//! The top bar (`TitleBar.css`) and its buttons.
use super::{
    common::{at_end, one_line, put},
    *,
};
use crate::icons::{self, Icon};
use eframe::egui::{pos2, vec2, Rect};

#[cfg(test)]
mod tests;

pub(in crate::solution) const HEIGHT: f32 = 36.0;
const GAP: f32 = 4.0;
const PAD_LEFT: f32 = 10.0;
const PAD_RIGHT: f32 = 8.0;
/// `.button.icon` in the title bar.
pub(in crate::solution) const TOOL: f32 = 26.0;
const GLYPH: f32 = 17.0;
const RADIUS: u8 = 4;
const LABEL: f32 = 12.0;
const LABEL_PAD: f32 = 10.0;
const LABEL_GAP: f32 = 7.0;

/// The bar on its ground with the line under it; `add` lays the parts in one row.
pub(in crate::solution) fn show<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), HEIGHT), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, theme::CHROME());
    line_below(ui, rect);
    let inner = Rect::from_min_max(
        pos2(rect.left() + PAD_LEFT, rect.top()),
        pos2(rect.right() - PAD_RIGHT, rect.bottom() - 1.0),
    );
    let mut row = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("title-bar")
            .max_rect(inner)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    row.spacing_mut().item_spacing.x = GAP;
    add(&mut row)
}

/// The parts after the spacer, at the right end of the bar.
pub(in crate::solution) fn trailing<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let rect = ui.available_rect_before_wrap();
    at_end(ui, rect, "title-bar-trailing", |ui| {
        ui.spacing_mut().item_spacing.x = GAP;
        add(ui)
    })
    .1
}

/// The room `trailing` took in the frame before.
pub(in crate::solution) fn trailing_width(ui: &Ui) -> f32 {
    ui.data(|data| data.get_temp::<f32>(ui.id().with("title-bar-trailing")))
        .unwrap_or_default()
}

/// The parts that do not fit one bar, on as many rows as they need.
pub(in crate::solution) fn wrapped<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let row = egui::Frame::new()
        .fill(theme::CHROME())
        .inner_margin(egui::Margin::symmetric(8, 4))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(GAP, GAP);
                add(ui)
            })
            .inner
        });
    line_below(ui, row.response.rect);
    row.inner
}

/// An icon button. `name` is what it is called; `on` marks a list that is open.
pub(in crate::solution) fn tool(ui: &mut Ui, icon: Icon, name: &str, on: bool) -> Response {
    draw(ui, Some(icon), "", name, on)
}

/// A button that is only a word.
pub(in crate::solution) fn word(ui: &mut Ui, label: &str) -> Response {
    draw(ui, None, label, label, false)
}

/// An icon with a word beside it (`.button.ghost`).
pub(in crate::solution) fn button(
    ui: &mut Ui,
    icon: Icon,
    label: &str,
    name: &str,
    on: bool,
) -> Response {
    draw(ui, Some(icon), label, name, on)
}

/// An empty `label` leaves only the icon.
fn draw(ui: &mut Ui, icon: Option<Icon>, label: &str, name: &str, on: bool) -> Response {
    let words = (!label.is_empty()).then(|| {
        one_line(
            ui,
            label,
            font(LABEL, true),
            theme::TEXT(),
            0.0,
            f32::INFINITY,
        )
    });
    let sign = icon.map_or(0.0, |_| GLYPH + LABEL_GAP);
    let width = words
        .as_ref()
        .map_or(TOOL, |words| 2.0 * LABEL_PAD + sign + words.size().x);
    let (rect, response) = ui.allocate_exact_size(vec2(width, TOOL), Sense::click());
    let response = crate::widgets::reveal_focus(response);
    let lit = response.hovered() && ui.is_enabled();
    let (ground, ink) = match (on, lit) {
        (true, _) => (Some(theme::ACCENT_SOFT()), theme::ACCENT_TEXT()),
        (false, true) => (Some(theme::HOVER()), theme::TEXT()),
        (false, false) => (None, theme::TEXT_2()),
    };
    let ink = if ui.is_enabled() {
        ink
    } else {
        ink.gamma_multiply(0.55)
    };
    if let Some(ground) = ground {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(RADIUS), ground);
    }
    let left = match &words {
        Some(_) => rect.left() + LABEL_PAD,
        None => rect.center().x - GLYPH / 2.0,
    };
    if let Some(icon) = icon {
        let at = pos2(left, rect.center().y - GLYPH / 2.0);
        icons::paint(ui, icon, Rect::from_min_size(at, vec2(GLYPH, GLYPH)), ink);
    }
    if !label.is_empty() {
        let words = one_line(ui, label, font(LABEL, true), ink, 0.0, f32::INFINITY);
        put(ui, left + sign, rect.center().y, words);
    }
    ring(ui, &response, RADIUS);
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::selected(egui::Role::Button, enabled, on, name));
    response
}
