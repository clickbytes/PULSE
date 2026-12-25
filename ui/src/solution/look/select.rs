//! A choice from a short list that opens (`Select.css`).
use super::*;
use eframe::egui::{vec2, AsIdSalt};

#[cfg(test)]
mod tests;

pub(in crate::solution) const WIDTH: f32 = 165.0;
const PAD: f32 = 6.0;
const TEXT: f32 = 13.0;
const RADIUS: u8 = 7;

/// Returns the option that was picked in this frame.
pub(in crate::solution) fn show(
    ui: &mut Ui,
    key: impl AsIdSalt,
    name: &str,
    options: &[&str],
    chosen: usize,
) -> Option<usize> {
    let mut picked = None;
    ui.scope(|ui| {
        ui.set_max_width(WIDTH.min(ui.available_width()));
        ui.spacing_mut().button_padding = vec2(PAD, PAD);
        let widgets = &mut ui.visuals_mut().widgets;
        for style in [
            &mut widgets.inactive,
            &mut widgets.hovered,
            &mut widgets.active,
            &mut widgets.open,
        ] {
            style.weak_bg_fill = theme::OVERLAY();
            style.corner_radius = CornerRadius::same(RADIUS);
        }
        widgets.inactive.bg_stroke = Stroke::new(1.0, theme::LINE_STRONG());
        let now = options.get(chosen).copied().unwrap_or_default();
        let shown = egui::ComboBox::from_id_salt(key)
            .width(ui.available_width())
            .selected_text(text(now, TEXT, false))
            .truncate()
            .show_ui(ui, |ui| {
                for (index, option) in options.iter().enumerate() {
                    if ui.selectable_label(index == chosen, *option).clicked() {
                        picked = Some(index);
                    }
                }
            });
        let response = crate::widgets::reveal_focus(shown.response.accessible_name(name));
        ring(ui, &response, RADIUS);
    });
    picked
}
