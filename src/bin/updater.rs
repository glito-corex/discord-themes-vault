//! updater.exe : tourne en arriere plan, tout le temps.
//!  - verifie les mises a jour (meme si Discord est ferme)
//!  - auto-update ON  : installe tout seul
//!  - auto-update OFF : previent l'utilisateur quand Discord est lance et initialise
//!  - remet le systeme en place apres une mise a jour de Discord

#![windows_subsystem = "windows"]

use std::{
    fs,
    panic::{catch_unwind, AssertUnwindSafe},
    thread,
    time::{Duration, SystemTime},
};

use tvl::{
    config::{Settings, State},
    discord::{self, ApplyError, Status},
    log, paths,
    update::{self, Mode, Outcome},
    winutil, ASSET_LOADER,
};

const TICK: Duration = Duration::from_secs(15);
/// Verification GitHub toutes les 6 h (30 min apres une erreur).
const CHECK_EVERY: u64 = 6 * 3600;
const CHECK_RETRY: u64 = 30 * 60;
/// Discord est considere comme "initialise" apres ce delai.
const DISCORD_READY_AFTER: Duration = Duration::from_secs(25);
/// Un nouveau dossier app-x.y.z doit etre stable avant qu'on y touche.
const FOLDER_SETTLED: Duration = Duration::from_secs(45);

#[derive(Default)]
struct Memory {
    /// (version proposee, pid de Discord) : on ne demande qu'une fois par session Discord
    prompted: Option<(String, u32)>,
    last_install_attempt: Option<std::time::Instant>,
    last_apply_error: String,
}

fn main() {
    let Some(_guard) = winutil::single_instance("Local\\ThemesVaultUpdater") else {
        return;
    };
    log::write("updater", &format!("started (v{})", tvl::VERSION));
    // reste d'une mise a jour precedente
    let _ = fs::remove_dir_all(update::client_update_dir());

    let mut memory = Memory::default();
    loop {
        let result = catch_unwind(AssertUnwindSafe(|| tick(&mut memory)));
        if result.is_err() {
            log::write("updater", "internal error, continuing");
        }
        thread::sleep(TICK);
    }
}

fn tick(memory: &mut Memory) {
    let settings = Settings::load();

    check_for_updates(&settings);
    keep_discord_patched(&settings, memory);
    handle_update(&settings, memory);
}

// ---------------------------------------------------------------- 1. verification

fn check_for_updates(settings: &Settings) {
    if !settings.check_updates {
        return;
    }
    let state = State::load();
    let interval = if state.last_error.is_empty() {
        CHECK_EVERY
    } else {
        CHECK_RETRY
    };
    if winutil::unix_now().saturating_sub(state.last_checked_unix) < interval {
        return;
    }
    match update::check_now() {
        Ok(state) => log::write(
            "updater",
            &format!(
                "check ok: latest={} installed={}",
                state.latest_version,
                update::installed_version(&state)
            ),
        ),
        Err(error) => log::write("updater", &format!("check failed: {error}")),
    }
}

// ---------------------------------------------------------------- 2. Discord

fn folder_is_settled(install: &discord::DiscordInstall) -> bool {
    fs::metadata(install.app_asar())
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| SystemTime::now().duration_since(t).ok())
        .map(|age| age >= FOLDER_SETTLED)
        .unwrap_or(false)
}

/// Discord vient de se mettre a jour (nouveau dossier) ou un fichier est perime : on reapplique.
fn keep_discord_patched(settings: &Settings, memory: &mut Memory) {
    if !settings.themes_enabled {
        return;
    }
    let assets = paths::assets_dir(&paths::install_dir());
    if !assets.join(ASSET_LOADER).exists() {
        return;
    }
    let Some(install) = discord::latest() else {
        return;
    };
    let status = discord::status(Some(&install), &assets);
    let pending = State::load().pending_apply;

    let needed = match status {
        Status::NotApplied => settings.reapply_after_discord_update && folder_is_settled(&install),
        Status::Outdated => true,
        _ => pending,
    };
    if !needed {
        if status == Status::Applied && pending {
            State::update(|s| s.pending_apply = false);
        }
        return;
    }

    match discord::apply(&install, &assets) {
        Ok(()) => {
            memory.last_apply_error.clear();
            State::update(|s| s.pending_apply = false);
            log::write(
                "updater",
                &format!("applied to Discord {} ({:?})", install.version, status),
            );
        }
        // Discord utilise ces fichiers : on reessaie au prochain passage
        Err(ApplyError::InUse(_)) => {}
        Err(error) => {
            let text = error.to_string();
            if text != memory.last_apply_error {
                log::write("updater", &format!("apply failed: {text}"));
                memory.last_apply_error = text;
            }
        }
    }
}

// ---------------------------------------------------------------- 3. mises a jour

fn handle_update(settings: &Settings, memory: &mut Memory) {
    if !settings.check_updates {
        return;
    }
    let state = State::load();
    let Some(pending) = update::pending_auto(&state) else {
        return;
    };
    let tag = format!("v{}", pending.version);

    if settings.auto_update {
        // auto-update : meme si Discord est ferme, et sans rien demander
        let recently_tried = memory
            .last_install_attempt
            .is_some_and(|t| t.elapsed() < Duration::from_secs(10 * 60));
        if recently_tried {
            return;
        }
        memory.last_install_attempt = Some(std::time::Instant::now());
        log::write(
            "updater",
            &format!(
                "auto-update to {tag} (assets: {}, client: {})",
                pending.assets.is_some(),
                pending.client.is_some()
            ),
        );
        match update::install_updates(Mode::Silent, false, &mut |_, _| {}) {
            Ok(done) if done.restart_needed => restart_for_client_update(),
            Ok(done) => {
                if settings.notify_installed {
                    winutil::info("Themes-Vault", &installed_message(&tag, done.outcome));
                }
            }
            Err(error) => log::write("updater", &format!("auto-update failed: {error}")),
        }
        return;
    }

    if !settings.notify_update {
        return;
    }
    // pas d'auto-update : on previent, mais seulement quand Discord est lance et initialise
    let Some(age) = discord::running_for() else {
        return;
    };
    if age < DISCORD_READY_AFTER {
        return;
    }
    let session = main_discord_pid();
    let key = (pending.version.clone(), session);
    if memory.prompted.as_ref() == Some(&key) {
        return;
    }
    memory.prompted = Some(key);

    let current = if pending.client.is_some() {
        tvl::VERSION.to_string()
    } else {
        update::installed_version(&state)
    };
    let wants = winutil::ask_yes_no(
        "Themes-Vault update",
        &format!(
            "Themes-Vault {tag} is available (you have v{current}).\n\nDo you want to update now?"
        ),
    );
    if !wants {
        log::write("updater", "update declined by the user");
        return;
    }
    match update::install_updates(Mode::Interactive, false, &mut |_, _| {}) {
        Ok(done) if done.restart_needed => restart_for_client_update(),
        Ok(done) => {
            if settings.notify_installed || done.outcome != Outcome::Applied {
                winutil::info("Themes-Vault", &installed_message(&tag, done.outcome));
            }
        }
        Err(error) => winutil::error(
            "Themes-Vault update",
            &format!("The update failed:\n\n{error}"),
        ),
    }
}

/// Le nouvel installateur est lance : il remplace updater.exe, donc on se ferme.
fn restart_for_client_update() -> ! {
    log::write("updater", "closing for the client update");
    std::process::exit(0)
}

fn installed_message(tag: &str, outcome: Outcome) -> String {
    match outcome {
        Outcome::Applied => format!("Themes-Vault was updated to {tag}."),
        Outcome::Pending => format!(
            "Themes-Vault {tag} was downloaded. It will be applied as soon as Discord is closed."
        ),
        Outcome::Cancelled => format!(
            "Themes-Vault {tag} was downloaded but not applied because Discord stayed open. It will be applied the next time Discord is closed."
        ),
    }
}

/// Identifiant de la session Discord en cours (processus le plus ancien).
fn main_discord_pid() -> u32 {
    winutil::find_processes("Discord.exe")
        .into_iter()
        .filter_map(|p| winutil::process_age(p.pid).map(|age| (age, p.pid)))
        .max()
        .map(|(_, pid)| pid)
        .unwrap_or(0)
}
