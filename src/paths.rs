//! Emplacements des fichiers.

use std::{
    env, fs,
    path::{Path, PathBuf},
};

fn env_path(name: &str) -> PathBuf {
    env::var_os(name).map(PathBuf::from).unwrap_or_default()
}

pub fn local_app_data() -> PathBuf {
    env_path("LOCALAPPDATA")
}

pub fn roaming_app_data() -> PathBuf {
    env_path("APPDATA")
}

/// Dossier d'installation propose par defaut : %LOCALAPPDATA%\themes-vault
pub fn default_install_dir() -> PathBuf {
    local_app_data().join("themes-vault")
}

/// Dossier de l'installation en cours = dossier de l'executable.
pub fn install_dir() -> PathBuf {
    env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_else(default_install_dir)
}

/// Fichiers .asar telecharges (copie de reference), a cote des executables.
pub fn assets_dir(install: &Path) -> PathBuf {
    install.join("assets")
}

/// Reglages, etat et logs : %APPDATA%\themes-vault
pub fn data_dir() -> PathBuf {
    let dir = roaming_app_data().join("themes-vault");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn settings_file() -> PathBuf {
    data_dir().join("settings.json")
}

pub fn state_file() -> PathBuf {
    data_dir().join("state.json")
}

pub fn log_dir() -> PathBuf {
    let dir = data_dir().join("logs");
    let _ = fs::create_dir_all(&dir);
    dir
}

/// Dossier des themes utilises par le systeme charge dans Discord.
pub fn discord_themes_data() -> PathBuf {
    roaming_app_data().join("discord-themes")
}

/// Racine de Discord : %LOCALAPPDATA%\Discord
/// (TVL_DISCORD_ROOT permet de tester sur un faux dossier.)
pub fn discord_root() -> PathBuf {
    match env::var_os("TVL_DISCORD_ROOT") {
        Some(p) if !p.is_empty() => PathBuf::from(p),
        _ => local_app_data().join("Discord"),
    }
}

pub fn start_menu_dir() -> PathBuf {
    roaming_app_data().join("Microsoft/Windows/Start Menu/Programs")
}

pub fn desktop_dir() -> PathBuf {
    env_path("USERPROFILE").join("Desktop")
}
