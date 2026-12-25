//! What the lab holds now, at the head of the start page, and what in it was made up.
use super::*;
use pulse::{
    solution::{experiment::history::HistoryProjection, staleness::Staleness},
    verification::Task,
};

#[cfg(test)]
mod tests;

pub(super) struct Summary {
    who: String,
    missing: usize,
    decisions: usize,
    /// None where no check database tells which results are out of date.
    outdated: Option<usize>,
    judgement: usize,
    made_up: Option<Vec<String>>,
}

impl Summary {
    pub(super) fn read(
        l: Lang,
        w: &SolutionView,
        tasks: Option<&[Task]>,
        staleness: Option<&Staleness>,
        (missing, decisions): (usize, usize),
    ) -> Self {
        let scope = w.manifest.scope(&w.manifest.entry);
        let waiting = review_queue::collect(w, tasks, staleness, &scope, l);
        Self {
            who: who(l, w),
            missing,
            decisions,
            outdated: staleness.map(old_results::count),
            judgement: review_queue::judgeable(&waiting),
            made_up: made_up_runs(w),
        }
    }
}

fn who(l: Lang, w: &SolutionView) -> String {
    let projects: Vec<_> = w
        .manifest
        .nodes
        .iter()
        .filter(|node| node.kind == Kind::Research)
        .collect();
    if let [only] = projects[..] {
        return format!("{}: {}", l.t("Your project", "Twój projekt"), only.name);
    }
    let lab = w
        .manifest
        .nodes
        .iter()
        .find(|node| node.id == w.manifest.entry)
        .map_or(w.manifest.lab_id.as_str(), |node| node.name.as_str());
    format!(
        "{}: {lab} · {}: {}",
        l.t("Your lab", "Twoje laboratorium"),
        l.t("projects", "projekty"),
        projects.len()
    )
}

/// The runs of histories that say they are made up; None when no history says so.
pub(in crate::solution) fn made_up_runs(w: &SolutionView) -> Option<Vec<String>> {
    let mut runs = None;
    for experiment in w.view.experiments.values() {
        let Some(HistoryProjection::Available(history)) = &experiment.history else {
            continue;
        };
        if history.synthetic {
            runs.get_or_insert_with(Vec::new)
                .extend(history.runs.iter().map(|run| run.id.clone()));
        }
    }
    runs
}

/// Returns true when the person asks to see what needs attention.
pub(super) fn show(ui: &mut Ui, l: Lang, summary: &Summary) -> bool {
    let mut wanted = false;
    card(ui, &summary.who, |ui| {
        count(
            ui,
            l.t("Missing or broken", "Brakuje lub uszkodzone"),
            summary.missing,
        );
        count(
            ui,
            l.t("Need your decision", "Do Twojej decyzji"),
            summary.decisions,
        );
        match summary.outdated {
            Some(outdated) => count(
                ui,
                l.t("Checks out of date", "Nieaktualne sprawdzenia"),
                outdated,
            ),
            None => {
                ui.weak(l.t(
                    "Checks out of date: not known, no check database is open",
                    "Nieaktualne sprawdzenia: nie wiadomo, nie otwarto bazy sprawdzeń",
                ));
            }
        }
        count(
            ui,
            l.t("Waiting for judgement", "Czeka na ocenę"),
            summary.judgement,
        );
        wanted = widgets::reveal_focus(
            ui.button(l.t("Show what needs attention", "Pokaż, co wymaga uwagi")),
        )
        .clicked();
    });
    if let Some(runs) = &summary.made_up {
        card(ui, l.t("What is made up", "Co jest zmyślone"), |ui| {
            ui.label(l.t(
                "This lab holds made-up test data.",
                "To laboratorium zawiera zmyślone dane testowe.",
            ));
            if !runs.is_empty() {
                ui.label(format!(
                    "{}: {}.",
                    l.t(
                        "These runs are only described; PULSE did not run them",
                        "Te przebiegi są tylko opisane; PULSE ich nie wykonał"
                    ),
                    runs.join(", ")
                ));
            }
        });
    }
    wanted
}

fn count(ui: &mut Ui, label: &str, count: usize) {
    let line = format!("{label}: {count}");
    if count > 0 {
        ui.colored_label(theme::AMBER(), line);
    } else {
        ui.label(line);
    }
}
