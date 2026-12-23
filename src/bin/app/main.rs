//! themes-vault.exe : l'interface (egui natif, aucun navigateur).

#![windows_subsystem = "windows"]

mod pages;
mod tray;

use std::{
    sync::{
        mpsc::{channel, Receiver, Sender},
        Arc,
    },
    thread,
    time::Duration,
};

use eframe::egui::{
    self, pos2, vec2, Align, Align2, CentralPanel, Color32, CornerRadius, CursorIcon, FontId,
    Frame, Layout, Margin, Panel, PointerButton, Rect, ResizeDirection, ScrollArea, Sense, Stroke,
    TextureHandle, Ui, ViewportCommand,
};
use tvl::{
    config::{Settings, State},
    discord::{self, Status},
    install, paths,
    ui::{self, Icon},
    update::{self, Mode, Outcome},
    winutil, GITHUB_URL, VERSION,
};

/// Hauteur de la barre de titre.
const TITLE_BAR_HEIGHT: f32 = 36.0;

/// Titre reel de la fenetre (la barre affichee est dessinee par l'appli).
pub const WINDOW_TITLE: &str = "Themes-Vault Desktop App";

#[derive(Clone, Copy, PartialEq)]
pub enum Page {
    Overview,
    WhatsNew,
    Updates,
    Info,
    Settings,
}

pub enum Msg {
    State(State),
    Checked(Result<State, String>),
    Progress(f32, String),
    Updated(Result<update::InstallResult, String>),
    Status(Status, String),
    /// themes actives / coupes : Ok(true) = fait, Ok(false) = annule par l'utilisateur
    Toggled { enabled: bool, result: Result<bool, String> },
}

pub enum Action {
    Check,
    Update,
    SetThemes(bool),
}

pub struct App {
    pub page: Page,
    pub settings: Settings,
    saved_settings: Settings,
    pub state: State,
    pub status: Status,
    pub discord_version: String,
    pub checking: bool,
    pub updating: bool,
    pub toggling: bool,
    pub progress: f32,
    pub progress_label: String,
    pub notice: Option<(String, Color32)>,
    pub logo: TextureHandle,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    hide_on_start: bool,
}

impl App {
    fn new(ctx: &egui::Context, hide_on_start: bool) -> Self {
        let (tx, rx) = channel();
        let settings = Settings::load();
        let app = Self {
            page: Page::Overview,
            saved_settings: settings.clone(),
            settings,
            state: State::load(),
            status: Status::NotApplied,
            discord_version: String::new(),
            checking: false,
            updating: false,
            toggling: false,
            progress: 0.0,
            progress_label: String::new(),
            notice: None,
            logo: ui::load_logo(ctx),
            tx,
            rx,
            hide_on_start,
        };
        app.spawn_poller(ctx.clone());
        app
    }

    /// Surveille Discord et state.json (ecrit aussi par updater.exe).
    fn spawn_poller(&self, ctx: egui::Context) {
        let tx = self.tx.clone();
        thread::spawn(move || loop {
            let assets = paths::assets_dir(&paths::install_dir());
            let install = discord::latest();
            let version = install.as_ref().map(|i| i.version.clone()).unwrap_or_default();
            let status = discord::status(install.as_ref(), &assets);
            if tx.send(Msg::Status(status, version)).is_err() {
                break;
            }
            let _ = tx.send(Msg::State(State::load()));
            ctx.request_repaint();
            thread::sleep(Duration::from_secs(3));
        });
    }

    // ---------------------------------------------------------------- actions

    pub fn start_check(&mut self, ctx: &egui::Context) {
        if self.checking || self.updating {
            return;
        }
        self.checking = true;
        self.notice = None;
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        thread::spawn(move || {
            let _ = tx.send(Msg::Checked(update::check_now()));
            ctx.request_repaint();
        });
    }

    pub fn start_update(&mut self, ctx: &egui::Context) {
        if self.updating || self.checking {
            return;
        }
        let Some(release) = update::latest_release(&self.state) else {
            return;
        };
        self.updating = true;
        self.progress = 0.0;
        self.progress_label = format!("Downloading {}...", release.tag);
        self.notice = None;
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        thread::spawn(move || {
            let progress_tx = tx.clone();
            let progress_ctx = ctx.clone();
            let result = update::install_release(&release, Mode::Interactive, &mut |p, label| {
                let _ = progress_tx.send(Msg::Progress(p, label));
                progress_ctx.request_repaint();
            });
            let _ = tx.send(Msg::Updated(result));
            ctx.request_repaint();
        });
    }

    pub fn start_toggle(&mut self, ctx: &egui::Context, enable: bool) {
        if self.toggling {
            return;
        }
        self.toggling = true;
        self.notice = None;
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        thread::spawn(move || {
            let result = if enable {
                update::apply_to_discord(Mode::Interactive).map(|o| o == Outcome::Applied)
            } else {
                match discord::revert_all_interactive() {
                    Ok(()) => Ok(true),
                    Err(discord::ApplyError::Cancelled) => Ok(false),
                    Err(other) => Err(other.to_string()),
                }
            };
            let _ = tx.send(Msg::Toggled { enabled: enable, result });
            ctx.request_repaint();
        });
    }

    fn pump(&mut self, ctx: &egui::Context) {
        while let Ok(message) = self.rx.try_recv() {
            match message {
                Msg::State(state) => {
                    if !self.updating {
                        self.state = state;
                    }
                }
                Msg::Status(status, version) => {
                    self.status = status;
                    self.discord_version = version;
                }
                Msg::Checked(result) => {
                    self.checking = false;
                    match result {
                        Ok(state) => self.state = state,
                        Err(error) => self.notice = Some((error, ui::RED)),
                    }
                }
                Msg::Progress(progress, label) => {
                    self.progress = progress;
                    self.progress_label = label;
                }
                Msg::Updated(result) => {
                    self.updating = false;
                    self.state = State::load();
                    self.notice = Some(match result {
                        Ok(done) if done.restart_needed => {
                            // le nouvel installateur remplace themes-vault.exe puis le relance
                            ctx.send_viewport_cmd(ViewportCommand::Close);
                            ("Themes-Vault is updating and will restart.".into(), ui::GREEN)
                        }
                        Ok(done) => match done.outcome {
                            Outcome::Applied => ("Update installed.".into(), ui::GREEN),
                            Outcome::Pending => (
                                "Update downloaded. It will be applied as soon as Discord is closed.".into(),
                                ui::AMBER,
                            ),
                            Outcome::Cancelled => (
                                "Update downloaded, but not applied because Discord stayed open.".into(),
                                ui::AMBER,
                            ),
                        },
                        Err(error) => (error, ui::RED),
                    });
                }
                Msg::Toggled { enabled, result } => {
                    self.toggling = false;
                    match result {
                        Ok(true) => {
                            self.settings.themes_enabled = enabled;
                            self.notice = Some((
                                if enabled {
                                    "Themes applied. Restart Discord to see them.".into()
                                } else {
                                    "Themes turned off. Discord is back to its original files.".into()
                                },
                                ui::GREEN,
                            ));
                        }
                        Ok(false) => {
                            self.notice = Some((
                                "Cancelled: Discord has to be closed for this change.".into(),
                                ui::AMBER,
                            ));
                        }
                        Err(error) => self.notice = Some((error, ui::RED)),
                    }
                }
            }
        }
    }

    fn sync_settings(&mut self) {
        if self.settings == self.saved_settings {
            return;
        }
        if self.settings.launch_at_startup != self.saved_settings.launch_at_startup {
            install::set_app_autostart(self.settings.launch_at_startup);
        }
        let _ = self.settings.save();
        self.saved_settings = self.settings.clone();
    }

    pub fn open(url: &str) {
        winutil::open_target(url);
    }

    // ---------------------------------------------------------------- fenetre

    fn title_bar(&mut self, ui: &mut Ui, maximized: bool) {
        let ctx = ui.ctx().clone();
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), TITLE_BAR_HEIGHT), Sense::hover());

        let drag = ui.interact(rect, ui.scope_id().with("title-drag"), Sense::click_and_drag());
        if drag.drag_started_by(PointerButton::Primary) {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }
        if drag.double_clicked() {
            ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
        }

        let painter = ui.painter().clone();
        painter.image(
            self.logo.id(),
            Rect::from_min_size(rect.left_top() + vec2(14.0, 7.0), vec2(22.0, 22.0)),
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
        painter.text(
            rect.left_center() + vec2(48.0, 0.0),
            Align2::LEFT_CENTER,
            "Themes-Vault",
            FontId::new(16.0, egui::FontFamily::Name("bold".into())),
            ui::TEXT,
        );

        let corner = if maximized { 0 } else { 12 };
        let buttons = [
            (Icon::Close, 0, true),
            (if maximized { Icon::Restore } else { Icon::Maximize }, 1, false),
            (Icon::Minimize, 2, false),
        ];
        for (index, (icon, action, is_close)) in buttons.iter().enumerate() {
            let button = Rect::from_min_size(
                pos2(rect.right() - 46.0 * (index as f32 + 1.0), rect.top()),
                vec2(46.0, TITLE_BAR_HEIGHT),
            );
            let response = ui.interact(button, ui.scope_id().with(("title-btn", *action)), Sense::click());
            if response.hovered() {
                let radius = if *is_close {
                    CornerRadius { nw: 0, ne: corner, sw: 0, se: 0 }
                } else {
                    CornerRadius::ZERO
                };
                let fill = if *is_close { Color32::from_rgb(196, 43, 56) } else { ui::NAV_HOVER };
                painter.rect_filled(button, radius, fill);
            }
            ui::paint_icon(&painter, *icon, button.center(), 13.0, Color32::WHITE);
            if response.clicked() {
                match action {
                    0 => ctx.send_viewport_cmd(ViewportCommand::Close),
                    1 => ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized)),
                    _ => {
                        if self.settings.minimize_to_tray {
                            tray::hide_main_window();
                        } else {
                            ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
                        }
                    }
                }
            }
        }
    }

    fn sidebar(&mut self, ui: &mut Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space(4.0);
            ui::logo(ui, &self.logo, 72.0);
            ui.add_space(6.0);
            ui.label(egui::RichText::new("Themes-Vault").size(19.0).color(Color32::from_rgb(208, 198, 240)));
        });
        ui.add_space(10.0);
        ui::separator(ui);
        ui.add_space(10.0);

        let entries = [
            (Page::Overview, Icon::Grid, "Overview"),
            (Page::WhatsNew, Icon::Bell, "What's New"),
            (Page::Updates, Icon::Download, "Updates"),
            (Page::Info, Icon::Info, "Project Information"),
            (Page::Settings, Icon::Gear, "Settings"),
        ];
        for (page, icon, label) in entries {
            if ui::nav_item(ui, icon, label, self.page == page).clicked() {
                self.page = page;
            }
            ui.add_space(2.0);
        }

        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                ui.add_space(6.0);
                ui.label(ui::muted(format!("v{VERSION} \u{2022} Desktop App"), 13.0));
            });
            if ui::nav_item(ui, Icon::GitHub, "GitHub", false).clicked() {
                Self::open(GITHUB_URL);
            }
            ui::separator(ui);
        });
    }
}

impl eframe::App for App {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if self.hide_on_start {
            self.hide_on_start = false;
            tray::hide_main_window();
        }
        self.pump(&ctx);

        let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        let radius: u8 = if maximized { 0 } else { 12 };
        resize_grips(&ctx, maximized);

        let window = Frame::new()
            .fill(ui::BG_WINDOW)
            .stroke(Stroke::new(1.0, ui::STROKE_CARD))
            .corner_radius(CornerRadius::same(radius));
        let mut action: Option<Action> = None;

        CentralPanel::default().frame(window).show(ui, |ui| {
            Panel::top("title")
                .exact_size(TITLE_BAR_HEIGHT)
                .show_separator_line(false)
                .frame(Frame::new().fill(ui::BG_HEADER).corner_radius(CornerRadius {
                    nw: radius,
                    ne: radius,
                    sw: 0,
                    se: 0,
                }))
                .show(ui, |ui| self.title_bar(ui, maximized));

            Panel::left("sidebar")
                .exact_size(250.0)
                .show_separator_line(false)
                .frame(
                    Frame::new()
                        .fill(ui::BG_SIDEBAR)
                        .inner_margin(Margin::symmetric(16, 14))
                        .corner_radius(CornerRadius { nw: 0, ne: 0, sw: radius, se: 0 }),
                )
                .show(ui, |ui| self.sidebar(ui));

            CentralPanel::default()
                .frame(Frame::new().inner_margin(Margin {
                    left: 32,
                    right: 32,
                    top: 22,
                    bottom: 18,
                }))
                .show(ui, |ui| {
                    ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                        let width = ui.available_width();
                        ui.set_width(width);
                        ui.set_max_width(width);
                        action = match self.page {
                            Page::Overview => self.page_overview(ui),
                            Page::WhatsNew => self.page_whats_new(ui),
                            Page::Updates => self.page_updates(ui),
                            Page::Info => self.page_info(ui),
                            Page::Settings => self.page_settings(ui),
                        };
                    });
                });
        });

        match action {
            Some(Action::Check) => self.start_check(&ctx),
            Some(Action::Update) => self.start_update(&ctx),
            Some(Action::SetThemes(on)) => self.start_toggle(&ctx, on),
            None => {}
        }
        self.sync_settings();
    }
}

/// Fenetre sans bordure : on gere nous-memes le redimensionnement sur les bords.
fn resize_grips(ctx: &egui::Context, maximized: bool) {
    if maximized {
        return;
    }
    let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else {
        return;
    };
    let rect = ctx.content_rect();
    let margin = 6.0;
    let left = pos.x - rect.left() < margin;
    let right = rect.right() - pos.x < margin;
    let top = pos.y - rect.top() < margin;
    let bottom = rect.bottom() - pos.y < margin;
    let (direction, cursor) = match (left, right, top, bottom) {
        (true, _, true, _) => (ResizeDirection::NorthWest, CursorIcon::ResizeNorthWest),
        (_, true, true, _) => (ResizeDirection::NorthEast, CursorIcon::ResizeNorthEast),
        (true, _, _, true) => (ResizeDirection::SouthWest, CursorIcon::ResizeSouthWest),
        (_, true, _, true) => (ResizeDirection::SouthEast, CursorIcon::ResizeSouthEast),
        (true, ..) => (ResizeDirection::West, CursorIcon::ResizeWest),
        (_, true, ..) => (ResizeDirection::East, CursorIcon::ResizeEast),
        (_, _, true, _) => (ResizeDirection::North, CursorIcon::ResizeNorth),
        (_, _, _, true) => (ResizeDirection::South, CursorIcon::ResizeSouth),
        _ => return,
    };
    ctx.set_cursor_icon(cursor);
    if ctx.input(|i| i.pointer.primary_pressed()) {
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(direction));
    }
}

fn main() -> eframe::Result {
    let Some(_guard) = winutil::single_instance("Local\\ThemesVaultApp") else {
        // deja ouvert (peut-etre cache dans la zone de notification) : on le ramene
        tray::show_main_window();
        return Ok(());
    };
    let minimized = std::env::args().any(|a| a == "--minimized");
    let settings = Settings::load();
    let hide_on_start = minimized && settings.minimize_to_tray;
    tray::start();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(WINDOW_TITLE)
            .with_decorations(false)
            .with_transparent(true)
            .with_inner_size([1000.0, 690.0])
            .with_min_inner_size([860.0, 600.0])
            .with_icon(Arc::new(ui::window_icon())),
        centered: true,
        ..Default::default()
    };
    eframe::run_native(
        "Themes-Vault",
        options,
        Box::new(move |cc| {
            ui::setup(&cc.egui_ctx);
            let mut app = App::new(&cc.egui_ctx, hide_on_start);
            // verification au demarrage si la derniere date de plus de 30 minutes
            if app.settings.check_updates
                && winutil::unix_now().saturating_sub(app.state.last_checked_unix) > 30 * 60
            {
                app.start_check(&cc.egui_ctx);
            }
            Ok(Box::new(app))
        }),
    )
}
