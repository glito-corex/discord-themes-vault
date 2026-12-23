//! Verification et installation des mises a jour (utilise par l'app ET l'updater).
//! Une mise a jour = les .asar (themes) + le client (themes-vault.exe, updater.exe, uninstall.exe).

use std::fs;

use crate::{
    config::{Settings, State},
    discord::{self, ApplyError},
    paths,
    release::{self, ReleaseInfo},
    winutil, ASSET_LOADER, ASSET_SETUP, ASSET_SETUP_SUM, ASSET_THEMES,
};

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Outcome {
    /// Installe dans Discord
    Applied,
    /// Telecharge, sera applique quand Discord sera ferme
    Pending,
    /// L'utilisateur a refuse de fermer Discord
    Cancelled,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    /// Popup "je peux arreter Discord ?" si necessaire
    Interactive,
    /// Ne ferme jamais Discord
    Silent,
}

#[derive(Debug, Clone, Copy)]
pub struct InstallResult {
    /// Etat des .asar dans Discord
    pub outcome: Outcome,
    /// Le nouvel installateur est lance : le programme appelant doit se fermer
    pub restart_needed: bool,
}

/// Version des .asar actuellement installes (VERSION du programme si rien n'est enregistre).
pub fn installed_version(state: &State) -> String {
    if state.installed_version.is_empty() {
        crate::VERSION.to_string()
    } else {
        state.installed_version.clone()
    }
}

pub fn latest_release(state: &State) -> Option<ReleaseInfo> {
    release::latest_stable(&state.releases).cloned()
}

/// Nouveaux .asar disponibles.
pub fn asset_update_available(state: &State) -> bool {
    !state.latest_version.is_empty()
        && release::is_newer(&state.latest_version, &installed_version(state))
}

/// Nouvelle version du client (themes-vault.exe, updater.exe, uninstall.exe).
pub fn client_update_available(state: &State) -> bool {
    !state.latest_version.is_empty() && release::is_newer(&state.latest_version, crate::VERSION)
}

pub fn update_available(state: &State) -> bool {
    asset_update_available(state) || client_update_available(state)
}

/// Interroge GitHub et memorise le resultat dans state.json.
pub fn check_now() -> Result<State, String> {
    match release::fetch_releases() {
        Ok(list) => {
            let latest = release::latest_stable(&list).cloned();
            Ok(State::update(|s| {
                s.last_checked = winutil::local_date();
                s.last_checked_unix = winutil::unix_now();
                s.last_error.clear();
                if let Some(l) = &latest {
                    s.latest_version = l.version().to_string();
                    s.latest_url = l.url.clone();
                }
                s.releases = list;
            }))
        }
        Err(error) => {
            State::update(|s| {
                s.last_checked_unix = winutil::unix_now();
                s.last_error = error.clone();
            });
            Err(error)
        }
    }
}

/// Telecharge app.asar + discord-themes.asar de la release dans le dossier assets.
pub fn download_assets(
    release: &ReleaseInfo,
    progress: &mut dyn FnMut(f32, String),
) -> Result<(), String> {
    let assets = paths::assets_dir(&paths::install_dir());
    let staging = assets.join("staging");
    let _ = fs::remove_dir_all(&staging);
    fs::create_dir_all(&staging).map_err(|e| e.to_string())?;

    let files = [ASSET_LOADER, ASSET_THEMES];
    for (index, file) in files.iter().enumerate() {
        let url = release::asset_url(&release.tag, file);
        let label = format!("Downloading {file}...");
        release::download(&url, &staging.join(file), &mut |done, total| {
            let part = total.map(|t| done as f32 / t as f32).unwrap_or(0.5);
            progress((index as f32 + part) / files.len() as f32, label.clone());
        })?;
    }
    for file in files {
        let from = staging.join(file);
        let to = assets.join(file);
        fs::copy(&from, &to).map_err(|e| format!("{file}: {e}"))?;
    }
    let _ = fs::remove_dir_all(&staging);
    Ok(())
}

/// Applique les .asar de assets/ sur le Discord le plus recent.
pub fn apply_to_discord(mode: Mode) -> Result<Outcome, String> {
    let Some(install) = discord::latest() else {
        return Err("Discord was not found on this computer.".into());
    };
    let assets = paths::assets_dir(&paths::install_dir());
    let result = match mode {
        Mode::Interactive => discord::apply_interactive(&install, &assets),
        Mode::Silent => discord::apply(&install, &assets),
    };
    match result {
        Ok(()) => Ok(Outcome::Applied),
        Err(ApplyError::InUse(_)) if mode == Mode::Silent => Ok(Outcome::Pending),
        Err(ApplyError::Cancelled) => Ok(Outcome::Cancelled),
        Err(other) => Err(other.to_string()),
    }
}

/// Dossier temporaire du nouvel installateur.
pub fn client_update_dir() -> std::path::PathBuf {
    std::env::temp_dir().join("themes-vault-update")
}

/// Premier mot d'un fichier .sha256 ("<hash>  nom").
fn expected_hash(text: &str) -> Option<String> {
    let word = text.split_whitespace().next()?.to_ascii_lowercase();
    (word.len() == 64 && word.chars().all(|c| c.is_ascii_hexdigit())).then_some(word)
}

/// Met a jour le client : telecharge themes-vault-setup.exe de la release, verifie son
/// SHA-256, puis le lance en mode silencieux (--update). C'est lui qui remplace themes-vault.exe,
/// updater.exe et uninstall.exe, puis relance l'updater (et l'app si elle etait ouverte).
pub fn update_client(
    release: &ReleaseInfo,
    progress: &mut dyn FnMut(f32, String),
) -> Result<(), String> {
    let dir = client_update_dir();
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let setup = dir.join(ASSET_SETUP);
    let sum_file = dir.join(ASSET_SETUP_SUM);

    progress(0.0, "Checking the new version...".into());
    release::download(
        &release::asset_url(&release.tag, ASSET_SETUP_SUM),
        &sum_file,
        &mut |_, _| {},
    )
    .map_err(|_| format!("{ASSET_SETUP_SUM} is missing from release {}.", release.tag))?;
    let expected = fs::read_to_string(&sum_file)
        .ok()
        .and_then(|text| expected_hash(&text))
        .ok_or_else(|| format!("{ASSET_SETUP_SUM} is not valid."))?;

    let label = "Downloading the new Themes-Vault...".to_string();
    release::download(
        &release::asset_url(&release.tag, ASSET_SETUP),
        &setup,
        &mut |done, total| {
            let part = total.map(|t| done as f32 / t as f32).unwrap_or(0.5);
            progress(part * 0.9, label.clone());
        },
    )?;

    progress(0.95, "Verifying the download...".into());
    if release::sha256_file(&setup)? != expected {
        let _ = fs::remove_dir_all(&dir);
        return Err("The downloaded update is corrupted (checksum mismatch). Nothing was changed.".into());
    }

    progress(1.0, "Starting the update...".into());
    let install_dir = paths::install_dir();
    winutil::spawn_detached(
        &setup,
        &["--update", "--dir", &install_dir.to_string_lossy()],
    )
    .map_err(|e| format!("Could not start the update: {e}"))?;
    crate::log::write("update", &format!("client update to {} started", release.tag));
    Ok(())
}

/// .asar puis, si besoin, client.
fn install_assets(
    release: &ReleaseInfo,
    mode: Mode,
    progress: &mut dyn FnMut(f32, String),
) -> Result<Outcome, String> {
    progress(0.0, format!("Downloading {}...", release.tag));
    download_assets(release, progress)?;
    State::update(|s| {
        s.record_install(release.version(), &winutil::local_date());
        s.pending_apply = true;
    });

    progress(1.0, "Applying to Discord...".into());
    let settings = Settings::load();
    let outcome = if settings.themes_enabled {
        apply_to_discord(mode)?
    } else {
        // themes coupes par l'utilisateur : on garde juste les fichiers a jour
        Outcome::Applied
    };
    State::update(|s| s.pending_apply = outcome == Outcome::Pending);
    crate::log::write(
        "update",
        &format!("assets {} installed -> {:?}", release.tag, outcome),
    );
    Ok(outcome)
}

/// Installe une release : les .asar (si nouveaux) puis le client (si nouveau).
pub fn install_release(
    release: &ReleaseInfo,
    mode: Mode,
    progress: &mut dyn FnMut(f32, String),
) -> Result<InstallResult, String> {
    let state = State::load();
    let need_assets = release::is_newer(release.version(), &installed_version(&state));
    let need_client = release::is_newer(release.version(), crate::VERSION);

    let mut outcome = Outcome::Applied;
    if need_assets {
        let span = if need_client { 0.5 } else { 1.0 };
        let mut scaled = |p: f32, label: String| progress(p * span, label);
        outcome = install_assets(release, mode, &mut scaled)?;
    }

    let mut restart_needed = false;
    if need_client {
        let base = if need_assets { 0.5 } else { 0.0 };
        let mut scaled = |p: f32, label: String| progress(base + p * (1.0 - base), label);
        update_client(release, &mut scaled)?;
        restart_needed = true;
    }
    Ok(InstallResult {
        outcome,
        restart_needed,
    })
}
