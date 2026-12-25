//! A short message over the foot of the window (`Toast.css`).
use super::*;
use eframe::egui::{vec2, Align2, Margin};

#[cfg(test)]
mod tests;

const FOOT: f32 = 15.0;
const WIDEST: f32 = 0.92;
const PAD_X: i8 = 18;
const PAD_Y: i8 = 13;
const RADIUS: u8 = 10;
const TEXT: f32 = 13.0;

/// Draws `words` centred at the foot of the window; the caller decides for how long.
pub(in crate::solution) fn show(ctx: &egui::Context, words: &str) -> Response {
    let widest = ctx.content_rect().width() * WIDEST - 2.0 * f32::from(PAD_X) - 2.0;
    egui::Area::new(egui::Id::unique("look-toast"))
        .anchor(Align2::CENTER_BOTTOM, vec2(0.0, -FOOT))
        .order(egui::Order::Foreground)
        .interactable(false)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(theme::ACCENT_SOFT())
                .stroke(Stroke::new(1.0, theme::ACCENT_TEXT()))
                .corner_radius(CornerRadius::same(RADIUS))
                .inner_margin(Margin::symmetric(PAD_X, PAD_Y))
                .shadow(ui.visuals().popup_shadow)
                .show(ui, |ui| {
                    ui.set_max_width(widest);
                    let galley = ui.painter().layout(
                        words.to_owned(),
                        font(TEXT, false),
                        theme::TEXT(),
                        widest,
                    );
                    let (rect, response) = ui.allocate_exact_size(galley.size(), Sense::hover());
                    ui.painter().galley(rect.min, galley, theme::TEXT());
                    response.widget_info(|| WidgetInfo::labeled(egui::Role::Status, true, words));
                    response
                })
                .inner
        })
        .inner
}
