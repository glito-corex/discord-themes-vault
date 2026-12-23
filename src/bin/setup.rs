//! themes-vault-setup.exe : assistant d'installation.
//! Embarque themes-vault.exe, updater.exe et uninstall.exe ; telecharge app.asar et
//! discord-themes.asar depuis la release GitHub, puis les applique a Discord.

#![windows_subsystem = "windows"]

use std::{
    path::PathBuf,
    sync::{
        mpsc::{channel, Receiver},
        Arc,
    },
    thread,
};

use eframe::egui::{
    self, vec2, Align, CentralPanel, Color32, CornerRadius, Frame, Layout, Margin, Panel,
    RichText, ScrollArea, Stroke, TextEdit, TextureHandle, Ui,
};
use tvl::{
    discord,
    install::{self, Options, Payload, Report},
    paths,
    ui::{self, Icon},
    winutil, APP_NAME, EXE_APP, VERSION,
};

static PAYLOAD: Payload = Payload {
    app: include_bytes!(concat!(env!("TV_PAYLOAD_DIR"), "/themes-vault.exe")),
    updater: include_bytes!(concat!(env!("TV_PAYLOAD_DIR"), "/updater.exe")),
    uninstall: include_bytes!(concat!(env!("TV_PAYLOAD_DIR"), "/uninstall.exe")),
};

const LICENSE: &str = "GNU GENERAL PUBLIC LICENSE\nVersion 3, 29 June 2007\n\n\
Copyright (C) 2026 Corex Institut\n\n\
Themes-Vault is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.\n\n\
Themes-Vault is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.\n\n\
Any distribution of this software or of derivative works must comply with the GNU GPL v3.0, including the obligation to provide the corresponding source code.\n\n\
Themes-Vault modifies the files of the Discord desktop client. Discord is a trademark of its owner; Themes-Vault is not affiliated with or endorsed by Discord Inc., and customizing the client may go against Discord's terms of service. You use it at your own risk.\n\n\
The full license text is available at:\nhttps://www.gnu.org/licenses/gpl-3.0.txt";

#[derive(PartialEq, Clone, Copy)]
enum Step {
    Welcome,
    Options,
    Installing,
    Finished,
}

enum Msg {
    Progress(f32, String),
    Done(Result<Report, String>),
}

struct Setup {
    step: Step,
    accepted: bool,
    dir: String,
    desktop_shortcut: bool,
    start_menu: bool,
    startup: bool,
    launch_after: bool,
    progress: f32,
    status: String,
    rx: Option<Receiver<Msg>>,
    result: Option<Result<Report, String>>,
    discord_version: Option<String>,
    logo: TextureHandle,
}

impl Setup {
    fn new(ctx: &egui::Context) -> Self {
        Self {
            step: Step::Welcome,
            accepted: false,
            dir: paths::default_install_dir().to_string_lossy().into_owned(),
            desktop_shortcut: true,
            start_menu: true,
            startup: false,
            launch_after: true,
            progress: 0.0,
            status: String::new(),
            rx: None,
            result: None,
            discord_version: discord::latest().map(|d| d.version),
            logo: ui::load_logo(ctx),
        }
    }

    fn start_install(&mut self, ctx: &egui::Context) {
        let options = Options {
            dir: PathBuf::from(self.dir.trim()),
            desktop_shortcut: self.desktop_shortcut,
            start_menu_shortcut: self.start_menu,
            launch_at_startup: self.startup,
        };
        let (tx, rx) = channel();
        let ctx = ctx.clone();
        self.rx = Some(rx);
        self.step = Step::Installing;
        self.progress = 0.0;
        self.status = "Starting...".into();
        thread::spawn(move || {
            let progress_tx = tx.clone();
            let progress_ctx = ctx.clone();
            let result = install::install(&options, &PAYLOAD, &mut |p, label| {
                let _ = progress_tx.send(Msg::Progress(p, label.to_string()));
                progress_ctx.request_repaint();
            });
            let _ = tx.send(Msg::Done(result));
            ctx.request_repaint();
        });
    }

    fn pump(&mut self) {
        let Some(rx) = &self.rx else { return };
        let mut finished = None;
        while let Ok(message) = rx.try_recv() {
            match message {
                Msg::Progress(p, label) => {
                    self.progress = p;
                    self.status = label;
                }
                Msg::Done(result) => finished = Some(result),
            }
        }
        if let Some(result) = finished {
            self.result = Some(result);
            self.step = Step::Finished;
            self.rx = None;
        }
    }

    fn browse(&mut self) {
        if let Some(picked) = winutil::pick_folder() {
            let leaf = picked
                .file_name()
                .map(|n| n.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            let dir = if leaf == "themes-vault" {
                picked
            } else {
                picked.join("themes-vault")
            };
            self.dir = dir.to_string_lossy().into_owned();
        }
    }

    // ---------------------------------------------------------------- pages

    fn sidebar(&self, ui: &mut Ui) {
        ui.add_space(26.0);
        ui.vertical_centered(|ui| {
            ui::logo(ui, &self.logo, 84.0);
            ui.add_space(8.0);
            ui.label(ui::bold(APP_NAME, 20.0));
            ui.label(ui::muted(format!("Setup  v{VERSION}"), 13.0));
        });
        ui.add_space(30.0);

        let steps = [
            (Step::Welcome, "Welcome"),
            (Step::Options, "Options"),
            (Step::Installing, "Installation"),
            (Step::Finished, "Finish"),
        ];
        let current = steps.iter().position(|(s, _)| *s == self.step).unwrap_or(0);
        for (index, (_, label)) in steps.iter().enumerate() {
            ui.horizontal(|ui| {
                ui.add_space(26.0);
                let (rect, _) = ui.allocate_exact_size(vec2(26.0, 26.0), egui::Sense::hover());
                let painter = ui.painter();
                if index < current {
                    painter.circle_filled(rect.center(), 12.0, ui::GREEN);
                    ui::paint_icon(painter, Icon::Check, rect.center(), 14.0, Color32::from_rgb(10, 40, 24));
                } else if index == current {
                    painter.circle_filled(rect.center(), 12.0, ui::ACCENT_BTN);
                    painter.text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        (index + 1).to_string(),
                        egui::FontId::proportional(14.0),
                        Color32::WHITE,
                    );
                } else {
                    painter.circle_stroke(rect.center(), 11.5, Stroke::new(1.5, ui::STROKE_CARD));
                    painter.text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        (index + 1).to_string(),
                        egui::FontId::proportional(14.0),
                        ui::MUTED,
                    );
                }
                let label = if index == current {
                    ui::bold(*label, 16.0)
                } else {
                    ui::muted(*label, 16.0)
                };
                ui.label(label);
            });
            ui.add_space(6.0);
        }
    }

    fn heading(&self, ui: &mut Ui, title: &str, subtitle: &str) {
        ui.label(ui::bold(title, 28.0));
        ui.label(ui::muted(subtitle, 14.5));
        ui.add_space(12.0);
    }

    fn welcome(&mut self, ui: &mut Ui) {
        self.heading(
            ui,
            "Welcome to Themes-Vault",
            "Install, manage and update Discord themes from one organized dashboard.",
        );

        match &self.discord_version {
            Some(version) => ui::status_dot(ui, ui::GREEN, &format!("Discord found (version {version})")),
            None => ui::status_dot(
                ui,
                ui::RED,
                "Discord was not found. Install Discord first, then run this setup again.",
            ),
        }
        ui.add_space(4.0);
        ui.label(ui::bold("License agreement", 15.0));
        Frame::new()
            .fill(Color32::from_rgb(11, 10, 18))
            .stroke(Stroke::new(1.0, ui::STROKE_SOFT))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::same(10))
            .show(ui, |ui| {
                ScrollArea::vertical().max_height(150.0).auto_shrink([false, false]).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(ui::muted(LICENSE, 12.5));
                });
            });
        ui.add_space(4.0);
        ui.checkbox(&mut self.accepted, RichText::new("I accept the license terms").size(15.0));
    }

    fn options(&mut self, ui: &mut Ui) {
        self.heading(ui, "Installation options", "Choose where to install Themes-Vault and how it behaves.");

        ui.label(ui::bold("Install location", 15.0));
        ui.horizontal(|ui| {
            ui.add(
                TextEdit::singleline(&mut self.dir)
                    .desired_width(ui.available_width() - 130.0)
                    .margin(vec2(10.0, 8.0))
                    .font(egui::FontId::proportional(14.0)),
            );
            if ui::outline_button(ui, None, "Browse...").clicked() {
                self.browse();
            }
        });
        ui.label(ui::muted(
            "themes-vault.exe, updater.exe and uninstall.exe will be placed in this folder.",
            12.5,
        ));
        ui.add_space(8.0);

        ui.checkbox(&mut self.desktop_shortcut, RichText::new("Create a desktop shortcut").size(15.0));
        ui.checkbox(&mut self.start_menu, RichText::new("Add Themes-Vault to the Start menu").size(15.0));
        ui.checkbox(
            &mut self.startup,
            RichText::new("Open Themes-Vault when Windows starts").size(15.0),
        );
        ui.add_space(6.0);
        ui::card(ui, false, |ui| {
            ui.label(ui::muted(
                "The updater runs quietly in the background to look for new versions, even when Discord is closed. You can turn this off at any time in Themes-Vault > Settings.",
                13.0,
            ));
        });
    }

    fn installing(&mut self, ui: &mut Ui) {
        self.heading(ui, "Installing Themes-Vault", "Please wait, this only takes a moment.");
        ui.add_space(30.0);
        ui::progress_bar(ui, self.progress, 14.0);
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.label(ui::text(&self.status, 15.0));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(ui::muted(format!("{:.0}%", self.progress * 100.0), 15.0));
            });
        });
        ui.add_space(14.0);
        ui.label(ui::muted(
            "If Discord is open and blocks the files, you will be asked whether Themes-Vault may close it.",
            13.0,
        ));
    }

    fn finished(&mut self, ui: &mut Ui) {
        match self.result.as_ref() {
            Some(Ok(report)) => {
                let title = if report.applied {
                    "You're all set"
                } else {
                    "Installed, one step left"
                };
                self.heading(ui, title, "Themes-Vault was installed on this computer.");
                ui::card(ui, report.applied, |ui| {
                    if report.applied {
                        ui::status_dot(ui, ui::GREEN, "Themes-Vault is applied to Discord");
                        ui.label(ui::muted(
                            "Restart Discord if it was already open. Your themes are in Settings > discord-themes.",
                            13.5,
                        ));
                    } else {
                        ui::status_dot(ui, ui::AMBER, "Not applied to Discord yet");
                        if let Some(note) = &report.note {
                            ui.label(ui::muted(note, 13.5));
                        }
                    }
                });
                ui.add_space(8.0);
                ui.checkbox(&mut self.launch_after, RichText::new("Open Themes-Vault now").size(15.0));
            }
            Some(Err(error)) => {
                self.heading(ui, "Installation failed", "Nothing was changed in Discord.");
                ui::card(ui, false, |ui| {
                    ui::status_dot(ui, ui::RED, "Something went wrong");
                    ui.label(ui::muted(error, 13.5));
                });
            }
            None => {}
        }
    }
}

impl eframe::App for Setup {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.pump();
        let ctx = ui.ctx().clone();

        Panel::left("steps")
            .exact_size(210.0)
            .show_separator_line(false)
            .frame(Frame::new().fill(ui::BG_SIDEBAR))
            .show(ui, |ui| self.sidebar(ui));

        Panel::bottom("buttons")
            .exact_size(64.0)
            .show_separator_line(false)
            .frame(Frame::new().fill(ui::BG_WINDOW).inner_margin(Margin::symmetric(26, 12)))
            .show(ui, |ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| match self.step {
                    Step::Welcome => {
                        let ready = self.accepted && self.discord_version.is_some();
                        ui.add_enabled_ui(ready, |ui| {
                            if ui::primary_button(ui, None, "Next").clicked() {
                                self.step = Step::Options;
                            }
                        });
                        if ui::outline_button(ui, None, "Cancel").clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    }
                    Step::Options => {
                        let valid = !self.dir.trim().is_empty();
                        ui.add_enabled_ui(valid, |ui| {
                            if ui::primary_button(ui, Some(Icon::Download), "Install").clicked() {
                                self.start_install(&ctx);
                            }
                        });
                        if ui::outline_button(ui, None, "Back").clicked() {
                            self.step = Step::Welcome;
                        }
                    }
                    Step::Installing => {}
                    Step::Finished => {
                        let failed = matches!(self.result, Some(Err(_)));
                        if ui::primary_button(ui, None, if failed { "Close" } else { "Finish" }).clicked() {
                            if !failed && self.launch_after {
                                let exe = PathBuf::from(self.dir.trim()).join(EXE_APP);
                                let _ = winutil::spawn_detached(&exe, &[]);
                            }
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                        if failed && ui::outline_button(ui, None, "Back").clicked() {
                            self.step = Step::Options;
                            self.result = None;
                        }
                    }
                });
            });

        CentralPanel::default()
            .frame(Frame::new().fill(ui::BG_WINDOW).inner_margin(Margin::symmetric(30, 26)))
            .show(ui, |ui| match self.step {
                Step::Welcome => self.welcome(ui),
                Step::Options => self.options(ui),
                Step::Installing => self.installing(ui),
                Step::Finished => self.finished(ui),
            });
    }
}

/// themes-vault-setup.exe --update --dir <dossier> : mise a jour silencieuse du client.
fn run_silent_update(args: &[String]) {
    let Some(_guard) = winutil::single_instance("Local\\ThemesVaultSetup") else {
        return;
    };
    let dir = args
        .iter()
        .position(|a| a == "--dir")
        .and_then(|i| args.get(i + 1))
        .map(PathBuf::from)
        .unwrap_or_else(paths::default_install_dir);

    match install::update_client(&dir, &PAYLOAD) {
        Ok(()) => tvl::log::write("update", &format!("client updated to v{VERSION}")),
        Err(error) => {
            tvl::log::write("update", &format!("client update failed: {error}"));
            winutil::error(
                "Themes-Vault update",
                &format!("The update of Themes-Vault failed:\n\n{error}"),
            );
        }
    }
}

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--update") {
        run_silent_update(&args);
        return Ok(());
    }
    let Some(_guard) = winutil::single_instance("Local\\ThemesVaultSetup") else {
        return Ok(());
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Themes-Vault Setup")
            .with_inner_size([760.0, 520.0])
            .with_resizable(false)
            .with_maximize_button(false)
            .with_icon(Arc::new(ui::window_icon())),
        centered: true,
        ..Default::default()
    };
    eframe::run_native(
        "Themes-Vault Setup",
        options,
        Box::new(|cc| {
            ui::setup(&cc.egui_ctx);
            Ok(Box::new(Setup::new(&cc.egui_ctx)))
        }),
    )
}
