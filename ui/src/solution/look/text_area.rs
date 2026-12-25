//! A few lines of text to fill in (`TextArea.css`).
use super::*;
use eframe::egui::{vec2, Id, Margin};

#[cfg(test)]
mod tests;

pub(in crate::solution) const MIN_HEIGHT: f32 = 120.0;
const PAD: i8 = 8;
const RADIUS: u8 = 7;
const TEXT: f32 = 13.0;

pub(in crate::solution) fn show(
    ui: &mut Ui,
    id: Id,
    name: &str,
    hint: &str,
    words: &mut String,
    rows: usize,
) -> Response {
    let edge = if ui.memory(|memory| memory.has_focus(id)) {
        theme::ACCENT_TEXT()
    } else {
        theme::LINE_STRONG()
    };
    let response = ui
        .add(
            egui::TextEdit::multiline(words)
                .id(id)
                .hint_text(hint.to_owned())
                .font(font(TEXT, false))
                .frame(
                    egui::Frame::NONE
                        .fill(theme::OVERLAY())
                        .stroke(Stroke::new(1.0, edge))
                        .corner_radius(RADIUS)
                        .inner_margin(Margin::same(PAD)),
                )
                .desired_width(f32::INFINITY)
                .desired_rows(rows)
                .min_size(vec2(0.0, MIN_HEIGHT)),
        )
        .accessible_name(name);
    crate::widgets::reveal_focus(response)
}
