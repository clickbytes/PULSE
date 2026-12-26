//! What the lab holds now, at the head of the start page, and what in it was made up.
use super::*;
use crate::solution::look::{self, Ink};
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
    /// The head speaks of this project only, so its counts and notice do too.
    own_made_up: bool,
    /// The out-of-date count is of the whole lab while the head names one of several projects.
    lab_wide: bool,
}

impl Summary {
    pub(super) fn read(
        l: Lang,
        w: &SolutionView,
        tasks: Option<&[Task]>,
        staleness: Option<&Staleness>,
        (missing, decisions): (usize, usize),
        last: Option<&str>,
    ) -> Self {
        let projects: Vec<_> = w
            .manifest
            .nodes
            .iter()
            .filter(|node| node.kind == Kind::Research)
            .collect();
        let only = (projects.len() == 1).then(|| projects[0]);
        let named = only.or_else(|| {
            let id = last?;
            projects.iter().copied().find(|node| node.id == id)
        });
        // A head that names one of several projects must not carry the counts of all of them.
        let several = named.filter(|_| only.is_none());
        let (missing, decisions) = match several {
            Some(project) => {
                let rows = problems::collect(w, tasks, staleness, l);
                let of = |family| {
                    rows.iter()
                        .filter(|row| row.family == family && row.projects.contains(&project.id))
                        .count()
                };
                (
                    of(problems::Family::Record),
                    of(problems::Family::Decision),
                )
            }
            None => (missing, decisions),
        };
        let scope = w
            .manifest
            .scope(several.map_or(&w.manifest.entry, |project| &project.id));
        let waiting = review_queue::collect(w, tasks, staleness, &scope, l);
        let own = named.and_then(|project| runs_of(w, Some(&project.id)));
        let own_made_up = own.is_some();
        let mut who = match named {
            Some(project) => format!("{}: {}", l.t("Your project", "Twój projekt"), project.name),
            None => lab(l, w, projects.len()),
        };
        if own_made_up {
            who.push_str(l.t(" — made-up test data", " — zmyślone dane testowe"));
        }
        Self {
            who,
            missing,
            decisions,
            outdated: staleness.map(old_results::count),
            judgement: review_queue::judgeable(&waiting),
            made_up: own.or_else(|| made_up_runs(w)),
            own_made_up,
            lab_wide: several.is_some(),
        }
    }
}

fn lab(l: Lang, w: &SolutionView, projects: usize) -> String {
    let lab = w
        .manifest
        .nodes
        .iter()
        .find(|node| node.id == w.manifest.entry)
        .map_or(w.manifest.lab_id.as_str(), |node| node.name.as_str());
    format!(
        "{}: {lab} · {}: {projects}",
        l.t("Your lab", "Twoje laboratorium"),
        l.t("projects", "projekty"),
    )
}

/// Whether the history of this experiment says its data are made up. It still says so after a data
/// file changed and the history no longer fits it.
pub(super) fn says_synthetic(experiment: &experiment::Experiment) -> bool {
    let history = experiment.history.as_ref();
    history.is_some_and(HistoryProjection::says_synthetic)
}

/// Whether any history says its runs are made up, without listing them.
pub(in crate::solution) fn says_made_up(w: &SolutionView) -> bool {
    w.view.experiments.values().any(says_synthetic)
}

/// The runs of histories that say they are made up; None when no history says so. Empty when the
/// history says so and can no longer be listed.
pub(in crate::solution) fn made_up_runs(w: &SolutionView) -> Option<Vec<String>> {
    runs_of(w, None)
}

/// The same for one project, or for the whole lab.
fn runs_of(w: &SolutionView, project: Option<&str>) -> Option<Vec<String>> {
    let mut runs = None;
    for experiment in w.view.experiments.values() {
        if project.is_some_and(|id| experiment.node != id) || !says_synthetic(experiment) {
            continue;
        }
        let known = runs.get_or_insert_with(Vec::new);
        if let Some(HistoryProjection::Available(history)) = &experiment.history {
            known.extend(history.runs.iter().map(|run| run.id.clone()));
        }
    }
    runs
}

/// The head of the start page; `resume` draws the way back in between. Returns true when the
/// person asks to see what needs attention.
pub(super) fn show(
    ui: &mut Ui,
    l: Lang,
    summary: &Summary,
    resume: &mut dyn FnMut(&mut Ui),
) -> bool {
    let mut wanted = false;
    let start = PageKind::Start.title(l);
    look::page_band(ui, start, &summary.who, |ui| counts(ui, l, summary));
    resume(ui);
    let attention = l.t("Show what needs attention", "Pokaż, co wymaga uwagi");
    let mut ask = |ui: &mut Ui| {
        wanted |= look::button(ui, attention, look::ButtonStyle::Soft).clicked();
    };
    if let Some(runs) = &summary.made_up {
        let (caption, title) = if summary.own_made_up {
            (
                l.t("Made-up test data", "Zmyślone dane testowe"),
                l.t(
                    "This project uses made-up test data.",
                    "Ten projekt korzysta ze zmyślonych danych testowych.",
                ),
            )
        } else {
            (
                l.t("What is made up", "Co jest zmyślone"),
                l.t(
                    "This lab holds made-up test data.",
                    "To laboratorium zawiera zmyślone dane testowe.",
                ),
            )
        };
        look::notice_with(ui, Ink::Amber, caption, title, |ui| {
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
            ask(ui);
        });
    } else {
        ask(ui);
    }
    wanted
}

fn counts(ui: &mut Ui, l: Lang, summary: &Summary) {
    look::row::tools(ui, |ui| {
        count(
            ui,
            summary.missing,
            l.t("things are missing", "rzeczy brakuje"),
        );
        count(
            ui,
            summary.decisions,
            l.t("need your decision", "czeka na Twoją decyzję"),
        );
        let outdated_words = if summary.lab_wide {
            l.t(
                "checks out of date in the lab",
                "nieaktualnych sprawdzeń w laboratorium",
            )
        } else {
            l.t("checks out of date", "nieaktualnych sprawdzeń")
        };
        match summary.outdated {
            Some(outdated) => count(ui, outdated, outdated_words),
            // Short, so that the four counts keep one line.
            None => {
                look::stat(ui, Ink::Muted, "?", outdated_words).on_hover_text(l.t(
                    "Not known: no check database is open",
                    "Nie wiadomo: nie otwarto bazy sprawdzeń",
                ));
            }
        }
        count(
            ui,
            summary.judgement,
            l.t("waiting for your judgement", "czeka na Twoją ocenę"),
        );
    });
}

fn count(ui: &mut Ui, count: usize, words: &str) {
    let ink = if count > 0 { Ink::Amber } else { Ink::Muted };
    look::stat(ui, ink, &count.to_string(), words);
}
