# Themes-Vault

Themes-Vault is a Windows desktop application for installing, managing and updating custom themes for the Discord desktop client.

The project includes a native Rust application, an installer, an updater and an uninstaller. The desktop interface is built with [egui](https://github.com/emilk/egui) and does not use a browser-based UI.

## Features

- Detects the installed Discord desktop client.
- Installs the Themes-Vault application and its supporting executables.
- Downloads the theme loader and theme package from GitHub Releases.
- Applies the theme system to the Discord desktop client.
- Provides controls to manage the theme integration.
- Checks for releases and installs available updates.
- Supports restoring the original Discord client files during uninstallation.
- Offers installation options such as the destination folder, desktop shortcut, Start menu shortcut and Windows startup behavior.

## Requirements

- Windows 10 or Windows 11, 64-bit.
- The Discord desktop client installed locally.
- An internet connection for downloading release assets and checking for updates.

## Installation

Download `themes-vault-setup.exe` from the project's GitHub Releases page and run it.

The setup wizard checks for Discord, lets you choose the installation options, installs the application components and downloads the required Discord theme packages.

After installation, open Themes-Vault to manage the integration and its settings.

## Build from source

### Requirements

- Rust stable.
- The `x86_64-pc-windows-msvc` Rust target.
- Microsoft Visual C++ Build Tools with the MSVC linker and Windows SDK.

### Build

Install the target:

```powershell
rustup target add x86_64-pc-windows-msvc
```

Build the main application, updater and uninstaller:

```powershell
cargo build --release --target x86_64-pc-windows-msvc --bin themes-vault --bin updater --bin uninstall
```

The setup executable embeds those three binaries. To build it, first place the generated executables in a payload directory, then set `TV_PAYLOAD_DIR` to that directory:

```powershell
$env:TV_PAYLOAD_DIR = (Resolve-Path .\payload).Path
cargo build --release --target x86_64-pc-windows-msvc --bin themes-vault-setup
```

The repository's GitHub Actions workflow performs the complete Windows x64 build and publishes build artifacts. Pushing a version tag beginning with `v` also attaches the setup executable to the corresponding GitHub Release.

## Repository layout

| Path | Purpose |
| --- | --- |
| `src/` | Shared Rust code and the native application, setup, updater and uninstaller. |
| `loader/` | Source of the Discord ASAR loader. |
| `discord-themes/` | Source of the Discord theme integration. |
| `themes/` | Theme-related project assets and examples. |
| `client-dev/` | Separate Electron development client/prototype. |
| `setup/` | Additional setup-related files. |
| `.github/workflows/build.yml` | Automated Windows build and release workflow. |

## Discord compatibility and disclaimer

Themes-Vault is an independent, community-developed project. It is not affiliated with, sponsored by or endorsed by Discord Inc. Discord and its logos are trademarks of their respective owners.

The theme integration modifies files in the local Discord desktop installation. Discord updates may replace those files, so the integration may need to be applied again. Modifying the Discord client may be restricted by Discord's terms or policies. Review the applicable terms before using this software.

Use the software at your own risk. Back up important data before applying client modifications.

## License

Themes-Vault is licensed under the **GNU General Public License v3.0 only** (GPL-3.0-only). See the [LICENSE](LICENSE) file for the complete license text.

Third-party components and assets may be subject to their own licenses. Their respective terms remain applicable.
