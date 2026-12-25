//! `parts/keys.css`: a key of the keyboard, and keys pressed together.
use super::common::{one_line, put};
use super::*;
use eframe::egui::{vec2, StrokeKind};

const HEIGHT: f32 = 17.0;
const PAD: f32 = 6.0;
const RADIUS: u8 = 3;
const SIZE: f32 = 10.5;
const GAP: f32 = 3.0;

pub(in crate::solution) fn kbd(ui: &mut Ui, key: &str) -> Response {
    let galley = one_line(ui, key, mono(SIZE), theme::TEXT_2(), 0.0, f32::INFINITY);
    let size = vec2(galley.size().x + 2.0 * PAD, HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    let edge = Stroke::new(1.0, theme::LINE_STRONG());
    let radius = CornerRadius::same(RADIUS);
    ui.painter()
        .rect(rect, radius, theme::OVERLAY(), edge, StrokeKind::Inside);
    ui.painter()
        .hline(rect.shrink(2.0).x_range(), rect.bottom() - 1.5, edge);
    put(ui, rect.left() + PAD, rect.center().y - 0.5, galley);
    response.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, key));
    response
}

pub(in crate::solution) fn keys(ui: &mut Ui, keys: &[&str]) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = GAP;
        for key in keys {
            kbd(ui, key);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::super::common::window;
    use super::*;
    use egui_kittest::kittest::Queryable;

    #[test]
    fn keys_stand_side_by_side() {
        let h = window(240.0, |ui| keys(ui, &["Ctrl", "K"]));
        let first = h.get_by_label("Ctrl").rect();
        assert_eq!(first.height(), HEIGHT);
        assert!(h.get_by_label("K").rect().left() >= first.right() + GAP - 0.5);
    }
}
