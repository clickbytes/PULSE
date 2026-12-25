//! The heading of a group inside a panel (`PanelSection.css`).
use super::{
    common::{badge, badge_width, counted, one_line, put, BADGE},
    *,
};
use eframe::egui::{pos2, vec2, Rect};

#[cfg(test)]
mod tests;

pub(in crate::solution) const HEIGHT: f32 = 22.0;
pub(in crate::solution) const ABOVE: f32 = 2.0;
const PAD: f32 = 12.0;
const GAP: f32 = 6.0;
const TITLE: f32 = 11.0;
const TRACKING: f32 = 0.5;
const COUNT: f32 = 10.5;
const COUNT_PAD: f32 = 5.0;

#[derive(Clone, Copy)]
pub(in crate::solution) struct Section<'a> {
    pub label: &'a str,
    pub hint: &'a str,
    pub count: Option<&'a str>,
    /// Tints the number; `Ink::Muted` leaves it plain.
    pub ink: Ink,
    /// The first one has no line and no space above.
    pub first: bool,
}

pub(in crate::solution) fn show(ui: &mut Ui, section: &Section<'_>) -> Response {
    if !section.first {
        ui.add_space(ABOVE);
    }
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), HEIGHT), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, theme::RAISED());
    if !section.first {
        ui.painter().hline(
            rect.x_range(),
            rect.top() + 0.5,
            Stroke::new(1.0, theme::LINE()),
        );
    }
    let count = counted(section.count);
    let count_width = count.map_or(0.0, |count| badge_width(ui, count, COUNT, COUNT_PAD));
    let room = rect.width() - 2.0 * PAD - count.map_or(0.0, |_| count_width + GAP);
    let words = one_line(
        ui,
        &section.label.to_uppercase(),
        font(TITLE, true),
        theme::TEXT_2(),
        TRACKING,
        room,
    );
    let cut = words.elided;
    let end = rect.left() + PAD + words.size().x;
    put(ui, rect.left() + PAD, rect.center().y, words);
    if let Some(count) = count {
        let at = Rect::from_min_size(
            pos2(end + GAP, rect.center().y - BADGE / 2.0),
            vec2(count_width, BADGE),
        );
        let (ground, ink) = match section.ink {
            Ink::Muted => (theme::LINE_STRONG(), theme::TEXT()),
            tone => (mix(tone.color(), theme::PANEL(), 0.22), tone.color()),
        };
        badge(ui, at, count, COUNT, ground, ink);
    }
    response.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, section.label));
    if !section.hint.is_empty() {
        response.on_hover_text(section.hint)
    } else if cut {
        response.on_hover_text(section.label)
    } else {
        response
    }
}
