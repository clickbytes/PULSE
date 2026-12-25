//! A word with its meaning on hover and focus (Term.css): a dotted line under it.
use super::row_parts::cut;
use super::*;
use eframe::egui::{self, pos2, vec2, Response, Sense, Shape, Stroke, Ui, WidgetInfo};

const DASH: f32 = 1.0;
const GAP: f32 = 2.0;

pub(in crate::solution) fn term(ui: &mut Ui, word: &str, meaning: &str, size: f32) -> Response {
    let color = theme::TEXT_2();
    let galley = cut(ui, word, font(size, false), color, ui.available_width());
    let sense = Sense::focusable_noninteractive();
    let (rect, response) = ui.allocate_exact_size(galley.size(), sense);
    ui.painter().galley(rect.min, galley, color);
    let under = rect.bottom() - 1.0;
    ui.painter().extend(Shape::dashed_line(
        &[pos2(rect.left(), under), pos2(rect.right(), under)],
        Stroke::new(1.0, color),
        DASH,
        GAP,
    ));
    response.widget_info(|| {
        let mut info = WidgetInfo::labeled(egui::Role::Label, true, word);
        info.hint_text = Some(meaning.to_owned());
        info
    });
    ring(ui, &response, 2);
    let response = crate::widgets::reveal_focus(response);
    if response.has_focus() {
        response.show_tooltip_text(meaning);
    }
    response.on_hover_text(meaning)
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{kittest::Queryable, Harness};

    #[test]
    fn the_meaning_shows_to_the_keyboard_too() {
        let mut h = Harness::builder()
            .with_context_setup(crate::theme::apply)
            .with_size(vec2(240.0, 160.0))
            .build_ui(|ui| {
                term(ui, "S013", "Point 13 of the data set", 13.0);
            });
        h.get_by_label("S013").focus();
        h.run_steps(3);
        h.get_by_label("Point 13 of the data set");
    }
}
