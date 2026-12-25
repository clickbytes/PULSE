//! `.hairline`: a thin line between two groups.
use super::*;
use eframe::egui::vec2;

pub(in crate::solution) fn hairline(ui: &mut Ui) {
    let size = vec2(ui.available_width(), 1.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::ZERO, theme::LINE());
}

#[cfg(test)]
mod tests {
    use super::super::common::window;
    use super::*;
    use egui_kittest::kittest::Queryable;

    #[test]
    fn one_point_between_two_rows() {
        let h = window(240.0, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.label("above");
            hairline(ui);
            ui.label("below");
        });
        let gap = h.get_by_label("below").rect().top() - h.get_by_label("above").rect().bottom();
        assert!((gap - 1.0).abs() < 0.51, "{gap}");
    }
}
