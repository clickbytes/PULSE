//! One line of a comparison (Diff.css): removed, added or the same.
use super::*;
use eframe::egui::{self, vec2, Rect, Response, Ui};

const PAD: egui::Margin = egui::Margin::symmetric(14, 10);
const BAR: f32 = 2.0;
const TEXT: f32 = 13.0;
const LINE_HEIGHT: f32 = 1.6;
const SHARE: f32 = 0.18;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::solution) enum Change {
    Minus,
    Plus,
    Same,
}

impl Change {
    fn ink(self) -> Color32 {
        match self {
            Self::Minus => theme::ROSE(),
            Self::Plus => theme::GREEN(),
            Self::Same => theme::TEXT_DISABLED(),
        }
    }
}

pub(in crate::solution) fn diff(ui: &mut Ui, change: Change, words: &str) -> Response {
    let ink = change.ink();
    let color = if change == Change::Same {
        theme::TEXT_2()
    } else {
        theme::TEXT()
    };
    let shown = egui::Frame::new()
        .fill(mix(ink, theme::PANEL(), SHARE))
        .inner_margin(PAD)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            let words = text(words, TEXT, false)
                .color(color)
                .line_height(Some(TEXT * LINE_HEIGHT));
            ui.add(egui::Label::new(words).wrap());
        });
    let rect = shown.response.rect;
    let bar = Rect::from_min_size(rect.min, vec2(BAR, rect.height()));
    ui.painter().rect_filled(bar, 0.0, ink);
    shown.response
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{kittest::Queryable, Harness};

    #[test]
    fn a_long_line_wraps_and_stays_inside() {
        let long = "For every s from -0.02 to 0.02 the absolute relative error is at most 0.2%.";
        let mut h = Harness::builder()
            .with_context_setup(crate::theme::apply)
            .with_size(egui::vec2(220.0, 200.0))
            .build_ui(move |ui| {
                diff(ui, Change::Minus, long);
            });
        h.run();
        let line = h.get_by_label(long).rect();
        assert!(line.right() <= 220.0 && line.height() > TEXT * LINE_HEIGHT);
    }
}
