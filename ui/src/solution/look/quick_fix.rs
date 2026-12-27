//! The list of what can be done about one problem (`QuickFix.css`).
use super::*;
use crate::icons::{self, Icon};
use eframe::egui::{pos2, text::LayoutJob, vec2, Galley, Rect};
use std::sync::Arc;

#[cfg(test)]
mod tests;

pub(in crate::solution) const WIDTH: f32 = 560.0;
const PAD_X: f32 = 14.0;
const TOP: f32 = 8.0;
const BETWEEN: f32 = 2.0;
const BOTTOM: f32 = 8.0;
const LABEL: f32 = 13.0;
const EFFECT: f32 = 12.0;
const HEAD: f32 = 11.0;
const TRACKING: f32 = 0.4;
const GLYPH: f32 = 15.0;
const HEAD_GAP: f32 = 7.0;
const RADIUS: u8 = 5;

pub(in crate::solution) fn frame<R>(
    ui: &mut Ui,
    title: &str,
    body: impl FnOnce(&mut Ui) -> R,
) -> R {
    let width = (ui.available_width() - 2.0).clamp(0.0, WIDTH);
    let shadow = ui.style().visuals.popup_shadow;
    egui::Frame::NONE
        .fill(theme::OVERLAY())
        .stroke(Stroke::new(1.0, theme::LINE_STRONG()))
        .corner_radius(RADIUS)
        .shadow(shadow)
        .show(ui, |ui| {
            ui.set_width(width);
            ui.spacing_mut().item_spacing.y = 0.0;
            head(ui, title);
            dense(ui, body)
        })
        .inner
}

fn head(ui: &mut Ui, title: &str) {
    let left = 10.0 + GLYPH + HEAD_GAP;
    let words = capitals_galley(
        ui,
        title,
        HEAD,
        TRACKING,
        theme::TEXT_2(),
        ui.available_width() - left - 10.0,
    );
    let least = theme::with(|t| t.controls.pane_head);
    let height = (words.size().y.max(GLYPH) + 12.0).max(least);
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    icons::paint(
        ui,
        Icon::Alert,
        Rect::from_min_size(
            pos2(rect.left() + 10.0, rect.center().y - GLYPH / 2.0),
            vec2(GLYPH, GLYPH),
        ),
        theme::AMBER(),
    );
    let at = pos2(rect.left() + left, rect.center().y - words.size().y / 2.0);
    ui.painter().galley(at, words, theme::TEXT_2());
    line_below(ui, rect);
    response.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, title));
}

pub(in crate::solution) fn separator(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    line_below(ui, rect);
}

/// A name with a line of explanation under it. The name is the button; the pointer over either
/// lights both. `open` marks an entry whose record is shown under it.
pub(in crate::solution) fn item(
    ui: &mut Ui,
    label: &str,
    effect: &str,
    enabled: bool,
    open: bool,
) -> Response {
    let width = ui.available_width();
    let room = (width - 2.0 * PAD_X).max(0.0);
    let name = lay(ui, label, font(LABEL, true), room, None);
    let about = lay(ui, effect, font(EFFECT, false), room, Some(EFFECT * 1.4));
    let above = TOP + name.size().y + BETWEEN;
    // A name and its explanation are a row of two lines.
    let (two_lines, target) = theme::with(|t| (t.controls.item, t.controls.target));
    let height = (above + about.size().y + BOTTOM).max(two_lines);
    let (_, rect) = ui.allocate_space(vec2(width, height));
    let upper = Rect::from_min_size(rect.min, vec2(width, above.max(target)));
    let id = ui.make_persistent_id(("quick-fix", label));
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let response = crate::widgets::reveal_focus(ui.interact(upper, id, sense));
    if (enabled && ui.rect_contains_pointer(rect)) || open {
        ui.painter().rect_filled(rect, 0.0, theme::SELECTED());
    }
    let ink = if enabled {
        theme::TEXT()
    } else {
        theme::TEXT().gamma_multiply(0.55)
    };
    let left = rect.left() + PAD_X;
    ui.painter().galley(pos2(left, rect.top() + TOP), name, ink);
    let below = pos2(left, rect.top() + above);
    let lower = Rect::from_min_size(below, about.size());
    ui.painter().galley(below, about, theme::TEXT_3());
    ring(ui, &response, 0);
    response.widget_info(|| WidgetInfo::selected(egui::Role::Button, enabled, open, label));
    ui.interact(lower, id.with("effect"), Sense::hover())
        .widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, effect));
    response
}

/// A line of explanation that belongs to no button.
pub(in crate::solution) fn note(ui: &mut Ui, words: &str) {
    egui::Frame::NONE
        .inner_margin(egui::Margin {
            left: 14,
            right: 14,
            top: 2,
            bottom: 8,
        })
        .show(ui, |ui| {
            ui.label(text(words, EFFECT, false).color(theme::TEXT_3()));
        });
}

fn lay(ui: &Ui, words: &str, font: FontId, width: f32, line_height: Option<f32>) -> Arc<Galley> {
    let mut job = LayoutJob::single_section(
        words.to_owned(),
        egui::TextFormat {
            font_id: font,
            color: Color32::PLACEHOLDER,
            line_height,
            ..Default::default()
        },
    );
    job.wrap.max_width = width;
    ui.fonts_mut(|fonts| fonts.layout_job(job))
}
