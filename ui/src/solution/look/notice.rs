//! `.notice`: a box that must not be missed. Only a warning has a tinted ground.
use super::*;
use crate::icons::{self, Icon};
use eframe::egui::{vec2, Margin};

const PAD_X: i8 = 15;
const PAD_Y: i8 = 12;
const ICON: f32 = 14.0;
const CAPTION: f32 = 10.0;
const TRACKING: f32 = 1.1;
const TITLE: f32 = 13.0;
const WORDS: f32 = 12.0;
const WARM: f32 = 0.11;

/// A caption and one sentence. An empty caption draws the sentence alone.
pub(in crate::solution) fn notice(ui: &mut Ui, ink: Ink, caption: &str, words: &str) -> Response {
    notice_with(ui, ink, caption, "", |ui| {
        let words = text(words, WORDS, false).color(theme::TEXT_2());
        ui.add(egui::Label::new(words).wrap());
    })
}

/// A caption, a title (either may be empty) and whatever `add` draws under them.
pub(in crate::solution) fn notice_with(
    ui: &mut Ui,
    ink: Ink,
    caption: &str,
    title: &str,
    add: impl FnOnce(&mut Ui),
) -> Response {
    let ground = if ink == Ink::Amber {
        mix(ink.color(), theme::PANEL(), WARM)
    } else {
        Color32::TRANSPARENT
    };
    let frame = egui::Frame::new()
        .fill(ground)
        .inner_margin(Margin::symmetric(PAD_X, PAD_Y));
    let out = frame.show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        if !caption.is_empty() {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(ICON, ICON), Sense::hover());
                let icon = if ink == Ink::Green {
                    Icon::Check
                } else {
                    Icon::Alert
                };
                icons::paint(ui, icon, rect, mark_words(ink));
                capitals(ui, caption, CAPTION, TRACKING, mark_words(ink));
            });
        }
        if !title.is_empty() {
            let title = text(title, TITLE, true).color(theme::TEXT());
            ui.add(egui::Label::new(title).wrap());
        }
        add(ui);
    });
    line_below(ui, out.response.rect);
    out.response
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{kittest::Queryable, Harness};

    #[test]
    fn caption_and_sentence_are_read_as_written() {
        let long = "These results use the same data. ".repeat(10);
        let words = long.clone();
        let mut h = Harness::builder()
            .with_size(vec2(240.0, 600.0))
            .with_context_setup(theme::apply)
            .build_ui(move |ui| {
                notice(ui, Ink::Amber, "Same data", &words);
            });
        h.run();
        h.get_by_label("Same data");
        assert!(h.get_by_label(&long).rect().right() <= 240.0);
    }
}
