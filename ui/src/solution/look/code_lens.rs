//! Short facts and actions over a page, with a line between them (`CodeLens.css`).
use super::*;
use eframe::egui::{pos2, vec2};

#[cfg(test)]
mod tests;

pub(in crate::solution) const HEIGHT: f32 = 20.0;
const TEXT: f32 = 11.5;
const BAR: f32 = 7.0;
const PAD_Y: f32 = 2.0;

pub(in crate::solution) enum Lens<'a> {
    Fact(&'a str),
    Action { label: &'a str, hover: &'a str },
}

/// Returns the place in `parts` of the action that was chosen.
pub(in crate::solution) fn show(ui: &mut Ui, parts: &[Lens<'_>]) -> Option<usize> {
    let mut chosen = None;
    ui.add_space(PAD_Y);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        ui.spacing_mut().interact_size.y = HEIGHT;
        for (index, part) in parts.iter().enumerate() {
            if index > 0 {
                bar(ui);
            }
            match part {
                Lens::Fact(words) => {
                    ui.label(text(*words, TEXT, false).color(theme::TEXT_3()));
                }
                Lens::Action { label, hover } => {
                    if action(ui, label).on_hover_text(*hover).clicked() {
                        chosen = Some(index);
                    }
                }
            }
        }
    });
    ui.add_space(PAD_Y);
    chosen
}

/// The line between two parts; a reader of the screen does not hear it.
fn bar(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(2.0 * BAR + 4.0, HEIGHT), Sense::hover());
    ui.painter().vline(
        rect.center().x,
        rect.center().y - TEXT / 2.0..=rect.center().y + TEXT / 2.0,
        Stroke::new(1.0, theme::TEXT_DISABLED()),
    );
}

fn action(ui: &mut Ui, label: &str) -> Response {
    let words = ui.painter().layout(
        label.to_owned(),
        font(TEXT, false),
        theme::TEXT_3(),
        ui.available_width().max(100.0),
    );
    let (rect, response) = ui.allocate_exact_size(
        vec2(words.size().x, words.size().y.max(HEIGHT)),
        Sense::click(),
    );
    let response = crate::widgets::reveal_focus(response);
    let at = pos2(rect.left(), rect.center().y - words.size().y / 2.0);
    let under = at.y + words.size().y - 1.0;
    ui.painter().galley(at, words, theme::TEXT_3());
    if response.hovered() {
        ui.painter()
            .hline(rect.x_range(), under, Stroke::new(1.0, theme::TEXT_3()));
    }
    ring(ui, &response, 2);
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::labeled(egui::Role::Button, enabled, label));
    response
}
