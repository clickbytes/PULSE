//! `.stack.page`, `.stack.feed` and `.stack.head`: the insets of things that stand under each other,
//! and the insets of the bodies of the panels (`SidePanel.css`, `ViewPane.css`).
use super::*;
use eframe::egui::{vec2, Margin};

/// The insets are tokens of the theme (`theme::Stack`).
fn tokens() -> theme::Stack {
    theme::with(|theme| theme.stack)
}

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
    let t = tokens();
    let wide = ui.ctx().content_rect().width() >= t.wide_from;
    let pad = if wide { t.wide_page } else { t.page };
    inset(ui, Margin::same(i8::try_from(pad).unwrap_or(i8::MAX)), add)
}

pub(in crate::solution) fn feed<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    inset(ui, tokens().feed.margin(), add)
}

/// The name and the choices over a list, and the line under them. The lines of the head touch
/// each other: `line` gives each its height.
pub(in crate::solution) fn head<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let out = inset(ui, tokens().head.margin(), |ui| {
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
    inset(ui, tokens().note.margin(), add)
}

/// The body of the right panel.
pub(in crate::solution) fn side<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let t = tokens();
    inset(ui, t.side.margin(), |ui| {
        ui.spacing_mut().item_spacing.y = t.side_gap;
        add(ui)
    })
}

/// What a part that folds shows while it is open.
pub(in crate::solution) fn fold<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let t = tokens();
    inset(ui, t.fold.margin(), |ui| {
        ui.spacing_mut().item_spacing.y = t.fold_gap;
        add(ui)
    })
}

/// Sentences in the body of the bottom panel, between rows that reach its edges.
pub(in crate::solution) fn words<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    inset(ui, tokens().words.margin(), add)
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
        let t = tokens();
        assert_eq!(
            at("page") - at("feed"),
            f32::from(t.page) - f32::from(t.feed.left)
        );
    }
}
