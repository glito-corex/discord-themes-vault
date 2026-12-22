// Script de build :
//  1. genere l'icone des .exe (logo TVL, dessine par src/icon.rs)
//  2. prepare le dossier des executables embarques dans themes-vault-setup.exe
//     (variable TV_PAYLOAD_DIR, remplie par GitHub Actions ; sinon fichiers vides en local)

#[path = "src/icon.rs"]
#[allow(dead_code)]
mod icon;

use std::{
    env, fs,
    io::BufReader,
    path::{Path, PathBuf},
};

const GITHUB_SIDE: usize = 128;

/// icon/github.png (3840x2160, logo noir sur fond transparent) -> masque 128x128
/// (8 bits d'opacite) integre au programme : pas de decodage PNG au lancement.
fn github_mask(out: &Path) {
    println!("cargo:rerun-if-changed=icon/github.png");
    let mut mask = vec![0u8; GITHUB_SIDE * GITHUB_SIDE];

    if let Ok(file) = fs::File::open("icon/github.png") {
        let mut decoder = png::Decoder::new(BufReader::new(file));
        decoder.set_transformations(png::Transformations::normalize_to_color8());
        if let Ok(mut reader) = decoder.read_info() {
            let mut buffer = vec![0u8; reader.output_buffer_size()];
            if let Ok(info) = reader.next_frame(&mut buffer) {
                let (w, h) = (info.width as usize, info.height as usize);
                let (bpp, alpha) = match info.color_type {
                    png::ColorType::Rgba => (4, Some(3)),
                    png::ColorType::GrayscaleAlpha => (2, Some(1)),
                    png::ColorType::Rgb => (3, None),
                    png::ColorType::Grayscale => (1, None),
                    _ => (0, None),
                };
                let at = |x: usize, y: usize| -> u32 {
                    let i = y * info.line_size + x * bpp;
                    match alpha {
                        Some(offset) => buffer[i + offset] as u32,
                        None => 255 - buffer[i] as u32,
                    }
                };
                if bpp > 0 {
                    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0usize, 0usize);
                    for y in 0..h {
                        for x in 0..w {
                            if at(x, y) > 16 {
                                x0 = x0.min(x);
                                y0 = y0.min(y);
                                x1 = x1.max(x);
                                y1 = y1.max(y);
                            }
                        }
                    }
                    if x1 > x0 && y1 > y0 {
                        let side = (x1 - x0 + 1).max(y1 - y0 + 1) as i64;
                        let left = ((x0 + x1) / 2) as i64 - side / 2;
                        let top = ((y0 + y1) / 2) as i64 - side / 2;
                        let n = GITHUB_SIDE as i64;
                        for ty in 0..n {
                            for tx in 0..n {
                                let xs = left + tx * side / n;
                                let xe = (left + (tx + 1) * side / n).max(xs + 1);
                                let ys = top + ty * side / n;
                                let ye = (top + (ty + 1) * side / n).max(ys + 1);
                                let (mut sum, mut count) = (0u64, 0u64);
                                for y in ys..ye {
                                    for x in xs..xe {
                                        if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
                                            sum += at(x as usize, y as usize) as u64;
                                        }
                                        count += 1;
                                    }
                                }
                                mask[(ty * n + tx) as usize] = (sum / count.max(1)) as u8;
                            }
                        }
                    }
                }
            }
        }
    }
    if mask.iter().all(|&a| a == 0) {
        println!("cargo:warning=icon/github.png not usable: the drawn GitHub icon is used instead.");
    }
    fs::write(out.join("github.a8"), mask).unwrap();
}

/// Manifeste : active les controles Windows modernes (boites de dialogue Yes / No en anglais).
const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <dependency>
    <dependentAssembly>
      <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
    </dependentAssembly>
  </dependency>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application>
      <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>
    </application>
  </compatibility>
</assembly>
"#;

fn main() {
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    github_mask(&out);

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
        res.set_manifest(MANIFEST);
        res.set("ProductName", "Themes-Vault");
        res.set("CompanyName", "Corex Institut");
        res.set("LegalCopyright", "GNU GPL v3.0");
        res.set("FileDescription", "Themes-Vault");
        if let Err(error) = res.compile() {
            println!("cargo:warning=icon resource not embedded: {error}");
        }
    }
}
