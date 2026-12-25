//! `.stat`: a number with a dot and a word.
use super::row::room;
use super::*;
use eframe::egui::{
    pos2,
    text::{LayoutJob, TextWrapping},
    vec2, TextFormat,
};

const SIZE: f32 = 12.0;
const DOT: f32 = 6.0;
const GAP: f32 = 7.0;
const HEIGHT: f32 = 17.0;

pub(in crate::solution) fn stat(ui: &mut Ui, ink: Ink, value: &str, words: &str) -> Response {
    let mut job = LayoutJob::default();
    let part = |strong, color| TextFormat::simple(font(SIZE, strong), color);
    job.append(value, 0.0, part(true, theme::TEXT()));
    job.append(&format!(" {words}"), 0.0, part(false, theme::TEXT_2()));
    job.wrap = TextWrapping::truncate_at_width((room(ui) - DOT - GAP).max(0.0));
    let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
    let size = vec2(DOT + GAP + galley.size().x, HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    let centre = pos2(rect.left() + DOT * 0.5, rect.center().y);
    ui.painter().circle_filled(centre, DOT * 0.5, ink.color());
    let at = pos2(
        rect.left() + DOT + GAP,
        rect.center().y - galley.size().y * 0.5,
    );
    ui.painter().galley(at, galley, theme::TEXT());
    let name = format!("{value} {words}");
    response.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, &name));
    response
}

#[cfg(test)]
mod tests {
    use super::super::common::window;
    use super::*;
    use egui_kittest::kittest::Queryable;

    #[test]
    fn read_as_the_number_and_its_word() {
        let h = window(240.0, |ui| {
            stat(ui, Ink::Rose, "2", "over the limit");
        });
        let rect = h.get_by_label("2 over the limit").rect();
        assert_eq!(rect.height(), HEIGHT);
        assert!(rect.right() <= 240.0);
    }
}
