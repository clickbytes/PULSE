//! Open work from task records and from the local check database.
use super::*;
use crate::solution::look;
#[cfg(test)]
mod tests;
use super::decisions::{document_row, draw, field, in_scope, observation_line, project_line, Row};
use pulse::command::{ExperimentFocus, Location};
use pulse::verification::{CheckResult, FrozenSample, Task};

/// Only a settled status, as the command line inbox counts it, ends a task. Any other one,
/// `proposed` among them, still needs someone.
fn is_open(status: Option<&str>) -> bool {
    status.is_none_or(|status| {
        !pulse::inbox::SETTLED
            .iter()
            .any(|settled| status.eq_ignore_ascii_case(settled))
    })
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum Group {
    Yours,
    Ready,
    Blocked,
    Closed,
}

impl Group {
    fn title(self, l: Lang) -> &'static str {
        match self {
            Self::Yours => l.t("Waiting for you", "Czeka na ciebie"),
            Self::Ready => l.t("Can be done", "Można zrobić"),
            Self::Blocked => l.t("Blocked", "Zablokowane"),
            Self::Closed => l.t("No longer open", "Już nieotwarte"),
        }
    }
}

pub(super) struct Subject {
    pub title: String,
    pub project: Option<String>,
    pub page: Option<Page>,
}

pub(super) struct Item {
    pub group: Group,
    pub row: Row,
}

#[cfg(test)]
thread_local! {
    /// How many times this thread built the items of the panel.
    pub(super) static BUILDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many of them are still to be done.
pub(super) fn open(l: Lang, w: &SolutionView, tasks: &[Task], scope: &BTreeSet<String>) -> usize {
    let items = collect(l, w, tasks, scope);
    items
        .iter()
        .filter(|item| item.group != Group::Closed)
        .count()
}

/// Ordered by group; records come before the check database inside a group.
pub(super) fn collect(
    l: Lang,
    w: &SolutionView,
    tasks: &[Task],
    scope: &BTreeSet<String>,
) -> Vec<Item> {
    let mut items: Vec<Item> = w
        .view
        .documents
        .iter()
        .filter(|(_, doc)| doc.kind == "tasks" && scope.contains(&doc.node))
        .map(|(key, doc)| {
            let mut row = document_row(l, w, key, doc);
            let needs = needs(doc);
            if !needs.is_empty() {
                row.who = Some(format!(
                    "{}: {}",
                    l.t("Needs", "Potrzebuje"),
                    needs.join(", ")
                ));
            }
            let sort = field(doc, "sort");
            if let Some(sort) = &sort {
                row.concerns
                    .push(format!("{}: {sort}", l.t("Sort of work", "Rodzaj pracy")));
            }
            let group = if !is_open(field(doc, "status").as_deref()) {
                Group::Closed
            } else if needs.iter().any(|need| pulse::inbox::names_author(need)) {
                Group::Yours
            } else if sort.as_deref() == Some("blocked") {
                Group::Blocked
            } else {
                Group::Ready
            };
            Item { group, row }
        })
        .collect();
    items.extend(
        tasks
            .iter()
            .filter_map(|task| check_item(l, w, task, scope)),
    );
    items.sort_by_key(|item| item.group);
    items
}

fn needs(doc: &Document) -> Vec<String> {
    field(doc, "needs")
        .unwrap_or_default()
        .split(['[', ']', ',', '\n'])
        .map(|need| {
            let need = need.trim();
            need.strip_prefix("- ")
                .unwrap_or(need)
                .trim_matches(['"', '\''])
                .to_owned()
        })
        .filter(|need| !need.is_empty())
        .collect()
}

/// An assessed latest attempt is finished and is listed under Decisions instead.
fn check_item(l: Lang, w: &SolutionView, task: &Task, scope: &BTreeSet<String>) -> Option<Item> {
    let attempt = task.attempts.last()?;
    if attempt.assessment.is_some() {
        return None;
    }
    let subject = subject(l, w, &task.target);
    if !in_scope(scope, subject.project.as_deref()) {
        return None;
    }
    let mut who = format!(
        "{}: {}",
        l.t("Requested by", "Zlecił(a)"),
        attempt.requested_by
    );
    let (group, status) = match (&attempt.observation, &attempt.finding) {
        (None, _) => (Group::Ready, l.t("Queued", "W kolejce")),
        (Some(_), Some(finding)) => {
            who.push_str(&format!(
                " · {}: {}",
                l.t("proposed by", "zaproponował(a)"),
                finding.author
            ));
            (
                Group::Yours,
                l.t("Waiting for your judgement", "Czeka na twoją ocenę"),
            )
        }
        (Some(observation), None) if observation.result == CheckResult::Unavailable => (
            Group::Ready,
            l.t("Observation unavailable", "Brak obserwacji"),
        ),
        (Some(_), None) => (
            Group::Ready,
            l.t("Waiting for a proposal", "Czeka na propozycję"),
        ),
    };
    let mut concerns = Vec::new();
    if let Some(observation) = &attempt.observation {
        concerns.push(observation_line(l, observation));
    }
    concerns.push(project_line(l, w, subject.project.as_deref()));
    Some(Item {
        group,
        row: Row {
            key: format!("{}/{}", task.id, attempt.id),
            title: format!("{} · {}", l.t("Check", "Sprawdzenie"), subject.title),
            status: status.into(),
            who: Some(who),
            date: None,
            concerns,
            written: check_place(l, &task.id, &attempt.id),
            revision: None,
            reason: None,
            page: subject.page,
            check: Some(task.target.clone()),
        },
    })
}

pub(super) fn show(b: &mut Board<'_>, ui: &mut Ui) {
    // The stack reaches the edges of the panel; what stands in it brings its own inset.
    ui.spacing_mut().item_spacing.y = 0.0;
    let (l, w) = (b.l, b.w);
    let tasks = b.tasks.map(|tasks| tasks.all());
    let made = (
        problems::made(w, tasks, b.staleness, l),
        b.scope.clone(),
    );
    let id = egui::Id::unique("todo-items-kept");
    let items = review_queue::kept(ui, id, made, || {
        #[cfg(test)]
        BUILDS.with(|n| n.set(n.get() + 1));
        collect(l, w, tasks.unwrap_or_default(), &b.scope)
    });
    // Sorted by group, so the closed ones are the end of the list.
    let (open, closed) = items.split_at(items.partition_point(|item| item.group != Group::Closed));
    if tasks.is_none() {
        look::stack::words(ui, |ui| {
            ui.weak(l.t(
                "No check database is open, so queued checks are not listed. Open one in the Checks panel.",
                "Nie otwarto bazy sprawdzeń, więc brakuje zleconych sprawdzeń. Otwórz ją w panelu Sprawdzenia.",
            ))
        });
    }
    if open.is_empty() {
        look::stack::words(ui, |ui| {
            ui.label(l.t(
                "No open task is written down in what was read here.",
                "W odczytanym materiale nie ma tu otwartych zadań.",
            ))
        });
    }
    let range = look::stack::words(ui, |ui| widgets::page(ui, l, "todo-rows", open.len()));
    let mut group = None;
    for item in &open[range] {
        if group != Some(item.group) {
            group = Some(item.group);
            look::stack::words(ui, |ui| {
                look::label(ui, item.group.title(l));
            });
        }
        // `.row.line` has no inset at its sides.
        look::stack::words(ui, |ui| draw(b, ui, Panel::Tasks, &item.row, false));
    }
    if !closed.is_empty() {
        look::stack::words(ui, |ui| {
            widgets::folding(format!("{} · {}", Group::Closed.title(l), closed.len())).show(
                ui,
                |ui| {
                    let range = widgets::page(ui, l, "todo-closed", closed.len());
                    for item in &closed[range] {
                        draw(b, ui, Panel::Tasks, &item.row, false);
                    }
                },
            );
        });
    }
}

/// Checks whose latest attempt has a proposal and no judgement yet.
pub(super) fn awaiting_judgement(
    w: &SolutionView,
    tasks: &[Task],
    scope: &BTreeSet<String>,
) -> usize {
    tasks
        .iter()
        .filter(|task| {
            task.attempts.last().is_some_and(|attempt| {
                attempt.observation.is_some()
                    && attempt.finding.is_some()
                    && attempt.assessment.is_none()
            }) && in_scope(scope, project_of(w, &task.target))
        })
        .count()
}

fn project_of<'a>(w: &'a SolutionView, target: &'a FrozenSample) -> Option<&'a str> {
    match target.experiment() {
        Some(experiment) => Some(&experiment.selection.node),
        None => w
            .view
            .documents
            .get(target.document())
            .map(|doc| doc.node.as_str()),
    }
}

/// The page is the frozen sample itself, not only the view or record that holds it.
pub(super) fn subject(l: Lang, w: &SolutionView, target: &FrozenSample) -> Subject {
    let sample = format!("{} {}", l.t("sample", "próbka"), target.sample());
    if let Some(experiment) = target.experiment() {
        let pin = &experiment.selection;
        let page = w.view.experiments.get(&pin.experiment).map(|current| {
            let rank = current
                .evaluation
                .views
                .get(&pin.view)
                .and_then(|view| view.ids.iter().position(|id| id == target.sample()));
            Page::Workspace(
                PageKind::Data,
                Location {
                    node: current.node.clone(),
                    experiment: Some(ExperimentFocus {
                        id: pin.experiment.clone(),
                        view: pin.view.clone(),
                        sample: rank.map(|_| target.sample().to_owned()),
                        rank,
                    }),
                    ..Default::default()
                },
            )
        });
        return Subject {
            title: format!("{sample} · {} · {}", pin.experiment, pin.view),
            project: project_of(w, target).map(str::to_owned),
            page,
        };
    }
    let key = target.document();
    let document = TreeTarget::Document(key.to_owned());
    Subject {
        title: format!("{sample} · {}", explorer::title(l, w, &document)),
        project: project_of(w, target).map(str::to_owned),
        page: w.view.documents.get(key).map(|doc| {
            Page::Workspace(
                PageKind::Data,
                Location {
                    node: doc.node.clone(),
                    document: Some(key.to_owned()),
                    sample: Some(target.sample().to_owned()),
                    ..Default::default()
                },
            )
        }),
    }
}

pub(super) fn check_place(l: Lang, task: &str, attempt: &str) -> String {
    format!(
        "{} · {} {task} · {} {attempt}",
        l.t("check database", "baza sprawdzeń"),
        l.t("task", "zadanie"),
        l.t("attempt", "próba")
    )
}
