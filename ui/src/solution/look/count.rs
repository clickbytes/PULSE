//! `.count`: a number in a small box.
use super::common::{one_line, put};
use super::*;
use eframe::egui::vec2;

const SIDE: f32 = 18.0;
const PAD: f32 = 6.0;
const RADIUS: u8 = 6;
const SIZE: f32 = 11.0;

pub(in crate::solution) fn count(ui: &mut Ui, value: usize) -> Response {
    let words = value.to_string();
    let galley = one_line(
        ui,
        &words,
        font(SIZE, true),
        theme::TEXT_2(),
        0.0,
        f32::INFINITY,
    );
    let width = galley.size().x;
    let size = vec2((width + 2.0 * PAD).max(SIDE), SIDE);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::same(RADIUS), theme::LINE());
    put(ui, rect.center().x - width * 0.5, rect.center().y, galley);
    response.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, &words));
    response
}

#[cfg(test)]
mod tests {
    use super::super::common::window;
    use super::*;
    use egui_kittest::kittest::Queryable;

    #[test]
    fn a_small_number_is_about_as_wide_as_high() {
        let h = window(240.0, |ui| {
            count(ui, 5);
        });
        let size = h.get_by_label("5").rect().size();
        assert_eq!(size.y, SIDE);
        assert!(size.x >= SIDE && size.x < SIDE + 2.0, "{size}");
    }
}
