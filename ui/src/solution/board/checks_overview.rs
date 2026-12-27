//! One queue of checks: values PULSE recomputes from the pinned contracts, and the tasks of the
//! local check database. The two are counted apart because one value can appear in both.
use super::*;
use crate::solution::look::{
    check_item::{check_item, CheckItem},
    sign::Sign,
    Ink,
};
use pulse::{
    command::{ExperimentFocus, Location},
    rules::Method,
    solution::{
        experiment::Experiment,
        staleness::{Freshness, Staleness},
    },
    verification::{CheckResult, Decision, Task},
};
use wording::{body, branch, draw, group_title, line_label, subject_title, tally, worst};

mod results;
#[cfg(test)]
mod tests;
mod wording;

/// What the check answered; a proposed finding does not change it.
#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum Status {
    Over,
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
    /// Points of the declared grid.
    pub total: Option<usize>,
    /// Rows of the data file, kept only where no grid is declared.
    pub file_points: Option<usize>,
    pub over: usize,
    pub value: Option<f64>,
    pub limit: Option<Limit>,
    pub outdated: bool,
    pub open: Option<Page>,
    pub runs: Vec<(String, Page)>,
    pub origin: String,
    pub problem: Option<String>,
}

impl Row {
    /// A finding is proposed and nobody has assessed it. The result stands beside it.
    pub(super) fn waiting(&self) -> bool {
        self.local
            .as_ref()
            .is_some_and(|local| local.stage == Stage::Proposed)
    }

    /// The same however the queue is sorted, so that focus stays on the row.
    fn id(&self, panel: Panel) -> egui::Id {
        let task = self.local.as_ref().map(|local| &local.task);
        egui::Id::unique(("check-row", panel as u8, &self.group, &self.view, task))
    }
}

fn row_scope(ui: &mut Ui, panel: Panel, row: &Row, draw: impl FnOnce(&mut Ui)) {
    ui.scope_builder(egui::UiBuilder::new().scope_id(row.id(panel)), draw);
}

pub(super) fn collect(
    w: &SolutionView,
    tasks: Option<&[Task]>,
    scope: &BTreeSet<String>,
    staleness: Option<&Staleness>,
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
            .filter_map(|task| local(w, task, out_of_date(task, staleness)))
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
            total: view.coverage.grid_points_declared,
            file_points: view
                .coverage
                .grid_points_declared
                .is_none()
                .then_some(e.samples.len()),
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
        row.total = frozen.coverage.grid_points_declared;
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
            row.file_points = row.total.is_none().then_some(exp.evaluation.samples.len());
        }
    } else if let Some(key) = target.document_key() {
        row.group = key.into();
        row.record = Some(key.into());
        if let Some(document) = w.view.documents.get(key) {
            row.node = document.node.clone();
            row.record = Some(document.id.clone());
            row.origin = format!("{}/{}", document.repo, document.path);
            if !row.outdated {
                row.file_points = document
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

/// The attention projection lists the checks whose inputs are not as recorded; a check it
/// does not list is current.
fn out_of_date(task: &Task, staleness: Option<&Staleness>) -> bool {
    staleness.is_some_and(|staleness| {
        staleness
            .for_task(&task.id)
            .any(|affected| affected.freshness > Freshness::SameBytes)
    })
}

/// The checks over their limit that still answer for the current files.
pub(super) fn over_now(rows: &[Row]) -> usize {
    rows.iter()
        .filter(|row| !row.outdated && row.status == Status::Over)
        .count()
}

/// "2 within the limit, 1 over", then what was not done, cannot be calculated or is out of date.
/// An out-of-date check answers for other inputs, so it is counted only as that.
pub(super) fn counted_words(l: Lang, rows: &[Row]) -> String {
    let count = |status| {
        rows.iter()
            .filter(|row| !row.outdated && row.status == status)
            .count()
    };
    let mut words = format!(
        "{} {}, {} {}",
        count(Status::Within),
        l.t("within the limit", "w granicach"),
        count(Status::Over),
        l.t("over", "ponad")
    );
    let outdated = rows.iter().filter(|row| row.outdated).count();
    for (number, what) in [
        (count(Status::NotRun), l.t("not done", "niewykonane")),
        (
            count(Status::Unavailable),
            l.t("cannot be calculated", "nie da się obliczyć"),
        ),
        (outdated, l.t("out of date", "nieaktualne")),
    ] {
        if number > 0 {
            words = format!("{words}, {number} {what}");
        }
    }
    words
}

fn rows(b: &Board<'_>) -> Vec<Row> {
    let tasks = b.tasks.map(|tasks| tasks.all());
    collect(b.w, tasks, &b.scope, b.staleness)
}

pub(super) fn show_panel(b: &mut Board<'_>, ui: &mut Ui) {
    // The heads of the panes and the lines of the tree touch each other, as in the mockup.
    ui.spacing_mut().item_spacing.y = 0.0;
    let l = b.l;
    let rows = rows(b);
    let mut groups: Vec<(&str, &str, Vec<&Row>)> = Vec::new();
    for row in &rows {
        match groups
            .iter_mut()
            .find(|(node, group, _)| *node == row.node && *group == row.group)
        {
            Some((.., members)) => members.push(row),
            None => groups.push((&row.node, &row.group, vec![row])),
        }
    }
    // The groups of one project stand together, the projects in the order they came.
    let mut nodes: Vec<&str> = Vec::new();
    for (node, ..) in &groups {
        if !nodes.contains(node) {
            nodes.push(*node);
        }
    }
    groups.sort_by_key(|(node, ..)| nodes.iter().position(|known| known == node));
    let declared = declared_lines(b, &rows);
    let title = l.t("Results", "Wyniki");
    crate::solution::look::view_pane::show(ui, "checks-all", title, None, true, |ui| {
        header(b, ui, &rows);
        let chosen = ui.make_persistent_id((Panel::Checks as u8, "chosen-check"));
        let range = beside(ui, |ui| widgets::page(ui, l, "check-groups", groups.len()));
        let mut project = None;
        let mut open = true;
        for (node, group, members) in &groups[range] {
            // A check whose project is not known stands without the line of a project.
            let level = usize::from(!node.is_empty());
            if project != Some(*node) {
                project = Some(*node);
                open = node.is_empty() || {
                    let name = b.title(node);
                    let label = format!("{} {name}", l.t("Project", "Projekt"));
                    let under: Vec<&Row> = rows.iter().filter(|row| row.node == *node).collect();
                    branch(ui, ("project", *node), 0, worst(&under), &name, &label)
                };
            }
            if !open {
                continue;
            }
            let (name, label) = (subject_title(l, members[0]), group_title(b, members[0]));
            let sign = worst(members);
            if !branch(ui, ("group", *node, *group), level, sign, &name, &label) {
                continue;
            }
            let range = beside(ui, |ui| {
                widgets::page(ui, l, ("check-rows", group), members.len())
            });
            for row in &members[range] {
                row_scope(ui, Panel::Checks, row, |ui| {
                    draw(b, ui, row, Panel::Checks, level + 1, chosen)
                });
            }
            for (index, line) in declared.iter().enumerate() {
                if line.node == *node && line.experiment == *group {
                    declared_line(b, ui, line, index, Panel::Checks, level + 1, &line.name);
                }
            }
        }
        inset(ui, |ui| footer(b, ui));
        if b.tasks.is_none() {
            inset(ui, |ui| database_note(b, ui));
        }
    });
}

/// `.panel-body > .stack` and `.view-pane-body`: sentences stand in from the edges, 6 px between
/// two of them.
fn inset<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    crate::solution::look::stack::words(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        add(ui)
    })
}

/// For a pager between two lines of the tree: inset at the sides only, so that it takes no height
/// while there is one page.
fn beside<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(12, 0))
        .show(ui, add)
        .inner
}

/// The check of one view in one sentence, with the result as the Checks panel words it.
pub(super) fn view_sentence(l: Lang, experiment: &Experiment, view: &str) -> Option<String> {
    let mut rows = Vec::new();
    recomputed(experiment, &mut rows);
    let row = rows
        .into_iter()
        .find(|row| row.view.as_deref() == Some(view))?;
    Some(format!(
        "{} {} · {} {view}: {}",
        l.t("Checked", "Sprawdzono"),
        experiment.id,
        l.t("view", "widok"),
        row.result(l)
    ))
}

pub(super) fn show_results(b: &mut Board<'_>, ui: &mut Ui) {
    results::show(b, ui);
}

fn header(b: &mut Board<'_>, ui: &mut Ui, rows: &[Row]) {
    let l = b.l;
    inset(ui, |ui| {
        ui.label(totals_words(b, rows));
    });
    check_again(b, ui, rows);
    inset(ui, |ui| {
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
    });
}

/// The out-of-date rows of this panel, and how many of the lab's the status bar counts besides.
fn check_again(b: &mut Board<'_>, ui: &mut Ui, rows: &[Row]) {
    let old: Vec<String> = rows
        .iter()
        .filter(|row| row.outdated)
        .filter_map(|row| row.local.as_ref().map(|local| local.task.clone()))
        .collect();
    let entry = b.w.manifest.scope(&b.w.manifest.entry);
    let tasks = b.tasks.map(|tasks| tasks.all());
    let elsewhere = collect(b.w, tasks, &entry, b.staleness)
        .iter()
        .filter(|row| row.outdated)
        .count()
        .saturating_sub(old.len());
    old_results::check_again(b, ui, &old, elsewhere);
}

/// One line of counts: the files, the local database, then what was never run.
fn totals_words(b: &Board<'_>, rows: &[Row]) -> String {
    let l = b.l;
    // The status bar counts the whole lab; this line says which part it counts.
    let mut words = format!(
        "{} · {}: {}",
        b.title(&b.scope_node),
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
    if let Some(declared) = only_declared(b, rows) {
        words.push_str(" · ");
        words.push_str(&declared);
    }
    words
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Kind {
    Older,
    NotRun,
    Run,
}

/// Something the history file names that PULSE has no check of.
struct Declared {
    node: String,
    experiment: String,
    kind: Kind,
    name: String,
    /// The state in the words of a check; `detail` adds why.
    word: &'static str,
    detail: String,
    sign: (Sign, Ink),
    page: Option<Page>,
}

fn declared_lines(b: &Board<'_>, rows: &[Row]) -> Vec<Declared> {
    let l = b.l;
    let mut lines = Vec::new();
    for experiment in b.w.view.experiments.values() {
        if !b.scope.contains(&experiment.node) {
            continue;
        }
        let claim = &experiment.evaluation.claim;
        let line = |kind, name, word, detail, sign, page| Declared {
            node: experiment.node.clone(),
            experiment: experiment.id.clone(),
            kind,
            name,
            word,
            detail,
            sign,
            page,
        };
        let record = super::claim_compare::declared(experiment);
        // Only the current rule file holds a limit, so an older version has none to compare with.
        for older in record.into_iter().flat_map(|r| r.revision_history.iter()) {
            let saved = rows.iter().any(|row| {
                row.group == experiment.id
                    && row
                        .claim
                        .as_ref()
                        .is_some_and(|(_, revision)| *revision == older.revision)
            });
            if older.revision >= claim.revision || saved {
                continue;
            }
            lines.push(line(
                Kind::Older,
                format!(
                    "{} {}, {} {}",
                    l.t("claim", "teza"),
                    claim.alias,
                    l.t("version", "wersja"),
                    older.revision
                ),
                Status::Unavailable.word(l),
                l.t(
                    "Cannot be calculated: no limit written for this version",
                    "Nie da się policzyć: dla tej wersji nie zapisano granicy",
                )
                .into(),
                Status::Unavailable.sign(),
                None,
            ));
        }
        if let Some(record) = record {
            let target = format!("{}@{}", record.claim, claim.revision);
            for relation in record
                .relations
                .iter()
                .filter(|r| r.role == "tests" && r.source == target)
            {
                let written = b.w.view.documents.values().any(|document| {
                    document.node == experiment.node && document.id == relation.target
                });
                if written {
                    continue;
                }
                lines.push(line(
                    Kind::NotRun,
                    format!(
                        "{} · {} {}",
                        relation.target,
                        l.t("tested by claim", "sprawdza ją teza"),
                        claim.alias
                    ),
                    Status::NotRun.word(l),
                    Status::NotRun.word(l).into(),
                    Status::NotRun.sign(),
                    None,
                ));
            }
        }
        for (run, target) in lineage::experiment_runs(experiment) {
            lines.push(line(
                Kind::Run,
                format!(
                    "{} {} · {} {}",
                    l.t("Run", "Przebieg"),
                    run.id,
                    l.t("view", "widok"),
                    run.view
                ),
                l.t("only described", "tylko opisane"),
                l.t("only described", "tylko opisane").into(),
                (Sign::Declared, Ink::Muted),
                Some(Page::Run(workbench::ClaimKey::new(experiment), target)),
            ));
        }
    }
    lines
}

fn declared_line(
    b: &mut Board<'_>,
    ui: &mut Ui,
    line: &Declared,
    index: usize,
    panel: Panel,
    level: usize,
    name: &str,
) {
    let label = format!("{name} · {}", line.detail);
    // The tree is narrow: the name stands whole, and why is read on hover.
    let tree = panel == Panel::Checks;
    let detail = if tree { line.word } else { &line.detail };
    let item = CheckItem {
        level,
        open: None,
        sign: Some(line.sign),
        name,
        kind: "",
        detail,
        label: &label,
        selected: false,
        acts: line.page.is_some(),
        wrap: tree,
    };
    let id = egui::Id::unique(("declared-check", panel as u8, index));
    let scope = egui::UiBuilder::new().scope_id(id);
    let mut response = ui.scope_builder(scope, |ui| check_item(ui, &item)).inner;
    if detail != line.detail {
        response = response.on_hover_text(label.as_str());
    }
    if let Some(page) = line.page.as_ref().filter(|_| response.clicked()) {
        b.page_out = Some((page.clone(), response.id));
        b.page_panel = Some(panel);
    }
}

/// What the history file only says was run, what it says a claim tests without a record, and the
/// versions it names that have no limit. None is a check PULSE made, so they are counted apart.
fn only_declared(b: &Board<'_>, rows: &[Row]) -> Option<String> {
    let l = b.l;
    let lines = declared_lines(b, rows);
    let count = |kind| lines.iter().filter(|line| line.kind == kind).count();
    let (runs, not_run, older) = (count(Kind::Run), count(Kind::NotRun), count(Kind::Older));
    let mut words = Vec::new();
    if runs + not_run > 0 {
        words.push(format!(
            "{}: {runs} · {}: {not_run}",
            l.t(
                "Only described runs, not run by PULSE",
                "Przebiegi tylko opisane, nieuruchomione przez PULSE"
            ),
            l.t(
                "Hypotheses a claim tests, with no record",
                "Hipotezy sprawdzane przez tezy, bez zapisu"
            )
        ));
    }
    if older > 0 {
        words.push(format!(
            "{}: {older}",
            l.t(
                "Older versions with no limit written, cannot be calculated",
                "Starsze wersje bez zapisanej granicy, nie da się policzyć"
            )
        ));
    }
    (!words.is_empty()).then(|| words.join(" · "))
}

fn database_note(b: &mut Board<'_>, ui: &mut Ui) {
    if b.tasks.is_some() {
        return;
    }
    let l = b.l;
    ui.weak(l.t(
        "No local check database is open, so queued checks and decisions are not shown.",
        "Nie otwarto lokalnej bazy sprawdzeń, więc zlecone sprawdzenia i decyzje nie są widoczne.",
    ));
    let open = ui.button(l.t("Open local checks", "Otwórz lokalne sprawdzenia"));
    if widgets::reveal_focus(open).clicked() {
        b.open_checks = true;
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
    widgets::folding(l.t("Full experiment view", "Pełny widok eksperymentu"))
        .id_salt("checks-experiment-view")
        .show(ui, |ui| {
            b.experiments(ui);
        });
}
