//! Reglages (settings.json) et etat (state.json).

use std::{fs, path::Path};

use serde::{de::DeserializeOwned, Deserialize, Serialize};

use crate::{paths, release::ReleaseInfo};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Settings {
    /// Lancer Themes-Vault au demarrage de Windows
    pub launch_at_startup: bool,
    /// Reduire dans la zone de notification au lieu de la barre des taches
    pub minimize_to_tray: bool,
    /// Verifier les mises a jour automatiquement (updater)
    pub check_updates: bool,
    /// Telecharger et installer les mises a jour sans demander (auto-update)
    pub auto_update: bool,
    /// Prevenir l'utilisateur quand une mise a jour existe
    pub notify_update: bool,
    /// Prevenir quand un theme / une mise a jour vient d'etre installe
    pub notify_installed: bool,
    /// Reappliquer le systeme quand Discord se met a jour
    pub reapply_after_discord_update: bool,
    /// Systeme de themes actif dans Discord (false = Discord d'origine)
    pub themes_enabled: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            launch_at_startup: false,
            minimize_to_tray: true,
            check_updates: true,
            auto_update: false,
            notify_update: true,
            notify_installed: false,
            reapply_after_discord_update: true,
            themes_enabled: true,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct HistoryEntry {
    pub version: String,
    pub date: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct State {
    pub installed_version: String,
    pub history: Vec<HistoryEntry>,
    /// "Dec 19, 2026"
    pub last_checked: String,
    /// secondes depuis 1970
    pub last_checked_unix: u64,
    pub latest_version: String,
    pub latest_url: String,
    pub last_error: String,
    pub releases: Vec<ReleaseInfo>,
    /// Une mise a jour est telechargee mais pas encore appliquee (Discord ouvert)
    pub pending_apply: bool,
    /// Derniere version du client dont l'installation a ete lancee (anti-boucle)
    pub client_attempt: String,
    /// Identifiant GitHub de l'installateur utilise pour cette tentative
    pub client_attempt_asset: u64,
}

fn read_json<T: DeserializeOwned + Default>(path: &Path) -> T {
    fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(text.trim_start_matches('\u{feff}')).ok())
        .unwrap_or_default()
}

fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let text = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, text).map_err(|e| e.to_string())?;
    fs::rename(&tmp, path).map_err(|e| e.to_string())
}

impl Settings {
    pub fn load() -> Self {
        read_json(&paths::settings_file())
    }
    pub fn save(&self) -> Result<(), String> {
        write_json(&paths::settings_file(), self)
    }
}

impl State {
    pub fn load() -> Self {
        read_json(&paths::state_file())
    }
    pub fn save(&self) -> Result<(), String> {
        write_json(&paths::state_file(), self)
    }
    /// Relit, applique la modification, sauvegarde (limite les ecrasements entre processus).
    pub fn update(change: impl FnOnce(&mut State)) -> State {
        let mut state = State::load();
        change(&mut state);
        let _ = state.save();
        state
    }
    pub fn record_install(&mut self, version: &str, date: &str) {
        self.installed_version = version.to_string();
        if !self.history.iter().any(|h| h.version == version) {
            self.history.insert(
                0,
                HistoryEntry {
                    version: version.to_string(),
                    date: date.to_string(),
                },
            );
        }
        self.history.truncate(20);
    }
}
