//! Small shared widgets.
use crate::theme;
use eframe::egui::{self, RichText};

/// A pill-shaped toggle used for tabs / mode choices. Returns true when clicked.
pub fn pill(ui: &mut egui::Ui, selected: bool, text: &str) -> bool {
    let (fill, col) = if selected { (theme::GREEN, egui::Color32::WHITE) } else { (theme::CARD, theme::MUTED) };
    ui.add(egui::Button::new(RichText::new(text).color(col).strong()).fill(fill).rounding(14.0)).clicked()
}

/// Progress bar with a text label.
pub fn progress(ui: &mut egui::Ui, done: usize, total: usize, label: &str) {
    let f = if total == 0 { 0.0 } else { done as f32 / total as f32 };
    ui.add(egui::ProgressBar::new(f).text(format!("{label}  {done}/{total}")).desired_width(ui.available_width().min(520.0)));
}

/// Card container.
pub fn card<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::none()
        .fill(theme::CARD)
        .rounding(8.0)
        .inner_margin(egui::Margin::same(12.0))
        .show(ui, add)
        .inner
}
