//! A box on top of the window (`Dialog.css`).
use super::*;
use eframe::egui::{vec2, Align2, Context, Id, ModalResponse};

#[cfg(test)]
mod tests;

pub(in crate::solution) const SEARCH_WIDTH: f32 = 640.0;
const SEARCH_TOP: f32 = 44.0;
const SEARCH_RADIUS: u8 = 6;
const BACKDROP: u8 = 170;

/// The search box: no head, near the top. `body` gets the full width of the box.
pub(in crate::solution) fn search<R>(
    ctx: &Context,
    id: Id,
    body: impl FnOnce(&mut Ui) -> R,
) -> ModalResponse<R> {
    let width = (ctx.content_rect().width() * 0.92).clamp(100.0, SEARCH_WIDTH) - 2.0;
    modal(ctx, id, theme::OVERLAY(), SEARCH_RADIUS)
        .area(egui::Modal::default_area(id).anchor(Align2::CENTER_TOP, vec2(0.0, SEARCH_TOP)))
        .show(ctx, |ui| {
            ui.set_width(width);
            ui.spacing_mut().item_spacing.y = 0.0;
            body(ui)
        })
}

fn modal(ctx: &Context, id: Id, fill: Color32, radius: u8) -> egui::Modal {
    let shadow = ctx.global_style().visuals.window_shadow;
    egui::Modal::new(id)
        .frame(
            egui::Frame::NONE
                .fill(fill)
                .stroke(Stroke::new(1.0, theme::LINE_STRONG()))
                .corner_radius(radius)
                .shadow(shadow),
        )
        .backdrop_color(Color32::from_black_alpha(BACKDROP))
}
