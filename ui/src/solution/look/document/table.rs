//! A table of a document: a line above it, under its head and below it, none between columns.
use super::super::common::fit;
use super::super::table::{Cell, Column};
use super::*;
use eframe::egui::{Galley, Stroke};
use std::sync::Arc;

/// A column is not cut narrower than this; its words wrap.
const NARROWEST: f32 = 40.0;

/// Returns the row that was opened.
pub(in crate::solution) fn table(
    ui: &mut Ui,
    style: &Style,
    columns: &[Column<'_>],
    rows: &[Vec<Cell<'_>>],
) -> Option<usize> {
    let pad = Style::px(style.cell_pad.x);
    let room = ui.available_width();
    let lay = |ui: &Ui, words: &str, strong: bool, color: Color32, width: f32| -> Arc<Galley> {
        let mut job = LayoutJob::single_section(
            paragraph::whole_codes(words).into_owned(),
            TextFormat {
                font_id: font(style.caption.size, strong),
                line_height: Some(Style::px(style.caption.line).round()),
                color,
                ..Default::default()
            },
        );
        job.wrap.max_width = width.max(0.0);
        ui.fonts_mut(|fonts| fonts.layout_job(job))
    };
    // Every column but the first and the last has its space on the right; the last has it on the
    // left, so that the first words and the last end at the edges of the text.
    let last = columns.len().saturating_sub(1);
    let sides = |at: usize| match at == last {
        true => (pad, 0.0),
        false => (0.0, pad),
    };
    let naturals: Vec<f32> = columns
        .iter()
        .enumerate()
        .map(|(at, column)| {
            let head = lay(ui, column.title, true, theme::TEXT_2(), f32::INFINITY)
                .size()
                .x;
            let widest = rows
                .iter()
                .filter_map(|row| row.get(at))
                .map(|cell| {
                    lay(ui, cell.words, false, theme::TEXT_2(), f32::INFINITY)
                        .size()
                        .x
                })
                .fold(head, f32::max);
            (widest + pad).ceil()
        })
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
            bottom = rect;
        }
        rule(ui, bottom.bottom(), bottom.x_range());
    });
    opened
}
