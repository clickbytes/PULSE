//! `.stack.page` and `.stack.feed`: the insets of things that stand under each other.
use super::*;
use eframe::egui::Margin;

const PAGE: i8 = 18;
const WIDE_PAGE: i8 = 23;
const WIDE: f32 = 1450.0;
const FEED_X: i8 = 18;
const FEED_Y: i8 = 12;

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
