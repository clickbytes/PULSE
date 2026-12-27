//! One answer to "can I rely on this?" (TrustItem.css): a sign, a question, what is known and, under
//! them, a note. An unanswered line is quiet and never alarms.
use super::row_parts::{badge, badge_width, ground, put, say, wrapped, Badge};
use super::sign::{sign, Sign};
use super::*;
use eframe::egui::{self, pos2, vec2, Rect, Response, Sense, Ui, WidgetInfo};

pub(in crate::solution) const MIN_HEIGHT: f32 = 24.0;
const PAD_X: f32 = 12.0;
const PAD_Y: f32 = 3.0;
const GAP: f32 = 8.0;
const ROW_GAP: f32 = 2.0;
const SIGN_BOX: f32 = 16.0;
const SIGN: f32 = 14.0;
const TEXT: f32 = 13.0;
const NOTE: f32 = 12.0;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::solution) enum Trust {
    Recorded,
    NotRecorded,
    NotApplicable,
    Warn,
}

impl Trust {
    fn sign(self) -> (Sign, Option<Ink>) {
        match self {
            Self::Recorded => (Sign::Within, Some(Ink::Green)),
            Self::NotRecorded => (Sign::NotRun, None),
            Self::NotApplicable => (Sign::NotApplicable, None),
            Self::Warn => (Sign::Tension, Some(Ink::Amber)),
        }
    }

    fn unanswered(self) -> bool {
        matches!(self, Self::NotRecorded | Self::NotApplicable)
    }
}

pub(in crate::solution) struct TrustItem<'a> {
    pub state: Trust,
    pub name: &'a str,
    pub value: &'a str,
    pub note: &'a str,
    pub badge: Option<Badge<'a>>,
    /// The accessible name: question, state, value and note in words.
    pub label: &'a str,
    /// A line that leads somewhere is a button.
    pub acts: bool,
}

/// Words that the name of a row already says are not said again by a part that lies over it. A row
/// that takes a click says its parts.
fn unsaid(item: &TrustItem<'_>, words: &str) -> bool {
    item.acts || !item.label.contains(words)
}

pub(in crate::solution) fn trust_item(ui: &mut Ui, item: &TrustItem<'_>) -> Response {
    let width = ui.available_width();
    let indent = SIGN_BOX + GAP;
    let room = width - 2.0 * PAD_X - indent;
    let taken = item
        .badge
        .as_ref()
        .map_or(0.0, |origin| badge_width(ui, origin.words) + GAP);
    let color = if item.state.unanswered() {
        theme::TEXT_2()
    } else {
        theme::TEXT()
    };
    let name = wrapped(ui, item.name, font(TEXT, true), color, room - taken);
    let value_color = if item.state.unanswered() {
        theme::TEXT_DISABLED()
    } else {
        theme::TEXT_2()
    };
    // The value follows the question on its line when it fits there, else it goes under it.
    let beside = room - taken - name.size().x - GAP;
    let inline = !item.value.is_empty()
        && name.rows.len() == 1
        && super::row_parts::width_of(ui, item.value, font(TEXT, false)) <= beside;
    let value = (!item.value.is_empty()).then(|| {
        let most = if inline { beside + 1.0 } else { room };
        wrapped(ui, item.value, font(TEXT, false), value_color, most)
    });
    let note = (!item.note.is_empty())
        .then(|| wrapped(ui, item.note, font(NOTE, false), theme::TEXT_3(), room));
    let mut height = name.size().y;
    if let Some(value) = &value {
        if !inline {
            height += ROW_GAP + value.size().y;
        }
    }
    if let Some(note) = &note {
        height += ROW_GAP + note.size().y;
    }
    let height = (height + 2.0 * PAD_Y).max(MIN_HEIGHT);
    let sense = if item.acts {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), sense);
    if item.acts {
        ground(ui, &response, rect, false);
    }
    let first = rect.top() + PAD_Y.max((MIN_HEIGHT - name.size().y) / 2.0);
    let line = name.rows.first().map_or(name.size().y, |row| row.height());
    let middle = first + line / 2.0;
    let (shape, ink) = item.state.sign();
    let ink = ink.map_or_else(theme::TEXT_DISABLED, Ink::color);
    let at = Rect::from_center_size(
        pos2(rect.left() + PAD_X + SIGN_BOX / 2.0, middle),
        vec2(SIGN, SIGN),
    );
    sign(ui, at, shape, ink);
    let left = rect.left() + PAD_X + indent;
    let name_size = name.size();
    ui.painter().galley(pos2(left, first), name, color);
    let mut bottom = first + name_size.y;
    if let Some(value) = value {
        let at = if inline {
            put(ui, left + name_size.x + GAP, middle, value)
        } else {
            let at = Rect::from_min_size(pos2(left, bottom + ROW_GAP), value.size());
            bottom = at.bottom();
            ui.painter().galley(at.min, value, value_color);
            at
        };
        if unsaid(item, item.value) {
            say(ui, response.id.with("value"), at, item.value);
        }
    }
    if let Some(note) = note {
        let at = Rect::from_min_size(pos2(left, bottom + ROW_GAP), note.size());
        ui.painter().galley(at.min, note, theme::TEXT_3());
        if unsaid(item, item.note) {
            say(ui, response.id.with("note"), at, item.note);
        }
    }
    if let Some(origin) = &item.badge {
        badge(
            ui,
            response.id.with("origin"),
            rect.right() - PAD_X,
            middle,
            origin,
        );
    }
    let role = if item.acts {
        egui::Role::Button
    } else {
        egui::Role::Label
    };
    response.widget_info(|| WidgetInfo::labeled(role, ui.is_enabled(), item.label));
    ring(ui, &response, 0);
    if item.acts {
        crate::widgets::reveal_focus(response)
    } else {
        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{kittest::Queryable, Harness};

    #[test]
    fn a_long_answer_wraps_inside_a_narrow_place() {
        let long = "the uncertainty of this measurement is not written down anywhere in the files";
        let mut h = Harness::builder()
            .with_context_setup(crate::theme::apply)
            .with_size(egui::vec2(220.0, 200.0))
            .build_ui(move |ui| {
                trust_item(
                    ui,
                    &TrustItem {
                        state: Trust::NotRecorded,
                        name: "How large is the error?",
                        value: long,
                        note: "",
                        badge: None,
                        label: "How large is the error: not recorded",
                        acts: false,
                    },
                );
            });
        h.run();
        let row = h.get_by_label("How large is the error: not recorded");
        assert!(row.rect().height() > MIN_HEIGHT);
        assert!(h.get_by_label(long).rect().right() <= 220.0);
    }
}
