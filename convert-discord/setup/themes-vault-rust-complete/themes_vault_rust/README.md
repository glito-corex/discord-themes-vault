# Themes-Vault Setup — Rust

Windows x64 installer interface written in Rust using Win32.

## GitHub Actions

Push this project to the `main` branch or run the workflow manually from the Actions tab.
GitHub's `windows-latest` runner supplies the MSVC build environment. The executable is
uploaded as the `Themes-Vault-Setup-Windows-x64` artifact.

## Local build

A local MSVC build requires the MSVC linker:

```powershell
rustup target add x86_64-pc-windows-msvc
cargo build --release --target x86_64-pc-windows-msvc
```

## Current behavior

The interface includes language selection (French, English, German, Spanish), a license
acceptance screen, destination folder selection, progress display, and status/error messages.

The original BAT creates an `app.txt` file containing `Themes-Vault` and a desktop shortcut.
This Rust version preserves the marker-file behavior and creates a `.url` shortcut. It does
not install the actual Themes-Vault application because the original BAT does not contain
or copy the application payload.

## Files

- `src/main.rs`: Rust Win32 application.
- `Cargo.toml`: Rust package and Windows API dependencies.
- `.github/workflows/build.yml`: GitHub Actions Windows build.
