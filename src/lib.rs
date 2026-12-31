//! Themes-Vault : code partage entre l'installateur, l'application,
//! l'updater et le desinstallateur.

pub mod config;
pub mod discord;
pub mod icon;
pub mod install;
pub mod log;
pub mod paths;
pub mod release;
pub mod ui;
pub mod update;
pub mod winutil;

pub const APP_NAME: &str = "Themes-Vault";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const DEVELOPER: &str = "Corex Institut";
pub const LICENSE_NAME: &str = "GNU GPL v3.0";
pub const GITHUB_REPO: &str = "glito-corex/discord-themes-vault";
pub const GITHUB_URL: &str = "https://github.com/glito-corex/discord-themes-vault";
pub const DOCS_URL: &str = "https://glito-corex.github.io/discord-themes-vault/";

/// Noms des fichiers publies dans chaque release GitHub.
pub const ASSET_LOADER: &str = "app.asar";
pub const ASSET_THEMES: &str = "discord-themes.asar";
/// Installateur publie dans chaque release : sert aussi a mettre a jour le client.
pub const ASSET_SETUP: &str = "themes-vault-setup.exe";
/// Son empreinte SHA-256 (verifiee avant de lancer quoi que ce soit).
pub const ASSET_SETUP_SUM: &str = "themes-vault-setup.exe.sha256";

/// Noms des executables installes.
pub const EXE_APP: &str = "themes-vault.exe";
pub const EXE_UPDATER: &str = "updater.exe";
pub const EXE_UNINSTALL: &str = "uninstall.exe";
