//! Style commun (fenetre principale + installateur) : couleurs, polices,
//! icones dessinees en code et petits composants.

use std::{
    f32::consts::PI,
    fs,
    sync::{Arc, OnceLock},
};

use eframe::egui::{
    self, epaint::Shadow, pos2, vec2, Align2, Color32, CornerRadius, FontData, FontDefinitions,
    Align, FontFamily, FontId, Frame, Layout, Margin, Painter, Pos2, Rect, Response, RichText, Sense, Shape,
    Stroke, StrokeKind, TextureHandle, Ui,
};

// ---------------------------------------------------------------- couleurs

pub const BG_WINDOW: Color32 = Color32::from_rgb(14, 12, 22);
pub const BG_SIDEBAR: Color32 = Color32::from_rgb(19, 16, 30);
pub const BG_CARD: Color32 = Color32::from_rgb(23, 20, 36);
pub const BG_HEADER: Color32 = Color32::from_rgb(24, 21, 36);
pub const STROKE_CARD: Color32 = Color32::from_rgb(62, 46, 96);
pub const STROKE_SOFT: Color32 = Color32::from_rgb(40, 34, 60);
pub const ACCENT: Color32 = Color32::from_rgb(139, 92, 246);
pub const ACCENT_BTN: Color32 = Color32::from_rgb(147, 96, 240);
pub const ACCENT_BTN_HOVER: Color32 = Color32::from_rgb(168, 118, 252);
pub const ACCENT_TEXT: Color32 = Color32::from_rgb(196, 140, 252);
pub const HIGHLIGHT: Color32 = Color32::from_rgb(86, 52, 160);
pub const HIGHLIGHT_STROKE: Color32 = Color32::from_rgb(168, 120, 250);
pub const NAV_SELECTED: Color32 = Color32::from_rgb(94, 56, 172);
pub const NAV_HOVER: Color32 = Color32::from_rgb(34, 29, 52);
pub const TEXT: Color32 = Color32::from_rgb(242, 240, 250);
pub const MUTED: Color32 = Color32::from_rgb(158, 150, 184);
pub const GREEN: Color32 = Color32::from_rgb(74, 222, 128);
pub const AMBER: Color32 = Color32::from_rgb(251, 191, 36);
pub const RED: Color32 = Color32::from_rgb(248, 113, 113);

fn bold_family() -> FontFamily {
    FontFamily::Name("bold".into())
}

pub fn text(value: impl Into<String>, size: f32) -> RichText {
    RichText::new(value.into()).size(size).color(TEXT)
}

pub fn muted(value: impl Into<String>, size: f32) -> RichText {
    RichText::new(value.into()).size(size).color(MUTED)
}

pub fn bold(value: impl Into<String>, size: f32) -> RichText {
    RichText::new(value.into())
        .font(FontId::new(size, bold_family()))
        .color(TEXT)
}

// ---------------------------------------------------------------- mise en place

fn load_font(name: &str) -> Option<Vec<u8>> {
    let windir = std::env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into());
    fs::read(std::path::Path::new(&windir).join("Fonts").join(name)).ok()
}

/// Segoe UI (police de Windows) si elle est la, sinon polices integrees a egui.
fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let regular = load_font("segoeui.ttf");
    let strong = load_font("segoeuib.ttf").or_else(|| load_font("seguisb.ttf"));

    if let Some(bytes) = regular {
        fonts
            .font_data
            .insert("segoe".into(), Arc::new(FontData::from_owned(bytes)));
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "segoe".into());
    }
    let mut bold_list: Vec<String> = Vec::new();
    if let Some(bytes) = strong {
        fonts
            .font_data
            .insert("segoe-bold".into(), Arc::new(FontData::from_owned(bytes)));
        bold_list.push("segoe-bold".into());
    }
    bold_list.extend(
        fonts
            .families
            .get(&FontFamily::Proportional)
            .cloned()
            .unwrap_or_default(),
    );
    fonts.families.insert(bold_family(), bold_list);
    ctx.set_fonts(fonts);
}

fn setup_style(ctx: &egui::Context) {
    let mut style = (*ctx.global_style()).clone();
    let v = &mut style.visuals;
    v.dark_mode = true;
    v.override_text_color = Some(TEXT);
    v.window_fill = BG_WINDOW;
    v.panel_fill = BG_WINDOW;
    v.extreme_bg_color = Color32::from_rgb(11, 10, 18);
    v.faint_bg_color = BG_CARD;
    v.window_stroke = Stroke::new(1.0, STROKE_CARD);
    v.window_shadow = Shadow::NONE;
    v.popup_shadow = Shadow::NONE;
    v.selection.bg_fill = ACCENT;
    v.selection.stroke = Stroke::new(1.0, Color32::WHITE);
    v.hyperlink_color = ACCENT_TEXT;
    for widget in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
    ] {
        widget.corner_radius = CornerRadius::same(10);
    }
    v.widgets.inactive.bg_fill = Color32::from_rgb(34, 29, 52);
    v.widgets.inactive.weak_bg_fill = Color32::from_rgb(34, 29, 52);
    v.widgets.hovered.bg_fill = Color32::from_rgb(48, 40, 74);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(48, 40, 74);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, STROKE_SOFT);
    style.spacing.item_spacing = vec2(10.0, 10.0);
    style.spacing.button_padding = vec2(14.0, 8.0);
    style.spacing.scroll.bar_width = 6.0;
    ctx.set_global_style(style);
}

/// Logo GitHub (masque 128x128 genere par build.rs depuis icon/github.png).
static GITHUB_TEXTURE: OnceLock<TextureHandle> = OnceLock::new();
const GITHUB_MASK: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/github.a8"));
const GITHUB_SIDE: usize = 128;

fn load_icons(ctx: &egui::Context) {
    if GITHUB_TEXTURE.get().is_some()
        || GITHUB_MASK.len() != GITHUB_SIDE * GITHUB_SIDE
        || GITHUB_MASK.iter().all(|&a| a == 0)
    {
        return;
    }
    let mut rgba = Vec::with_capacity(GITHUB_MASK.len() * 4);
    for &alpha in GITHUB_MASK {
        rgba.extend_from_slice(&[255, 255, 255, alpha]);
    }
    let image = egui::ColorImage::from_rgba_unmultiplied([GITHUB_SIDE, GITHUB_SIDE], &rgba);
    let texture = ctx.load_texture("tvl-github", image, egui::TextureOptions::LINEAR);
    let _ = GITHUB_TEXTURE.set(texture);
}

pub fn setup(ctx: &egui::Context) {
    setup_fonts(ctx);
    setup_style(ctx);
    load_icons(ctx);
}

pub fn load_logo(ctx: &egui::Context) -> TextureHandle {
    let pixels = crate::icon::rgba(256);
    let image = egui::ColorImage::from_rgba_unmultiplied([256, 256], &pixels);
    ctx.load_texture("tvl-logo", image, egui::TextureOptions::LINEAR)
}

pub fn window_icon() -> egui::IconData {
    egui::IconData {
        rgba: crate::icon::rgba(64),
        width: 64,
        height: 64,
    }
}

pub fn logo(ui: &mut Ui, texture: &TextureHandle, size: f32) {
    ui.add(egui::Image::new(texture).fit_to_exact_size(vec2(size, size)));
}

// ---------------------------------------------------------------- icones

#[derive(Clone, Copy, PartialEq)]
pub enum Icon {
    Grid,
    Bell,
    Download,
    Info,
    Gear,
    Shield,
    Refresh,
    Link,
    Clock,
    Megaphone,
    GitHub,
    Users,
    Doc,
    Check,
    Warning,
    Minimize,
    Maximize,
    Restore,
    Close,
    Chevron,
    Power,
}

fn arc_points(center: Pos2, radius: f32, from: f32, to: f32, steps: usize) -> Vec<Pos2> {
    (0..=steps)
        .map(|i| {
            let a = from + (to - from) * i as f32 / steps as f32;
            center + vec2(a.cos(), a.sin()) * radius
        })
        .collect()
}

/// Dessine une icone dans un carre de `size` centre sur `c`.
pub fn paint_icon(painter: &Painter, kind: Icon, c: Pos2, size: f32, color: Color32) {
    let s = size;
    let p = |x: f32, y: f32| c + vec2((x - 0.5) * s, (y - 0.5) * s);
    let w = (s * 0.09).max(1.4);
    let stroke = Stroke::new(w, color);
    let line = |points: Vec<Pos2>| painter.add(Shape::line(points, stroke));

    match kind {
        Icon::Grid => {
            for (x, y) in [(0.08, 0.08), (0.54, 0.08), (0.08, 0.54), (0.54, 0.54)] {
                let rect = Rect::from_min_max(p(x, y), p(x + 0.38, y + 0.38));
                painter.rect_stroke(
                    rect,
                    CornerRadius::same((s * 0.08) as u8),
                    stroke,
                    StrokeKind::Inside,
                );
            }
        }
        Icon::Bell => {
            let mut pts = arc_points(p(0.5, 0.40), 0.27 * s, PI, 2.0 * PI, 14);
            pts.push(p(0.80, 0.70));
            pts.push(p(0.88, 0.76));
            pts.push(p(0.12, 0.76));
            pts.push(p(0.20, 0.70));
            painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
            painter.circle_filled(p(0.5, 0.88), 0.08 * s, color);
            painter.circle_filled(p(0.5, 0.11), 0.05 * s, color);
        }
        Icon::Download => {
            line(vec![p(0.5, 0.10), p(0.5, 0.62)]);
            line(vec![p(0.28, 0.42), p(0.5, 0.64), p(0.72, 0.42)]);
            line(vec![p(0.14, 0.70), p(0.14, 0.88), p(0.86, 0.88), p(0.86, 0.70)]);
        }
        Icon::Info => {
            painter.circle_stroke(p(0.5, 0.5), 0.43 * s, stroke);
            painter.circle_filled(p(0.5, 0.29), 0.055 * s, color);
            line(vec![p(0.5, 0.45), p(0.5, 0.74)]);
        }
        Icon::Gear => {
            painter.circle_stroke(p(0.5, 0.5), 0.2 * s, Stroke::new(s * 0.12, color));
            for i in 0..8 {
                let a = i as f32 * PI / 4.0;
                let dir = vec2(a.cos(), a.sin());
                painter.line_segment(
                    [c + dir * 0.28 * s, c + dir * 0.44 * s],
                    Stroke::new(s * 0.16, color),
                );
            }
        }
        Icon::Shield => {
            let pts = vec![
                p(0.5, 0.06),
                p(0.88, 0.2),
                p(0.88, 0.5),
                p(0.5, 0.94),
                p(0.12, 0.5),
                p(0.12, 0.2),
            ];
            painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
            painter.add(Shape::line(
                vec![p(0.31, 0.48), p(0.45, 0.62), p(0.70, 0.34)],
                Stroke::new(w * 1.2, Color32::from_rgb(70, 42, 130)),
            ));
        }
        Icon::Refresh => {
            // lucide "rotate-cw" : M21 12a9 9 0 1 1-9-9c2.52 0 4.93 1 6.74 2.74L21 8 / M21 3v5h-5
            let k = s / 24.0;
            let q = |x: f32, y: f32| c + vec2((x - 12.0) * k, (y - 12.0) * k);
            let pen = Stroke::new(2.0 * k, color);
            let mut path: Vec<Pos2> = (0..=28)
                .map(|i| {
                    let a = i as f32 / 28.0 * 1.5 * PI;
                    q(12.0 + 9.0 * a.cos(), 12.0 + 9.0 * a.sin())
                })
                .collect();
            let (p0, p1, p2, p3) = ((12.0, 3.0), (14.52, 3.0), (16.93, 4.0), (18.74, 5.74));
            for i in 1..=10 {
                let t = i as f32 / 10.0;
                let u = 1.0 - t;
                let x = u * u * u * p0.0 + 3.0 * u * u * t * p1.0 + 3.0 * u * t * t * p2.0 + t * t * t * p3.0;
                let y = u * u * u * p0.1 + 3.0 * u * u * t * p1.1 + 3.0 * u * t * t * p2.1 + t * t * t * p3.1;
                path.push(q(x, y));
            }
            path.push(q(21.0, 8.0));
            let arrow = vec![q(21.0, 3.0), q(21.0, 8.0), q(16.0, 8.0)];
            for end in [path[0], q(21.0, 8.0), q(21.0, 3.0), q(16.0, 8.0)] {
                painter.circle_filled(end, k, color);
            }
            painter.add(Shape::line(path, pen));
            painter.add(Shape::line(arrow, pen));
        }
        Icon::Link => {
            painter.circle_stroke(p(0.34, 0.66), 0.20 * s, stroke);
            painter.circle_stroke(p(0.66, 0.34), 0.20 * s, stroke);
            line(vec![p(0.40, 0.60), p(0.60, 0.40)]);
        }
        Icon::Clock => {
            painter.circle_stroke(p(0.5, 0.5), 0.43 * s, stroke);
            line(vec![p(0.5, 0.25), p(0.5, 0.5), p(0.68, 0.6)]);
        }
        Icon::Megaphone => {
            let pts = vec![
                p(0.10, 0.38),
                p(0.34, 0.38),
                p(0.82, 0.12),
                p(0.82, 0.78),
                p(0.34, 0.58),
                p(0.10, 0.58),
            ];
            painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
            painter.rect_filled(
                Rect::from_min_max(p(0.18, 0.58), p(0.32, 0.88)),
                CornerRadius::same(2),
                color,
            );
        }
        Icon::GitHub => {
            if let Some(texture) = GITHUB_TEXTURE.get() {
                let rect = Rect::from_center_size(c, vec2(s, s));
                let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
                painter.image(texture.id(), rect, uv, color);
                return;
            }
            painter.circle_filled(p(0.5, 0.52), 0.40 * s, color);
            painter.add(Shape::convex_polygon(
                vec![p(0.22, 0.30), p(0.22, 0.06), p(0.42, 0.20)],
                color,
                Stroke::NONE,
            ));
            painter.add(Shape::convex_polygon(
                vec![p(0.78, 0.30), p(0.78, 0.06), p(0.58, 0.20)],
                color,
                Stroke::NONE,
            ));
            painter.circle_filled(p(0.5, 0.56), 0.22 * s, BG_SIDEBAR);
        }
        Icon::Users => {
            painter.circle_filled(p(0.36, 0.30), 0.15 * s, color);
            painter.circle_filled(p(0.70, 0.34), 0.12 * s, color);
            let mut a = arc_points(p(0.36, 0.86), 0.26 * s, PI, 2.0 * PI, 12);
            a.push(p(0.62, 0.9));
            a.push(p(0.10, 0.9));
            painter.add(Shape::convex_polygon(a, color, Stroke::NONE));
            let mut b = arc_points(p(0.72, 0.86), 0.2 * s, PI, 2.0 * PI, 10);
            b.push(p(0.92, 0.9));
            b.push(p(0.52, 0.9));
            painter.add(Shape::convex_polygon(b, color, Stroke::NONE));
        }
        Icon::Doc => {
            line(vec![
                p(0.22, 0.08),
                p(0.64, 0.08),
                p(0.82, 0.26),
                p(0.82, 0.92),
                p(0.22, 0.92),
                p(0.22, 0.08),
            ]);
            line(vec![p(0.64, 0.08), p(0.64, 0.26), p(0.82, 0.26)]);
            line(vec![p(0.34, 0.5), p(0.70, 0.5)]);
            line(vec![p(0.34, 0.68), p(0.70, 0.68)]);
        }
        Icon::Check => {
            painter.add(Shape::line(
                vec![p(0.18, 0.54), p(0.42, 0.78), p(0.84, 0.24)],
                Stroke::new(w * 1.4, color),
            ));
        }
        Icon::Warning => {
            painter.add(Shape::convex_polygon(
                vec![p(0.5, 0.08), p(0.94, 0.88), p(0.06, 0.88)],
                color,
                Stroke::NONE,
            ));
            let dark = Color32::from_rgb(40, 28, 10);
            painter.line_segment([p(0.5, 0.36), p(0.5, 0.62)], Stroke::new(w, dark));
            painter.circle_filled(p(0.5, 0.76), 0.05 * s, dark);
        }
        Icon::Minimize => {
            line(vec![p(0.12, 0.5), p(0.88, 0.5)]);
        }
        Icon::Maximize => {
            let rect = Rect::from_min_max(p(0.14, 0.14), p(0.86, 0.86));
            painter.rect_stroke(rect, CornerRadius::same(1), stroke, StrokeKind::Inside);
        }
        Icon::Restore => {
            let back = Rect::from_min_max(p(0.30, 0.08), p(0.90, 0.68));
            let front = Rect::from_min_max(p(0.10, 0.30), p(0.70, 0.90));
            painter.rect_stroke(back, CornerRadius::same(1), stroke, StrokeKind::Inside);
            painter.rect_filled(front, CornerRadius::same(1), BG_HEADER);
            painter.rect_stroke(front, CornerRadius::same(1), stroke, StrokeKind::Inside);
        }
        Icon::Close => {
            line(vec![p(0.14, 0.14), p(0.86, 0.86)]);
            line(vec![p(0.86, 0.14), p(0.14, 0.86)]);
        }
        Icon::Chevron => {
            line(vec![p(0.36, 0.16), p(0.68, 0.5), p(0.36, 0.84)]);
        }
        Icon::Power => {
            painter.add(Shape::line(
                arc_points(p(0.5, 0.54), 0.34 * s, -PI * 0.3, PI * 1.3, 22),
                stroke,
            ));
            line(vec![p(0.5, 0.08), p(0.5, 0.5)]);
        }
    }
}

// ---------------------------------------------------------------- composants

/// Interrupteur (comme sur les maquettes).
pub fn toggle(ui: &mut Ui, on: &mut bool) -> Response {
    let (rect, mut response) = ui.allocate_exact_size(vec2(48.0, 26.0), Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let t = ui.ctx().animate_bool_responsive(response.id, *on);
    let off = Color32::from_rgb(70, 66, 88);
    let mix = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t) as u8;
    let bg = Color32::from_rgb(
        mix(off.r(), ACCENT.r()),
        mix(off.g(), ACCENT.g()),
        mix(off.b(), ACCENT.b()),
    );
    let radius = rect.height() / 2.0;
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(radius as u8), bg);
    let x = rect.left() + radius + (rect.width() - 2.0 * radius) * t;
    let knob = if *on {
        Color32::from_rgb(244, 232, 255)
    } else {
        Color32::from_rgb(200, 196, 214)
    };
    painter.circle_filled(Pos2::new(x, rect.center().y), radius - 3.5, knob);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Carte arrondie. `highlight` = carte violette mise en avant.
pub fn card<R>(ui: &mut Ui, highlight: bool, add: impl FnOnce(&mut Ui) -> R) -> R {
    let (fill, stroke) = if highlight {
        (HIGHLIGHT, Stroke::new(1.5, HIGHLIGHT_STROKE))
    } else {
        (BG_CARD, Stroke::new(1.0, STROKE_CARD))
    };
    Frame::new()
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin::same(18))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            // ui.columns() utilise une disposition "justifiee" : on la remplace pour que
            // le texte ne soit pas etire (lettres espacees).
            ui.with_layout(Layout::top_down(Align::Min), add).inner
        })
        .inner
}

/// "[icone] Titre" violet clair en haut d'une carte.
pub fn card_title(ui: &mut Ui, icon: Icon, title: &str) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::hover());
        paint_icon(ui.painter(), icon, rect.center(), 20.0, ACCENT_TEXT);
        ui.label(
            RichText::new(title)
                .font(FontId::new(17.0, bold_family()))
                .color(ACCENT_TEXT),
        );
    });
}

pub fn separator(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::ZERO, STROKE_SOFT);
}

fn button_inner(
    ui: &mut Ui,
    icon: Option<Icon>,
    label: &str,
    min_width: f32,
    filled: bool,
) -> Response {
    let font = FontId::new(15.0, bold_family());
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font, Color32::WHITE);
    let icon_w = if icon.is_some() { 26.0 } else { 0.0 };
    let width = (galley.size().x + icon_w + 36.0).max(min_width);
    let (rect, response) = ui.allocate_exact_size(vec2(width, 40.0), Sense::click());
    let hovered = response.hovered();
    let painter = ui.painter();
    let radius = CornerRadius::same(10);
    let text_color;
    if filled {
        painter.rect_filled(rect, radius, if hovered { ACCENT_BTN_HOVER } else { ACCENT_BTN });
        text_color = Color32::WHITE;
    } else {
        if hovered {
            painter.rect_filled(rect, radius, Color32::from_rgb(40, 32, 66));
        }
        painter.rect_stroke(rect, radius, Stroke::new(1.5, ACCENT_TEXT), StrokeKind::Inside);
        text_color = ACCENT_TEXT;
    }
    let content_w = galley.size().x + icon_w;
    let mut x = rect.center().x - content_w / 2.0;
    if let Some(icon) = icon {
        paint_icon(painter, icon, Pos2::new(x + 10.0, rect.center().y), 18.0, text_color);
        x += icon_w;
    }
    painter.text(
        Pos2::new(x, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::new(15.0, bold_family()),
        text_color,
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn primary_button(ui: &mut Ui, icon: Option<Icon>, label: &str) -> Response {
    button_inner(ui, icon, label, 120.0, true)
}

pub fn outline_button(ui: &mut Ui, icon: Option<Icon>, label: &str) -> Response {
    button_inner(ui, icon, label, 120.0, false)
}

/// Entree du menu de gauche.
pub fn nav_item(ui: &mut Ui, icon: Icon, label: &str, selected: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::click());
    let painter = ui.painter();
    let radius = CornerRadius::same(11);
    if selected {
        painter.rect_filled(rect, radius, NAV_SELECTED);
        painter.rect_stroke(rect, radius, Stroke::new(1.2, HIGHLIGHT_STROKE), StrokeKind::Inside);
    } else if response.hovered() {
        painter.rect_filled(rect, radius, NAV_HOVER);
    }
    let color = if selected {
        Color32::WHITE
    } else {
        Color32::from_rgb(206, 198, 232)
    };
    paint_icon(painter, icon, Pos2::new(rect.left() + 26.0, rect.center().y), 19.0, color);
    let family = if selected { bold_family() } else { FontFamily::Proportional };
    painter.text(
        Pos2::new(rect.left() + 50.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::new(15.0, family),
        color,
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Barre de progression arrondie.
pub fn progress_bar(ui: &mut Ui, fraction: f32, height: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let painter = ui.painter();
    let radius = CornerRadius::same((height / 2.0) as u8);
    painter.rect_filled(rect, radius, Color32::from_rgb(40, 35, 58));
    let fraction = fraction.clamp(0.0, 1.0);
    if fraction > 0.0 {
        let mut filled = rect;
        filled.set_width((rect.width() * fraction).max(height));
        painter.rect_filled(filled, radius, ACCENT);
    }
}

/// Pastille de couleur + texte.
pub fn status_dot(ui: &mut Ui, color: Color32, label: &str) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
        ui.painter().circle_filled(rect.center(), 5.0, color);
        ui.add(egui::Label::new(text(label, 15.0)).wrap());
    });
}
