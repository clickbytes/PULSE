//! The search box of the top bar (`CommandCenter.css`).
use super::{
    common::{one_line, put},
    *,
};
use crate::icons::{self, Icon};
use eframe::egui::{pos2, vec2, Rect, StrokeKind};

#[cfg(test)]
mod tests;

/// The height of the box.
pub(in crate::solution) fn height() -> f32 {
    theme::with(|t| t.controls.command)
}
const PAD: f32 = 10.0;
const GAP: f32 = 8.0;
const GLYPH: f32 = 14.0;
const RADIUS: u8 = 6;
const LABEL: f32 = 12.0;
const LABEL_PAD: f32 = 14.0;
const HINT: f32 = 10.5;

/// `min(34vw, 500px)`, and `min(30vw, 300px)` up to 1100 wide.
pub(in crate::solution) fn width_for(window: f32) -> f32 {
    if window <= 1100.0 {
        (0.30 * window).min(300.0)
    } else {
        (0.34 * window).min(500.0)
    }
}

/// `name` is what the box is called; `label` is what it says and `hint` stands at its end.
pub(in crate::solution) fn show(
    ui: &mut Ui,
    label: &str,
    hint: &str,
    name: &str,
    width: f32,
) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(vec2(width.max(GLYPH + 2.0 * PAD), height()), Sense::click());
    let response = crate::widgets::reveal_focus(response);
    let (ground, border) = if response.hovered() {
        (theme::HOVER(), theme::TEXT_DISABLED())
    } else {
        (theme::OVERLAY(), theme::LINE_STRONG())
    };
    ui.painter().rect(
        rect,
        CornerRadius::same(RADIUS),
        ground,
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
    let middle = rect.center().y;
    let glyph = Rect::from_min_size(
        pos2(rect.left() + PAD, middle - GLYPH / 2.0),
        vec2(GLYPH, GLYPH),
    );
    icons::paint(ui, Icon::Search, glyph, theme::TEXT_3());
    let start = glyph.right() + GAP;
    let mut end = rect.right() - PAD;
    let tail = one_line(
        ui,
        hint,
        mono(HINT),
        theme::TEXT_3(),
        0.0,
        rect.width() / 2.0,
    );
    let tail_shown = !hint.is_empty() && end - start > 2.0 * tail.size().x;
    if tail_shown {
        let left = end - tail.size().x;
        put(ui, left, middle, tail);
        end = left - GAP - LABEL_PAD;
    }
    let words = one_line(
        ui,
        label,
        font(LABEL, false),
        theme::TEXT_2(),
        0.0,
        end - start,
    );
    let cut = words.elided;
    let left = start + ((end - start - words.size().x) / 2.0).max(0.0);
    put(ui, left, middle, words);
    ring(ui, &response, RADIUS);
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::labeled(egui::Role::Button, enabled, name));
    match (cut || !tail_shown, hint.is_empty()) {
        (true, false) => response.on_hover_text(format!("{label} · {hint}")),
        (true, true) => response.on_hover_text(label),
        (false, false) => response.on_hover_text(hint),
        (false, true) => response,
    }
}
