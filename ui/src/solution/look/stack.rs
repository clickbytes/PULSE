//! `.stack.page`, `.stack.feed` and `.stack.head`: the insets of things that stand under each other,
//! and the insets of the bodies of the panels (`SidePanel.css`, `ViewPane.css`).
use super::*;
use eframe::egui::{vec2, Margin};

const PAGE: i8 = 18;
const WIDE_PAGE: i8 = 23;
const WIDE: f32 = 1450.0;
const FEED_X: i8 = 18;
const FEED_Y: i8 = 12;
/// `.stack.head`: 0 12px 8px 20px.
const HEAD: Margin = Margin {
    left: 20,
    right: 12,
    top: 0,
    bottom: 8,
};
/// A sentence between a head and its list; it starts where the head starts.
const NOTE: Margin = Margin {
    left: 20,
    right: 12,
    top: 4,
    bottom: 4,
};
/// `.side-panel.right .side-panel-body`: 6px 16px 16px, and 6 px between what stands in it.
const SIDE: Margin = Margin {
    left: 16,
    right: 16,
    top: 6,
    bottom: 16,
};
const SIDE_GAP: f32 = 6.0;
/// `.view-pane-body` (2px 0 6px) and what stands in it (3px 12px each).
const FOLD: Margin = Margin {
    left: 12,
    right: 12,
    top: 5,
    bottom: 9,
};
const FOLD_GAP: f32 = 3.0;
/// `.panel-body > .stack > p`: 3px 12px.
const WORDS: Margin = Margin {
    left: 12,
    right: 12,
    top: 3,
    bottom: 3,
};

fn inset<R>(ui: &mut Ui, margin: Margin, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .inner_margin(margin)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            add(ui)
        })
        .inner
}

pub(in crate::solution) fn page<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let wide = ui.ctx().content_rect().width() >= WIDE;
    let pad = if wide { WIDE_PAGE } else { PAGE };
    inset(ui, Margin::same(pad), add)
}

pub(in crate::solution) fn feed<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    inset(ui, Margin::symmetric(FEED_X, FEED_Y), add)
}

/// The name and the choices over a list, and the line under them. The lines of the head touch
/// each other: `line` gives each its height.
pub(in crate::solution) fn head<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let out = inset(ui, HEAD, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        add(ui)
    });
    hairline(ui);
    out
}

/// One line of text as tall as its line box in the mockup, with the text in the middle of it.
pub(in crate::solution) fn line<R>(ui: &mut Ui, height: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    let size = vec2(ui.available_width(), tall(height));
    let across = egui::Layout::left_to_right(egui::Align::Center);
    ui.allocate_ui_with_layout(size, across, |ui| {
        // A name that is a button takes no more room than its words.
        ui.spacing_mut().button_padding = vec2(0.0, 0.0);
        ui.spacing_mut().interact_size.y = 0.0;
        add(ui)
    })
    .inner
}

pub(in crate::solution) fn note<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    inset(ui, NOTE, add)
}

/// The body of the right panel.
pub(in crate::solution) fn side<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    inset(ui, SIDE, |ui| {
        ui.spacing_mut().item_spacing.y = SIDE_GAP;
        add(ui)
    })
}

/// What a part that folds shows while it is open.
pub(in crate::solution) fn fold<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    inset(ui, FOLD, |ui| {
        ui.spacing_mut().item_spacing.y = FOLD_GAP;
        add(ui)
    })
}

/// Sentences in the body of the bottom panel, between rows that reach its edges.
pub(in crate::solution) fn words<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    inset(ui, WORDS, add)
}

#[cfg(test)]
mod tests {
    use super::super::common::window;
    use super::*;
    use egui_kittest::kittest::Queryable;

    #[test]
    fn a_page_and_a_feed_start_at_their_insets() {
        let h = window(600.0, |ui| {
            page(ui, |ui| ui.label("page"));
            feed(ui, |ui| ui.label("feed"));
        });
        let at = |words| h.get_by_label(words).rect().left();
        assert_eq!(at("page") - at("feed"), f32::from(PAGE - FEED_X));
    }
}
