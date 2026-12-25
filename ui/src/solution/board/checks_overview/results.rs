//! The "Check results" tab: the totals in one line, one line per check, then the picked check.
use super::*;
use crate::solution::look::{
    self,
    table::{table, Cell, Column},
};

pub(super) fn show(b: &mut Board<'_>, ui: &mut Ui) {
    let l = b.l;
    let mut rows = rows(b);
    // Over the limit first, then what waits for a decision.
    rows.sort_by_key(|row| (row.status != Status::Over, !row.waiting(), row.status));
    totals(b, ui, &rows);
    if rows.is_empty() {
        ui.label(l.t(
            "No checks for the selected part of the lab.",
            "Brak sprawdzeń dla wybranej części laboratorium.",
        ));
    } else {
        lines(b, ui, &rows);
    }
    ui.colored_label(
        theme::AMBER(),
        l.t(
            "Within the limit at the points checked does not prove it holds everywhere.",
            "W granicy w sprawdzonych punktach nie znaczy, że wszędzie.",
        ),
    );
    database_note(b, ui);
    footer(b, ui);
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

/// The table, and under it the picked check, at first the first one. A check of the local database
/// is always shown there, because it has things to do.
fn lines(b: &mut Board<'_>, ui: &mut Ui, rows: &[Row]) {
    let l = b.l;
    let slot = egui::Id::unique("check-results-chosen");
    let chosen: Option<egui::Id> = ui.data(|data| data.get_temp(slot));
    let range = widgets::page(ui, l, "check-results", rows.len());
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
    let cells: Vec<Vec<Cell<'_>>> = page
        .iter()
        .zip(&words)
        .map(|(row, [name, result, when])| {
            vec![
                Cell {
                    words: name,
                    ink: None,
                    sign: Some(row.status.sign()),
                },
                Cell {
                    words: result,
                    ink: None,
                    sign: None,
                },
                Cell {
                    words: when,
                    ink: (row.outdated || row.waiting()).then_some(look::Ink::Amber),
                    sign: None,
                },
            ]
        })
        .collect();
    let columns = [
        l.t("What was checked", "Co sprawdzono"),
        l.t("Result", "Wynik"),
        l.t("When", "Kiedy"),
    ]
    .map(|title| Column {
        title,
        right: false,
    });
    if let Some(index) = table(ui, "check-results-table", &columns, &cells, Some(picked)) {
        let id = page[index].id(Panel::Results);
        ui.data_mut(|data| data.insert_temp(slot, id));
    }
    for (index, row) in page.iter().enumerate() {
        if index != picked && row.local.is_none() {
            continue;
        }
        row_scope(ui, Panel::Results, row, |ui| {
            ui.add_space(6.0);
            ui.strong(&words[index][0]);
            body(b, ui, row, Panel::Results);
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
