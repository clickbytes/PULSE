//! A quiet box around a few lines (`Shade.css`).
use super::*;
use eframe::egui::Margin;

#[cfg(test)]
mod tests;

#[allow(dead_code)] // No page shades a part now.
const MARGIN: f32 = 12.0;

#[allow(dead_code)]
pub(in crate::solution) fn show<R>(ui: &mut Ui, body: impl FnOnce(&mut Ui) -> R) -> R {
    ui.add_space(MARGIN);
    let inner = egui::Frame::NONE
        .fill(theme::RAISED())
        .stroke(Stroke::new(1.0, theme::LINE()))
        .corner_radius(6)
        .inner_margin(Margin::symmetric(15, 13))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            body(ui)
        })
        .inner;
    ui.add_space(MARGIN);
    inner
}
