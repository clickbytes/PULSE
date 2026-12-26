//! Which file the measurements page shows, and the rows behind its chart as a table.
use super::experiments::Place;
use super::*;
use crate::solution::look;
use pulse::{
    command::ExperimentFocus,
    rules::{Method, SampleInput},
    solution::experiment::Experiment,
};

#[cfg(test)]
mod tests;

/// The page title and the line under it.
pub(super) fn heading(l: Lang, experiment: &Experiment) -> (String, String) {
    let file = experiment
        .dataset
        .path
        .rsplit('/')
        .next()
        .unwrap_or(&experiment.dataset.path);
    let mut line = format!(
        "{} {} · {} {}",
        l.t("Data set", "Zbiór danych"),
        experiment.evaluation.dataset.alias,
        experiment.evaluation.samples.len(),
        l.t("points", "punktów")
    );
    if start_summary::says_synthetic(experiment) {
        line.push_str(" · ");
        line.push_str(l.t("made-up test data", "zmyślone dane testowe"));
    }
    (file.to_owned(), line)
}

#[derive(Debug)]
pub(super) struct Row {
    pub sample: String,
    pub cells: Vec<String>,
    pub over: bool,
}

pub(super) fn columns(l: Lang, method: Method) -> Vec<&'static str> {
    match method {
        Method::ExpV1 => vec![
            l.t("Point", "Punkt"),
            "s",
            l.t("Measured", "Zmierzono"),
            "exp(s)",
            l.t("Difference, %", "Różnica, %"),
        ],
        Method::BudgetV1 => vec![
            l.t("Point", "Punkt"),
            l.t("Measured, ms", "Zmierzono, ms"),
            l.t("Budget, ms", "Budżet, ms"),
            l.t("Difference, ms", "Różnica, ms"),
        ],
    }
}

/// The rows of one view in its own order, with the numbers exactly as the file gives them.
pub(super) fn rows(experiment: &Experiment, view: &str) -> Vec<Row> {
    let evaluation = &experiment.evaluation;
    let Some(view) = evaluation.views.get(view) else {
        return Vec::new();
    };
    view.ids
        .iter()
        .filter_map(|id| {
            let sample = evaluation.samples.get(id)?;
            let difference = format!("{:+.4}", sample.value);
            let cells = match sample.input {
                SampleInput::Exponential { s, observed } => vec![
                    s.to_string(),
                    observed.to_string(),
                    s.exp().to_string(),
                    difference,
                ],
                SampleInput::Budget {
                    latency_ms,
                    limit_ms,
                } => vec![latency_ms.to_string(), limit_ms.to_string(), difference],
            };
            Some(Row {
                sample: id.clone(),
                cells,
                over: sample.exceeds,
            })
        })
        .collect()
}

/// The height of the table on the tab, from the mockup.
const TABLE_HEIGHT: f32 = 255.0;

/// The button that folds the table of the card. Returns whether the table is open.
fn table_switch(ui: &mut Ui, l: Lang, method: Method) -> bool {
    let id = ui.make_persistent_id("measured-values");
    let mut open = ui.data(|data| data.get_temp::<bool>(id).unwrap_or(method == Method::ExpV1));
    let toggle = l.t("Measured values", "Zmierzone wartości");
    if look::toggle_button(ui, toggle, open).clicked() {
        open = !open;
        ui.data_mut(|data| data.insert_temp(id, open));
    }
    open
}

/// What of the table has to be on screen before it can scroll to a row.
const TABLE_SEEN: f32 = 80.0;

/// What the table last saw chosen: the view and the point.
type Choice = (String, Option<String>);

fn choice_id(ui: &Ui, experiment: &Experiment) -> egui::Id {
    ui.make_persistent_id(("measured-values-chosen", &experiment.id))
}

/// Whether the choice is new since the table was last on screen. A row is brought into view once
/// for each choice; after that the person scrolls freely.
fn newly_chosen(ui: &Ui, experiment: &Experiment, cursor: &ExperimentFocus) -> bool {
    let top = ui.next_widget_position().y;
    let seen = ui.clip_rect();
    // Off screen there is nothing to scroll in: the table follows when it comes into view.
    if top + TABLE_SEEN > seen.bottom() || top + TABLE_HEIGHT - TABLE_SEEN < seen.top() {
        return false;
    }
    let id = choice_id(ui, experiment);
    let now: Choice = (cursor.view.clone(), cursor.sample.clone());
    ui.data_mut(|data| {
        let changed = data.get_temp::<Choice>(id).as_ref() != Some(&now);
        data.insert_temp(id, now);
        changed
    })
}

/// The table under the chart. On the tab of a data set it always shows and scrolls; on the card
/// that of a scan is open until it is folded. Choosing a row chooses the same point as the chart
/// does.
pub(super) fn table(
    ui: &mut Ui,
    l: Lang,
    experiment: &Experiment,
    cursor: &mut ExperimentFocus,
    place: Place,
) -> bool {
    look::hairline(ui);
    if place == Place::Card && !table_switch(ui, l, experiment.evaluation.method) {
        return false;
    }
    let rows = rows(experiment, &cursor.view);
    if place == Place::Tab {
        if let (Some(first), Some(last)) = (rows.first(), rows.last()) {
            let words = l.t("Points", "Punkty");
            let title = format!("{words} {}–{}", first.sample, last.sample);
            let icon = crate::icons::of(crate::icons::Thing::Data);
            super::page_sections::section(ui, &title, icon);
        }
    }
    // The table of the tab fills the page; the mark of a point over the limit is one more column.
    let cells = columns(l, experiment.evaluation.method).len() + 1;
    let wide = ((ui.available_width() - 60.0) / cells as f32).max(0.0);
    let range = widgets::page(ui, l, ("measured-values", &cursor.view), rows.len());
    let start = range.start;
    let mut chosen = None;
    let area = match place {
        Place::Card => egui::ScrollArea::horizontal(),
        Place::Tab => egui::ScrollArea::both().max_height(TABLE_HEIGHT),
    };
    let follow = place == Place::Tab && newly_chosen(ui, experiment, cursor);
    area.id_salt("measured-values-scroll").show(ui, |ui| {
        let mut grid = egui::Grid::new("measured-values-grid").striped(true);
        if place == Place::Tab {
            grid = grid.min_col_width(wide);
        }
        grid.show(ui, |ui| {
                for name in columns(l, experiment.evaluation.method) {
                    ui.weak(name);
                }
                ui.end_row();
                for (offset, row) in rows[range].iter().enumerate() {
                    let selected = cursor.sample.as_deref() == Some(row.sample.as_str());
                    let response = ui.selectable_label(selected, &row.sample);
                    let label = format!("{} {}", l.t("Row", "Wiersz"), row.sample);
                    response.widget_info(|| {
                        egui::WidgetInfo::selected(egui::Role::Button, true, selected, &label)
                    });
                    if follow && selected {
                        // The scroll area of the table takes this; the page stays put.
                        response.scroll_to_me(Some(egui::Align::Center));
                    }
                    if widgets::reveal_focus(response).clicked() {
                        chosen = Some((row.sample.clone(), start + offset));
                    }
                    for cell in &row.cells {
                        ui.monospace(cell);
                    }
                    if row.over {
                        ui.colored_label(theme::ROSE(), l.t("over the limit", "ponad granicą"));
                    }
                    ui.end_row();
                }
            });
    });
    let Some((sample, rank)) = chosen else {
        return false;
    };
    cursor.sample = Some(sample);
    cursor.rank = Some(rank);
    // A row picked here is already on screen; the table stays where it is.
    let id = choice_id(ui, experiment);
    let now: Choice = (cursor.view.clone(), cursor.sample.clone());
    ui.data_mut(|data| data.insert_temp(id, now));
    true
}
