// Script de build :
//  1. genere l'icone des .exe (logo TVL, dessine par src/icon.rs)
//  2. prepare le dossier des executables embarques dans themes-vault-setup.exe
//     (variable TV_PAYLOAD_DIR, remplie par GitHub Actions ; sinon fichiers vides en local)

#[path = "src/icon.rs"]
#[allow(dead_code)]
mod icon;

use std::{env, fs, path::PathBuf};

fn main() {
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());

    println!("cargo:rerun-if-env-changed=TV_PAYLOAD_DIR");
    let payload = match env::var("TV_PAYLOAD_DIR") {
        Ok(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => {
            let dir = out.join("payload");
            fs::create_dir_all(&dir).unwrap();
            for name in ["themes-vault.exe", "updater.exe", "uninstall.exe"] {
                let file = dir.join(name);
                if !file.exists() {
                    fs::write(&file, b"").unwrap();
                }
            }
            println!("cargo:warning=TV_PAYLOAD_DIR not set: the setup is built with an empty payload (dev build).");
            dir
        }
    };
    let payload = fs::canonicalize(&payload).unwrap_or(payload);
    let payload = payload.to_string_lossy().trim_start_matches(r"\\?\").to_string();
    println!("cargo:rustc-env=TV_PAYLOAD_DIR={payload}");
    for name in ["themes-vault.exe", "updater.exe", "uninstall.exe"] {
        println!("cargo:rerun-if-changed={payload}/{name}");
    }

    println!("cargo:rerun-if-changed=src/icon.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let ico = out.join("themes-vault.ico");
        fs::write(&ico, icon::ico(&[16, 32, 48, 64, 128, 256])).unwrap();

        let mut res = winresource::WindowsResource::new();
        res.set_icon(ico.to_str().unwrap());
        res.set("ProductName", "Themes-Vault");
        res.set("CompanyName", "Corex Institut");
        res.set("LegalCopyright", "GNU GPL v3.0");
        res.set("FileDescription", "Themes-Vault");
        if let Err(error) = res.compile() {
            println!("cargo:warning=icon resource not embedded: {error}");
        }
    }
}
