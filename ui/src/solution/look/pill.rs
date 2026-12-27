//! `.pill`: a state in one or two words.
use super::common::{one_line, put};
use super::row::room;
use super::*;
use eframe::egui::{vec2, StrokeKind};

const HEIGHT: f32 = 22.0;
/// The padding and the border.
const INSET: f32 = 9.0;
const RADIUS: u8 = 12;
const SIZE: f32 = 10.0;

pub(in crate::solution) fn pill(ui: &mut Ui, words: &str, ink: Ink) -> Response {
    let width = room(ui) - 2.0 * INSET;
    let galley = one_line(ui, words, font(SIZE, true), mark_words(ink), 0.0, width);
    let size = vec2(galley.size().x + 2.0 * INSET, HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    let radius = CornerRadius::same(RADIUS);
    let (ground, edge) = state_frame(ink);
    ui.painter()
        .rect(rect, radius, ground, edge, StrokeKind::Inside);
    let elided = galley.elided;
    put(ui, rect.left() + INSET, rect.center().y, galley);
    response.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, words));
    if elided {
        response.on_hover_text(words)
    } else {
        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{kittest::Queryable, Harness};

    #[test]
    fn named_in_full_and_never_wider_than_its_place() {
        let long = "challenged ".repeat(30);
        let words = long.clone();
        let mut h = Harness::builder()
            .with_size(vec2(240.0, 200.0))
            .with_context_setup(theme::apply)
            .build_ui(move |ui| {
                pill(ui, "Challenged", Ink::Rose);
                pill(ui, &words, Ink::Amber);
            });
        h.run();
        assert_eq!(h.get_by_label("Challenged").rect().height(), HEIGHT);
        assert!(h.get_by_label(&long).rect().right() <= 240.0);
    }
}
