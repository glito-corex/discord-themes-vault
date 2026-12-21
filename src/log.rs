//! Petit journal texte (taille limitee) dans %APPDATA%\themes-vault\logs.

use std::{fs, io::Write};

use crate::{paths, winutil};

const MAX_BYTES: u64 = 256 * 1024;

pub fn write(name: &str, message: &str) {
    let path = paths::log_dir().join(format!("{name}.log"));
    if let Ok(meta) = fs::metadata(&path) {
        if meta.len() > MAX_BYTES {
            let _ = fs::rename(&path, path.with_extension("old.log"));
        }
    }
    if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "[{}] {}", winutil::timestamp(), message);
    }
}
