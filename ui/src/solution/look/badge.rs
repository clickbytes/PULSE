//! `.badge`: the number on the icon or the tab of a panel. Nothing to count draws nothing.
use super::common::{badge as paint, badge_width, BADGE};
use super::*;
use eframe::egui::{pos2, vec2, Rect};

const SIZE: f32 = 10.5;
const PAD: f32 = 5.0;
const ON_ICON: f32 = 10.0;
const ON_ICON_PAD: f32 = 4.0;
const SHARE: f32 = 0.22;

/// `hint` says what is counted and may be empty.
pub(in crate::solution) fn badge(
    ui: &mut Ui,
    number: usize,
    ink: Option<Ink>,
    hint: &str,
) -> Option<Response> {
    if number == 0 {
        return None;
    }
    let words = number.to_string();
    let size = vec2(badge_width(ui, &words, SIZE, PAD), BADGE);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    let (ground, color) = match ink {
        Some(ink) => (mix(ink.color(), theme::PANEL(), SHARE), ink.color()),
        None => (theme::LINE_STRONG(), theme::TEXT()),
    };
    paint(ui, rect, &words, SIZE, ground, color);
    let name = if hint.is_empty() {
        words
    } else {
        format!("{hint}: {words}")
    };
    response.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, &name));
    Some(if hint.is_empty() {
        response
    } else {
        response.on_hover_text(hint)
    })
}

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
    paint(ui, rect, &words, ON_ICON, theme::ACCENT(), theme::TEXT());
}

#[cfg(test)]
mod tests {
    use super::super::common::window;
    use super::*;
    use egui_kittest::kittest::Queryable;

    #[test]
    fn a_count_with_its_hint_and_nothing_for_zero() {
        let h = window(240.0, |ui| {
            badge(ui, 3, None, "To review");
            badge(ui, 0, None, "Empty");
        });
        assert_eq!(h.get_by_label("To review: 3").rect().height(), BADGE);
        assert!(h.query_by_label("Empty: 0").is_none());
    }
}
