//! What several parts share: one cut line, the number in a pill, the right end of a row and the
//! widths of a row that does not fit.
use super::*;
use eframe::egui::{
    pos2,
    text::{LayoutJob, TextWrapping},
    Align2, Galley, Rect,
};
use std::sync::Arc;

/// `.badge` height.
pub(super) const BADGE: f32 = 16.0;

/// One line, cut with … at `width`.
pub(super) fn one_line(
    ui: &Ui,
    words: &str,
    font: FontId,
    color: Color32,
    tracking: f32,
    width: f32,
) -> Arc<Galley> {
    let mut job = LayoutJob::single_section(
        words.to_owned(),
        egui::TextFormat {
            font_id: font,
            extra_letter_spacing: tracking,
            color,
            ..Default::default()
        },
    );
    job.wrap = TextWrapping::truncate_at_width(width.max(0.0));
    ui.fonts_mut(|fonts| fonts.layout_job(job))
}

/// Puts `galley` with its left edge at `left`, centred on `middle`.
pub(super) fn put(ui: &Ui, left: f32, middle: f32, galley: Arc<Galley>) {
    let at = pos2(left, middle - galley.size().y / 2.0);
    ui.painter().galley(at, galley, theme::TEXT());
}

/// Nothing to count draws nothing.
pub(super) fn counted(count: Option<&str>) -> Option<&str> {
    count.filter(|count| !count.is_empty() && *count != "0")
}

pub(super) fn badge_width(ui: &Ui, words: &str, size: f32, pad: f32) -> f32 {
    let galley = one_line(
        ui,
        words,
        font(size, true),
        theme::TEXT(),
        0.0,
        f32::INFINITY,
    );
    (galley.size().x + 2.0 * pad).max(BADGE)
}

pub(super) fn badge(ui: &Ui, rect: Rect, words: &str, size: f32, ground: Color32, ink: Color32) {
    ui.painter()
        .rect_filled(rect, CornerRadius::same(8), ground);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        words,
        font(size, true),
        ink,
    );
}

/// Lays `add` at the right end of `rect`, left to right so that Tab follows the eye. The width
/// is the one of the frame before; a change asks for another frame.
pub(super) fn at_end<R>(
    ui: &mut Ui,
    rect: Rect,
    key: &str,
    add: impl FnOnce(&mut Ui) -> R,
) -> (f32, R) {
    let id = ui.scope_id().with(key);
    let known = ui.data(|data| data.get_temp::<f32>(id));
    let left = (rect.right() - known.unwrap_or(rect.width())).max(rect.left());
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            // the ids must not move when the parts before these come and go
            .scope_id(id)
            .max_rect(Rect::from_min_max(
                pos2(left, rect.top()),
                rect.right_bottom(),
            ))
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    let inner = add(&mut child);
    let used = child.min_rect().width();
    if known != Some(used) {
        ui.data_mut(|data| data.insert_temp(id, used));
        ui.ctx().request_repaint();
    }
    (used, inner)
}

/// The widths of a row that is wider than `available`: each part gives up in proportion to its
/// own width (`flex-shrink`), never below `least`.
pub(super) fn fit(naturals: &[f32], gap: f32, available: f32, least: f32) -> Vec<f32> {
    let mut widths = naturals.to_vec();
    let gaps = gap * naturals.len().saturating_sub(1) as f32;
    loop {
        let excess = widths.iter().sum::<f32>() + gaps - available;
        let shrinkable: f32 = widths.iter().filter(|width| **width > least).sum();
        if excess <= 0.5 || shrinkable <= 0.0 {
            return widths;
        }
        for width in widths.iter_mut().filter(|width| **width > least) {
            *width = (*width - excess * *width / shrinkable).max(least);
        }
    }
}

#[cfg(test)]
pub(super) fn window<'a>(width: f32, add: impl FnMut(&mut Ui) + 'a) -> egui_kittest::Harness<'a> {
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(width, 320.))
        .with_context_setup(theme::apply)
        .build_ui(add);
    harness.run();
    harness
}
