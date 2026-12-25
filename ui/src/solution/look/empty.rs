//! `.empty`: what stands where there is nothing to show.
use super::*;
use eframe::egui::Margin;

const PAD_X: i8 = 20;
const PAD_Y: i8 = 28;
const SIZE: f32 = 13.0;

pub(in crate::solution) fn empty(ui: &mut Ui, words: &str) -> Response {
    let frame = egui::Frame::new().inner_margin(Margin::symmetric(PAD_X, PAD_Y));
    frame
        .show(ui, |ui| {
            ui.vertical_centered(|ui| {
                let words = text(words, SIZE, false).color(theme::TEXT_3());
                ui.add(egui::Label::new(words).wrap())
            })
            .inner
        })
        .inner
}

#[cfg(test)]
mod tests {
    use super::super::common::window;
    use super::*;
    use egui_kittest::kittest::Queryable;

    #[test]
    fn centred_and_wrapped() {
        let long = "Nothing is written down here. ".repeat(8);
        let words = long.clone();
        let h = window(240.0, move |ui| {
            empty(ui, &words);
        });
        let rect = h.get_by_label(&long).rect();
        assert!(rect.left() >= f32::from(PAD_X) - 0.5 && rect.right() <= 240.0);
    }
}
