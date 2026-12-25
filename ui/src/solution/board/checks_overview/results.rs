//! The "Check results" tab: the totals in one line, one line per check, then the picked check.
use super::*;
use crate::solution::look::check_item::{check_item, CheckItem};

pub(super) fn show(b: &mut Board<'_>, ui: &mut Ui) {
    let l = b.l;
    let mut rows = rows(b);
    // Over the limit first, then what waits for a decision.
    rows.sort_by_key(|row| (row.status != Status::Over, !row.waiting(), row.status));
    inset(ui, |ui| totals(b, ui, &rows));
    if rows.is_empty() {
        inset(ui, |ui| {
            ui.label(l.t(
                "No checks for the selected part of the lab.",
                "Brak sprawdzeń dla wybranej części laboratorium.",
            ));
        });
    } else {
        lines(b, ui, &rows);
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

fn totals(b: &Board<'_>, ui: &mut Ui, rows: &[Row]) {
    let l = b.l;
    let mut words = format!(
        "{}: {}",
        l.t("Recomputed from the files", "Przeliczone z plików"),
        tally(l, rows.iter().filter(|row| row.local.is_none()))
    );
    if b.tasks.is_some() {
        words.push_str(&format!(
            " · {}: {}",
            l.t("Local check database", "Lokalna baza sprawdzeń"),
            tally(l, rows.iter().filter(|row| row.local.is_some()))
        ));
    }
    if let Some(declared) = only_declared(b) {
        words.push_str(" · ");
        words.push_str(&declared);
    }
    ui.label(words);
}

/// One line per check, and under them the picked check, at first the first one. A check of the
/// local database is always shown there, because it has things to do.
fn lines(b: &mut Board<'_>, ui: &mut Ui, rows: &[Row]) {
    let l = b.l;
    let slot = egui::Id::unique("check-results-chosen");
    let chosen: Option<egui::Id> = ui.data(|data| data.get_temp(slot));
    let range = inset(ui, |ui| widgets::page(ui, l, "check-results", rows.len()));
    let page = &rows[range];
    let picked = chosen
        .and_then(|id| page.iter().position(|row| row.id(Panel::Results) == id))
        .unwrap_or(0);
    let words: Vec<[String; 3]> = page
        .iter()
        .map(|row| {
            let name = format!("{} · {}", group_title(b, row), row.subject(l));
            [name, row.result(l), when(l, row)]
        })
        .collect();
    for (index, (row, [name, result, when])) in page.iter().zip(&words).enumerate() {
        let status = row.status.word(l);
        let label = line_label(l, row, format!("{name} · {status} · {when}"));
        let item = CheckItem {
            level: 0,
            open: None,
            sign: Some(row.status.sign()),
            name,
            kind: when,
            detail: result,
            label: &label,
            selected: index == picked,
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
            ui.data_mut(|data| data.insert_temp(slot, id));
            ui.ctx().request_repaint();
        }
    }
    for (index, row) in page.iter().enumerate() {
        if index != picked && row.local.is_none() {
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
