//! A table of a document: a line above it, under its head and below it, none between columns.
use super::super::common::fit;
use super::super::table::{lay, widest, Cell, Column, NARROWEST};
use super::*;
use eframe::egui::{Galley, Stroke};
use std::sync::Arc;

/// A table whose every row opens something. Returns the row that was opened.
#[cfg(test)]
pub(in crate::solution) fn table(
    ui: &mut Ui,
    style: &Style,
    columns: &[Column<'_>],
    rows: &[Vec<Cell<'_>>],
) -> Option<usize> {
    table_opening(ui, style, columns, rows, |_| true)
}

/// A table where `opens` says which rows open something. Such a row is one link, named by its
/// cells. The others are only read: no link, no Tab stop, no ground under the pointer, and each
/// cell is words of its own. Returns the row that was opened.
pub(in crate::solution) fn table_opening(
    ui: &mut Ui,
    style: &Style,
    columns: &[Column<'_>],
    rows: &[Vec<Cell<'_>>],
    opens: impl Fn(usize) -> bool,
) -> Option<usize> {
    let pad = Style::px(style.cell_pad.x);
    let room = ui.available_width();
    let line_height = Some(Style::px(style.caption.line).round());
    let lay = |ui: &Ui, words: &str, strong: bool, color: Color32, width: f32| {
        let font = font(style.caption.size, strong);
        lay(ui, words, font, line_height, color, width)
    };
    // Every column but the first and the last has its space on the right; the last has it on the
    // left, so that the first words and the last end at the edges of the text.
    let last = columns.len().saturating_sub(1);
    let sides = |at: usize| match at == last {
        true => (pad, 0.0),
        false => (0.0, pad),
    };
    let one_line = |words: &str, strong| {
        lay(ui, words, strong, theme::TEXT_2(), f32::INFINITY)
            .size()
            .x
    };
    let naturals: Vec<f32> = widest(
        columns,
        rows,
        |title| one_line(title, true),
        |cell| one_line(cell.words, false),
    )
    .into_iter()
    .map(|words| (words + pad).ceil())
    .collect();
    let total: f32 = naturals.iter().sum();
    let widths = match total < room && total > 0.0 {
        true => naturals.iter().map(|w| w * room / total).collect(),
        false => fit(&naturals, 0.0, room, Style::px(NARROWEST)),
    };

    let mut opened = None;
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        let rule = |ui: &Ui, y: f32, x: egui::Rangef| {
            ui.painter()
                .hline(x, y - 0.5, Stroke::new(1.0, theme::LINE_STRONG()));
        };
        let head: Vec<_> = columns
            .iter()
            .enumerate()
            .map(|(at, column)| {
                let words = widths[at] - pad;
                lay(ui, column.title, true, theme::TEXT_2(), words)
            })
            .collect();
        let line = |ui: &mut Ui, galleys: Vec<Arc<Galley>>, sense: Sense| {
            let tallest = galleys.iter().map(|g| g.size().y).fold(0.0, f32::max);
            let height = (tallest + 2.0 * Style::px(style.cell_pad.y)).max(tall(style.row));
            let (rect, response) = ui.allocate_exact_size(vec2(room, height), sense);
            if response.hovered() && sense.senses_click() {
                ui.painter().rect_filled(rect, 0.0, theme::HOVER());
            }
            let mut left = rect.left();
            let mut cells = Vec::with_capacity(galleys.len());
            for (at, galley) in galleys.into_iter().enumerate() {
                let (before, after) = sides(at);
                let x = match columns[at].right {
                    true => left + widths[at] - after - galley.size().x,
                    false => left + before,
                };
                let at_point = pos2(x, rect.center().y - galley.size().y / 2.0);
                cells.push(Rect::from_min_size(at_point, galley.size()));
                ui.painter().galley(at_point, galley, theme::TEXT_2());
                left += widths[at];
            }
            (rect, response, cells)
        };
        let top = ui.cursor().top();
        rule(
            ui,
            top + 1.0,
            egui::Rangef::new(ui.cursor().left(), ui.cursor().left() + room),
        );
        let (rect, _, cells) = line(ui, head, Sense::hover());
        rule(ui, rect.bottom(), rect.x_range());
        let id = ui.scope_id().with("table");
        for (at, (area, column)) in cells.into_iter().zip(columns).enumerate() {
            ui.interact(area, id.with(("head", at)), Sense::hover())
                .widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, column.title));
        }
        let mut bottom = rect;
        for (index, row) in rows.iter().enumerate() {
            let galleys = row
                .iter()
                .zip(&widths)
                .map(|(cell, width)| {
                    let color = cell.ink.map_or_else(theme::TEXT_2, Ink::color);
                    lay(ui, cell.words, false, color, width - pad)
                })
                .collect();
            bottom = if opens(index) {
                let (rect, response, _) = line(ui, galleys, Sense::click());
                // The whole row is one link, named by its cells.
                response.widget_info(|| {
                    let words: Vec<&str> = row.iter().map(|cell| cell.words).collect();
                    WidgetInfo::labeled(egui::Role::Link, ui.is_enabled(), words.join(" · "))
                });
                ring(ui, &response, 0);
                let response = crate::widgets::reveal_focus(response)
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                if response.clicked() {
                    opened = Some(index);
                }
                rect
            } else {
                let (rect, _, cells) = line(ui, galleys, Sense::hover());
                for (at, (area, cell)) in cells.into_iter().zip(row).enumerate() {
                    if !cell.words.is_empty() {
                        ui.interact(area, id.with(("cell", index, at)), Sense::hover())
                            .widget_info(|| {
                                WidgetInfo::labeled(egui::Role::Label, true, cell.words)
                            });
                    }
                }
                rect
            };
        }
        rule(ui, bottom.bottom(), bottom.x_range());
    });
    opened
}
