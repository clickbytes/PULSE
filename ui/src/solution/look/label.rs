//! `.label`: a small heading over a group of lines.
use super::*;

const ABOVE: f32 = 15.0;
const BELOW: f32 = 8.0;
const SIZE: f32 = 10.5;
const TRACKING: f32 = 1.1;

pub(in crate::solution) fn label(ui: &mut Ui, words: &str) -> Response {
    let gap = ui.spacing().item_spacing.y;
    // The first label of a page has no room above it.
    if ui.cursor().top() > ui.max_rect().top() + 0.5 {
        ui.add_space((ABOVE - gap).max(0.0));
    }
    let response = capitals(ui, words, SIZE, TRACKING, theme::TEXT_3());
    ui.add_space((BELOW - gap).max(0.0));
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{kittest::Queryable, Harness};

    #[test]
    fn drawn_in_capitals_and_named_as_written() {
        let long = "Why it says ".repeat(20);
        let words = long.clone();
        let mut h = Harness::builder()
            .with_size(egui::vec2(240.0, 200.0))
            .with_context_setup(theme::apply)
            .build_ui(move |ui| {
                label(ui, "Worth knowing");
                label(ui, &words);
            });
        h.run();
        h.get_by_label("Worth knowing");
        assert!(h.get_by_label(&long).rect().right() <= 240.0);
    }
}
