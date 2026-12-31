//! Les 5 pages : Overview, What's New, Updates, Project Information, Settings.

use eframe::egui::{self, vec2, Align, Color32, Layout, RichText, Sense, Ui};
use tvl::{
    config::Settings,
    discord::Status,
    release::{self, ReleaseInfo},
    ui::{self, Icon},
    update, DEVELOPER, DOCS_URL, GITHUB_URL, LICENSE_NAME, VERSION,
};

use crate::{Action, App};

fn page_header(ui: &mut Ui, title: &str, subtitle: &str) {
    ui.label(ui::bold(title, 34.0));
    ui.label(ui::muted(subtitle, 15.0).color(Color32::from_rgb(190, 180, 225)));
    ui.add_space(12.0);
}

fn label_value(ui: &mut Ui, label: &str, value: &str) {
    ui.vertical(|ui| {
        ui.label(ui::muted(label, 14.0).color(ui::ACCENT_TEXT));
        ui.label(ui::bold(value, 16.0));
    });
}

fn notice(ui: &mut Ui, notice: &Option<(String, Color32)>) {
    if let Some((text, color)) = notice {
        ui::card(ui, false, |ui| {
            ui::status_dot(ui, *color, text);
        });
        ui.add_space(10.0);
    }
}

fn short(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.to_string()
    } else {
        let cut: String = text.chars().take(max).collect();
        format!("{}\u{2026}", cut.trim_end())
    }
}

/// Une puce par ligne ; le texte passe a la ligne au lieu d'elargir la carte.
fn bullets(ui: &mut Ui, notes: &[String], size: f32) {
    for note in notes {
        let line = format!("\u{2022}  {}", short(note, 90));
        ui.add(egui::Label::new(ui::text(line, size)).wrap());
    }
}

fn link_row(ui: &mut Ui, title: &str, shown: &str, url: &str, icon: Icon, button: &str) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(ui::muted(title, 14.0).color(Color32::from_rgb(220, 214, 240)));
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
                ui::paint_icon(ui.painter(), Icon::Link, rect.center(), 16.0, ui::ACCENT_TEXT);
                if ui.link(RichText::new(shown).size(16.0)).clicked() {
                    App::open(url);
                }
            });
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui::primary_button(ui, Some(icon), button).clicked() {
                App::open(url);
            }
        });
    });
}

/// Bouton principal de la carte "Project Status".
fn status_button(ui: &mut Ui, available: bool, busy: bool, action: &mut Option<Action>) {
    ui.add_enabled_ui(!busy, |ui| {
        if available {
            if ui::primary_button(ui, Some(Icon::Download), "Update now").clicked() {
                *action = Some(Action::Update);
            }
        } else if ui::primary_button(ui, Some(Icon::Refresh), "Check for updates").clicked() {
            *action = Some(Action::Check);
        }
    });
}

impl App {
    /// (titre, texte, couleur) du statut de mise a jour
    fn headline(&self) -> (String, String, Color32) {
        if self.updating {
            ("Updating...".into(), self.progress_label.clone(), Color32::WHITE)
        } else if self.checking {
            (
                "Checking...".into(),
                "Looking for a newer version.".into(),
                Color32::WHITE,
            )
        } else if let Some(stuck) = update::client_update_stuck(&self.state) {
            (
                "Update not applied".into(),
                format!(
                    "v{stuck} was installed but this app still reports v{VERSION}. The release must be built with the same version number in Cargo.toml."
                ),
                Color32::WHITE,
            )
        } else if update::update_available(&self.state) {
            (
                "Update available".into(),
                format!(
                    "Themes-Vault v{} is ready to install.",
                    update::pending(&self.state).map(|p| p.version).unwrap_or_default()
                ),
                Color32::WHITE,
            )
        } else if !self.settings.check_updates && self.state.latest_version.is_empty() {
            (
                "Update checks are off".into(),
                "Turn them back on in Settings.".into(),
                Color32::WHITE,
            )
        } else if !self.state.last_error.is_empty() && self.state.latest_version.is_empty() {
            (
                "Couldn't check".into(),
                self.state.last_error.clone(),
                Color32::WHITE,
            )
        } else {
            (
                "Up to date".into(),
                "All components are up to date and running the latest version.".into(),
                Color32::WHITE,
            )
        }
    }

    fn releases(&self) -> Vec<ReleaseInfo> {
        if self.state.releases.is_empty() {
            vec![release::builtin_release()]
        } else {
            self.state.releases.clone()
        }
    }

    // ================================================================ Overview

    pub fn page_overview(&mut self, ui: &mut Ui) -> Option<Action> {
        let mut action = None;
        page_header(
            ui,
            "Welcome to Themes-Vault",
            "Themes-Vault is a Discord theme management project. Install, manage, and update Discord themes easily from a single organized dashboard.",
        );
        notice(ui, &self.notice.clone());

        let (title, text, _) = self.headline();
        let installed = VERSION.to_string();
        let available = update::update_available(&self.state);
        let busy = self.checking || self.updating;
        let latest = self.releases().into_iter().next().unwrap_or_else(release::builtin_release);

        ui.columns(2, |cols| {
            ui::card(&mut cols[0], true, |ui| {
                ui::card_title(ui, Icon::Shield, "Project Status");
                ui.add_space(2.0);
                ui.label(ui::bold(&title, 32.0));
                ui.label(ui::text(&text, 15.0));
                ui.add_space(8.0);
                ui.label(ui::text("Current installed version:", 14.0));
                if ui.available_width() > 300.0 {
                    ui.horizontal(|ui| {
                        ui.label(ui::bold(format!("v{installed}"), 20.0));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            status_button(ui, available, busy, &mut action);
                        });
                    });
                } else {
                    // fenetre etroite : le bouton passe sous la version
                    ui.label(ui::bold(format!("v{installed}"), 20.0));
                    status_button(ui, available, busy, &mut action);
                }
            });

            ui::card(&mut cols[1], false, |ui| {
                ui::card_title(ui, Icon::Megaphone, "Latest News");
                ui.add_space(2.0);
                ui.label(ui::bold(&latest.name, 21.0));
                ui.label(ui::muted(format!("Published {}", latest.date), 13.5));
                ui.add_space(4.0);
                bullets(ui, &latest.notes[..latest.notes.len().min(4)], 14.0);
                ui.add_space(6.0);
                if ui::outline_button(ui, None, "View changelog  >").clicked() {
                    App::open(&latest.url);
                }
            });
        });
        ui.add_space(14.0);

        // ---- Discord integration : le systeme est-il applique ?
        ui::card(ui, false, |ui| {
            ui::card_title(ui, Icon::Power, "Discord integration");
            ui.add_space(2.0);
            let (dot, line) = match (&self.status, self.settings.themes_enabled) {
                (Status::NoDiscord, _) => (
                    ui::RED,
                    "Discord was not found on this computer.".to_string(),
                ),
                (Status::Applied, true) => (
                    ui::GREEN,
                    format!("Applied \u{2014} Discord {}", self.discord_version),
                ),
                (Status::Outdated, true) => (
                    ui::AMBER,
                    "Outdated files in use. Apply again to refresh.".to_string(),
                ),
                (_, false) => (
                    ui::MUTED,
                    "Themes are turned off. Discord runs with its original files.".to_string(),
                ),
                (Status::NotApplied, true) => (
                    ui::AMBER,
                    "Not applied yet. Discord was probably updated.".to_string(),
                ),
            };
            ui.horizontal(|ui| {
                ui::status_dot(ui, dot, &line);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let mut on = self.settings.themes_enabled;
                    ui.add_enabled_ui(!self.toggling, |ui| {
                        if ui::toggle(ui, &mut on).changed() {
                            action = Some(Action::SetThemes(on));
                        }
                    });
                    ui.label(ui::text("Themes enabled", 15.0));
                });
            });
            if self.state.pending_apply {
                ui.label(ui::muted(
                    "An update is downloaded and will be applied when Discord is closed.",
                    13.5,
                ));
            }
            let needs_apply = self.settings.themes_enabled
                && matches!(self.status, Status::NotApplied | Status::Outdated);
            if needs_apply {
                ui.add_space(4.0);
                ui.add_enabled_ui(!self.toggling, |ui| {
                    if ui::primary_button(ui, Some(Icon::Check), "Apply now").clicked() {
                        action = Some(Action::SetThemes(true));
                    }
                });
            }
        });
        ui.add_space(14.0);

        // ---- Project Information (resume)
        ui::card(ui, false, |ui| {
            ui::card_title(ui, Icon::Info, "Project Information");
            ui.add_space(4.0);
            ui.columns(3, |cols| {
                label_value(&mut cols[0], "Project name", "Themes-Vault");
                label_value(&mut cols[1], "Developer", DEVELOPER);
                label_value(&mut cols[2], "License", LICENSE_NAME);
            });
            ui.add_space(6.0);
            ui::separator(ui);
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.link(RichText::new("github.com/glito-corex/discord-themes-vault").size(15.0)).clicked() {
                    App::open(GITHUB_URL);
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.link(RichText::new("glito-corex.github.io/discord-themes-vault/").size(15.0)).clicked() {
                        App::open(DOCS_URL);
                    }
                    ui.label(ui::muted("Documentation \u{2192}", 14.0));
                });
            });
        });
        action
    }

    // ================================================================ What's New

    pub fn page_whats_new(&mut self, ui: &mut Ui) -> Option<Action> {
        page_header(ui, "What's New", "Recent announcements and release notes for Themes-Vault.");
        for (index, release) in self.releases().iter().enumerate() {
            ui::card(ui, false, |ui| {
                if index == 0 {
                    egui::Frame::new()
                        .fill(Color32::from_rgb(124, 77, 214))
                        .corner_radius(egui::CornerRadius::same(6))
                        .inner_margin(egui::Margin::symmetric(10, 3))
                        .show(ui, |ui| ui.label(ui::bold("Latest", 14.0)));
                }
                ui.label(ui::bold(&release.name, 23.0));
                ui.label(ui::muted(format!("Published {}", release.date), 14.5));
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        if release.notes.is_empty() {
                            ui.label(ui::text("See the changelog for details.", 15.0));
                        } else {
                            bullets(ui, &release.notes, 15.0);
                        }
                    });
                    ui.with_layout(Layout::right_to_left(Align::Max), |ui| {
                        if index == 0 && ui::primary_button(ui, None, "View changelog  >").clicked() {
                            App::open(&release.url);
                        }
                    });
                });
            });
            ui.add_space(12.0);
        }
        None
    }

    // ================================================================ Updates

    pub fn page_updates(&mut self, ui: &mut Ui) -> Option<Action> {
        let mut action = None;
        page_header(ui, "Updates", "Check for new versions and manage application updates.");
        notice(ui, &self.notice.clone());

        let (title, text, _) = self.headline();
        let installed = VERSION.to_string();
        let assets_version = update::installed_version(&self.state);
        let latest = if self.state.latest_version.is_empty() {
            installed.clone()
        } else {
            self.state.latest_version.clone()
        };
        let available = update::update_available(&self.state);
        let busy = self.checking || self.updating;
        let last_checked = if self.state.last_checked.is_empty() {
            "never".to_string()
        } else {
            self.state.last_checked.clone()
        };

        ui::card(ui, true, |ui| {
            ui::card_title(ui, Icon::Shield, "Project Status");
            ui.add_space(2.0);
            ui.label(ui::bold(&title, 32.0));
            ui.label(ui::text(&text, 15.0));
            ui.add_space(6.0);
            let versions = |ui: &mut Ui| {
                ui.label(ui::text("Current installed version:", 14.0));
                ui.label(ui::bold(format!("v{installed}"), 17.0));
                ui.label(ui::text("Latest available version:", 14.0));
                ui.label(ui::bold(format!("v{latest}"), 17.0));
                ui.label(ui::text(format!("Last checked: {last_checked}"), 14.0));
                ui.label(ui::muted(format!("Theme files: v{assets_version}"), 13.0));
            };
            if ui.available_width() > 460.0 {
                ui.horizontal(|ui| {
                    ui.vertical(versions);
                    ui.with_layout(Layout::right_to_left(Align::Max), |ui| {
                        status_button(ui, available, busy, &mut action);
                    });
                });
            } else {
                versions(ui);
                ui.add_space(4.0);
                status_button(ui, available, busy, &mut action);
            }
        });
        ui.add_space(14.0);

        ui::card(ui, false, |ui| {
            ui::card_title(ui, Icon::Info, "Download and installation");
            ui.add_space(2.0);
            if self.updating {
                ui.label(ui::text(&self.progress_label, 15.0));
                ui::progress_bar(ui, self.progress, 12.0);
                ui.label(ui::muted(format!("{:.0}%", self.progress * 100.0), 14.0));
            } else {
                ui.label(ui::text("No download in progress", 15.0));
                ui::progress_bar(ui, 0.0, 12.0);
                ui.label(ui::muted("0%", 14.0));
            }
        });
        ui.add_space(14.0);

        ui::card(ui, false, |ui| {
            ui::card_title(ui, Icon::Clock, "Update history");
            ui.add_space(2.0);
            if self.state.history.is_empty() {
                ui.label(ui::muted("Nothing installed yet.", 15.0));
            }
            let last = self.state.history.len().saturating_sub(1);
            for (index, entry) in self.state.history.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(ui::bold(format!("v{}", entry.version), 17.0));
                    ui.add_space(ui.available_width().min(190.0));
                    ui.label(ui::text(format!("Installed {}", entry.date), 15.0));
                });
                if index != last {
                    ui::separator(ui);
                }
            }
        });
        action
    }

    // ================================================================ Project Information

    pub fn page_info(&mut self, ui: &mut Ui) -> Option<Action> {
        page_header(ui, "Project Information", "About Themes-Vault and the people behind the project.");
        ui.label(ui::muted("", 4.0));

        ui::card(ui, true, |ui| {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::hover());
                ui::paint_icon(ui.painter(), Icon::Megaphone, rect.center(), 24.0, ui::ACCENT_TEXT);
                ui.add(
                    egui::Label::new(ui::text(
                        "Themes-Vault is a Discord theme management project. Install, manage, and update Discord themes easily from a single organized dashboard.",
                        15.5,
                    ))
                    .wrap(),
                );
            });
        });
        ui.add_space(12.0);

        ui::card(ui, false, |ui| {
            ui::card_title(ui, Icon::Megaphone, "Details");
            ui.add_space(2.0);
            egui::Grid::new("details").num_columns(2).spacing([40.0, 10.0]).show(ui, |ui| {
                for (label, value) in [
                    ("Project name", "Themes-Vault".to_string()),
                    ("Developer", DEVELOPER.to_string()),
                    ("License", LICENSE_NAME.to_string()),
                    ("Version", format!("v{VERSION}")),
                    ("Platform", "Windows".to_string()),
                ] {
                    ui.label(ui::muted(label, 15.5).color(ui::ACCENT_TEXT));
                    ui.label(ui::bold(value, 15.5));
                    ui.end_row();
                }
            });
        });
        ui.add_space(12.0);

        ui::card(ui, false, |ui| {
            ui::card_title(ui, Icon::Link, "Links");
            ui.add_space(2.0);
            link_row(
                ui,
                "GitHub repository",
                "github.com/glito-corex/discord-themes-vault",
                GITHUB_URL,
                Icon::GitHub,
                "View on GitHub",
            );
            ui.add_space(6.0);
            link_row(
                ui,
                "Documentation",
                "glito-corex.github.io/discord-themes-vault/",
                DOCS_URL,
                Icon::Doc,
                "View documentation",
            );
        });
        ui.add_space(12.0);

        ui::card(ui, false, |ui| {
            ui::card_title(ui, Icon::Users, "Credits and acknowledgements");
            ui.label(ui::bold(DEVELOPER, 20.0));
            ui.label(ui::text("Thank you to the open source community.", 15.0));
        });
        None
    }

    // ================================================================ Settings

    pub fn page_settings(&mut self, ui: &mut Ui) -> Option<Action> {
        page_header(ui, "Settings", "Manage your Themes-Vault preferences.");

        fn row(ui: &mut Ui, label: &str, value: &mut bool, last: bool) {
            ui.horizontal(|ui| {
                ui.label(ui::text(label, 16.0));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui::toggle(ui, value);
                });
            });
            if !last {
                ui::separator(ui);
            }
        }

        let s = &mut self.settings;
        ui::card(ui, false, |ui| {
            ui::card_title(ui, Icon::Gear, "General");
            row(ui, "Launch at startup", &mut s.launch_at_startup, false);
            row(ui, "Minimize to system tray", &mut s.minimize_to_tray, false);
            row(ui, "Re-apply themes after a Discord update", &mut s.reapply_after_discord_update, true);
        });
        ui.add_space(12.0);

        ui::card(ui, false, |ui| {
            ui::card_title(ui, Icon::Download, "Updates");
            row(ui, "Check for updates automatically", &mut s.check_updates, false);
            row(ui, "Download and install updates automatically", &mut s.auto_update, true);
            if !s.check_updates {
                ui.label(ui::muted(
                    "Update checks are off: the updater will not contact GitHub.",
                    13.0,
                ));
            }
        });
        ui.add_space(12.0);

        ui::card(ui, false, |ui| {
            ui::card_title(ui, Icon::Bell, "Notifications");
            row(ui, "Notify when an update is available", &mut s.notify_update, false);
            row(ui, "Notify when an update has been installed", &mut s.notify_installed, true);
        });
        ui.add_space(12.0);

        ui::card(ui, false, |ui| {
            ui::card_title(ui, Icon::Info, "Application information");
            ui.horizontal(|ui| {
                ui.label(ui::bold("Themes-Vault", 16.0));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(ui::muted(format!("Version v{VERSION}"), 16.0));
                });
            });
        });
        ui.add_space(14.0);

        if ui::outline_button(ui, None, "Reset settings").clicked() {
            let keep_themes = self.settings.themes_enabled;
            self.settings = Settings {
                themes_enabled: keep_themes,
                ..Settings::default()
            };
        }
        None
    }
}
