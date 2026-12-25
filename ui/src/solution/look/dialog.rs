//! A box on top of the window (`Dialog.css`).
use super::{common::one_line, editor_tab::cross, *};
use eframe::egui::{pos2, vec2, Align2, Context, Id, Margin, ModalResponse, Rect};

#[cfg(test)]
mod tests;

pub(in crate::solution) const WIDTH: f32 = 560.0;
pub(in crate::solution) const SEARCH_WIDTH: f32 = 640.0;
const SEARCH_TOP: f32 = 44.0;
const HEAD: f32 = 40.0;
const RADIUS: u8 = 9;
const SEARCH_RADIUS: u8 = 6;
const TITLE: f32 = 13.0;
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

/// A dialog with a title and a close button. The first value says the button was pressed.
#[allow(dead_code)] // no dialog of the window is drawn with it yet
pub(in crate::solution) fn plain<R>(
    ctx: &Context,
    id: Id,
    title: &str,
    close_name: &str,
    body: impl FnOnce(&mut Ui) -> R,
) -> ModalResponse<(bool, R)> {
    let width = (ctx.content_rect().width() * 0.94).clamp(100.0, WIDTH) - 2.0;
    modal(ctx, id, theme::PANEL(), RADIUS).show(ctx, |ui| {
        ui.set_width(width);
        ui.spacing_mut().item_spacing.y = 0.0;
        let closed = head(ui, title, close_name);
        let inner = egui::Frame::NONE
            .inner_margin(Margin {
                left: 22,
                right: 22,
                top: 18,
                bottom: 22,
            })
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                body(ui)
            })
            .inner;
        (closed, inner)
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

fn head(ui: &mut Ui, title: &str, close_name: &str) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), HEAD), Sense::hover());
    line_below(ui, rect);
    let at = Rect::from_center_size(
        pos2(rect.right() - 15.0 - 10.0, rect.center().y),
        vec2(20.0, 20.0),
    );
    let words = one_line(
        ui,
        title,
        font(TITLE, true),
        Color32::PLACEHOLDER,
        0.0,
        at.left() - rect.left() - 23.0,
    );
    let place = pos2(rect.left() + 15.0, rect.center().y - words.size().y / 2.0);
    ui.painter().galley(place, words, theme::TEXT());
    response.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, title));
    let close =
        crate::widgets::reveal_focus(ui.interact(at, ui.id().with("dialog-close"), Sense::click()));
    if close.hovered() {
        ui.painter()
            .rect_filled(at, CornerRadius::same(4), theme::HOVER());
    }
    cross(ui, at.center(), 13.0, theme::TEXT_2());
    ring(ui, &close, 4);
    let enabled = ui.is_enabled();
    close.widget_info(|| WidgetInfo::labeled(egui::Role::Button, enabled, close_name));
    close.clicked()
}
