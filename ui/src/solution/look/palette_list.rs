//! The search field of the search box, its modes and its rows (`PaletteList.css`,
//! `ResultRow.css`, `keys.css`).
use super::{
    common::one_line,
    hover_card::{badge_galley, badge_size, paint_badge},
    *,
};
use crate::icons::{self, Icon};
use eframe::egui::{pos2, vec2, Id, Margin, Rect};

#[cfg(test)]
mod tests;

pub(in crate::solution) const ROW: f32 = 26.0;
pub(in crate::solution) const FIELD: f32 = 26.0;
const ROW_PAD: f32 = 12.0;
const GAP: f32 = 8.0;
const ICON: f32 = 15.0;
const NAME: f32 = 13.0;
const DETAIL: f32 = 12.0;
const NAME_SHARE: f32 = 0.6;
const KEY: f32 = 10.5;
const KEY_PAD: f32 = 5.0;
const KEY_HEIGHT: f32 = 17.0;
const KEY_GAP: f32 = 3.0;
const CHIP: f32 = 11.5;

/// The field, with the mark of the mode before it: the mark and what it stands for.
pub(in crate::solution) fn field(
    ui: &mut Ui,
    mark: Option<(&str, &str)>,
    query: &mut String,
    id: Id,
    hint: &str,
    name: &str,
) -> Response {
    let focused = ui.memory(|memory| memory.has_focus(id));
    egui::Frame::NONE
        .inner_margin(Margin {
            left: 8,
            right: 8,
            top: 8,
            bottom: 4,
        })
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = GAP;
                if let Some((mark, meaning)) = mark {
                    let words = ui.painter().layout_no_wrap(
                        mark.to_owned(),
                        mono(13.0),
                        theme::ACCENT_TEXT(),
                    );
                    let width = (words.size().x + 8.0).max(20.0);
                    let (rect, response) =
                        ui.allocate_exact_size(vec2(width, 24.0), Sense::hover());
                    ui.painter()
                        .rect_filled(rect, CornerRadius::same(3), theme::ACCENT_SOFT());
                    let at = rect.center() - words.size() / 2.0;
                    ui.painter().galley(at, words, theme::ACCENT_TEXT());
                    response.on_hover_text(meaning);
                }
                let edge = if focused {
                    theme::ACCENT_TEXT()
                } else {
                    theme::LINE_STRONG()
                };
                ui.add(
                    egui::TextEdit::singleline(query)
                        .id(id)
                        .hint_text(hint.to_owned())
                        .font(font(NAME, false))
                        .frame(
                            egui::Frame::NONE
                                .fill(theme::PANEL())
                                .stroke(Stroke::new(1.0, edge))
                                .corner_radius(3)
                                .inner_margin(Margin::symmetric(8, 4)),
                        )
                        .min_size(vec2(0.0, FIELD))
                        .align(egui::Align2::LEFT_CENTER)
                        .desired_width(f32::INFINITY),
                )
                .accessible_name(name)
            })
            .inner
        })
        .inner
}

/// The modes as small words: what is written, what the chip is called and whether it is the one.
pub(in crate::solution) fn chips(ui: &mut Ui, chips: &[(&str, String, bool)]) -> Option<usize> {
    let mut chosen = None;
    let row = egui::Frame::NONE
        .inner_margin(Margin {
            left: 8,
            right: 8,
            top: 2,
            bottom: 6,
        })
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
                for (index, (label, name, on)) in chips.iter().enumerate() {
                    if chip(ui, label, name, *on).clicked() {
                        chosen = Some(index);
                    }
                }
            });
        });
    line_below(ui, row.response.rect);
    chosen
}

fn chip(ui: &mut Ui, label: &str, name: &str, on: bool) -> Response {
    let words = one_line(
        ui,
        label,
        font(CHIP, true),
        Color32::PLACEHOLDER,
        0.0,
        f32::INFINITY,
    );
    let (rect, response) =
        ui.allocate_exact_size(vec2(words.size().x + 16.0, 20.0), Sense::click());
    let response = crate::widgets::reveal_focus(response);
    let (ground, ink) = if response.hovered() {
        (theme::HOVER(), theme::TEXT())
    } else {
        (theme::ACCENT_SOFT(), theme::ACCENT_TEXT())
    };
    ui.painter()
        .rect_filled(rect, CornerRadius::same(10), ground);
    let at = pos2(rect.left() + 8.0, rect.center().y - words.size().y / 2.0);
    ui.painter().galley(at, words, ink);
    ring(ui, &response, 10);
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::selected(egui::Role::Button, enabled, on, name));
    response
}

pub(in crate::solution) struct Row<'a> {
    pub icon: Option<Icon>,
    /// The colour of the icon.
    pub ink: Ink,
    pub label: &'a str,
    pub detail: &'a str,
    /// The keys of a command, written as `Ctrl+Shift+P`.
    pub keys: Option<&'a str>,
    pub badge: Option<(&'a str, Ink)>,
    /// What the row is called for a reader of the screen.
    pub name: &'a str,
    /// The row Enter would open.
    pub at: bool,
}

pub(in crate::solution) fn row(ui: &mut Ui, row: &Row<'_>) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
    let response = crate::widgets::reveal_focus(response);
    let ground = if row.at {
        Some(theme::SELECTED())
    } else {
        response.hovered().then(theme::HOVER)
    };
    if let Some(ground) = ground {
        ui.painter().rect_filled(rect, 0.0, ground);
    }
    let middle = rect.center().y;
    let mut left = rect.left() + ROW_PAD;
    if let Some(icon) = row.icon {
        let color = if row.ink == Ink::Muted {
            theme::TEXT_3()
        } else {
            row.ink.color()
        };
        icons::paint(
            ui,
            icon,
            Rect::from_min_size(pos2(left, middle - ICON / 2.0), vec2(ICON, ICON)),
            color,
        );
    }
    left += ICON + GAP;
    let mut right = rect.right() - ROW_PAD;
    if let Some(keys) = row.keys {
        right = keys_at(ui, keys, right, middle) - GAP;
    }
    if let Some((words, ink)) = row.badge {
        let galley = badge_galley(ui, words, (right - left) * 0.4);
        let size = badge_size(&galley);
        let at = Rect::from_min_size(pos2(right - size.x, middle - size.y / 2.0), size);
        paint_badge(ui, at, galley, ink);
        right = at.left() - GAP;
    }
    let room = (right - left).max(0.0);
    let share = if row.detail.is_empty() {
        room
    } else {
        rect.width() * NAME_SHARE
    };
    let name = one_line(
        ui,
        row.label,
        font(NAME, false),
        Color32::PLACEHOLDER,
        0.0,
        share.min(room),
    );
    let used = name.size().x;
    let mut cut = name.elided;
    let ink = if row.at {
        theme::TEXT()
    } else {
        theme::TEXT_2()
    };
    ui.painter()
        .galley(pos2(left, middle - name.size().y / 2.0), name, ink);
    if !row.detail.is_empty() {
        let detail = one_line(
            ui,
            row.detail,
            font(DETAIL, false),
            Color32::PLACEHOLDER,
            0.0,
            room - used - GAP,
        );
        cut |= detail.elided;
        ui.painter().galley(
            pos2(left + used + GAP, middle - detail.size().y / 2.0),
            detail,
            theme::TEXT_3(),
        );
    }
    ring(ui, &response, 0);
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::selected(egui::Role::Button, enabled, row.at, row.name));
    if cut {
        response.on_hover_text(if row.detail.is_empty() {
            row.label.to_owned()
        } else {
            format!("{} · {}", row.label, row.detail)
        })
    } else {
        response
    }
}

/// Draws each key in its own box, ending at `right`; returns where they start.
fn keys_at(ui: &Ui, keys: &str, right: f32, middle: f32) -> f32 {
    let mut edge = right;
    for key in keys.split('+').rev() {
        // `Ctrl++` ends in the plus key itself.
        let key = if key.is_empty() { "+" } else { key.trim() };
        let words = ui
            .painter()
            .layout_no_wrap(key.to_owned(), mono(KEY), theme::TEXT_2());
        let width = words.size().x + 2.0 * KEY_PAD;
        let rect = Rect::from_min_size(
            pos2(edge - width, middle - KEY_HEIGHT / 2.0),
            vec2(width, KEY_HEIGHT),
        );
        ui.painter().rect(
            rect,
            CornerRadius::same(3),
            theme::OVERLAY(),
            Stroke::new(1.0, theme::LINE_STRONG()),
            egui::StrokeKind::Inside,
        );
        ui.painter().hline(
            rect.x_range().shrink(2.0),
            rect.bottom() - 1.5,
            Stroke::new(1.0, theme::LINE_STRONG()),
        );
        ui.painter().galley(
            pos2(rect.left() + KEY_PAD, middle - words.size().y / 2.0),
            words,
            theme::TEXT_2(),
        );
        edge = rect.left() - KEY_GAP;
    }
    edge + KEY_GAP
}
