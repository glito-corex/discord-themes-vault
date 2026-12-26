//! GitHub : releases, telechargement.

use std::{
    fs,
    io::{Read, Write},
    path::Path,
    time::Duration,
};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{winutil, GITHUB_REPO, GITHUB_URL};

/// Un fichier attache a une release GitHub.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct ReleaseAsset {
    pub name: String,
    pub url: String,
    /// identifiant GitHub du fichier : change quand le fichier est remplace
    pub id: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct ReleaseInfo {
    /// "v1.0.0"
    pub tag: String,
    pub name: String,
    /// "Dec 12, 2026"
    pub date: String,
    /// lignes "- ..." des notes de version
    pub notes: Vec<String>,
    pub url: String,
    pub prerelease: bool,
    /// fichiers de la release (une release "client seul" n'a pas les .asar)
    pub assets: Vec<ReleaseAsset>,
}

impl ReleaseInfo {
    pub fn version(&self) -> &str {
        self.tag.trim_start_matches(['v', 'V'])
    }

    pub fn asset(&self, name: &str) -> Option<&ReleaseAsset> {
        self.assets.iter().find(|a| a.name.eq_ignore_ascii_case(name))
    }

    /// Cette release contient app.asar ET discord-themes.asar.
    pub fn has_theme_assets(&self) -> bool {
        self.asset(crate::ASSET_LOADER).is_some() && self.asset(crate::ASSET_THEMES).is_some()
    }

    /// L'installateur (*setup.exe) qui sert a mettre a jour le client.
    pub fn setup_asset(&self) -> Option<&ReleaseAsset> {
        self.assets
            .iter()
            .find(|a| a.name.to_ascii_lowercase().ends_with("setup.exe"))
    }
}

/// Notes affichees tant qu'on n'a rien recu de GitHub.
pub fn builtin_release() -> ReleaseInfo {
    ReleaseInfo {
        tag: "v1.0.0".into(),
        name: "Themes-Vault v1.0.0 Released".into(),
        date: "Dec 12, 2026".into(),
        notes: vec![
            "First stable release".into(),
            "Theme library management".into(),
            "One-click installs".into(),
            "Performance improvements".into(),
        ],
        url: format!("{GITHUB_URL}/releases/tag/v1.0.0"),
        prerelease: false,
        assets: Vec::new(),
    }
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(30))
        .user_agent(&format!("Themes-Vault/{}", crate::VERSION))
        .build()
}

/// "v1.2.3-beta" -> [1, 2, 3]
fn parse_version(v: &str) -> Vec<u64> {
    v.trim_start_matches(['v', 'V'])
        .split(['-', '+'])
        .next()
        .unwrap_or("")
        .split('.')
        .map(|p| p.trim().parse().unwrap_or(0))
        .collect()
}

pub fn compare(a: &str, b: &str) -> std::cmp::Ordering {
    let mut x = parse_version(a);
    let mut y = parse_version(b);
    let len = x.len().max(y.len());
    x.resize(len, 0);
    y.resize(len, 0);
    x.cmp(&y)
}

pub fn is_newer(candidate: &str, current: &str) -> bool {
    compare(candidate, current).is_gt()
}

pub fn asset_url(tag: &str, file: &str) -> String {
    format!("{GITHUB_URL}/releases/download/{tag}/{file}")
}

pub fn fetch_releases() -> Result<Vec<ReleaseInfo>, String> {
    let url = format!("https://api.github.com/repos/{GITHUB_REPO}/releases?per_page=10");
    let response = agent()
        .get(&url)
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| match e {
            ureq::Error::Status(404, _) => "No release published yet.".to_string(),
            ureq::Error::Status(403, _) => {
                "GitHub rate limit reached, try again later.".to_string()
            }
            other => format!("Cannot reach GitHub ({other})"),
        })?;
    let json: serde_json::Value = response.into_json().map_err(|e| e.to_string())?;
    let list = json.as_array().ok_or("Unexpected answer from GitHub")?;

    let mut out = Vec::new();
    for item in list {
        if item["draft"].as_bool().unwrap_or(false) {
            continue;
        }
        let tag = item["tag_name"].as_str().unwrap_or("").to_string();
        if tag.is_empty() {
            continue;
        }
        let body = item["body"].as_str().unwrap_or("");
        let notes: Vec<String> = body
            .lines()
            .map(str::trim)
            .filter_map(|l| l.strip_prefix("- ").or_else(|| l.strip_prefix("* ")))
            .map(clean_markdown)
            .filter(|l| !l.is_empty())
            .take(8)
            .collect();
        let name = item["name"]
            .as_str()
            .filter(|n| !n.is_empty())
            .map(str::to_string);
        let assets: Vec<ReleaseAsset> = item["assets"]
            .as_array()
            .map(|list| {
                list.iter()
                    .filter_map(|a| {
                        Some(ReleaseAsset {
                            name: a["name"].as_str()?.to_string(),
                            url: a["browser_download_url"].as_str()?.to_string(),
                            id: a["id"].as_u64().unwrap_or(0),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        out.push(ReleaseInfo {
            name: name.unwrap_or_else(|| format!("Themes-Vault {tag}")),
            assets,
            date: winutil::pretty_date(item["published_at"].as_str().unwrap_or("")),
            notes,
            url: item["html_url"].as_str().unwrap_or(GITHUB_URL).to_string(),
            prerelease: item["prerelease"].as_bool().unwrap_or(false),
            tag,
        });
    }
    Ok(out)
}

/// Retire le markdown d'une ligne de notes : **gras**, `code`, [texte](lien).
fn clean_markdown(line: &str) -> String {
    let mut text = line.replace("**", "").replace("__", "").replace('`', "");
    while let (Some(open), Some(mid)) = (text.find('['), text.find("](")) {
        let Some(close) = text[mid..].find(')') else {
            break;
        };
        if open >= mid {
            break;
        }
        let label = text[open + 1..mid].to_string();
        text.replace_range(open..mid + close + 1, &label);
    }
    text.trim().to_string()
}

/// La release stable la plus recente.
pub fn latest_stable(releases: &[ReleaseInfo]) -> Option<&ReleaseInfo> {
    latest_where(releases, |_| true)
}

/// La release stable la plus recente qui verifie `keep`.
pub fn latest_where(
    releases: &[ReleaseInfo],
    keep: impl Fn(&ReleaseInfo) -> bool,
) -> Option<&ReleaseInfo> {
    releases
        .iter()
        .filter(|r| !r.prerelease && keep(r))
        .max_by(|a, b| compare(&a.tag, &b.tag))
}

/// Telecharge `url` vers `dest` (fichier .part puis renommage). progress(octets, total)
pub fn download(
    url: &str,
    dest: &Path,
    progress: &mut dyn FnMut(u64, Option<u64>),
) -> Result<(), String> {
    let response = agent().get(url).call().map_err(|e| match e {
        ureq::Error::Status(code, _) => format!("Download failed (HTTP {code}) : {url}"),
        other => format!("Download failed: {other}"),
    })?;
    let total = response
        .header("Content-Length")
        .and_then(|v| v.parse::<u64>().ok());

    if let Some(dir) = dest.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let part = dest.with_extension("part");
    let mut reader = response.into_reader();
    let mut file = fs::File::create(&part).map_err(|e| e.to_string())?;
    let mut buffer = vec![0u8; 64 * 1024];
    let mut done = 0u64;
    loop {
        let read = reader
            .read(&mut buffer)
            .map_err(|e| format!("Download interrupted: {e}"))?;
        if read == 0 {
            break;
        }
        file.write_all(&buffer[..read]).map_err(|e| e.to_string())?;
        done += read as u64;
        progress(done, total);
    }
    file.flush().map_err(|e| e.to_string())?;
    drop(file);

    if done == 0 || total.is_some_and(|t| t != done) {
        let _ = fs::remove_file(&part);
        return Err("Incomplete download.".into());
    }
    fs::rename(&part, dest).map_err(|e| e.to_string())
}

/// Empreinte SHA-256 d'un fichier (hexadecimal, minuscules).
pub fn sha256_file(path: &Path) -> Result<String, String> {
    let mut file = fs::File::open(path).map_err(|e| e.to_string())?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer).map_err(|e| e.to_string())?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_of_a_file() {
        let path = std::env::temp_dir().join(format!("tvl-sha-{}.txt", std::process::id()));
        fs::write(&path, b"abc").unwrap();
        let hash = sha256_file(&path).unwrap();
        let _ = fs::remove_file(&path);
        assert_eq!(hash, "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }

    #[test]
    fn markdown_is_cleaned() {
        assert_eq!(clean_markdown("**app.asar** - see [docs](https://x.y) `now`"), "app.asar - see docs now");
    }

    #[test]
    fn versions() {
        assert!(is_newer("v1.0.1", "1.0.0"));
        assert!(is_newer("1.1", "1.0.9"));
        assert!(!is_newer("v1.0.0", "1.0.0"));
        assert!(!is_newer("v0.9.0", "1.0.0"));
        assert!(is_newer("v2.0.0", "v1.99.99"));
    }
}
