//! The path of the page under the tabs (`Breadcrumb.css`).
use super::*;
use eframe::egui::{pos2, text::LayoutJob, vec2};

#[cfg(test)]
mod tests;

pub(in crate::solution) const HEIGHT: f32 = 22.0;
const PAD_X: f32 = 14.0;
const PAD_Y: f32 = 3.0;
const TEXT: f32 = 12.0;

/// One node for a reader of the screen, so that no step of the path stands for a button.
pub(in crate::solution) fn show(ui: &mut Ui, path: &str) -> Response {
    let width = (ui.available_width() - 2.0 * PAD_X).max(0.0);
    let job = LayoutJob::simple(path.to_owned(), font(TEXT, false), theme::TEXT_3(), width);
    let words = ui.fonts_mut(|fonts| fonts.layout_job(job));
    let height = (words.size().y + 2.0 * PAD_Y).max(HEIGHT);
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let at = pos2(rect.left() + PAD_X, rect.center().y - words.size().y / 2.0);
    ui.painter().galley(at, words, theme::TEXT_3());
    response.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, path));
    response
}
