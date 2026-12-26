//! The "Check results" tab: the totals in one line, one line per check, then the picked check.
use super::*;
use crate::solution::look::check_item::{check_item, CheckItem};

pub(super) fn show(b: &mut Board<'_>, ui: &mut Ui) {
    let l = b.l;
    let mut rows = rows(b);
    // Over the limit first, then what waits for a decision.
    rows.sort_by_key(|row| (row.status != Status::Over, !row.waiting(), row.status));
    let declared = declared_lines(b, &rows);
    inset(ui, |ui| {
        ui.label(totals_words(b, &rows));
    });
    // Without a database there is nothing to compare; `database_note` below says so.
    if b.staleness.is_some() || b.tasks.is_some() {
        inset(ui, |ui| old_results::section(b, ui));
    }
    if rows.is_empty() {
        inset(ui, |ui| {
            ui.label(l.t(
                "No checks for the selected part of the lab.",
                "Brak sprawdzeń dla wybranej części laboratorium.",
            ));
        });
    }
    if !rows.is_empty() || !declared.is_empty() {
        lines(b, ui, &rows, &declared);
    }
    inset(ui, |ui| {
        ui.colored_label(
            theme::AMBER(),
            l.t(
                "Within the limit at the points checked does not prove it holds everywhere.",
                "W granicy w sprawdzonych punktach nie znaczy, że wszędzie.",
            ),
        );
    });
    inset(ui, |ui| {
        database_note(b, ui);
        footer(b, ui);
    });
}

/// One line per check, and under them the picked one. A check of the local database is always
/// shown there, because it has things to do.
fn lines(b: &mut Board<'_>, ui: &mut Ui, rows: &[Row], declared: &[Declared]) {
    let l = b.l;
    let slot = egui::Id::unique("check-results-chosen");
    let chosen: Option<egui::Id> = ui.data(|data| data.get_temp(slot));
    let total = rows.len() + declared.len();
    let range = inset(ui, |ui| widgets::page(ui, l, "check-results", total));
    let page = &rows[range.start.min(rows.len())..range.end.min(rows.len())];
    let others = range.start.saturating_sub(rows.len())..range.end.saturating_sub(rows.len());
    let picked = chosen.and_then(|id| page.iter().position(|row| row.id(Panel::Results) == id));
    let words: Vec<[String; 3]> = page
        .iter()
        .map(|row| {
            let name = format!("{} · {}", group_title(b, row), row.subject(l));
            [name, row.result(l), when(l, row)]
        })
        .collect();
    for (index, (row, [name, result, when])) in page.iter().zip(&words).enumerate() {
        let (sign, status) = row.mark(l);
        let label = line_label(l, row, format!("{name} · {status} · {when}"));
        // Rows of one claim differ by their view, so it is painted first.
        let first = row
            .view
            .as_ref()
            .filter(|_| row.local.is_none())
            .map(|view| format!("{} {view} · {}", l.t("View", "Widok"), group_title(b, row)));
        let item = CheckItem {
            level: 0,
            open: None,
            sign: Some(sign),
            name: first.as_deref().unwrap_or(name),
            kind: when,
            detail: result,
            label: &label,
            selected: picked == Some(index),
            acts: true,
            wrap: false,
        };
        // A scope of its own: the body below takes the scope of the row.
        let id = row.id(Panel::Results);
        let scope = egui::UiBuilder::new().scope_id(egui::Id::unique(("check-line", id)));
        if ui
            .scope_builder(scope, |ui| check_item(ui, &item))
            .inner
            .clicked()
        {
            if picked == Some(index) {
                ui.data_mut(|data| data.remove::<egui::Id>(slot));
            } else {
                ui.data_mut(|data| data.insert_temp(slot, id));
            }
            ui.ctx().request_repaint();
        }
    }
    for index in others {
        let line = &declared[index];
        let name = format!("{} · {}", b.title(&line.node), line.name);
        declared_line(b, ui, line, index, Panel::Results, 0, &name);
    }
    for (index, row) in page.iter().enumerate() {
        if picked != Some(index) && row.local.is_none() {
            continue;
        }
        row_scope(ui, Panel::Results, row, |ui| {
            inset(ui, |ui| {
                ui.add_space(6.0);
                ui.strong(&words[index][0]);
                body(b, ui, row, Panel::Results);
            });
        });
    }
}

fn when(l: Lang, row: &Row) -> String {
    if row.outdated {
        l.t("Out of date", "Nieaktualne")
    } else if row.waiting() {
        l.t("Waiting for your decision", "Czeka na twoją decyzję")
    } else if row.local.is_some() {
        // The database keeps the order of attempts and no time.
        l.t("Saved, time not recorded", "Zapisane, czasu nie ma")
    } else {
        l.t("Recomputed at this read", "Policzone przy tym odczycie")
    }
    .into()
}
