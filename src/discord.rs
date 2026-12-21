//! Tout ce qui touche au Discord officiel :
//!   resources/app.asar            <- notre loader
//!   resources/_app.asar           <- l'app.asar d'origine de Discord (renomme)
//!   resources/discord-themes.asar <- le systeme de themes

use std::{
    fmt, fs, io,
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};

use crate::{paths, winutil, ASSET_LOADER, ASSET_THEMES};

/// Le loader pese quelques Ko, l'app.asar de Discord plusieurs Mo.
const LOADER_MAX_LEN: u64 = 256 * 1024;

#[derive(Clone, Debug)]
pub struct DiscordInstall {
    pub app_dir: PathBuf,
    pub resources: PathBuf,
    pub version: String,
}

impl DiscordInstall {
    pub fn app_asar(&self) -> PathBuf {
        self.resources.join("app.asar")
    }
    pub fn original_asar(&self) -> PathBuf {
        self.resources.join("_app.asar")
    }
    pub fn themes_asar(&self) -> PathBuf {
        self.resources.join(ASSET_THEMES)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    /// Discord introuvable
    NoDiscord,
    /// Discord est la, mais sans le systeme de themes
    NotApplied,
    /// Systeme en place et a jour
    Applied,
    /// Systeme en place mais les .asar different des derniers telecharges
    Outdated,
}

#[derive(Debug)]
pub enum ApplyError {
    /// Fichier verrouille : Discord tourne
    InUse(String),
    Missing(String),
    Io(String),
    Cancelled,
}

impl fmt::Display for ApplyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ApplyError::InUse(m) => write!(f, "File in use: {m}"),
            ApplyError::Missing(m) => write!(f, "{m}"),
            ApplyError::Io(m) => write!(f, "{m}"),
            ApplyError::Cancelled => write!(f, "Cancelled"),
        }
    }
}

fn classify(error: io::Error, context: &str) -> ApplyError {
    let text = format!("{context}: {error}");
    match error.raw_os_error() {
        Some(5) | Some(32) | Some(33) => ApplyError::InUse(text),
        _ if error.kind() == io::ErrorKind::PermissionDenied => ApplyError::InUse(text),
        _ => ApplyError::Io(text),
    }
}

// ---------------------------------------------------------------- recherche

fn parse_version(name: &str) -> Option<Vec<u32>> {
    name.strip_prefix("app-")?
        .split('.')
        .map(|part| part.parse().ok())
        .collect()
}

/// Tous les dossiers app-x.y.z de Discord, du plus recent au plus ancien.
pub fn installs() -> Vec<DiscordInstall> {
    let root = paths::discord_root();
    let mut found: Vec<(Vec<u32>, DiscordInstall)> = fs::read_dir(&root)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            let version = parse_version(&name)?;
            let app_dir = entry.path();
            let resources = app_dir.join("resources");
            resources.is_dir().then(|| {
                (
                    version,
                    DiscordInstall {
                        app_dir,
                        resources,
                        version: name.trim_start_matches("app-").to_string(),
                    },
                )
            })
        })
        .collect();
    found.sort_by(|a, b| b.0.cmp(&a.0));
    found.into_iter().map(|(_, install)| install).collect()
}

pub fn latest() -> Option<DiscordInstall> {
    installs().into_iter().next()
}

// ---------------------------------------------------------------- processus

pub fn is_running() -> bool {
    !winutil::find_processes("Discord.exe").is_empty()
}

/// Depuis combien de temps Discord tourne (le plus ancien processus).
pub fn running_for() -> Option<Duration> {
    winutil::find_processes("Discord.exe")
        .iter()
        .filter_map(|p| winutil::process_age(p.pid))
        .max()
}

/// Ferme Discord. Retourne true quand plus aucun processus ne tourne.
pub fn stop(timeout: Duration) -> bool {
    let started = Instant::now();
    while started.elapsed() < timeout {
        let procs = winutil::find_processes("Discord.exe");
        if procs.is_empty() {
            thread::sleep(Duration::from_millis(400));
            return true;
        }
        for p in procs {
            winutil::kill_process(p.pid);
        }
        thread::sleep(Duration::from_millis(500));
    }
    !is_running()
}

pub fn start() {
    let update = paths::discord_root().join("Update.exe");
    if update.exists() {
        let _ = winutil::spawn_detached(&update, &["--processStart", "Discord.exe"]);
    }
}

// ---------------------------------------------------------------- etat

fn is_loader(path: &Path) -> bool {
    fs::metadata(path)
        .map(|m| m.len() < LOADER_MAX_LEN)
        .unwrap_or(false)
}

fn same_file(a: &Path, b: &Path) -> bool {
    match (fs::metadata(a), fs::metadata(b)) {
        (Ok(ma), Ok(mb)) if ma.len() == mb.len() => match (fs::read(a), fs::read(b)) {
            (Ok(x), Ok(y)) => x == y,
            _ => false,
        },
        _ => false,
    }
}

pub fn status(install: Option<&DiscordInstall>, assets: &Path) -> Status {
    let Some(install) = install else {
        return Status::NoDiscord;
    };
    let app = install.app_asar();
    if !install.original_asar().exists()
        || !app.exists()
        || !is_loader(&app)
        || !install.themes_asar().exists()
    {
        return Status::NotApplied;
    }
    let up_to_date = same_file(&app, &assets.join(ASSET_LOADER))
        && same_file(&install.themes_asar(), &assets.join(ASSET_THEMES));
    if up_to_date || !assets.join(ASSET_LOADER).exists() {
        Status::Applied
    } else {
        Status::Outdated
    }
}

// ---------------------------------------------------------------- appliquer

fn copy_replace(src: &Path, dst: &Path) -> io::Result<()> {
    let tmp = dst.with_extension("asar.tmp");
    fs::copy(src, &tmp)?;
    fs::rename(&tmp, dst)
}

/// app.asar -> _app.asar, puis copie du loader et de discord-themes.asar a cote.
pub fn apply(install: &DiscordInstall, assets: &Path) -> Result<(), ApplyError> {
    let loader_src = assets.join(ASSET_LOADER);
    let themes_src = assets.join(ASSET_THEMES);
    for file in [&loader_src, &themes_src] {
        if !file.exists() {
            return Err(ApplyError::Missing(format!(
                "Missing file: {}",
                file.display()
            )));
        }
    }

    let app = install.app_asar();
    let original = install.original_asar();
    let mut renamed = false;

    if app.exists() && !is_loader(&app) {
        // c'est le vrai Discord (premiere fois, ou Discord vient de se mettre a jour)
        if original.exists() {
            fs::remove_file(&original).map_err(|e| classify(e, "remove old _app.asar"))?;
        }
        fs::rename(&app, &original).map_err(|e| classify(e, "rename app.asar to _app.asar"))?;
        renamed = true;
    } else if !original.exists() {
        return Err(ApplyError::Missing(
            "Discord's original app.asar was not found.".into(),
        ));
    }

    let result = copy_replace(&loader_src, &app)
        .map_err(|e| classify(e, "copy app.asar"))
        .and_then(|_| {
            copy_replace(&themes_src, &install.themes_asar())
                .map_err(|e| classify(e, "copy discord-themes.asar"))
        });

    if result.is_err() && renamed {
        // on remet Discord comme avant
        let _ = fs::remove_file(&app);
        let _ = fs::rename(&original, &app);
    }
    result
}

/// Remet Discord d'origine : supprime nos 2 fichiers, _app.asar redevient app.asar.
pub fn revert(install: &DiscordInstall) -> Result<(), ApplyError> {
    let app = install.app_asar();
    let original = install.original_asar();
    let themes = install.themes_asar();

    if original.exists() {
        if app.exists() {
            if is_loader(&app) {
                fs::remove_file(&app).map_err(|e| classify(e, "remove app.asar"))?;
                fs::rename(&original, &app).map_err(|e| classify(e, "restore app.asar"))?;
            } else {
                // Discord s'est mis a jour par dessus : _app.asar est perime
                fs::remove_file(&original).map_err(|e| classify(e, "remove _app.asar"))?;
            }
        } else {
            fs::rename(&original, &app).map_err(|e| classify(e, "restore app.asar"))?;
        }
    } else if app.exists() && is_loader(&app) {
        return Err(ApplyError::Missing(
            "Discord's original _app.asar is missing: reinstall Discord to repair it.".into(),
        ));
    }
    if themes.exists() {
        fs::remove_file(&themes).map_err(|e| classify(e, "remove discord-themes.asar"))?;
    }
    Ok(())
}

// ---------------------------------------------------------------- avec boite de dialogue

fn retry<T>(mut action: impl FnMut() -> Result<T, ApplyError>) -> Result<T, ApplyError> {
    let mut last = None;
    for _ in 0..4 {
        match action() {
            Ok(value) => return Ok(value),
            Err(ApplyError::InUse(m)) => {
                last = Some(ApplyError::InUse(m));
                thread::sleep(Duration::from_millis(500));
            }
            Err(other) => return Err(other),
        }
    }
    Err(last.unwrap_or(ApplyError::Cancelled))
}

fn ask_to_stop_discord(action: &str) -> bool {
    winutil::ask_yes_no(
        "Themes-Vault",
        &format!(
            "Discord is currently running and its files are locked.\n\n\
             Can I close Discord to {action}?\n\n\
             Discord will be restarted automatically afterwards."
        ),
    )
}

fn with_discord_closed(
    action: &str,
    mut job: impl FnMut() -> Result<(), ApplyError>,
) -> Result<(), ApplyError> {
    match retry(&mut job) {
        Err(ApplyError::InUse(reason)) if is_running() => {
            crate::log::write("discord", &format!("locked ({reason}), asking the user"));
            if !ask_to_stop_discord(action) {
                return Err(ApplyError::Cancelled);
            }
            if !stop(Duration::from_secs(12)) {
                return Err(ApplyError::Io("Discord could not be closed.".into()));
            }
            let result = retry(&mut job);
            start();
            result
        }
        other => other,
    }
}

/// Applique le systeme. Si Discord bloque : popup "je peux arreter Discord ?" (Oui / Non).
pub fn apply_interactive(install: &DiscordInstall, assets: &Path) -> Result<(), ApplyError> {
    with_discord_closed("install the themes", || apply(install, assets))
}

/// Retire le systeme de tous les dossiers app-* (avec la meme popup si besoin).
pub fn revert_all_interactive() -> Result<(), ApplyError> {
    with_discord_closed("restore the original Discord", || {
        for install in installs() {
            revert(&install)?;
        }
        Ok(())
    })
}

// ---------------------------------------------------------------- tests

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("tvl-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn fake(name: &str) -> (DiscordInstall, PathBuf) {
        let root = temp(name);
        let resources = root.join("app-1.0.9999").join("resources");
        fs::create_dir_all(&resources).unwrap();
        fs::write(resources.join("app.asar"), vec![7u8; 400_000]).unwrap();
        let assets = root.join("assets");
        fs::create_dir_all(&assets).unwrap();
        fs::write(assets.join(ASSET_LOADER), b"loader").unwrap();
        fs::write(assets.join(ASSET_THEMES), b"themes").unwrap();
        (
            DiscordInstall {
                app_dir: root.join("app-1.0.9999"),
                resources,
                version: "1.0.9999".into(),
            },
            assets,
        )
    }

    #[test]
    fn apply_then_revert() {
        let (inst, assets) = fake("apply");
        assert_eq!(status(Some(&inst), &assets), Status::NotApplied);
        apply(&inst, &assets).unwrap();
        assert_eq!(status(Some(&inst), &assets), Status::Applied);
        assert_eq!(fs::read(inst.app_asar()).unwrap(), b"loader");
        assert_eq!(fs::metadata(inst.original_asar()).unwrap().len(), 400_000);
        apply(&inst, &assets).unwrap();
        assert_eq!(fs::metadata(inst.original_asar()).unwrap().len(), 400_000);
        revert(&inst).unwrap();
        assert_eq!(fs::metadata(inst.app_asar()).unwrap().len(), 400_000);
        assert!(!inst.original_asar().exists() && !inst.themes_asar().exists());
        assert_eq!(status(Some(&inst), &assets), Status::NotApplied);
    }

    #[test]
    fn discord_update_over_patched_folder() {
        let (inst, assets) = fake("update");
        apply(&inst, &assets).unwrap();
        fs::write(inst.app_asar(), vec![9u8; 500_000]).unwrap();
        assert_eq!(status(Some(&inst), &assets), Status::NotApplied);
        apply(&inst, &assets).unwrap();
        assert_eq!(fs::metadata(inst.original_asar()).unwrap().len(), 500_000);
        assert_eq!(status(Some(&inst), &assets), Status::Applied);
    }

    #[test]
    fn outdated_when_assets_change() {
        let (inst, assets) = fake("outdated");
        apply(&inst, &assets).unwrap();
        fs::write(assets.join(ASSET_THEMES), b"themes v2").unwrap();
        assert_eq!(status(Some(&inst), &assets), Status::Outdated);
        apply(&inst, &assets).unwrap();
        assert_eq!(status(Some(&inst), &assets), Status::Applied);
    }

    #[test]
    fn version_order() {
        assert!(parse_version("app-1.0.9275") > parse_version("app-1.0.9274"));
        assert!(parse_version("app-1.0.10000") > parse_version("app-1.0.9999"));
        assert!(parse_version("Update.exe").is_none());
    }
}
