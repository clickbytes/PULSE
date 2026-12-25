//! What the painted rows share: a cut line, the ground of a row and a badge placed at its right.
use super::{
    common::one_line,
    origin::{origin, Origin},
    *,
};
use eframe::egui::{self, pos2, vec2, CornerRadius, FontId, Galley, Rect, Response, Sense, Ui};
use std::sync::Arc;

const BADGE_HEIGHT: f32 = 16.0;
/// As `origin.rs` sizes its words.
const BADGE_PAD: f32 = 6.0;
const BADGE_TEXT: f32 = 10.0;
const BADGE_TRACKING: f32 = 0.2;

pub(in crate::solution) struct Badge<'a> {
    pub words: &'a str,
    pub kind: Origin,
}

/// One line, cut with … at `width`.
pub(super) fn cut(ui: &Ui, words: &str, font: FontId, color: Color32, width: f32) -> Arc<Galley> {
    one_line(ui, words, font, color, 0.0, width)
}

/// The whole of `words`, on as many lines of at most `width` as they need.
pub(super) fn wrapped(
    ui: &Ui,
    words: &str,
    font: FontId,
    color: Color32,
    width: f32,
) -> Arc<Galley> {
    let mut job =
        eframe::egui::text::LayoutJob::simple(words.to_owned(), font, color, width.max(40.0));
    job.wrap.break_anywhere = false;
    ui.fonts_mut(|fonts| fonts.layout_job(job))
}

pub(super) fn width_of(ui: &Ui, words: &str, font: FontId) -> f32 {
    cut(ui, words, font, theme::TEXT(), f32::INFINITY).size().x
}

/// Draws `galley` from `x`, centred on `y`, and returns where it lies.
pub(super) fn put(ui: &Ui, x: f32, y: f32, galley: Arc<Galley>) -> Rect {
    let rect = Rect::from_min_size(pos2(x, y - galley.size().y / 2.0), galley.size());
    ui.painter().galley(rect.min, galley, theme::TEXT());
    rect
}

/// The fill of a row that is picked or under the pointer.
pub(super) fn ground(ui: &Ui, response: &Response, rect: Rect, selected: bool) {
    let fill = if selected {
        theme::SELECTED()
    } else if response.hovered() {
        theme::HOVER()
    } else {
        return;
    };
    ui.painter().rect_filled(rect, CornerRadius::ZERO, fill);
}

/// Painted words as a node of their own, so they are read and found like a label.
pub(super) fn say(ui: &Ui, id: egui::Id, rect: Rect, words: &str) {
    ui.interact(rect, id, Sense::hover())
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, words));
}

pub(super) fn badge_width(ui: &Ui, words: &str) -> f32 {
    let galley = one_line(
        ui,
        words,
        font(BADGE_TEXT, true),
        theme::TEXT(),
        BADGE_TRACKING,
        f32::INFINITY,
    );
    galley.size().x + 2.0 * BADGE_PAD
}

/// The origin badge with its right edge at `right`, centred on `y`.
pub(super) fn badge(ui: &mut Ui, id: egui::Id, right: f32, y: f32, badge: &Badge<'_>) {
    let width = badge_width(ui, badge.words);
    let rect = Rect::from_min_size(
        pos2(right - width, y - BADGE_HEIGHT / 2.0),
        vec2(width + 0.5, BADGE_HEIGHT),
    );
    let mut place = ui.new_child(egui::UiBuilder::new().id_salt(id).max_rect(rect));
    origin(&mut place, badge.kind, badge.words);
}
