//! A table of records (Table.css): a raised head, a line under every row, the picked row filled.
//! A table wider than its place scrolls sideways.
use super::row_parts::{cut, ground, put, say, width_of};
use super::*;
use eframe::egui::{self, pos2, vec2, Rect, Sense, Ui, WidgetInfo};

pub(in crate::solution) const ROW_HEIGHT: f32 = 31.0;
const PAD: f32 = 8.0;
const TEXT: f32 = 12.0;

pub(in crate::solution) struct Column<'a> {
    pub title: &'a str,
    /// Numbers stand at the right, words at the left.
    pub right: bool,
}

pub(in crate::solution) struct Cell<'a> {
    pub words: &'a str,
    pub ink: Option<Ink>,
}

/// Returns the row that was clicked.
pub(in crate::solution) fn table(
    ui: &mut Ui,
    id: &str,
    columns: &[Column<'_>],
    rows: &[Vec<Cell<'_>>],
    selected: Option<usize>,
) -> Option<usize> {
    let mut widths: Vec<f32> = columns
        .iter()
        .enumerate()
        .map(|(at, column)| {
            let head = width_of(ui, column.title, font(TEXT, true));
            rows.iter()
                .filter_map(|row| row.get(at))
                .map(|cell| width_of(ui, cell.words, font(TEXT, false)))
                .fold(head, f32::max)
                + 2.0 * PAD
        })
        .collect();
    let total: f32 = widths.iter().sum();
    let room = ui.available_width();
    if total < room && total > 0.0 {
        let spare = (room - total) / widths.len() as f32;
        widths.iter_mut().for_each(|width| *width += spare);
    }
    let mut picked = None;
    egui::ScrollArea::horizontal().id_salt(id).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let whole = widths.iter().sum::<f32>();
        let (head, _) = ui.allocate_exact_size(vec2(whole, ROW_HEIGHT), Sense::hover());
        ui.painter().rect_filled(head, 0.0, theme::RAISED());
        line_below(ui, head);
        let mut left = head.left();
        for (at, (column, width)) in columns.iter().zip(&widths).enumerate() {
            let cell = Rect::from_min_size(pos2(left, head.top()), vec2(*width, ROW_HEIGHT));
            let words = cut(ui, column.title, font(TEXT, true), theme::TEXT_3(), *width);
            let x = if column.right {
                cell.right() - PAD - words.size().x
            } else {
                cell.left() + PAD
            };
            put(ui, x, cell.center().y, words);
            say(ui, ui.id().with(("head", at)), cell, column.title);
            left += width;
        }
        for (index, row) in rows.iter().enumerate() {
            let (rect, response) = ui.allocate_exact_size(vec2(whole, ROW_HEIGHT), Sense::click());
            ground(ui, &response, rect, selected == Some(index));
            line_below(ui, rect);
            let mut left = rect.left();
            let mut said = Vec::new();
            for (at, ((cell, column), width)) in row.iter().zip(columns).zip(&widths).enumerate() {
                let area = Rect::from_min_size(pos2(left, rect.top()), vec2(*width, ROW_HEIGHT));
                let color = cell.ink.map_or_else(theme::TEXT_2, Ink::color);
                let words = cut(ui, cell.words, font(TEXT, false), color, *width);
                let x = if column.right {
                    area.right() - PAD - words.size().x
                } else {
                    area.left() + PAD
                };
                put(ui, x, area.center().y, words);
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
            if crate::widgets::reveal_focus(response).clicked() {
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
                let cell = |words| Cell { words, ink: None };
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
}
