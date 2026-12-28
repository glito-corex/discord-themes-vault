//! Installation et desinstallation (utilisees par themes-vault-setup.exe et uninstall.exe).

use std::{
    fs,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::Duration,
};

use crate::{
    config::{Settings, State},
    discord::{self, ApplyError},
    paths, release, update, winutil, APP_NAME, ASSET_LOADER, ASSET_THEMES, EXE_APP, EXE_UNINSTALL,
    EXE_UPDATER,
};

const RUN_NAME_UPDATER: &str = "Themes-Vault Updater";
const RUN_NAME_APP: &str = "Themes-Vault";

pub struct Payload {
    pub app: &'static [u8],
    pub updater: &'static [u8],
    pub uninstall: &'static [u8],
}

impl Payload {
    pub fn is_complete(&self) -> bool {
        !self.app.is_empty() && !self.updater.is_empty() && !self.uninstall.is_empty()
    }
}

#[derive(Clone)]
pub struct Options {
    pub dir: PathBuf,
    pub desktop_shortcut: bool,
    pub start_menu_shortcut: bool,
    pub launch_at_startup: bool,
}

pub struct Report {
    /// Le systeme de themes est en place dans Discord
    pub applied: bool,
    pub note: Option<String>,
}

fn same_dir(a: &Path, b: &Path) -> bool {
    a.to_string_lossy()
        .trim_end_matches('\\')
        .eq_ignore_ascii_case(b.to_string_lossy().trim_end_matches('\\'))
}

/// Ferme nos propres programmes installes dans `dir` (sauf le processus courant).
pub fn stop_our_processes(dir: &Path) {
    let me = std::process::id();
    for name in [EXE_APP, EXE_UPDATER, EXE_UNINSTALL] {
        for process in winutil::find_processes(name) {
            if process.pid == me {
                continue;
            }
            let ours = winutil::process_path(process.pid)
                .and_then(|p| p.parent().map(|d| same_dir(d, dir)))
                .unwrap_or(false);
            if ours {
                winutil::kill_process(process.pid);
            }
        }
    }
    thread::sleep(Duration::from_millis(600));
}

fn write_exe(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let tmp = path.with_extension("exe.new");
    fs::write(&tmp, bytes).map_err(|e| format!("{}: {e}", path.display()))?;
    fs::rename(&tmp, path).map_err(|e| format!("{}: {e}", path.display()))?;
    match fs::metadata(path) {
        Ok(meta) if meta.len() == bytes.len() as u64 => Ok(()),
        _ => Err(format!("{}: the file was not written correctly", path.display())),
    }
}

fn dir_size_kb(dir: &Path) -> u32 {
    let total: u64 = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.metadata().ok())
        .map(|m| if m.is_file() { m.len() } else { 0 })
        .sum();
    (total / 1024) as u32
}

pub fn install(
    options: &Options,
    payload: &Payload,
    progress: &mut dyn FnMut(f32, &str),
) -> Result<Report, String> {
    if !payload.is_complete() {
        return Err("This setup was built without its payload (development build).".into());
    }
    let dir = &options.dir;
    let assets = paths::assets_dir(dir);

    progress(0.02, "Looking for Discord...");
    let discord = discord::latest().ok_or(
        "Discord was not found. Install Discord first (expected in %LOCALAPPDATA%\\Discord).",
    )?;

    progress(0.06, "Stopping previous Themes-Vault processes...");
    stop_our_processes(dir);

    progress(0.10, "Copying Themes-Vault...");
    fs::create_dir_all(&assets).map_err(|e| format!("{}: {e}", assets.display()))?;
    write_exe(&dir.join(EXE_APP), payload.app)?;
    write_exe(&dir.join(EXE_UPDATER), payload.updater)?;
    write_exe(&dir.join(EXE_UNINSTALL), payload.uninstall)?;

    // Les .asar ne changent pas a chaque version du client : on prend la release la plus
    // recente qui les contient (pas forcement celle de ce setup).
    progress(0.14, "Looking for the latest theme files...");
    let state = update::check_now()
        .map_err(|e| format!("Could not read the releases on GitHub: {e}"))?;
    let theme_release = update::latest_assets_release(&state).ok_or(
        "No GitHub release contains app.asar and discord-themes.asar yet.",
    )?;

    let files = [ASSET_LOADER, ASSET_THEMES];
    for (index, file) in files.iter().enumerate() {
        let asset = theme_release
            .asset(file)
            .ok_or_else(|| format!("{file} is missing from release {}.", theme_release.tag))?;
        let label = format!("Downloading {file}...");
        let base = 0.16 + 0.54 * index as f32 / files.len() as f32;
        let span = 0.54 / files.len() as f32;
        progress(base, &label);
        release::download(&asset.url, &assets.join(file), &mut |done, total| {
            let part = total.map(|t| done as f32 / t as f32).unwrap_or(0.5);
            progress(base + span * part, &label);
        })?;
    }

    progress(0.72, "Saving settings...");
    let mut settings = Settings::load();
    settings.launch_at_startup = options.launch_at_startup;
    settings.themes_enabled = true;
    settings.save()?;
    // installed_version = version des .asar (celle de la release qui les contient)
    State::update(|s| s.record_install(theme_release.version(), &winutil::local_date()));

    progress(0.78, "Applying to Discord...");
    let mut report = Report {
        applied: true,
        note: None,
    };
    match discord::apply_interactive(&discord, &assets) {
        Ok(()) => {}
        Err(ApplyError::Cancelled) => {
            report.applied = false;
            report.note = Some(
                "Discord was left open, so the themes are not applied yet. Open Themes-Vault and use \"Apply now\" when you are ready."
                    .into(),
            );
        }
        Err(other) => {
            report.applied = false;
            report.note = Some(format!(
                "Themes-Vault is installed, but applying it to Discord failed: {other}"
            ));
        }
    }

    progress(0.88, "Creating shortcuts...");
    let exe = dir.join(EXE_APP);
    if options.desktop_shortcut {
        let lnk = winutil::desktop_dir().join(format!("{APP_NAME}.lnk"));
        winutil::create_shortcut(&lnk, &exe, "", &exe, "Themes-Vault - Discord theme manager")?;
    }
    if options.start_menu_shortcut {
        let folder = paths::start_menu_dir();
        let _ = fs::create_dir_all(&folder);
        let lnk = folder.join(format!("{APP_NAME}.lnk"));
        winutil::create_shortcut(&lnk, &exe, "", &exe, "Themes-Vault - Discord theme manager")?;
    }

    progress(0.94, "Registering Themes-Vault...");
    winutil::write_uninstall_entry(dir, crate::VERSION, dir_size_kb(dir) + dir_size_kb(&assets))?;
    winutil::set_run_entry(
        RUN_NAME_UPDATER,
        &format!("\"{}\"", dir.join(EXE_UPDATER).display()),
    )?;
    if options.launch_at_startup {
        winutil::set_run_entry(RUN_NAME_APP, &format!("\"{}\" --minimized", exe.display()))?;
    } else {
        winutil::remove_run_entry(RUN_NAME_APP);
    }

    progress(0.98, "Starting the updater...");
    let _ = winutil::spawn_detached(&dir.join(EXE_UPDATER), &[]);

    progress(1.0, "Done.");
    Ok(report)
}

fn our_process_running(dir: &Path, name: &str) -> bool {
    let me = std::process::id();
    winutil::find_processes(name).iter().any(|p| {
        p.pid != me
            && winutil::process_path(p.pid)
                .and_then(|path| path.parent().map(|d| same_dir(d, dir)))
                .unwrap_or(false)
    })
}

/// Mise a jour du client (themes-vault-setup.exe --update) : remplace les 3 programmes,
/// puis relance l'updater (et l'application si elle etait ouverte).
pub fn update_client(dir: &Path, payload: &Payload) -> Result<(), String> {
    if !payload.is_complete() {
        return Err("This update package is incomplete.".into());
    }
    let app_was_running = our_process_running(dir, EXE_APP);
    stop_our_processes(dir);

    let result = (|| -> Result<(), String> {
        for (name, bytes) in [
            (EXE_APP, payload.app),
            (EXE_UPDATER, payload.updater),
            (EXE_UNINSTALL, payload.uninstall),
        ] {
            let path = dir.join(name);
            let mut last = write_exe(&path, bytes);
            for _ in 0..10 {
                if last.is_ok() {
                    break;
                }
                thread::sleep(Duration::from_millis(500));
                last = write_exe(&path, bytes);
            }
            last?;
        }
        let assets = paths::assets_dir(dir);
        let _ = winutil::write_uninstall_entry(
            dir,
            crate::VERSION,
            dir_size_kb(dir) + dir_size_kb(&assets),
        );
        let _ = winutil::set_run_entry(
            RUN_NAME_UPDATER,
            &format!("\"{}\"", dir.join(EXE_UPDATER).display()),
        );
        Ok(())
    })();

    // quoi qu'il arrive, l'updater doit tourner a nouveau
    let _ = winutil::spawn_detached(&dir.join(EXE_UPDATER), &[]);
    if app_was_running {
        let _ = winutil::spawn_detached(&dir.join(EXE_APP), &[]);
    }
    result
}

/// Active / coupe le demarrage automatique de l'application (reglage "Launch at startup").
pub fn set_app_autostart(enabled: bool) {
    if enabled {
        let exe = paths::install_dir().join(EXE_APP);
        let _ = winutil::set_run_entry(RUN_NAME_APP, &format!("\"{}\" --minimized", exe.display()));
    } else {
        winutil::remove_run_entry(RUN_NAME_APP);
    }
}

pub enum UninstallResult {
    Done,
    Cancelled,
}

pub fn uninstall(dir: &Path, delete_user_data: bool) -> Result<UninstallResult, String> {
    // 1) Discord d'origine (peut demander de fermer Discord)
    match discord::revert_all_interactive() {
        Ok(()) => {}
        Err(ApplyError::Cancelled) => return Ok(UninstallResult::Cancelled),
        Err(other) => return Err(other.to_string()),
    }

    // 2) nos programmes
    stop_our_processes(dir);
    winutil::remove_run_entry(RUN_NAME_UPDATER);
    winutil::remove_run_entry(RUN_NAME_APP);
    winutil::remove_uninstall_entry();
    let _ = fs::remove_file(winutil::desktop_dir().join(format!("{APP_NAME}.lnk")));
    let _ = fs::remove_file(paths::start_menu_dir().join(format!("{APP_NAME}.lnk")));

    // 3) donnees utilisateur (optionnel)
    if delete_user_data {
        let _ = fs::remove_dir_all(paths::discord_themes_data());
        let _ = fs::remove_dir_all(paths::data_dir());
    }

    // 4) le dossier d'installation (nous sommes dedans : suppression differee)
    let command = format!(
        "/C ping 127.0.0.1 -n 3 >nul & rmdir /S /Q \"{}\"",
        dir.display()
    );
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    Command::new("cmd.exe")
        .raw_arg(command)
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(UninstallResult::Done)
}
