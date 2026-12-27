//! The path of the page under the tabs (`Breadcrumb.css`).
use super::*;
use eframe::egui::{pos2, text::LayoutJob, vec2};

#[cfg(test)]
mod tests;

pub(in crate::solution) const HEIGHT: f32 = 22.0;
const PAD_X: f32 = 14.0;
const PAD_Y: f32 = 3.0;
const TEXT: f32 = 12.0;

/// Where the text of the document drawn last in this pass starts, on the screen.
fn edge_id() -> egui::Id {
    egui::Id::unique("document-text-edge")
}

/// Called by `document`: its text starts at `x`.
pub(in crate::solution) fn text_starts_at(ui: &Ui, x: f32) {
    ui.data_mut(|data| data.insert_temp(edge_id(), x));
}

/// Draws the path, if any, then the page under it. Over a document the path starts where the
/// text of the document starts. The page says where that is only as it is drawn, so when the path
/// stood elsewhere the pass is drawn again before it is shown: right from the first frame.
pub(in crate::solution) fn over<R>(
    ui: &mut Ui,
    path: Option<&str>,
    page: impl FnOnce(&mut Ui) -> R,
) -> R {
    let key = ui.scope_id().with("breadcrumb-edge");
    let used = ui.data(|data| data.get_temp::<Option<f32>>(key)).flatten();
    if let Some(path) = path {
        show(ui, path, used);
    }
    ui.data_mut(|data| data.remove::<f32>(edge_id()));
    let out = page(ui);
    let found = ui.data_mut(|data| data.remove_temp::<f32>(edge_id()));
    if path.is_some() && found != used {
        ui.data_mut(|data| data.insert_temp(key, found));
        ui.ctx()
            .request_discard("the path stands over the document");
    }
    out
}

/// One node for a reader of the screen, so that no step of the path stands for a button.
/// `from` is where the words start on the screen, where that is further right than the margin.
pub(in crate::solution) fn show(ui: &mut Ui, path: &str, from: Option<f32>) -> Response {
    let margin = ui.cursor().left() + PAD_X;
    let pad = from.map_or(PAD_X, |x| PAD_X + (x - margin).max(0.0));
    let width = (ui.available_width() - pad - PAD_X).max(0.0);
    let job = LayoutJob::simple(path.to_owned(), font(TEXT, false), theme::TEXT_3(), width);
    let words = ui.fonts_mut(|fonts| fonts.layout_job(job));
    let height = (words.size().y + 2.0 * PAD_Y).max(HEIGHT);
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let at = pos2(rect.left() + pad, rect.center().y - words.size().y / 2.0);
    ui.painter().galley(at, words, theme::TEXT_3());
    response.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, path));
    response
}
