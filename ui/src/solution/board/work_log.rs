//! What this load read and calculated, what was opened and what the stores record.
//! Only the review journal records times; everything else is shown in order, without one.
use super::*;
mod stores;
#[cfg(test)]
mod tests;
use super::decisions::{journal_loaded, no_journal};
use crate::solution::look;
use experiment::{history::HistoryProjection, Experiment};
use pulse::command::{ExperimentFocus, Location};
use pulse::rules::Method;
use pulse::solution::relations::RelationshipIndex;
use pulse::verification::Task;
use stores::{recorded, store};

#[cfg(test)]
thread_local! {
    /// How many times this thread built the lines of the log.
    pub(super) static BUILDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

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
            Self::Opened => l.t("record opened", "otwarto rekord"),
            Self::Store => l.t("check database", "baza sprawdzeń"),
            Self::Journal => l.t("review journal", "dziennik ocen"),
        }
    }
}

pub(super) struct Line {
    pub tag: Tag,
    pub text: String,
    /// The sentence of the row, where `text` holds more fields than a row says.
    pub short: Option<String>,
    pub source: String,
    pub revision: Option<String>,
    pub page: Option<Page>,
    /// What a file says happened; PULSE did not see it.
    pub declared: bool,
}

impl Line {
    fn new(tag: Tag, text: String, source: impl Into<String>) -> Self {
        Self {
            tag,
            text,
            short: None,
            source: source.into(),
            revision: None,
            page: None,
            declared: false,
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
            let mut read = Line::new(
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
            .open(file(&record.path));
            read.declared = !history.runs.is_empty();
            lines.push(read);
            let runs: Vec<_> = history.runs.iter().map(|run| run.id.as_str()).collect();
            if !runs.is_empty() {
                let note = Line::new(
                    Tag::Note,
                    format!(
                        "{} {}. {}",
                        l.t("Described in the history:", "Opisane w historii:"),
                        runs.join(", "),
                        l.t("PULSE did not run them.", "PULSE ich nie uruchamiał.")
                    ),
                    source(&record.path),
                );
                lines.push(Line {
                    declared: true,
                    ..note
                });
            }
        }
        Some(HistoryProjection::Unavailable { reason, .. }) => lines.push(Line::new(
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
    // The stored figure is the largest magnitude; for a budget that can be a value under it.
    let largest = match evaluation.method {
        Method::ExpV1 => l.t("largest difference", "największa różnica"),
        Method::BudgetV1 => l.t(
            "largest gap to budget, over or under",
            "największa odległość od budżetu, w górę lub w dół",
        ),
    };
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
        let (most, limit) = figures::pair(view.max_abs, evaluation.threshold);
        let mut check =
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
                    limit,
                    largest,
                    most,
                    l.t("over the limit", "ponad granicą"),
                    l.t("within the limit", "w granicy"),
                    view.ids.len().saturating_sub(over),
                ),
                source(&experiment.dataset.path),
            )
            .at(&experiment.dataset.hash)
            .open(Some(page));
        check.short = super::checks_overview::view_sentence(l, experiment, name);
        lines.push(check);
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

pub(super) fn show(b: &mut Board<'_>, ui: &mut Ui) {
    // The stack reaches the edges of the panel; what stands in it brings its own inset.
    let gap = ui.spacing().item_spacing.y;
    ui.spacing_mut().item_spacing.y = 0.0;
    let l = b.l;
    let (w, graph, nav) = (b.w, b.graph, b.nav);
    let tasks = b.tasks.map(|tasks| tasks.all());
    let visited = || nav.history.iter().chain(std::iter::once(&nav.current));
    // The serial of the journal stands for the graph, the keys for what was opened.
    let made = (
        problems::made(w, tasks, b.staleness, l),
        b.reads.1,
        b.scope.clone(),
        visited()
            .filter_map(|at| at.document.clone())
            .collect::<Vec<String>>(),
    );
    let id = egui::Id::unique("log-lines-kept");
    let lines = review_queue::kept(ui, id, made, || {
        #[cfg(test)]
        BUILDS.with(|n| n.set(n.get() + 1));
        collect(
            l,
            &Sources {
                w,
                graph,
                tasks: tasks.unwrap_or_default(),
                visited: visited().collect(),
                scope: &b.scope,
            },
        )
    });
    // What was read and calculated stands first; what is missing is never pushed down.
    let mut order: Vec<usize> = (0..lines.len()).collect();
    order.sort_by_key(|&index| match (lines[index].tag, &lines[index].page) {
        (Tag::Missing, _) => 0,
        (Tag::Read, Some(_)) => 1,
        (Tag::Check, _) => 2,
        _ => 3,
    });
    let range = look::stack::words(ui, |ui| widgets::page(ui, l, "work-log", order.len()));
    for &index in &order[range] {
        ui.push_id(index, |ui| {
            look::stack::words(ui, |ui| {
                // A long line wraps; its rows keep their gap.
                ui.spacing_mut().item_spacing.y = gap;
                entry(b, ui, &lines[index]);
            });
            look::hairline(ui);
        });
    }
    if tasks.is_none() {
        look::stack::words(ui, |ui| {
            ui.weak(l.t(
                "No check database is open, so its actions are not listed.",
                "Nie otwarto bazy sprawdzeń, więc brakuje jej działań.",
            ))
        });
    }
    if !journal_loaded(w, graph) {
        look::stack::words(ui, |ui| ui.weak(no_journal(l)));
    }
    look::stack::words(ui, |ui| {
        ui.weak(l.t(
            "No time is shown unless one is recorded. What is missing stands first, then the experiment files read, then the calculations, then the rest: the lab file, folders and notes, records opened, the check database and the review journal. The check database records the order within a task, not between tasks.",
            "Czas widać tylko tam, gdzie go zapisano. Najpierw to, czego brakuje, potem odczytane pliki eksperymentów, potem obliczenia, a dalej reszta: plik labu, foldery i uwagi, otwarte rekordy, baza sprawdzeń i dziennik ocen. Baza sprawdzeń zapisuje kolejność w obrębie zadania, nie między zadaniami.",
        ))
    });
    look::stack::words(ui, |ui| {
        ui.spacing_mut().item_spacing.y = gap;
        sources(b, ui, &lines);
    });
}

/// Where each line comes from, with its whole revision to copy, and the identity of this read.
fn sources(b: &mut Board<'_>, ui: &mut Ui, lines: &[Line]) {
    let l = b.l;
    // An id of its own, so the fold stays open while the list grows.
    let slot = egui::Id::unique("log-sources-open");
    let mut open = ui.data(|data| data.get_temp::<bool>(slot).unwrap_or_default());
    let title = l.t(
        "Session, checksums and files",
        "Sesja, sumy kontrolne i pliki",
    );
    if widgets::reveal_focus(ui.selectable_label(open, title)).clicked() {
        open = !open;
        ui.data_mut(|data| data.insert_temp(slot, open));
    }
    if !open {
        return;
    }
    let range = widgets::page(ui, l, "log-sources", lines.len());
    for (index, line) in lines.iter().enumerate().take(range.end).skip(range.start) {
        ui.push_id(("source", index), |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(&line.text);
                ui.weak(&line.source);
                if let Some(revision) = &line.revision {
                    ui.weak(l.t("Revision", "Wersja"));
                    let short: String = revision.chars().take(18).collect();
                    crate::widgets::copy_identifier(ui, short, revision);
                }
            });
        });
    }
    b.provenance(ui);
}

/// One thing that happened: what kind, what it says, where from and its fingerprint.
fn entry(b: &mut Board<'_>, ui: &mut Ui, line: &Line) {
    let l = b.l;
    ui.horizontal_wrapped(|ui| {
        let tag = egui::RichText::new(format!("[{}]", line.tag.title(l)));
        let font = crate::solution::look::record_font(11.0);
        ui.label(tag.font(font).color(theme::TEXT_3()));
        let from = match &line.revision {
            Some(revision) => format!("{}\n{}: {revision}", line.source, l.t("Revision", "Wersja")),
            None => line.source.clone(),
        };
        let shown = line.short.as_deref().unwrap_or(&line.text);
        // What the sentence leaves out is read on hover and in the fold below.
        let from = match &line.short {
            Some(_) => format!("{}\n{from}", line.text),
            None => from,
        };
        match &line.page {
            Some(page) => {
                let response = widgets::reveal_focus(ui.link(shown)).on_hover_text(from);
                b.utility_follow(response, Panel::Log, page.clone());
            }
            None => {
                ui.label(shown).on_hover_text(from);
            }
        }
        if line.declared {
            let words = l.t("only described", "tylko opisane");
            crate::solution::look::origin(ui, crate::solution::look::Origin::Declared, words);
        }
    });
}
