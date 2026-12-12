//! Colours taken from the screenshots (Music Library Tide Up + Song Analyzer).
use eframe::egui::{self, Color32, Rounding, Stroke};

pub const BG: Color32 = Color32::from_rgb(0x18, 0x1b, 0x26);
pub const HEADER: Color32 = Color32::from_rgb(0x0f, 0x11, 0x18);
pub const CARD: Color32 = Color32::from_rgb(0x24, 0x28, 0x38);
pub const PANEL: Color32 = Color32::from_rgb(0x15, 0x19, 0x22);
pub const PANEL_DARK: Color32 = Color32::from_rgb(0x0b, 0x0d, 0x12);
pub const ROW_ALT: Color32 = Color32::from_rgb(0x1b, 0x20, 0x2d);
pub const ACCENT: Color32 = Color32::from_rgb(0x7c, 0x6c, 0xff);
pub const ACCENT_DIM: Color32 = Color32::from_rgb(0x3a, 0x33, 0x80);
pub const GREEN: Color32 = Color32::from_rgb(0x22, 0xb1, 0x5a);
pub const DARK_GREEN: Color32 = Color32::from_rgb(0x1e, 0x65, 0x3a);
pub const TEAL: Color32 = Color32::from_rgb(0x19, 0x59, 0x48);
pub const BLUE: Color32 = Color32::from_rgb(0x46, 0x73, 0xa8);
pub const BLUE_DARK: Color32 = Color32::from_rgb(0x1d, 0x24, 0x3a);
pub const TEXT: Color32 = Color32::from_rgb(0xea, 0xea, 0xf2);
pub const MUTED: Color32 = Color32::from_rgb(0x9a, 0x9d, 0xab);
pub const DIM: Color32 = Color32::from_rgb(0x70, 0x70, 0x78);
pub const DANGER: Color32 = Color32::from_rgb(0xff, 0x5a, 0x5f);
pub const WARN: Color32 = Color32::from_rgb(0xe6, 0xb2, 0x5a);
pub const OK: Color32 = Color32::from_rgb(0x4f, 0xd1, 0x7f);

pub fn apply(ctx: &egui::Context) {
    let mut v = egui::Visuals::dark();
    v.override_text_color = Some(TEXT);
    v.panel_fill = BG;
    v.window_fill = CARD;
    v.extreme_bg_color = PANEL_DARK;
    v.faint_bg_color = ROW_ALT;
    v.window_stroke = Stroke::new(1.0, Color32::from_rgb(0x34, 0x3a, 0x50));
    v.hyperlink_color = ACCENT;
    v.selection.bg_fill = ACCENT_DIM;
    v.selection.stroke = Stroke::new(1.0, ACCENT);
    let r = Rounding::same(6.0);
    v.widgets.noninteractive.bg_fill = CARD;
    v.widgets.noninteractive.weak_bg_fill = CARD;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(0x2c, 0x31, 0x45));
    v.widgets.noninteractive.rounding = r;
    v.widgets.inactive.bg_fill = Color32::from_rgb(0x2a, 0x2f, 0x44);
    v.widgets.inactive.weak_bg_fill = Color32::from_rgb(0x2a, 0x2f, 0x44);
    v.widgets.inactive.rounding = r;
    v.widgets.hovered.bg_fill = Color32::from_rgb(0x38, 0x3e, 0x5a);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x38, 0x3e, 0x5a);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT);
    v.widgets.hovered.rounding = r;
    v.widgets.active.bg_fill = ACCENT_DIM;
    v.widgets.active.weak_bg_fill = ACCENT_DIM;
    v.widgets.active.rounding = r;
    v.widgets.open.rounding = r;
    ctx.set_visuals(v);
    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    ctx.set_style(style);
}

/// Primary (violet) button like "Προσθήκη φακέλων".
pub fn primary_btn(text: impl Into<String>) -> egui::Button<'static> {
    egui::Button::new(egui::RichText::new(text).color(Color32::WHITE).strong()).fill(ACCENT)
}
/// Green action button like "Εκτέλεση".
pub fn go_btn(text: impl Into<String>) -> egui::Button<'static> {
    egui::Button::new(egui::RichText::new(text).color(Color32::WHITE).strong()).fill(DARK_GREEN)
}
pub fn danger_btn(text: impl Into<String>) -> egui::Button<'static> {
    egui::Button::new(egui::RichText::new(text).color(Color32::WHITE).strong()).fill(Color32::from_rgb(0x9a, 0x2f, 0x35))
}
pub fn heading(ui: &mut egui::Ui, text: &str) {
    ui.label(egui::RichText::new(text).size(16.0).strong().color(ACCENT));
}
pub fn muted(ui: &mut egui::Ui, text: &str) {
    ui.label(egui::RichText::new(text).color(MUTED));
}
