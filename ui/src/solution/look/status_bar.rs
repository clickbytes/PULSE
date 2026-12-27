//! The line at the foot of the window and its items (`StatusBar.css`, `StatusItem.css`).
use super::{
    button::{click_area, ring_on},
    common::{fit, one_line, put},
    *,
};
use crate::icons::{self, Icon};
use eframe::egui::{pos2, vec2, Rect, StrokeKind};

#[cfg(test)]
mod tests;

/// The height of a row of the bar and of an item.
pub(in crate::solution) fn height() -> f32 {
    theme::with(|t| t.controls.status)
}

/// How much of the text colour lies over an item under the pointer.
const LIT: f32 = 0.15;

/// The ground of the bar and the colour of its words.
fn inks() -> (Color32, Color32) {
    match theme::with(|t| t.controls.status_quiet > 0.0) {
        true => (theme::CHROME(), theme::TEXT_2()),
        false => (theme::ACCENT(), theme::TEXT()),
    }
}

const BAR_PAD: f32 = 4.0;
const PAD: f32 = 8.0;
const GAP: f32 = 5.0;
const GLYPH: f32 = 13.0;
const TEXT: f32 = 12.0;
/// Below this an item is no longer cut: the items take another row instead.
const LEAST: f32 = 56.0;
const TITLE_RADIUS: u8 = 4;

#[derive(Clone, Copy)]
pub(in crate::solution) struct Item<'a> {
    pub icon: Option<Icon>,
    pub text: &'a str,
    pub hint: &'a str,
    pub tone: Option<Ink>,
    pub click: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::solution) enum Look {
    /// In the status bar.
    Bar,
    /// In the top bar, where a toned item has a border.
    Title,
}

pub(in crate::solution) fn width(ui: &Ui, item: &Item<'_>) -> f32 {
    let words = one_line(
        ui,
        item.text,
        font(TEXT, false),
        theme::TEXT(),
        0.0,
        f32::INFINITY,
    );
    2.0 * PAD + item.icon.map_or(0.0, |_| GLYPH + GAP) + words.size().x.ceil()
}

/// One item of at most `room` points.
pub(in crate::solution) fn item(ui: &mut Ui, item: &Item<'_>, look: Look, room: f32) -> Response {
    let (id, rect) = ui.allocate_space(vec2(width(ui, item).min(room), height()));
    // In the top bar there is room above and below an item. In the status bar the rows touch the
    // edges of the window and each other: there an item is clicked on its own row only.
    let room_y = match look {
        Look::Title => ui.spacing().item_spacing.y / 2.0,
        Look::Bar => 0.0,
    };
    let response = match item.click {
        true => ui.interact(click_area(rect, vec2(0.0, room_y)), id, Sense::click()),
        false => ui.interact(rect, id, Sense::hover()),
    };
    let response = crate::widgets::reveal_focus(response);
    let lit = item.click && response.hovered();
    // A word under the pointer or on a toned ground is in the first text colour.
    let mut ink = match look {
        Look::Bar if !lit && item.tone.is_none() => inks().1,
        _ => theme::TEXT(),
    };
    match (look, item.tone) {
        (Look::Bar, Some(tone)) => {
            let ground = mix(tone.color(), theme::CHROME(), 0.30);
            ui.painter().rect_filled(rect, 0.0, ground);
        }
        (Look::Title, Some(tone)) => {
            ink = tone.color();
            ui.painter().rect(
                rect,
                CornerRadius::same(TITLE_RADIUS),
                mix(ink, theme::PANEL(), 0.16),
                Stroke::new(1.0, mix(ink, theme::PANEL(), 0.38)),
                StrokeKind::Inside,
            );
        }
        _ => {}
    }
    if lit {
        ui.painter()
            .rect_filled(rect, 0.0, theme::TEXT().gamma_multiply(LIT));
    }
    let mut left = rect.left() + PAD;
    if let Some(icon) = item.icon {
        let glyph = Rect::from_min_size(
            pos2(left, rect.center().y - GLYPH / 2.0),
            vec2(GLYPH, GLYPH),
        );
        icons::paint(ui, icon, glyph, ink);
        left = glyph.right() + GAP;
    }
    let words = one_line(
        ui,
        item.text,
        font(TEXT, false),
        ink,
        0.0,
        rect.right() - PAD - left,
    );
    let cut = words.elided;
    put(ui, left, rect.center().y, words);
    ring_on(ui, &response, rect, 0);
    let enabled = ui.is_enabled();
    let role = if item.click {
        egui::Role::Button
    } else {
        egui::Role::Label
    };
    response.widget_info(|| WidgetInfo::labeled(role, enabled, item.text));
    if !item.hint.is_empty() {
        ui.ctx()
            .accesskit_node_builder(response.id, |node| node.set_description(item.hint));
    }
    match (cut, item.hint.is_empty()) {
        (true, false) => response.on_hover_text(format!("{} · {}", item.text, item.hint)),
        (true, true) => response.on_hover_text(item.text),
        (false, false) => response.on_hover_text(item.hint),
        (false, true) => response,
    }
}

/// The bar: the items from `split` on stand at the right end. Returns the item that was clicked.
pub(in crate::solution) fn show(ui: &mut Ui, items: &[Item<'_>], split: usize) -> Option<usize> {
    let width_all = ui.available_width();
    let room = (width_all - 2.0 * BAR_PAD).max(LEAST);
    let naturals: Vec<f32> = items.iter().map(|i| width(ui, i).min(room)).collect();
    let fitted = fit(&naturals, 0.0, room, LEAST);
    let one_row = fitted.iter().sum::<f32>() <= room + 0.5;
    let widths = if one_row { fitted } else { naturals };
    let line = height();
    let mut places = Vec::with_capacity(widths.len());
    let (mut x, mut row) = (0.0, 0);
    for item_width in &widths {
        if x > 0.0 && x + item_width > room + 0.5 {
            (x, row) = (0.0, row + 1);
        }
        places.push((x, row as f32 * line));
        x += item_width;
    }
    if one_row && split < widths.len() {
        let after: f32 = widths[split..].iter().sum();
        let mut x = room - after;
        for (place, item_width) in places[split..].iter_mut().zip(&widths[split..]) {
            place.0 = x;
            x += item_width;
        }
    }
    let all = line * (row + 1) as f32;
    let (rect, _) = ui.allocate_exact_size(vec2(width_all, all), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, inks().0);
    let mut clicked = None;
    for (index, ((entry, (x, y)), item_width)) in items.iter().zip(places).zip(widths).enumerate() {
        let at = Rect::from_min_size(
            pos2(rect.left() + BAR_PAD + x, rect.top() + y),
            vec2(item_width, line),
        );
        let mut slot = ui.new_child(
            egui::UiBuilder::new()
                .id_salt(("status", index))
                .max_rect(at),
        );
        if item(&mut slot, entry, Look::Bar, item_width).clicked() {
            clicked = Some(index);
        }
    }
    clicked
}
