//! The head of a part of a panel that folds (`ViewPane.css`).
use super::{
    common::{badge, badge_width, counted, one_line, put, BADGE},
    *,
};
use crate::icons::{self, Icon};
use eframe::egui::{pos2, vec2, Rect};

#[cfg(test)]
mod tests;

const PAD_LEFT: f32 = 4.0;
const PAD_RIGHT: f32 = 8.0;
const GAP: f32 = 4.0;
const FOLD: f32 = 12.0;
const TITLE: f32 = 11.0;
const TRACKING: f32 = 0.5;
const COUNT: f32 = 10.5;
const COUNT_PAD: f32 = 5.0;

/// The height of a head.
fn height() -> f32 {
    theme::with(|t| t.controls.pane_head)
}

/// `first` leaves out the line above. The caller owns whether the pane is open.
pub(in crate::solution) fn head(
    ui: &mut Ui,
    title: &str,
    count: Option<&str>,
    open: bool,
    first: bool,
) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height()), Sense::click());
    let response = crate::widgets::reveal_focus(response);
    ui.painter().rect_filled(rect, 0.0, theme::OVERLAY());
    if !first {
        ui.painter().hline(
            rect.x_range(),
            rect.top() + 0.5,
            Stroke::new(1.0, theme::LINE()),
        );
    }
    let middle = rect.center().y;
    let fold = Rect::from_min_size(
        pos2(rect.left() + PAD_LEFT, middle - FOLD / 2.0),
        vec2(FOLD, FOLD),
    );
    let icon = if open {
        Icon::ChevronDown
    } else {
        Icon::ChevronRight
    };
    icons::paint(ui, icon, fold, theme::TEXT_3());
    let count = counted(count);
    let count_width = count.map_or(0.0, |count| badge_width(ui, count, COUNT, COUNT_PAD));
    let room =
        rect.right() - PAD_RIGHT - fold.right() - GAP - count.map_or(0.0, |_| count_width + GAP);
    let words = one_line(
        ui,
        &title.to_uppercase(),
        font(TITLE, true),
        theme::TEXT_2(),
        TRACKING,
        room,
    );
    let cut = words.elided;
    let after = fold.right() + GAP + words.size().x + GAP;
    put(ui, fold.right() + GAP, middle, words);
    if let Some(count) = count {
        let at = Rect::from_min_size(pos2(after, middle - BADGE / 2.0), vec2(count_width, BADGE));
        badge(ui, at, count, COUNT, theme::LINE_STRONG(), theme::TEXT());
    }
    ring(ui, &response, 0);
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::selected(egui::Role::Button, enabled, open, title));
    if cut {
        response.on_hover_text(title)
    } else {
        response
    }
}

/// A head that remembers by itself whether it is folded, and `add` while it is open.
pub(in crate::solution) fn show<R>(
    ui: &mut Ui,
    key: &str,
    title: &str,
    count: Option<&str>,
    first: bool,
    add: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    let id = ui.make_persistent_id(("view-pane", key));
    let mut open = !ui.data(|data| data.get_temp::<bool>(id).unwrap_or_default());
    if head(ui, title, count, open, first).clicked() {
        open = !open;
        ui.data_mut(|data| data.insert_temp(id, !open));
    }
    open.then(|| add(ui))
}

/// The same for a body of sentences: they stand in from the edges of the head, as in
/// `.view-pane-body`. A body of rows that reach the edges uses `show`.
pub(in crate::solution) fn show_words<R>(
    ui: &mut Ui,
    key: &str,
    title: &str,
    count: Option<&str>,
    first: bool,
    add: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    show(ui, key, title, count, first, |ui| {
        // The head and its body touch, whatever the panel keeps between its parts.
        ui.add_space(-ui.spacing().item_spacing.y);
        super::stack::fold(ui, add)
    })
}

/// The same, folded until it is opened: for a long part that is read on demand, so the parts
/// after it stay on screen.
pub(in crate::solution) fn show_words_folded<R>(
    ui: &mut Ui,
    key: &str,
    title: &str,
    count: Option<&str>,
    first: bool,
    add: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    let id = ui.make_persistent_id(("view-pane-opened", key));
    let mut open = ui.data(|data| data.get_temp::<bool>(id).unwrap_or_default());
    if head(ui, title, count, open, first).clicked() {
        open = !open;
        ui.data_mut(|data| data.insert_temp(id, open));
    }
    open.then(|| {
        ui.add_space(-ui.spacing().item_spacing.y);
        super::stack::fold(ui, add)
    })
}
