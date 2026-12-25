//! What the marks mean, under the tree (Legend.css, Row.css `.row.marks`).
use super::row_parts::{cut, put, say};
use super::sign::{sign, Sign};
use super::*;
use eframe::egui::{pos2, vec2, Rect, Response, Sense, Stroke, Ui};

const PAD_LEFT: f32 = 20.0;
const PAD_RIGHT: f32 = 12.0;
const PAD_TOP: f32 = 5.0;
const PAD_BOTTOM: f32 = 6.0;
const COLUMN_GAP: f32 = 11.0;
const ROW_GAP: f32 = 2.0;
const LINE_HEIGHT: f32 = 16.0;
const SIGN: f32 = 12.0;
const SIGN_GAP: f32 = 4.0;
const TEXT: f32 = 11.5;

pub(in crate::solution) fn legend(ui: &mut Ui, items: &[(Sign, Ink, &str)]) -> Response {
    let width = ui.available_width();
    let room = (width - PAD_LEFT - PAD_RIGHT).max(0.0);
    let words: Vec<_> = items
        .iter()
        .map(|(_, _, words)| {
            let most = room - SIGN - SIGN_GAP;
            cut(ui, words, font(TEXT, false), theme::TEXT_3(), most)
        })
        .collect();
    let (mut x, mut y) = (0.0, 0.0);
    let places: Vec<(f32, f32, f32)> = words
        .iter()
        .map(|galley| {
            let each = SIGN + SIGN_GAP + galley.size().x;
            if x > 0.0 && x + each > room {
                x = 0.0;
                y += LINE_HEIGHT + ROW_GAP;
            }
            let place = (x, y, each);
            x += each + COLUMN_GAP;
            place
        })
        .collect();
    let height = PAD_TOP + y + LINE_HEIGHT + PAD_BOTTOM;
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    ui.painter().hline(
        rect.x_range(),
        rect.top() + 0.5,
        Stroke::new(1.0, theme::LINE()),
    );
    for (index, ((shape, ink, said), (galley, (x, y, each)))) in
        items.iter().zip(words.into_iter().zip(places)).enumerate()
    {
        let left = rect.left() + PAD_LEFT + x;
        let middle = rect.top() + PAD_TOP + y + LINE_HEIGHT / 2.0;
        let at = Rect::from_center_size(pos2(left + SIGN / 2.0, middle), vec2(SIGN, SIGN));
        sign(ui, at, *shape, ink.color());
        put(ui, left + SIGN + SIGN_GAP, middle, galley);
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
}
