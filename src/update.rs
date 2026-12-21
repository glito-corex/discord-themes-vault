//! Verification et installation des mises a jour (utilise par l'app ET l'updater).

use std::fs;

use crate::{
    config::{Settings, State},
    discord::{self, ApplyError},
    paths,
    release::{self, ReleaseInfo},
    winutil, ASSET_LOADER, ASSET_THEMES,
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

/// Version actuellement installee (VERSION du programme si rien n'est enregistre).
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

pub fn update_available(state: &State) -> bool {
    !state.latest_version.is_empty()
        && release::is_newer(&state.latest_version, &installed_version(state))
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

/// Telecharge puis applique une release.
pub fn install_release(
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
        &format!("installed {} -> {:?}", release.tag, outcome),
    );
    Ok(outcome)
}
