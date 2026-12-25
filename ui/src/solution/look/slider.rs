//! A number chosen on a line (`Slider.css`).
use super::*;
use std::ops::RangeInclusive;

#[cfg(test)]
mod tests;

pub(in crate::solution) const LEAST: f32 = 115.0;
const USUAL: f32 = 129.0;

pub(in crate::solution) fn show(
    ui: &mut Ui,
    name: &str,
    value: &mut f64,
    range: RangeInclusive<f64>,
    step: f64,
) -> Response {
    ui.scope(|ui| {
        ui.spacing_mut().slider_width = USUAL.min(ui.available_width()).max(LEAST);
        ui.visuals_mut().selection.bg_fill = theme::ACCENT_TEXT();
        let response = ui
            .add(
                egui::Slider::new(value, range)
                    .step_by(step)
                    .show_value(false)
                    .trailing_fill(true),
            )
            .accessible_name(name);
        crate::widgets::reveal_focus(response)
    })
    .inner
}
