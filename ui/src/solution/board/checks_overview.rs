//! One queue of checks: values PULSE recomputes from the pinned contracts, and the tasks of the
//! local check database. The two are counted apart because one value can appear in both.
use super::*;
use pulse::{
    command::{ExperimentFocus, Location},
    rules::Method,
    solution::experiment::Experiment,
    verification::{CheckResult, Decision, Task},
};
use std::collections::BTreeMap;
use wording::{draw, group_title, tally};

#[cfg(test)]
mod tests;
mod wording;

/// Declared in the order of the results queue.
#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum Status {
    Over,
    Waiting,
    #[default]
    Unavailable,
    NotRun,
    Within,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Stage {
    Queued,
    Ran,
    Proposed,
    Assessed {
        decision: Decision,
        reviewer: String,
    },
}

#[derive(Clone, Debug)]
pub(super) struct LocalTask {
    pub task: String,
    pub attempt: String,
    pub stage: Stage,
}

#[derive(Clone, Debug)]
pub(super) struct Limit {
    pub value: f64,
    pub unit: String,
    /// None for the signed upper limit of a measurement record.
    pub method: Option<Method>,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Row {
    /// Experiment ID or record key.
    pub group: String,
    pub node: String,
    pub claim: Option<(String, i64)>,
    pub record: Option<String>,
    /// None for a value recomputed from the files.
    pub local: Option<LocalTask>,
    pub status: Status,
    pub view: Option<String>,
    /// The task's sample, or the worst point of a recomputed view.
    pub sample: Option<String>,
    pub checked: usize,
    pub total: Option<usize>,
    pub over: usize,
    pub value: Option<f64>,
    pub limit: Option<Limit>,
    pub outdated: bool,
    pub open: Option<Page>,
    pub runs: Vec<(String, Page)>,
    pub origin: String,
    pub problem: Option<String>,
}

pub(super) fn collect(
    w: &SolutionView,
    tasks: Option<&[Task]>,
    scope: &BTreeSet<String>,
    outdated: &BTreeSet<String>,
) -> Vec<Row> {
    let mut rows = Vec::new();
    for reference in &w.manifest.experiments {
        if !scope.contains(&reference.node) {
            continue;
        }
        match w.view.experiments.get(&reference.id) {
            Some(experiment) => recomputed(experiment, &mut rows),
            None => rows.push(Row {
                group: reference.id.clone(),
                node: reference.node.clone(),
                problem: Some(
                    w.view
                        .experiment_problems
                        .get(&reference.id)
                        .cloned()
                        .unwrap_or_default(),
                ),
                ..Row::default()
            }),
        }
    }
    rows.extend(
        tasks
            .unwrap_or_default()
            .iter()
            .filter_map(|task| local(w, task, outdated.contains(task.target.hash())))
            .filter(|row| row.node.is_empty() || scope.contains(&row.node)),
    );
    rows
}

fn recomputed(exp: &Experiment, rows: &mut Vec<Row>) {
    let e = &exp.evaluation;
    let distance = |value: f64| match e.method {
        Method::ExpV1 => value.abs(),
        Method::BudgetV1 => value,
    };
    for (name, view) in &e.views {
        let worst = view
            .ids
            .iter()
            .enumerate()
            .filter_map(|(rank, id)| e.samples.get(id).map(|s| (rank, id, s.value)))
            .max_by(|a, b| distance(a.2).total_cmp(&distance(b.2)));
        let status = if !view.exceedances.is_empty() {
            Status::Over
        } else if worst.is_some() {
            Status::Within
        } else {
            Status::Unavailable
        };
        rows.push(Row {
            group: exp.id.clone(),
            node: exp.node.clone(),
            claim: Some((e.claim.alias.clone(), e.claim.revision)),
            status,
            view: Some(name.clone()),
            sample: worst.map(|(_, id, _)| id.clone()),
            checked: view.ids.len(),
            total: Some(
                view.coverage
                    .grid_points_declared
                    .unwrap_or(e.samples.len()),
            ),
            over: view.exceedances.len(),
            value: worst.map(|(_, _, value)| value),
            limit: Some(Limit {
                value: e.threshold,
                unit: short_unit(e.method.unit()),
                method: Some(e.method),
            }),
            open: worst.map(|(rank, id, _)| point_page(exp, name, id, Some(rank))),
            runs: runs(exp, name, None),
            origin: format!("{}/{}", exp.repo, exp.manifest.path),
            ..Row::default()
        });
    }
}

fn local(w: &SolutionView, task: &Task, outdated: bool) -> Option<Row> {
    let attempt = task.attempts.last()?;
    let target = &task.target;
    let observation = attempt.observation.as_ref();
    let result = observation.map(|o| o.result);
    let stage = match (observation, &attempt.finding, &attempt.assessment) {
        (None, ..) => Stage::Queued,
        (_, _, Some(assessment)) => Stage::Assessed {
            decision: assessment.decision,
            reviewer: assessment.reviewer.clone(),
        },
        (_, Some(_), None) => Stage::Proposed,
        _ => Stage::Ran,
    };
    let status = match result {
        None => Status::NotRun,
        Some(_) if stage == Stage::Proposed => Status::Waiting,
        Some(CheckResult::AboveThreshold) => Status::Over,
        Some(CheckResult::AtOrBelowThreshold) => Status::Within,
        Some(CheckResult::Unavailable) => Status::Unavailable,
    };
    let sample = target.sample();
    let mut row = Row {
        local: Some(LocalTask {
            task: task.id.clone(),
            attempt: attempt.id.clone(),
            stage,
        }),
        status,
        sample: Some(sample.into()),
        checked: usize::from(result.is_some_and(|r| r != CheckResult::Unavailable)),
        over: usize::from(result == Some(CheckResult::AboveThreshold)),
        value: observation.and_then(|o| o.value),
        limit: Some(Limit {
            value: target.threshold(),
            unit: short_unit(target.unit()),
            method: target.method(),
        }),
        outdated,
        ..Row::default()
    };
    if let Some(frozen) = target.experiment() {
        let pin = &frozen.selection;
        row.group = pin.experiment.clone();
        row.node = pin.node.clone();
        row.claim = Some((pin.claim.alias.clone(), pin.claim.revision));
        row.view = Some(pin.view.clone());
        row.total = Some(
            frozen
                .coverage
                .grid_points_declared
                .unwrap_or(frozen.coverage.samples),
        );
        row.origin = format!("{}/{}", pin.repo, frozen.manifest_input.path);
        if let Some(exp) = w
            .view
            .experiments
            .get(&pin.experiment)
            .filter(|_| !row.outdated)
        {
            let rank = exp
                .evaluation
                .views
                .get(&pin.view)
                .and_then(|view| view.ids.iter().position(|id| id == sample));
            row.open = Some(point_page(exp, &pin.view, sample, rank));
            row.runs = runs(exp, &pin.view, Some(sample));
        }
    } else if let Some(key) = target.document_key() {
        row.group = key.into();
        row.record = Some(key.into());
        if let Some(document) = w.view.documents.get(key) {
            row.node = document.node.clone();
            row.record = Some(document.id.clone());
            row.origin = format!("{}/{}", document.repo, document.path);
            if !row.outdated {
                row.total = document
                    .measurement
                    .as_ref()
                    .and_then(|series| w.view.series.get(series))
                    .map(|series| series.samples.len());
                row.open = Some(Page::Workspace(
                    PageKind::Data,
                    Location {
                        node: document.node.clone(),
                        document: Some(key.into()),
                        sample: Some(sample.into()),
                        ..Default::default()
                    },
                ));
            }
        }
    }
    Some(row)
}

fn short_unit(unit: &str) -> String {
    if unit == "percent" { "%" } else { unit }.into()
}

fn point_page(exp: &Experiment, view: &str, sample: &str, rank: Option<usize>) -> Page {
    Page::Workspace(
        PageKind::Data,
        Location {
            node: exp.node.clone(),
            experiment: Some(ExperimentFocus {
                id: exp.id.clone(),
                view: view.into(),
                sample: Some(sample.into()),
                rank,
            }),
            ..Default::default()
        },
    )
}

fn runs(exp: &Experiment, view: &str, sample: Option<&str>) -> Vec<(String, Page)> {
    lineage::experiment_runs(exp)
        .filter(|(run, _)| {
            run.view == view
                && sample.is_none_or(|id| run.sample.as_deref().is_none_or(|own| own == id))
        })
        .map(|(run, target)| {
            let page = Page::Run(workbench::ClaimKey::new(exp), target);
            (run.id.clone(), page)
        })
        .collect()
}

/// Hashes of the pinned targets that differ from what is open. `known` holds the answers already
/// given for this workspace, so each target is rebuilt once.
fn outdated(
    w: &SolutionView,
    tasks: &[Task],
    known: &mut BTreeMap<String, bool>,
) -> BTreeSet<String> {
    let mut hashes = BTreeSet::new();
    for task in tasks {
        let hash = task.target.hash();
        let differs = match known.get(hash) {
            Some(differs) => *differs,
            None => {
                let differs = !task.target.matches_workspace(w);
                known.insert(hash.to_owned(), differs);
                differs
            }
        };
        if differs {
            hashes.insert(hash.to_owned());
        }
    }
    hashes
}

#[derive(Clone, Default)]
struct Answers {
    workspace: (usize, String),
    known: BTreeMap<String, bool>,
}

fn rows(b: &Board<'_>, ui: &mut Ui) -> Vec<Row> {
    let w = b.w;
    let tasks = b.tasks.map(|tasks| tasks.all());
    // The address alone can be reused by a later read, so the content digests are part of the key.
    let mut digests = w.receipt.manifest_hash.clone();
    for version in w.receipt.versions.values() {
        digests.push_str(&version.revision);
    }
    let workspace = (std::ptr::from_ref(w) as usize, digests);
    let outdated = ui.data_mut(|data| {
        let answers = data.get_temp_mut_or_default::<Answers>(egui::Id::unique("checks-outdated"));
        if answers.workspace != workspace {
            *answers = Answers {
                workspace,
                known: BTreeMap::new(),
            };
        }
        outdated(w, tasks.unwrap_or_default(), &mut answers.known)
    });
    collect(w, tasks, &b.scope, &outdated)
}

pub(super) fn show_panel(b: &mut Board<'_>, ui: &mut Ui) {
    let rows = rows(b, ui);
    header(b, ui, &rows);
    let mut groups: Vec<(&str, Vec<&Row>)> = Vec::new();
    for row in &rows {
        match groups.iter_mut().find(|(group, _)| *group == row.group) {
            Some((_, members)) => members.push(row),
            None => groups.push((&row.group, vec![row])),
        }
    }
    let l = b.l;
    for (group, members) in &groups[widgets::page(ui, l, "check-groups", groups.len())] {
        let title = group_title(b, members[0]);
        ui.push_id(("check-group", group), |ui| {
            egui::CollapsingHeader::new(title)
                .default_open(true)
                .show(ui, |ui| {
                    let range = widgets::page(ui, l, ("check-rows", group), members.len());
                    for (index, row) in members[range].iter().enumerate() {
                        ui.push_id(index, |ui| draw(b, ui, row, Panel::Checks));
                    }
                });
        });
    }
    footer(b, ui);
}

pub(super) fn show_results(b: &mut Board<'_>, ui: &mut Ui) {
    let mut rows = rows(b, ui);
    header(b, ui, &rows);
    rows.sort_by_key(|row| row.status);
    let l = b.l;
    let range = widgets::page(ui, l, "check-results", rows.len());
    for (index, row) in rows[range].iter().enumerate() {
        ui.push_id(("check-result", index), |ui| {
            ui.strong(group_title(b, row));
            draw(b, ui, row, Panel::Results);
        });
    }
    footer(b, ui);
}

fn header(b: &mut Board<'_>, ui: &mut Ui, rows: &[Row]) {
    let l = b.l;
    ui.label(format!(
        "{}: {}",
        l.t("Recomputed from the files", "Przeliczone z plików"),
        tally(l, rows.iter().filter(|row| row.local.is_none()))
    ));
    if b.tasks.is_some() {
        ui.label(format!(
            "{}: {}",
            l.t("Local check database", "Lokalna baza sprawdzeń"),
            tally(l, rows.iter().filter(|row| row.local.is_some()))
        ));
    } else {
        ui.weak(l.t(
            "No local check database is open, so queued checks and decisions are not shown.",
            "Nie otwarto lokalnej bazy sprawdzeń, więc zlecone sprawdzenia i decyzje nie są widoczne.",
        ));
        let open = ui.button(l.t("Open local checks", "Otwórz lokalne sprawdzenia"));
        if widgets::reveal_focus(open).clicked() {
            b.open_checks = true;
        }
    }
    ui.colored_label(
        theme::AMBER(),
        l.t(
            "Within the limit at the points checked does not prove it holds everywhere.",
            "W granicy w sprawdzonych punktach nie znaczy, że wszędzie.",
        ),
    );
    if rows.is_empty() {
        ui.label(l.t(
            "No checks for the selected part of the lab.",
            "Brak sprawdzeń dla wybranej części laboratorium.",
        ));
    }
}

fn footer(b: &mut Board<'_>, ui: &mut Ui) {
    let l = b.l;
    if !b
        .w
        .manifest
        .experiments
        .iter()
        .any(|experiment| b.scope.contains(&experiment.node))
    {
        return;
    }
    egui::CollapsingHeader::new(l.t("Full experiment view", "Pełny widok eksperymentu"))
        .id_salt("checks-experiment-view")
        .show(ui, |ui| {
            b.experiments(ui);
        });
}
