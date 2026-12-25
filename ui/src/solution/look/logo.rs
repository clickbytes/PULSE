//! The sign and the name of PULSE (`Logo.css`).
use super::{
    common::{one_line, put},
    *,
};
use eframe::egui::{pos2, vec2};

#[cfg(test)]
mod tests;

const NAME: &str = "PULSE";
const SIGN: f32 = 22.0;
/// The sign's drawing box.
const BOX: (f32, f32) = (36.0, 28.0);
const LINE: f32 = 2.6;
const PATH: [(f32, f32); 8] = [
    (0.0, 15.0),
    (8.0, 15.0),
    (12.0, 3.0),
    (19.0, 25.0),
    (24.0, 8.0),
    (28.0, 8.0),
    (30.0, 15.0),
    (36.0, 15.0),
];
const TEXT: f32 = 12.5;
const TRACKING: f32 = 2.0;
const GAP: f32 = 7.0;
const BEFORE: f32 = 4.0;
const AFTER: f32 = 8.0;
pub(in crate::solution) const HEIGHT: f32 = 22.0;

/// A narrow window keeps the sign and drops the word; the name stays "PULSE".
pub(in crate::solution) fn show(ui: &mut Ui, words: bool) -> Response {
    let galley = words.then(|| {
        one_line(
            ui,
            NAME,
            font(TEXT, true),
            theme::TEXT(),
            TRACKING,
            f32::INFINITY,
        )
    });
    let width = BEFORE + SIGN + galley.as_ref().map_or(0.0, |g| GAP + g.size().x) + AFTER;
    let (rect, response) = ui.allocate_exact_size(vec2(width, HEIGHT), Sense::hover());
    let scale = SIGN / BOX.0;
    let origin = pos2(rect.left() + BEFORE, rect.center().y - BOX.1 * scale / 2.0);
    let points: Vec<_> = PATH
        .iter()
        .map(|(x, y)| origin + vec2(*x, *y) * scale)
        .collect();
    ui.painter().add(egui::Shape::line(
        points,
        Stroke::new(LINE * scale, theme::ACCENT_TEXT()),
    ));
    if let Some(galley) = galley {
        put(
            ui,
            rect.left() + BEFORE + SIGN + GAP,
            rect.center().y,
            galley,
        );
    }
    response.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, NAME));
    response
}
