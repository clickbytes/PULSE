//! What the marks mean, under the tree (Legend.css, Row.css `.row.marks`).
use super::row_parts::{cut, put, say};
use super::sign::{sign, Sign};
use super::*;
use eframe::egui::{pos2, vec2, Rect, Response, Sense, Stroke, Ui};

const LINE_HEIGHT: f32 = 16.0;

/// The measures of a row of entries; each entry is a mark and its words.
struct Measures {
    pad_left: f32,
    pad_right: f32,
    pad_top: f32,
    pad_bottom: f32,
    column_gap: f32,
    row_gap: f32,
    mark: f32,
    mark_gap: f32,
    text: f32,
}

const SIGNS: Measures = Measures {
    pad_left: 20.0,
    pad_right: 12.0,
    pad_top: 5.0,
    pad_bottom: 6.0,
    column_gap: 11.0,
    row_gap: 2.0,
    mark: 12.0,
    mark_gap: 4.0,
    text: 11.5,
};

/// `.legend` under a drawing: a dot in the colour of each kind.
const DOTS: Measures = Measures {
    pad_left: 14.0,
    pad_right: 14.0,
    pad_top: 10.0,
    pad_bottom: 10.0,
    column_gap: 14.0,
    row_gap: 14.0,
    mark: 6.0,
    mark_gap: 4.0,
    text: 11.0,
};

pub(in crate::solution) fn legend(ui: &mut Ui, items: &[(Sign, Ink, &str)]) -> Response {
    let words: Vec<_> = items.iter().map(|(_, _, words)| *words).collect();
    entries(ui, &SIGNS, &words, |ui, at, index| {
        let (shape, ink, _) = items[index];
        sign(ui, at, shape, ink.color());
    })
}

/// The kinds of the things in a drawing.
pub(in crate::solution) fn dots(ui: &mut Ui, items: &[(Ink, &str)]) -> Response {
    let words: Vec<_> = items.iter().map(|(_, words)| *words).collect();
    entries(ui, &DOTS, &words, |ui, at, index| {
        let color = items[index].0.color();
        ui.painter()
            .circle_filled(at.center(), at.width() / 2.0, color);
    })
}

/// Entries side by side under a hairline, wrapped where the place is narrow.
fn entries(
    ui: &mut Ui,
    measures: &Measures,
    said: &[&str],
    mark: impl Fn(&Ui, Rect, usize),
) -> Response {
    let width = ui.available_width();
    let room = (width - measures.pad_left - measures.pad_right).max(0.0);
    let lead = measures.mark + measures.mark_gap;
    let words: Vec<_> = said
        .iter()
        .map(|words| {
            let font = font(measures.text, false);
            cut(ui, words, font, theme::TEXT_3(), room - lead)
        })
        .collect();
    let (mut x, mut y) = (0.0, 0.0);
    let places: Vec<(f32, f32, f32)> = words
        .iter()
        .map(|galley| {
            let each = lead + galley.size().x;
            if x > 0.0 && x + each > room {
                x = 0.0;
                y += LINE_HEIGHT + measures.row_gap;
            }
            let place = (x, y, each);
            x += each + measures.column_gap;
            place
        })
        .collect();
    let height = measures.pad_top + y + LINE_HEIGHT + measures.pad_bottom;
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    ui.painter().hline(
        rect.x_range(),
        rect.top() + 0.5,
        Stroke::new(1.0, theme::LINE()),
    );
    for (index, (said, (galley, (x, y, each)))) in
        said.iter().zip(words.into_iter().zip(places)).enumerate()
    {
        let left = rect.left() + measures.pad_left + x;
        let middle = rect.top() + measures.pad_top + y + LINE_HEIGHT / 2.0;
        let at = Rect::from_center_size(
            pos2(left + measures.mark / 2.0, middle),
            vec2(measures.mark, measures.mark),
        );
        mark(ui, at, index);
        put(ui, left + lead, middle, galley);
        let whole = Rect::from_min_size(
            pos2(left, middle - LINE_HEIGHT / 2.0),
            vec2(each, LINE_HEIGHT),
        );
        say(ui, response.id.with(index), whole, said);
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{kittest::Queryable, Harness};

    #[test]
    fn every_mark_is_said_and_a_narrow_place_wraps_them() {
        let mut h = Harness::builder()
            .with_context_setup(crate::theme::apply)
            .with_size(egui::vec2(200.0, 120.0))
            .build_ui(|ui| {
                legend(
                    ui,
                    &[
                        (Sign::Tension, Ink::Claim, "to decide"),
                        (Sign::Above, Ink::Rose, "over the limit"),
                        (Sign::Missing, Ink::Amber, "folder missing"),
                    ],
                );
            });
        h.run();
        let first = h.get_by_label("to decide").rect();
        let last = h.get_by_label("folder missing").rect();
        assert!(last.top() > first.top() && last.right() <= 200.0);
        h.get_by_label("over the limit");
    }

    #[test]
    fn the_kinds_are_said_in_order_and_a_narrow_place_wraps_them() {
        let mut h = Harness::builder()
            .with_context_setup(crate::theme::apply)
            .with_size(egui::vec2(160.0, 160.0))
            .build_ui(|ui| {
                dots(
                    ui,
                    &[
                        (Ink::Data, "Data set"),
                        (Ink::Run, "Run"),
                        (Ink::Conflict, "Result that disagrees"),
                    ],
                );
            });
        h.run();
        let first = h.get_by_label("Data set").rect();
        let second = h.get_by_label("Run").rect();
        let last = h.get_by_label("Result that disagrees").rect();
        assert!(second.left() > first.right() && second.top() == first.top());
        assert!(last.top() > first.top() && last.right() <= 160.0);
    }
}
