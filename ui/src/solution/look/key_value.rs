//! `.key-value`: a name on the left and its value on the right.
use super::common::one_line;
use super::*;

const SIZE: f32 = 13.0;
const GAP: f32 = 8.0;
/// Room kept for what follows the value, such as a badge.
const AFTER: f32 = 110.0;

/// `after` holds badges. A value that does not fit beside its name goes under it.
pub(in crate::solution) fn key_value(
    ui: &mut Ui,
    key: &str,
    value: &str,
    after: impl FnOnce(&mut Ui),
) -> Response {
    let width = |words: &str| {
        let color = theme::TEXT();
        let galley = one_line(ui, words, font(SIZE, false), color, 0.0, f32::INFINITY);
        galley.size().x
    };
    let beside = width(key) + width(value) + 2.0 * GAP + AFTER <= ui.available_width();
    let label = |ui: &mut Ui, words: &str| {
        let words = text(words, SIZE, false).color(theme::TEXT());
        ui.add(egui::Label::new(words).wrap());
    };
    if beside {
        super::row::line(
            ui,
            |ui| label(ui, key),
            |ui| {
                after(ui);
                label(ui, value);
            },
        )
    } else {
        super::row::line(
            ui,
            |ui| {
                label(ui, key);
                ui.end_row();
                label(ui, value);
            },
            after,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::super::common::window;
    use super::*;
    use egui_kittest::kittest::Queryable;

    #[test]
    fn a_long_value_goes_under_its_name() {
        let long = "the whole range ".repeat(8);
        let value = long.clone();
        let h = window(300.0, move |ui| {
            key_value(ui, "Step", "R-014", |_| {});
            key_value(ui, "Where it applies", &value, |_| {});
        });
        let at = |words: &str| h.get_by_label(words).rect();
        assert!((at("Step").center().y - at("R-014").center().y).abs() < 2.0);
        assert!(at("R-014").right() > 280.0);
        assert!(at(&long).top() >= at("Where it applies").bottom() - 0.5);
        assert!(at(&long).right() <= 300.0);
    }
}
