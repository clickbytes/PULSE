//! `.badge.on-icon`: the number on the icon of a panel. Nothing to count draws nothing.
use super::common::{badge as paint, badge_width, BADGE};
use super::*;
use eframe::egui::{pos2, vec2, Rect};

const ON_ICON: f32 = 10.0;
const ON_ICON_PAD: f32 = 4.0;

/// `.badge.on-icon`: painted on the corner of `area`, which carries the accessible name.
pub(in crate::solution) fn badge_on_icon(ui: &Ui, area: Rect, number: usize) {
    if number == 0 {
        return;
    }
    let words = number.to_string();
    let width = badge_width(ui, &words, ON_ICON, ON_ICON_PAD);
    let min = pos2(area.right() - 8.0 - width, area.top() + 4.0);
    let rect = Rect::from_min_size(min, vec2(width, BADGE));
    ui.painter()
        .rect_filled(rect.expand(2.0), CornerRadius::same(10), theme::CHROME());
    let ground = if quiet() {
        theme::LINE_STRONG()
    } else {
        theme::ACCENT()
    };
    paint(ui, rect, &words, ON_ICON, ground, theme::TEXT());
}
