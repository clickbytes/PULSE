//! A table of records (Table.css): a raised head, a line under every row, the picked row filled.
//! In a place too narrow for it the words wrap and a row is as high as its tallest cell; numbers
//! and record codes stay whole, and only then does the table scroll sideways. What measures and
//! lays out a cell is shared with the table of a document (`document/table.rs`).
use super::paragraph::whole_codes;
use super::row_parts::{cut, ground, put, say, width_of};
use super::sign::{sign, Sign};
use super::*;
use eframe::egui::{
    self, pos2, text::LayoutJob, vec2, Galley, Rect, Sense, TextFormat, Ui, WidgetInfo,
};
use std::sync::Arc;

pub(in crate::solution) const ROW_HEIGHT: f32 = 31.0;
const PAD: f32 = 8.0;
const TEXT: f32 = 12.0;
const SIGN: f32 = 13.0;
const SIGN_ROOM: f32 = 19.0;
/// A column of a wrapping table is not narrower than this.
pub(super) const NARROWEST: f32 = 40.0;
/// A word wider than this does not hold its column open: it is broken.
const LONGEST_KEPT: f32 = 110.0;

pub(in crate::solution) struct Column<'a> {
    pub title: &'a str,
    /// Numbers stand at the right, words at the left.
    pub right: bool,
}

pub(in crate::solution) struct Cell<'a> {
    pub words: &'a str,
    pub ink: Option<Ink>,
    /// Drawn before the words. The words say the same thing for a reader who cannot see it.
    pub sign: Option<(Sign, Ink)>,
}

/// The words of a cell on as many lines of `width` as they need, record codes whole.
pub(super) fn lay(
    ui: &Ui,
    words: &str,
    font: FontId,
    line_height: Option<f32>,
    color: Color32,
    width: f32,
) -> Arc<Galley> {
    let mut job = LayoutJob::single_section(
        whole_codes(words).into_owned(),
        TextFormat {
            font_id: font,
            line_height,
            color,
            ..Default::default()
        },
    );
    job.wrap.max_width = width.max(0.0);
    ui.fonts_mut(|fonts| fonts.layout_job(job))
}

/// For every column the widest of its head and its cells.
pub(super) fn widest(
    columns: &[Column<'_>],
    rows: &[Vec<Cell<'_>>],
    head: impl Fn(&str) -> f32,
    cell: impl Fn(&Cell<'_>) -> f32,
) -> Vec<f32> {
    columns
        .iter()
        .enumerate()
        .map(|(at, column)| {
            rows.iter()
                .filter_map(|row| row.get(at))
                .map(&cell)
                .fold(head(column.title), f32::max)
        })
        .collect()
}

fn lead(cell: &Cell<'_>) -> f32 {
    if cell.sign.is_some() {
        SIGN_ROOM
    } else {
        0.0
    }
}

/// The width of the widest word among `texts`, taking from each the word of the most characters.
/// The words are compared by the widths of their letters and only the widest is laid out, so that a
/// long table costs next to nothing more.
fn longest_word<'a>(ui: &Ui, texts: impl Iterator<Item = &'a str>, strong: bool) -> f32 {
    let face = font(TEXT, strong);
    let mut widest = ("", 0.0_f32);
    ui.fonts_mut(|fonts| {
        for text in texts {
            let word = text.split_whitespace().max_by_key(|word| word.len());
            let Some(word) = word else { continue };
            // Words of a long table repeat, and much shorter ones cannot be the widest.
            if word == widest.0 || word.len() + 2 < widest.0.len() {
                continue;
            }
            let width = word.chars().map(|c| fonts.glyph_width(&face, c)).sum();
            if width > widest.1 {
                widest = (word, width);
            }
        }
    });
    width_of(ui, &whole_codes(widest.0), face)
}

/// How narrow each column may get before the table scrolls: a column of numbers holds its widest
/// number, a column of words its longest word up to `LONGEST_KEPT`.
fn floors(
    ui: &Ui,
    columns: &[Column<'_>],
    rows: &[Vec<Cell<'_>>],
    cells_wide: &[f32],
    naturals: &[f32],
) -> Vec<f32> {
    columns
        .iter()
        .enumerate()
        .map(|(at, column)| {
            let cells = || rows.iter().filter_map(move |row| row.get(at));
            let head = longest_word(ui, std::iter::once(column.title), true);
            let floor = if column.right {
                head.max(cells_wide[at])
            } else {
                let word = longest_word(ui, cells().map(|cell| cell.words), false);
                head.max(word.min(LONGEST_KEPT)) + cells().map(lead).fold(0.0, f32::max)
            };
            (floor.ceil() + 2.0 * PAD).max(NARROWEST).min(naturals[at])
        })
        .collect()
}

/// Returns the row that was clicked.
pub(in crate::solution) fn table(
    ui: &mut Ui,
    id: &str,
    columns: &[Column<'_>],
    rows: &[Vec<Cell<'_>>],
    selected: Option<usize>,
) -> Option<usize> {
    let cells_wide = widest(
        columns,
        rows,
        |_| 0.0,
        |cell| width_of(ui, cell.words, font(TEXT, false)) + lead(cell),
    );
    let naturals: Vec<f32> = columns
        .iter()
        .zip(&cells_wide)
        .map(|(column, cells)| width_of(ui, column.title, font(TEXT, true)).max(*cells) + 2.0 * PAD)
        .collect();
    let mut widths = naturals.clone();
    let total: f32 = widths.iter().sum();
    let room = ui.available_width();
    if total < room && total > 0.0 {
        let spare = (room - total) / widths.len() as f32;
        widths.iter_mut().for_each(|width| *width += spare);
    }
    let wraps = total - room > 0.5;
    if wraps {
        // The widest column gives way first.
        let floors = floors(ui, columns, rows, &cells_wide, &naturals);
        let mut excess = total - room;
        while excess > 0.5 {
            let Some((widest, floor)) = widths
                .iter_mut()
                .zip(&floors)
                .filter(|(width, floor)| **width > **floor)
                .max_by(|a, b| a.0.total_cmp(b.0))
            else {
                break;
            };
            let taken = excess.min(20.0).min(*widest - floor);
            *widest -= taken;
            excess -= taken;
        }
    }
    // One line as before where the table fits; wrapped words where it does not.
    let words_of = |ui: &Ui, words: &str, strong: bool, color, width: f32, one_line: f32| {
        if wraps {
            lay(ui, words, font(TEXT, strong), None, color, width)
        } else {
            cut(ui, words, font(TEXT, strong), color, one_line)
        }
    };
    let height_of = |galleys: &[Arc<Galley>]| {
        galleys
            .iter()
            .filter(|galley| galley.rows.len() > 1)
            .fold(ROW_HEIGHT, |height, galley| {
                height.max(galley.size().y + 2.0 * PAD)
            })
    };
    let mut picked = None;
    egui::ScrollArea::horizontal().id_salt(id).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let whole = widths.iter().sum::<f32>();
        let titles: Vec<_> = columns
            .iter()
            .zip(&widths)
            .map(|(column, width)| {
                let color = theme::TEXT_3();
                words_of(ui, column.title, true, color, width - 2.0 * PAD, *width)
            })
            .collect();
        let (head, _) = ui.allocate_exact_size(vec2(whole, height_of(&titles)), Sense::hover());
        ui.painter().rect_filled(head, 0.0, theme::RAISED());
        line_below(ui, head);
        let mut left = head.left();
        for (at, ((column, width), words)) in columns.iter().zip(&widths).zip(titles).enumerate() {
            let cell = Rect::from_min_size(pos2(left, head.top()), vec2(*width, head.height()));
            let x = if column.right {
                cell.right() - PAD - words.size().x
            } else {
                cell.left() + PAD
            };
            put(ui, x, cell.center().y, words);
            say(ui, ui.scope_id().with(("head", at)), cell, column.title);
            left += width;
        }
        for (index, row) in rows.iter().enumerate() {
            let galleys: Vec<_> = row
                .iter()
                .zip(columns)
                .zip(&widths)
                .map(|((cell, column), width)| {
                    let color = cell.ink.map_or_else(theme::TEXT_2, Ink::color);
                    // A number never wraps.
                    let room = match column.right {
                        true => f32::INFINITY,
                        false => width - 2.0 * PAD - lead(cell),
                    };
                    let one_line = width - PAD - lead(cell);
                    words_of(ui, cell.words, false, color, room, one_line)
                })
                .collect();
            let (rect, response) =
                ui.allocate_exact_size(vec2(whole, height_of(&galleys)), Sense::click());
            // A row out of sight is still read and reached, but nothing is painted for it.
            let seen = ui.is_rect_visible(rect);
            if seen {
                ground(ui, &response, rect, selected == Some(index));
                line_below(ui, rect);
            }
            let mut left = rect.left();
            let mut said = Vec::new();
            let mut whole_words = true;
            let cells = row.iter().zip(columns).zip(&widths).zip(galleys);
            for (at, (((cell, column), width), words)) in cells.enumerate() {
                let area = Rect::from_min_size(pos2(left, rect.top()), vec2(*width, rect.height()));
                whole_words &= !words.elided;
                if let Some((shape, ink)) = cell.sign.filter(|_| seen) {
                    let middle = pos2(area.left() + PAD + SIGN / 2.0, area.center().y);
                    let at = Rect::from_center_size(middle, vec2(SIGN, SIGN));
                    sign(ui, at, shape, ink.color());
                }
                let x = if column.right {
                    area.right() - PAD - words.size().x
                } else {
                    area.left() + PAD + lead(cell)
                };
                if seen {
                    put(ui, x, area.center().y, words);
                }
                say(ui, response.id.with(at), area, cell.words);
                said.push(cell.words);
                left += width;
            }
            let label = said.join(" · ");
            response.widget_info(|| {
                WidgetInfo::selected(
                    egui::Role::Button,
                    ui.is_enabled(),
                    selected == Some(index),
                    &label,
                )
            });
            ring(ui, &response, 0);
            let response = crate::widgets::reveal_focus(response);
            let response = if whole_words {
                response
            } else {
                response.on_hover_text(label.as_str())
            };
            if response.clicked() {
                picked = Some(index);
            }
        }
    });
    picked
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{
        kittest::{NodeT, Queryable},
        Harness,
    };

    #[test]
    fn a_picked_row_is_named_by_its_cells_and_a_narrow_table_does_not_panic() {
        let mut h = Harness::builder()
            .with_context_setup(crate::theme::apply)
            .with_size(egui::vec2(200.0, 160.0))
            .build_ui(|ui| {
                let columns = [
                    Column {
                        title: "Point",
                        right: false,
                    },
                    Column {
                        title: "Difference from the expected value",
                        right: true,
                    },
                ];
                let cell = |words| Cell {
                    words,
                    ink: None,
                    sign: None,
                };
                table(
                    ui,
                    "points",
                    &columns,
                    &[vec![cell("S013"), cell("+0.34%")]],
                    Some(0),
                );
            });
        h.run();
        let row = h.get_by_label("S013 · +0.34%");
        assert_eq!(
            row.accesskit_node().toggled(),
            Some(egui::accesskit::Toggled::True)
        );
        assert!((row.rect().height() - ROW_HEIGHT).abs() < 0.5);
        h.get_by_label("Point");
    }

    const LONG: &str = "The measured value differs from the expected curve at point S013 of run \
                        RUN-041 by more than the limit of 0.2 percent";

    fn long_table(
        width: f32,
        picked: std::rc::Rc<std::cell::Cell<Option<usize>>>,
    ) -> Harness<'static> {
        let mut h = Harness::builder()
            .with_context_setup(crate::theme::apply)
            .with_size(egui::vec2(width, 400.0))
            .build_ui(move |ui| {
                let column = |title, right| Column { title, right };
                let columns = [
                    column("Run", false),
                    column("What was seen", false),
                    column("Difference", true),
                ];
                let cell = |words| Cell {
                    words,
                    ink: None,
                    sign: None,
                };
                let rows = [
                    vec![cell("RUN-041"), cell(LONG), cell("+0.34%")],
                    vec![cell("RUN-031"), cell("within"), cell("+0.12%")],
                ];
                if let Some(row) = table(ui, "runs", &columns, &rows, None) {
                    picked.set(Some(row));
                }
            });
        h.run();
        h
    }

    #[test]
    fn a_long_text_wraps_in_a_narrow_table_and_is_read_without_scrolling() {
        let h = long_table(300.0, Default::default());
        let room = h.ctx.content_rect();
        let text = h.get_by_label(LONG).rect();
        let row = h.get_by_label(&format!("RUN-041 · {LONG} · +0.34%")).rect();
        assert!(row.height() > 2.0 * ROW_HEIGHT, "{row:?}");
        assert!(row.right() <= room.right(), "{row:?}");
        assert!(text.right() <= room.right(), "{text:?}");
        // A short row keeps its height.
        let short = h.get_by_label("RUN-031 · within · +0.12%").rect();
        assert!((short.height() - ROW_HEIGHT).abs() < 0.5, "{short:?}");
    }

    #[test]
    fn a_row_of_more_lines_is_clicked_and_focused_as_one() {
        let picked: std::rc::Rc<std::cell::Cell<Option<usize>>> = Default::default();
        let mut h = long_table(300.0, picked.clone());
        let name = format!("RUN-041 · {LONG} · +0.34%");
        let low = h.get_by_label(&name).rect().center_bottom() - egui::vec2(0.0, 4.0);
        h.hover_at(low);
        h.run();
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos: low,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            });
        }
        h.run();
        assert_eq!(picked.take(), Some(0));
        h.get_by_label(&name).focus();
        h.run();
        h.key_press(egui::Key::Enter);
        h.run();
        assert_eq!(picked.take(), Some(0));
    }

    #[test]
    fn numbers_and_codes_stay_whole_when_there_is_no_room() {
        let h = long_table(120.0, Default::default());
        for words in ["+0.34%", "RUN-041"] {
            let found: Vec<_> = h.query_all_by_label(words).collect();
            assert!(!found.is_empty(), "{words}");
        }
        let ctx = h.ctx.clone();
        let code = ctx.fonts_mut(|fonts| {
            fonts.layout_no_wrap(
                "RUN\u{2011}041".to_owned(),
                font(TEXT, false),
                Color32::WHITE,
            )
        });
        // The column of the code is at least as wide as the code.
        let cell = h.get_by_label("RUN-041").rect();
        assert!(cell.width() >= code.size().x, "{cell:?}");
    }
}
