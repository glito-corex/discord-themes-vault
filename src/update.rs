//! Verification et installation des mises a jour (utilise par l'app ET l'updater).
//!
//! Deux choses se mettent a jour separement :
//!   - les .asar (themes)  : seulement si une release en contient de plus recents ;
//!   - le client           : themes-vault.exe, updater.exe, uninstall.exe (via l'installateur).
//! Une release "client seul" ne declenche donc aucun telechargement de .asar.

use std::fs;

use crate::{
    config::{Settings, State},
    discord::{self, ApplyError},
    paths,
    release::{self, ReleaseInfo},
    winutil, ASSET_LOADER, ASSET_SETUP, ASSET_THEMES,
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

/// Ce qu'il y a a installer.
#[derive(Debug, Clone)]
pub struct Pending {
    /// version la plus recente parmi les deux (ex. "1.1.0")
    pub version: String,
    /// release des nouveaux .asar (None = les .asar sont a jour)
    pub assets: Option<ReleaseInfo>,
    /// release du nouveau client (None = le client est a jour)
    pub client: Option<ReleaseInfo>,
}

/// Version des .asar actuellement installes (VERSION du programme si rien n'est enregistre).
pub fn installed_version(state: &State) -> String {
    if state.installed_version.is_empty() {
        crate::VERSION.to_string()
    } else {
        state.installed_version.clone()
    }
}

/// La release la plus recente (tous types confondus).
pub fn latest_release(state: &State) -> Option<ReleaseInfo> {
    release::latest_stable(&state.releases).cloned()
}

/// La release la plus recente qui contient app.asar et discord-themes.asar (peu importe sa version).
pub fn latest_assets_release(state: &State) -> Option<ReleaseInfo> {
    release::latest_where(&state.releases, |r| r.has_theme_assets()).cloned()
}

/// La release la plus recente qui contient des .asar, si elle est plus recente que les notres.
fn newer_assets(state: &State) -> Option<ReleaseInfo> {
    release::latest_where(&state.releases, |r| r.has_theme_assets())
        .filter(|r| release::is_newer(r.version(), &installed_version(state)))
        .cloned()
}

/// La release la plus recente qui contient l'installateur, si elle est plus recente que nous.
fn newer_client(state: &State) -> Option<ReleaseInfo> {
    release::latest_where(&state.releases, |r| r.setup_asset().is_some())
        .filter(|r| release::is_newer(r.version(), crate::VERSION))
        .cloned()
}

fn make_pending(assets: Option<ReleaseInfo>, client: Option<ReleaseInfo>) -> Option<Pending> {
    let version = match (&assets, &client) {
        (None, None) => return None,
        (Some(a), None) => a.version().to_string(),
        (None, Some(c)) => c.version().to_string(),
        (Some(a), Some(c)) => {
            if release::is_newer(a.version(), c.version()) {
                a.version().to_string()
            } else {
                c.version().to_string()
            }
        }
    };
    Some(Pending {
        version,
        assets,
        client,
    })
}

/// Tout ce qui est disponible (demande manuelle de l'utilisateur).
pub fn pending(state: &State) -> Option<Pending> {
    make_pending(newer_assets(state), newer_client(state))
}

/// Le client a deja ete "mis a jour" vers cette version, mais il se voit toujours plus ancien :
/// le nouvel installateur a ete compile avec un autre numero de version (Cargo.toml).
pub fn client_update_stuck(state: &State) -> Option<String> {
    let attempt = &state.client_attempt;
    if attempt.is_empty() || !release::is_newer(attempt, crate::VERSION) {
        return None;
    }
    // L'installateur a-t-il ete remplace depuis (nouvelle compilation, meme tag) ? Alors on reessaie.
    let replaced = newer_client(state)
        .and_then(|c| c.setup_asset().map(|a| a.id))
        .is_some_and(|id| id != 0 && id != state.client_attempt_asset);
    (!replaced).then(|| attempt.clone())
}

/// Comme `pending`, sans reessayer en boucle une mise a jour du client qui n'a pas change la version.
pub fn pending_auto(state: &State) -> Option<Pending> {
    let client = newer_client(state).filter(|c| match client_update_stuck(state) {
        Some(stuck) => release::is_newer(c.version(), &stuck),
        None => true,
    });
    make_pending(newer_assets(state), client)
}

pub fn update_available(state: &State) -> bool {
    pending(state).is_some()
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
        let asset = release
            .asset(file)
            .ok_or_else(|| format!("{file} is not part of release {}.", release.tag))?;
        let label = format!("Downloading {file}...");
        release::download(&asset.url, &staging.join(file), &mut |done, total| {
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

/// Met a jour le client : telecharge l'installateur de la release, verifie son SHA-256,
/// puis le lance en mode silencieux (--update). C'est lui qui remplace themes-vault.exe,
/// updater.exe et uninstall.exe, puis relance l'updater (et l'app si elle etait ouverte).
pub fn update_client(
    release: &ReleaseInfo,
    progress: &mut dyn FnMut(f32, String),
) -> Result<(), String> {
    let setup_asset = release
        .setup_asset()
        .ok_or_else(|| format!("Release {} has no installer (setup.exe).", release.tag))?;
    let sum_name = format!("{}.sha256", setup_asset.name);
    let sum_asset = release.asset(&sum_name).ok_or_else(|| {
        format!("{sum_name} is missing from release {}: the update was not installed.", release.tag)
    })?;

    let dir = client_update_dir();
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let setup = dir.join(ASSET_SETUP);
    let sum_file = dir.join("setup.sha256");

    progress(0.0, "Checking the new version...".into());
    release::download(&sum_asset.url, &sum_file, &mut |_, _| {})?;
    let expected = fs::read_to_string(&sum_file)
        .ok()
        .and_then(|text| expected_hash(&text))
        .ok_or_else(|| format!("{sum_name} is not valid."))?;

    let label = "Downloading the new Themes-Vault...".to_string();
    release::download(&setup_asset.url, &setup, &mut |done, total| {
        let part = total.map(|t| done as f32 / t as f32).unwrap_or(0.5);
        progress(part * 0.9, label.clone());
    })?;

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
    let asset_id = setup_asset.id;
    State::update(|s| {
        s.client_attempt = release.version().to_string();
        s.client_attempt_asset = asset_id;
    });
    crate::log::write("update", &format!("client update to {} started", release.tag));
    Ok(())
}

/// Installe les nouveaux .asar d'une release.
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

/// Installe tout ce qui est en attente : les .asar (s'il y en a de nouveaux), puis le client.
/// `manual` = clic de l'utilisateur : on reessaie meme une mise a jour du client deja tentee.
pub fn install_updates(
    mode: Mode,
    manual: bool,
    progress: &mut dyn FnMut(f32, String),
) -> Result<InstallResult, String> {
    if manual {
        State::update(|s| s.client_attempt.clear());
    }
    let state = State::load();
    let todo = if manual {
        pending(&state)
    } else {
        pending_auto(&state)
    };
    let Some(todo) = todo else {
        return Ok(InstallResult {
            outcome: Outcome::Applied,
            restart_needed: false,
        });
    };

    let mut outcome = Outcome::Applied;
    if let Some(release) = &todo.assets {
        let span = if todo.client.is_some() { 0.5 } else { 1.0 };
        let mut scaled = |p: f32, label: String| progress(p * span, label);
        outcome = install_assets(release, mode, &mut scaled)?;
    }

    let mut restart_needed = false;
    if let Some(release) = &todo.client {
        let base = if todo.assets.is_some() { 0.5 } else { 0.0 };
        let mut scaled = |p: f32, label: String| progress(base + p * (1.0 - base), label);
        update_client(release, &mut scaled)?;
        restart_needed = true;
    }
    Ok(InstallResult {
        outcome,
        restart_needed,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::release::ReleaseAsset;

    fn release(tag: &str, files: &[&str]) -> ReleaseInfo {
        ReleaseInfo {
            tag: tag.into(),
            assets: files
                .iter()
                .map(|f| ReleaseAsset {
                    name: f.to_string(),
                    url: format!("https://example.invalid/{tag}/{f}"),
                    id: 0,
                })
                .collect(),
            ..Default::default()
        }
    }

    const ASARS: [&str; 2] = ["app.asar", "discord-themes.asar"];
    const CLIENT: [&str; 2] = ["themes-vault-setup.exe", "themes-vault-setup.exe.sha256"];

    fn state(installed_assets: &str, releases: Vec<ReleaseInfo>) -> State {
        State {
            installed_version: installed_assets.into(),
            releases,
            ..Default::default()
        }
    }

    #[test]
    fn client_only_release_does_not_touch_the_assets() {
        // v99.1.0 = client seul ; les .asar installes (99.0.0) sont deja les derniers
        let all = [ASARS.as_slice(), CLIENT.as_slice()].concat();
        let s = state(
            "99.0.0",
            vec![release("v99.1.0", &CLIENT), release("v99.0.0", &all)],
        );
        let todo = pending(&s).unwrap();
        assert!(todo.assets.is_none());
        assert_eq!(todo.client.unwrap().tag, "v99.1.0");
        assert_eq!(todo.version, "99.1.0");
    }

    #[test]
    fn assets_come_from_the_newest_release_that_has_them() {
        let all = [ASARS.as_slice(), CLIENT.as_slice()].concat();
        let s = state(
            "1.0.0",
            vec![release("v99.1.0", &CLIENT), release("v99.0.0", &all)],
        );
        let todo = pending(&s).unwrap();
        assert_eq!(todo.assets.unwrap().tag, "v99.0.0");
        assert_eq!(todo.client.unwrap().tag, "v99.1.0");
    }

    #[test]
    fn a_client_update_that_did_not_change_the_version_is_not_repeated() {
        let mut s = state("99.0.0", vec![release("v99.1.0", &CLIENT)]);
        s.client_attempt = "99.1.0".into();
        assert!(client_update_stuck(&s).is_some());
        assert!(pending(&s).is_some()); // l'utilisateur peut reessayer a la main
        assert!(pending_auto(&s).is_none()); // mais l'updater ne boucle pas
        // une release encore plus recente est de nouveau proposee automatiquement
        s.releases.push(release("v99.2.0", &CLIENT));
        assert_eq!(pending_auto(&s).unwrap().version, "99.2.0");
    }

    #[test]
    fn a_rebuilt_installer_is_tried_again() {
        let mut rel = release("v99.1.0", &CLIENT);
        rel.assets.iter_mut().for_each(|a| a.id = 5);
        let mut s = state("99.0.0", vec![rel]);
        s.client_attempt = "99.1.0".into();
        s.client_attempt_asset = 5;
        assert!(client_update_stuck(&s).is_some()); // meme fichier : on ne boucle pas
        s.releases[0].assets.iter_mut().for_each(|a| a.id = 6);
        assert!(client_update_stuck(&s).is_none()); // fichier remplace : on reessaie
        assert!(pending_auto(&s).is_some());
    }

    #[test]
    fn nothing_to_do_when_everything_is_current() {
        let s = state("99.0.0", vec![release("v99.0.0", &ASARS)]);
        // le client (version du programme) est plus ancien mais cette release n'a pas d'installateur
        assert!(pending(&s).is_none());
    }
}
