//! uninstall.exe : remet Discord d'origine, supprime Themes-Vault.

#![windows_subsystem = "windows"]

use tvl::{
    install::{self, UninstallResult},
    paths, winutil,
};

const TITLE: &str = "Themes-Vault Uninstall";

fn main() {
    let Some(_guard) = winutil::single_instance("Local\\ThemesVaultUninstall") else {
        return;
    };
    let dir = paths::install_dir();

    if !winutil::ask_yes_no(
        TITLE,
        "Do you want to uninstall Themes-Vault?\n\n\
         The original Discord files will be restored, and Themes-Vault, its updater and its shortcuts will be removed.",
    ) {
        return;
    }
    let delete_data = winutil::ask_yes_no(
        TITLE,
        "Also delete your themes and Themes-Vault settings?\n\n\
         Yes = delete everything\n\
         No = keep your themes for a future installation",
    );

    match install::uninstall(&dir, delete_data) {
        Ok(UninstallResult::Done) => winutil::info(
            TITLE,
            "Themes-Vault was uninstalled.\n\nDiscord is back to its original state.",
        ),
        Ok(UninstallResult::Cancelled) => winutil::info(
            TITLE,
            "Uninstall cancelled.\n\nDiscord has to be closed to restore its original files.",
        ),
        Err(error) => winutil::error(TITLE, &format!("The uninstall failed:\n\n{error}")),
    }
}
