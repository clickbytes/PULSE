//! What this load read and calculated, what was opened and what the stores record.
//! Only the review journal records times; everything else is shown in order, without one.
use super::*;
#[cfg(test)]
mod tests;
use super::decisions::{
    decision_word, endpoint_project, in_scope, journal, number, observation_line, role_word, utc,
};
use super::todo::{check_place, subject};
use experiment::{history::HistoryProjection, Experiment};
use pulse::command::{ExperimentFocus, Location};
use pulse::solution::relations::RelationshipIndex;
use pulse::verification::Task;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Tag {
    Read,
    Missing,
    Check,
    Note,
    Opened,
    Store,
    Journal,
}

impl Tag {
    fn title(self, l: Lang) -> &'static str {
        match self {
            Self::Read => l.t("read", "odczyt"),
            Self::Missing => l.t("missing", "brak"),
            Self::Check => l.t("check", "obliczenie"),
            Self::Note => l.t("note", "uwaga"),
            Self::Opened => l.t("opened", "otwarto"),
            Self::Store => l.t("check database", "baza sprawdzeń"),
            Self::Journal => l.t("review journal", "dziennik ocen"),
        }
    }
}

pub(super) struct Line {
    pub tag: Tag,
    pub text: String,
    pub source: String,
    pub revision: Option<String>,
    pub page: Option<Page>,
}

impl Line {
    fn new(tag: Tag, text: String, source: impl Into<String>) -> Self {
        Self {
            tag,
            text,
            source: source.into(),
            revision: None,
            page: None,
        }
    }

    fn at(mut self, revision: impl Into<String>) -> Self {
        self.revision = Some(revision.into());
        self
    }

    fn open(mut self, page: Option<Page>) -> Self {
        self.page = page;
        self
    }
}

pub(super) struct Sources<'a> {
    pub w: &'a SolutionView,
    pub graph: &'a RelationshipIndex,
    pub tasks: &'a [Task],
    /// The Back list of this session, oldest first, ending with the current place.
    pub visited: Vec<&'a Location>,
    pub scope: &'a BTreeSet<String>,
}

pub(super) fn collect(l: Lang, from: &Sources<'_>) -> Vec<Line> {
    let mut lines = Vec::new();
    reads(l, from, &mut lines);
    experiments(l, from, &mut lines);
    for problem in &from.w.view.problems {
        lines.push(Line::new(
            Tag::Missing,
            problem.clone(),
            l.t("this read", "ten odczyt"),
        ));
    }
    opened(l, from, &mut lines);
    store(l, from, &mut lines);
    recorded(l, from, &mut lines);
    lines
}

fn reads(l: Lang, from: &Sources<'_>, lines: &mut Vec<Line>) {
    let w = from.w;
    let m = &w.manifest;
    lines.push(
        Line::new(
            Tag::Read,
            format!(
                "{} {} / {}",
                l.t("Read the lab file", "Odczytano plik labu"),
                m.lab_id,
                m.solution_id
            ),
            "SHA-256",
        )
        .at(&w.receipt.manifest_hash),
    );
    let whole = from.scope.contains(&m.entry);
    for repo in &m.repositories {
        if !whole
            && !m
                .uses(&repo.id)
                .any(|(node, _)| from.scope.contains(&node.id))
        {
            continue;
        }
        if let Some(reason) = w.view.unavailable.get(&repo.id) {
            lines.push(Line::new(
                Tag::Missing,
                format!(
                    "{} {} · {reason}",
                    l.t("Not read:", "Nie odczytano:"),
                    repo.name
                ),
                repo.id.as_str(),
            ));
        } else if let Some(version) = w.receipt.versions.get(&repo.id) {
            lines.push(
                Line::new(
                    Tag::Read,
                    format!(
                        "{} {} · {:?} · {}: {}",
                        l.t("Read", "Odczytano"),
                        repo.name,
                        version.provider,
                        l.t("files", "pliki"),
                        version.files.len()
                    ),
                    repo.id.as_str(),
                )
                .at(&version.revision),
            );
        }
    }
}

fn experiments(l: Lang, from: &Sources<'_>, lines: &mut Vec<Line>) {
    let w = from.w;
    for reference in &w.manifest.experiments {
        if !from.scope.contains(&reference.node) {
            continue;
        }
        let problem = w.view.experiment_problems.get(&reference.id);
        match w.view.experiments.get(&reference.id) {
            Some(experiment) => evaluated(l, w, experiment, lines),
            None => lines.push(Line::new(
                Tag::Missing,
                format!(
                    "{} {} · {}",
                    l.t("Experiment not read:", "Nie odczytano eksperymentu:"),
                    reference.id,
                    problem.map_or_else(
                        || l.t("no reason recorded", "nie zapisano przyczyny"),
                        String::as_str
                    )
                ),
                reference.repo.as_str(),
            )),
        }
    }
}

fn evaluated(l: Lang, w: &SolutionView, experiment: &Experiment, lines: &mut Vec<Line>) {
    let file = |path: &str| {
        explorer::open_page(
            w,
            &TreeTarget::File(
                experiment.node.clone(),
                experiment.repo.clone(),
                path.to_owned(),
            ),
        )
    };
    let source = |path: &str| format!("{}/{path}", experiment.repo);
    let evaluation = &experiment.evaluation;
    for (artifact, detail) in [
        (&experiment.manifest, String::new()),
        (
            &experiment.dataset,
            format!(
                " · {}: {}",
                l.t("rows", "wiersze"),
                evaluation.samples.len()
            ),
        ),
    ] {
        lines.push(
            Line::new(
                Tag::Read,
                format!(
                    "{} {}{detail} · {}",
                    l.t("Read", "Odczytano"),
                    artifact.path,
                    experiment.id
                ),
                source(&artifact.path),
            )
            .at(&artifact.hash)
            .open(file(&artifact.path)),
        );
    }
    match &experiment.history {
        Some(HistoryProjection::Available(history)) => {
            let record = &history.provenance.history;
            lines.push(
                Line::new(
                    Tag::Read,
                    format!(
                        "{} {} · {}: {} · {}: {} · {}: {}",
                        l.t("Read", "Odczytano"),
                        record.path,
                        l.t("steps", "etapy"),
                        history.milestones.len(),
                        l.t("described runs", "opisane przebiegi"),
                        history.runs.len(),
                        l.t("links", "powiązania"),
                        history.relations.len()
                    ),
                    source(&record.path),
                )
                .at(&record.sha256)
                .open(file(&record.path)),
            );
            let runs: Vec<_> = history.runs.iter().map(|run| run.id.as_str()).collect();
            if !runs.is_empty() {
                lines.push(Line::new(
                    Tag::Note,
                    format!(
                        "{} {}. {}",
                        l.t("Described in the history:", "Opisane w historii:"),
                        runs.join(", "),
                        l.t("PULSE did not run them.", "PULSE ich nie uruchamiał.")
                    ),
                    source(&record.path),
                ));
            }
        }
        Some(HistoryProjection::Unavailable { reason }) => lines.push(Line::new(
            Tag::Missing,
            format!(
                "{} {} · {reason}",
                l.t("History not read:", "Nie odczytano historii:"),
                experiment.id
            ),
            experiment.repo.as_str(),
        )),
        None => {}
    }
    let unit = evaluation.method.unit();
    for (name, view) in &evaluation.views {
        let over = view.exceedances.len();
        let grid = view
            .coverage
            .grid_points_in_view
            .zip(view.coverage.grid_points_declared)
            .map_or_else(String::new, |(seen, declared)| {
                format!(
                    " · {}: {seen}/{declared}",
                    l.t("declared grid points", "punkty zadeklarowanej siatki")
                )
            });
        let page = Page::Workspace(
            PageKind::Data,
            Location {
                node: experiment.node.clone(),
                experiment: Some(ExperimentFocus {
                    id: experiment.id.clone(),
                    view: name.clone(),
                    ..Default::default()
                }),
                ..Default::default()
            },
        );
        lines.push(
            Line::new(
                Tag::Check,
                format!(
                    "{} {} · {name} · {}: {}{grid} · {}: {} · {}: {} {unit} · {}: {} {unit} · {}: {over} · {}: {}",
                    l.t("Calculated", "Policzono"),
                    experiment.id,
                    l.t("points", "punkty"),
                    view.ids.len(),
                    l.t("rule", "reguła"),
                    evaluation.method.id(),
                    l.t("limit", "granica"),
                    number(evaluation.threshold),
                    l.t("largest difference", "największa różnica"),
                    number(view.max_abs),
                    l.t("over the limit", "ponad granicą"),
                    l.t("within the limit", "w granicy"),
                    view.ids.len().saturating_sub(over),
                ),
                source(&experiment.dataset.path),
            )
            .at(&experiment.dataset.hash)
            .open(Some(page)),
        );
    }
}

fn opened(l: Lang, from: &Sources<'_>, lines: &mut Vec<Line>) {
    let mut last = None;
    for key in from.visited.iter().filter_map(|at| at.document.as_ref()) {
        if last == Some(key) {
            continue;
        }
        last = Some(key);
        let Some(doc) = from.w.view.documents.get(key) else {
            continue;
        };
        if !from.scope.contains(&doc.node) {
            continue;
        }
        let target = TreeTarget::Document(key.clone());
        let line = Line::new(
            Tag::Opened,
            explorer::title(l, from.w, &target),
            format!("{}/{}", doc.repo, doc.path),
        )
        .open(explorer::open_page(from.w, &target));
        lines.push(match from.w.receipt.versions.get(&doc.repo) {
            Some(version) => line.at(&version.revision),
            None => line,
        });
    }
}

fn store(l: Lang, from: &Sources<'_>, lines: &mut Vec<Line>) {
    for task in from.tasks {
        let subject = subject(l, from.w, &task.target);
        if !in_scope(from.scope, subject.project.as_deref()) {
            continue;
        }
        for attempt in &task.attempts {
            let mut add = |text: String| {
                lines.push(
                    Line::new(
                        Tag::Store,
                        format!("{} · {text}", subject.title),
                        check_place(l, &task.id, &attempt.id),
                    )
                    .open(subject.page.clone()),
                );
            };
            add(format!(
                "{}: {}",
                l.t("queued by", "zlecił(a)"),
                attempt.requested_by
            ));
            if let Some(observation) = &attempt.observation {
                add(format!(
                    "{}: {}",
                    l.t("check run", "wykonane sprawdzenie"),
                    observation_line(l, observation)
                ));
            }
            if let Some(finding) = &attempt.finding {
                add(format!(
                    "{}: {}",
                    l.t("finding proposed by", "ustalenie zaproponował(a)"),
                    finding.author
                ));
            }
            if let Some(assessment) = &attempt.assessment {
                add(format!(
                    "{} · {} · {}",
                    decision_word(l, assessment.decision),
                    assessment.reviewer,
                    assessment.reason
                ));
            }
        }
    }
}

fn recorded(l: Lang, from: &Sources<'_>, lines: &mut Vec<Line>) {
    for (claim, entry) in journal(from.graph) {
        let project = endpoint_project(from.w, &claim);
        if !in_scope(from.scope, project.as_deref()) {
            continue;
        }
        let target = TreeTarget::Document(claim.key.clone());
        lines.push(
            Line::new(
                Tag::Journal,
                format!(
                    "#{} · {} · {} · {} · {}",
                    entry.sequence,
                    utc(entry.occurred_at),
                    entry.reviewer,
                    role_word(l, entry.role),
                    entry.reason
                ),
                format!("{} · {}", entry.id, claim.key),
            )
            .at(&claim.revision)
            .open(explorer::open_page(from.w, &target)),
        );
    }
}

pub(super) fn show(b: &mut Board<'_>, ui: &mut Ui) {
    let l = b.l;
    let id = ui.make_persistent_id("log-shows-provenance");
    let mut provenance = ui.data(|data| data.get_temp::<bool>(id)).unwrap_or(false);
    ui.horizontal(|ui| {
        for (value, label) in [
            (false, l.t("Work log", "Przebieg pracy")),
            (true, l.t("Provenance", "Pochodzenie")),
        ] {
            widgets::reveal_focus(ui.selectable_value(&mut provenance, value, label));
        }
    });
    ui.data_mut(|data| data.insert_temp(id, provenance));
    if provenance {
        b.provenance(ui);
        return;
    }
    let (w, graph, nav) = (b.w, b.graph, b.nav);
    let tasks = b.tasks.map(|tasks| tasks.all());
    let lines = collect(
        l,
        &Sources {
            w,
            graph,
            tasks: tasks.unwrap_or_default(),
            visited: nav
                .history
                .iter()
                .chain(std::iter::once(&nav.current))
                .collect(),
            scope: &b.scope,
        },
    );
    ui.weak(l.t(
        "No time is shown unless one is recorded. Reading and calculating come first, then pages opened, then the check database, then the review journal. The check database records the order within a task, not between tasks.",
        "Czas widać tylko tam, gdzie go zapisano. Najpierw odczyty i obliczenia, potem otwarte strony, baza sprawdzeń i dziennik ocen. Baza sprawdzeń zapisuje kolejność w obrębie zadania, nie między zadaniami.",
    ));
    if tasks.is_none() {
        ui.weak(l.t(
            "No check database is open, so its actions are not listed.",
            "Nie otwarto bazy sprawdzeń, więc brakuje jej działań.",
        ));
    }
    let range = widgets::page(ui, l, "work-log", lines.len());
    for (index, line) in lines
        .into_iter()
        .enumerate()
        .take(range.end)
        .skip(range.start)
    {
        ui.push_id(index, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.weak(format!("[{}]", line.tag.title(l)));
                ui.label(&line.text);
            });
            ui.horizontal_wrapped(|ui| {
                ui.weak(&line.source);
                if let Some(revision) = &line.revision {
                    identifier(ui, l.t("Revision", "Wersja"), revision);
                }
                if let Some(page) = line.page {
                    b.utility_link(ui, Panel::Log, l.t("Open", "Otwórz"), page);
                }
            });
        });
    }
}
