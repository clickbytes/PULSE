//! One thing that needs attention (ProblemRow.css): a sign, what it is, where, and where it comes from.
#[cfg(test)]
use super::origin::Origin;
use super::row_parts::{badge, badge_width, cut, ground, put, say, width_of, wrapped, Badge};
use super::sign::{sign, Sign};
use super::*;
use eframe::egui::{self, pos2, vec2, Rect, Response, Sense, Ui, WidgetInfo};

pub(in crate::solution) const HEIGHT: f32 = 24.0;
const LEFT: f32 = 36.0;
const RIGHT: f32 = 12.0;
const GAP: f32 = 7.0;
const SIGN: f32 = 15.0;
const TEXT: f32 = 13.0;
const PLACE: f32 = 11.5;

pub(in crate::solution) struct ProblemRow<'a> {
    pub sign: Sign,
    pub ink: Ink,
    pub message: &'a str,
    pub place: &'a str,
    pub badge: Option<Badge<'a>>,
    pub selected: bool,
    /// Room kept at the right end, inside the row, for a button laid over it.
    pub tail: f32,
}

pub(in crate::solution) fn problem_row(ui: &mut Ui, row: &ProblemRow<'_>) -> Response {
    let width = ui.available_width();
    let pad = LEFT.min(width * 0.1).max(12.0);
    let color = if row.selected {
        theme::TEXT()
    } else {
        theme::TEXT_2()
    };
    // The chosen row shows the whole sentence, on more lines if one does not hold it.
    let origin_width = row
        .badge
        .as_ref()
        .map_or(0.0, |origin| badge_width(ui, origin.words) + GAP);
    let room = width - pad - SIGN - GAP - RIGHT - origin_width - row.tail;
    let lines = (row.selected && width_of(ui, row.message, font(TEXT, false)) > room)
        .then(|| wrapped(ui, row.message, font(TEXT, false), color, room));
    let line = tall(HEIGHT);
    let height = lines
        .as_ref()
        .map_or(line, |words| (words.size().y + 8.0).max(line));
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    ground(ui, &response, rect, row.selected);
    // Signs, the place and the origin stay with the first line.
    let y = rect.top() + line / 2.0;
    let mut x = rect.left() + pad;
    sign(
        ui,
        Rect::from_center_size(pos2(x + SIGN / 2.0, y), vec2(SIGN, SIGN)),
        row.sign,
        row.ink.color(),
    );
    x += SIGN + GAP;
    let mut right = rect.right() - RIGHT - row.tail;
    right -= origin_width;
    let mut whole = true;
    let message = match lines {
        Some(words) => {
            let at = Rect::from_min_size(pos2(x, rect.top() + 4.0), words.size());
            ui.painter().galley(at.min, words, color);
            // No room is left beside a sentence of several lines.
            Rect::from_min_max(at.min, pos2(right, at.max.y))
        }
        None => {
            let message = cut(ui, row.message, font(TEXT, false), color, right - x);
            whole = !message.elided;
            put(ui, x, y, message)
        }
    };
    let place_left = message.right() + GAP;
    let place_width = (right - place_left).min(width_of(ui, row.place, mono(PLACE)) + 0.5);
    if !row.place.is_empty() {
        let shown = cut(ui, row.place, mono(PLACE), theme::TEXT_3(), place_width);
        whole &= !shown.elided && place_width > 8.0;
        let at = if place_width > 8.0 {
            put(ui, place_left, y, shown)
        } else {
            Rect::from_min_size(pos2(right, rect.top()), vec2(1.0, line))
        };
        say(ui, response.id.with("place"), at, row.place);
    }
    if let Some(origin) = &row.badge {
        badge(
            ui,
            response.id.with("origin"),
            rect.right() - RIGHT - row.tail,
            y,
            origin,
        );
    }
    response.widget_info(|| {
        WidgetInfo::selected(
            egui::Role::Button,
            ui.is_enabled(),
            row.selected,
            row.message,
        )
    });
    ring(ui, &response, 0);
    let response = crate::widgets::reveal_focus(response);
    if whole {
        response
    } else {
        response.on_hover_text(format!("{}\n{}", row.message, row.place))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{
        kittest::{NodeT, Queryable},
        Harness,
    };

    #[test]
    fn a_row_says_what_and_where_at_any_width() {
        let long = "A long sentence about a gap that no narrow bottom panel can show in one line";
        for width in [200.0, 900.0] {
            let mut h = Harness::builder()
                .with_context_setup(crate::theme::apply)
                .with_size(egui::vec2(width, 80.0))
                .build_ui(move |ui| {
                    problem_row(
                        ui,
                        &ProblemRow {
                            sign: Sign::Info,
                            ink: Ink::Blue,
                            message: long,
                            place: "Result F-057 · point S013",
                            badge: Some(Badge {
                                words: "only described",
                                kind: Origin::Declared,
                            }),
                            selected: true,
                            tail: 0.0,
                        },
                    );
                });
            h.run();
            let row = h.get_by_label(long);
            assert_eq!(
                row.accesskit_node().toggled(),
                Some(egui::accesskit::Toggled::True)
            );
            // Chosen: one line where the sentence fits, all of it on more lines where not.
            if width > 500.0 {
                assert!((row.rect().height() - HEIGHT).abs() < 0.5);
            } else {
                assert!(row.rect().height() > 2.0 * HEIGHT);
            }
            assert!(row.rect().right() <= width);
            h.get_by_label("Result F-057 · point S013");
            h.get_by_label("only described");
        }
    }
}
