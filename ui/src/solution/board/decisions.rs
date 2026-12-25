//! What was decided, by whom, why and where that is written down.
use super::todo::{check_place, subject};
use super::*;
use crate::solution::look;
mod handover;
mod review_journal;
#[cfg(test)]
pub(super) mod tests;
use pulse::solution::relations::RelationshipIndex;
use pulse::verification::{CheckResult, Decision, FrozenSample, Observation, Task};
use review_journal::journal_row;
pub(super) use review_journal::{
    circular_word, endpoint_project, journal, journal_loaded, no_journal, role_word, utc,
};

const LONG_REASON: usize = 400;

#[cfg(test)]
thread_local! {
    /// How many times this thread built the rows of the panel.
    pub(super) static BUILDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// One record with the place it is written in. To do rows share this shape.
pub(super) struct Row {
    pub key: String,
    pub title: String,
    pub status: String,
    pub who: Option<String>,
    pub date: Option<String>,
    pub concerns: Vec<String>,
    pub written: String,
    pub revision: Option<String>,
    pub reason: Option<String>,
    pub page: Option<Page>,
    pub check: Option<FrozenSample>,
}

pub(super) fn collect(
    l: Lang,
    w: &SolutionView,
    graph: &RelationshipIndex,
    tasks: &[Task],
    scope: &BTreeSet<String>,
) -> Vec<Row> {
    let mut rows: Vec<Row> = w
        .view
        .documents
        .iter()
        .filter(|(_, doc)| doc.kind == "decisions" && scope.contains(&doc.node))
        .map(|(key, doc)| {
            let mut row = document_row(l, w, key, doc);
            row.date = field(doc, "date");
            row.reason = written_reason(doc);
            row
        })
        .collect();
    for task in tasks {
        let subject = subject(l, w, &task.target);
        if !in_scope(scope, subject.project.as_deref()) {
            continue;
        }
        for attempt in &task.attempts {
            let Some(assessment) = &attempt.assessment else {
                continue;
            };
            let mut concerns = Vec::new();
            if let Some(observation) = &attempt.observation {
                concerns.push(observation_line(l, observation));
            }
            concerns.push(project_line(l, w, subject.project.as_deref()));
            rows.push(Row {
                key: assessment.id.clone(),
                title: format!(
                    "{} · {}",
                    l.t("Assessment of a check", "Ocena sprawdzenia"),
                    subject.title
                ),
                status: decision_word(l, assessment.decision).into(),
                who: Some(format!(
                    "{}: {}",
                    l.t("Reviewer", "Oceniający"),
                    assessment.reviewer
                )),
                date: None,
                concerns,
                written: check_place(l, &task.id, &attempt.id),
                revision: None,
                reason: Some(assessment.reason.clone()).filter(|r| !r.trim().is_empty()),
                page: subject.page.clone(),
                check: Some(task.target.clone()),
            });
        }
    }
    let entries = if journal_loaded(w, graph) {
        journal(graph)
    } else {
        Vec::new()
    };
    for (claim, entry) in entries {
        let project = endpoint_project(w, &claim);
        if !in_scope(scope, project.as_deref()) {
            continue;
        }
        rows.push(journal_row(l, w, &claim, &entry, project.as_deref()));
    }
    rows
}

pub(super) fn show(b: &mut Board<'_>, ui: &mut Ui) {
    // The stack reaches the edges of the panel; what stands in it brings its own inset.
    let gap = ui.spacing().item_spacing.y;
    ui.spacing_mut().item_spacing.y = 0.0;
    let (l, w, graph) = (b.l, b.w, b.graph);
    let tasks = b.tasks.map(|tasks| tasks.all());
    // The serial of the journal stands for the graph the rows were read from.
    let made = (
        problems::made(w, tasks, b.staleness, l),
        b.reads.1,
        b.scope.clone(),
    );
    let id = egui::Id::unique("decision-rows-kept");
    let built = review_queue::kept(ui, id, made, || {
        #[cfg(test)]
        BUILDS.with(|n| n.set(n.get() + 1));
        let tasks = tasks.unwrap_or_default();
        (
            collect(l, w, graph, tasks, &b.scope),
            todo::awaiting_judgement(w, tasks, &b.scope),
        )
    });
    let (rows, waiting) = (&built.0, built.1);
    if waiting > 0 {
        look::stack::words(ui, |ui| {
            ui.colored_label(
                theme::AMBER(),
                format!(
                    "{}: {waiting}. {}",
                    l.t(
                        "Proposals waiting for your judgement",
                        "Propozycje czekające na twoją ocenę"
                    ),
                    l.t("They are listed under To do.", "Są na liście Do zrobienia.")
                ),
            )
        });
    }
    // `.card` stands in from the edges of the stack.
    look::stack::words(ui, |ui| {
        ui.spacing_mut().item_spacing.y = gap;
        handover::show(b, ui);
    });
    if tasks.is_none() {
        look::stack::words(ui, |ui| {
            ui.weak(l.t(
                "No check database is open, so assessments of checks are not listed. Open one in the Checks panel.",
                "Nie otwarto bazy sprawdzeń, więc brakuje ocen sprawdzeń. Otwórz ją w panelu Sprawdzenia.",
            ))
        });
    }
    if rows.is_empty() {
        look::stack::words(ui, |ui| {
            ui.label(l.t(
                "No decision is written down in what was read here.",
                "W odczytanym materiale nie zapisano tu żadnej decyzji.",
            ))
        });
    }
    look::stack::words(ui, |ui| {
        if !journal_loaded(w, graph) {
            ui.weak(no_journal(l));
        } else {
            ui.weak(l.t(
                "From the review journal only entries in force with all their inputs are listed. Corrections and withdrawals are in the journal itself.",
                "Z dziennika ocen widać tylko obowiązujące wpisy z kompletem wejść. Korekty i wycofania są w samym dzienniku.",
            ));
        }
    });
    let range = look::stack::words(ui, |ui| widgets::page(ui, l, "decision-rows", rows.len()));
    for row in &rows[range] {
        // `.row.line` has no inset at its sides.
        look::stack::words(ui, |ui| {
            ui.spacing_mut().item_spacing.y = gap;
            draw(b, ui, Panel::Decisions, row, true)
        });
    }
}

pub(super) fn draw(b: &mut Board<'_>, ui: &mut Ui, panel: Panel, row: &Row, reason: bool) {
    ui.push_id(&row.key, |ui| {
        look::row::line(
            ui,
            |ui| {
                ui.vertical(|ui| written(b, ui, panel, row, reason));
            },
            |ui| {
                look::pill(ui, &row.status, look::Ink::Muted);
            },
        );
    });
}

fn written(b: &mut Board<'_>, ui: &mut Ui, panel: Panel, row: &Row, reason: bool) {
    let l = b.l;
    ui.strong(&row.title);
    if let Some(who) = &row.who {
        ui.label(who);
    }
    for line in &row.concerns {
        ui.label(line);
    }
    if reason {
        match &row.reason {
            Some(text) if text.chars().count() > LONG_REASON => {
                widgets::folding(l.t("Reason, as written", "Uzasadnienie, dosłownie"))
                    .show(ui, |ui| ui.label(text));
            }
            Some(text) => {
                ui.label(format!("{}: {text}", l.t("Reason", "Uzasadnienie")));
            }
            None => {
                ui.weak(l.t("No reason written down", "Nie zapisano uzasadnienia"));
            }
        }
        match &row.date {
            Some(date) => ui.weak(format!("{}: {date}", l.t("Date", "Data"))),
            None => ui.weak(l.t("No date written down", "Nie zapisano daty")),
        };
    }
    ui.weak(format!(
        "{}: {}",
        l.t("Written in", "Zapisane w"),
        row.written
    ));
    if let Some(revision) = &row.revision {
        identifier(ui, l.t("Revision", "Wersja"), revision);
    }
    source(b, ui, panel, row);
}

fn source(b: &mut Board<'_>, ui: &mut Ui, panel: Panel, row: &Row) {
    let l = b.l;
    if let Some(target) = &row.check {
        if pinned_matches(ui, b.w, target) {
            let words = l.t("Show pinned sample", "Pokaż przypiętą próbkę");
            if look::button(ui, words, look::ButtonStyle::Outline).clicked() {
                b.out = Some(crate::solution::pins::source(target));
                widgets::show_content(ui);
            }
            return;
        }
        ui.colored_label(
            theme::AMBER(),
            l.t(
                "Frozen inputs differ from this view",
                "Przypięte wejścia różnią się od bieżącego widoku",
            ),
        );
    }
    match &row.page {
        Some(page) => b.utility_link(ui, panel, l.t("Open source", "Otwórz źródło"), page.clone()),
        None => {
            ui.weak(l.t(
                "The source cannot be opened in this read",
                "W tym odczycie nie można otworzyć źródła",
            ));
        }
    }
}

/// The comparison rebuilds and hashes the inputs, so it runs once per load and target.
fn pinned_matches(ui: &Ui, w: &SolutionView, target: &FrozenSample) -> bool {
    let id = egui::Id::unique(("pinned-match", &w.receipt.session, target.hash()));
    if let Some(matches) = ui.data(|data| data.get_temp::<bool>(id)) {
        return matches;
    }
    let matches = target.matches_workspace(w);
    ui.data_mut(|data| data.insert_temp(id, matches));
    matches
}

pub(super) fn document_row(l: Lang, w: &SolutionView, key: &str, doc: &Document) -> Row {
    let target = TreeTarget::Document(key.to_owned());
    let title = field(doc, "title").unwrap_or_else(|| explorer::title(l, w, &target));
    let mut concerns = vec![project_line(l, w, Some(&doc.node))];
    let mentions: Vec<_> = doc
        .links
        .iter()
        .map(|(alias, mention)| match mention {
            Mention::Resolved { .. } => alias.clone(),
            Mention::Missing => format!("{alias} ({})", l.t("not found", "nie znaleziono")),
            Mention::Ambiguous { candidates } => {
                format!("{alias} ({candidates} {})", l.t("matches", "dopasowań"))
            }
        })
        .collect();
    if !mentions.is_empty() {
        concerns.push(format!(
            "{}: {}",
            l.t("Mentions", "Wymienia"),
            mentions.join(", ")
        ));
    }
    Row {
        key: key.to_owned(),
        title: format!("{} · {title}", doc.id),
        status: field(doc, "status")
            .unwrap_or_else(|| l.t("No status written down", "Nie zapisano stanu").into()),
        who: None,
        date: None,
        concerns,
        written: format!("{}/{}", doc.repo, doc.path),
        revision: w
            .receipt
            .versions
            .get(&doc.repo)
            .map(|version| version.revision.clone()),
        reason: None,
        page: explorer::open_page(w, &target),
        check: None,
    }
}

pub(super) fn field(doc: &Document, name: &str) -> Option<String> {
    let value = doc.fields.get(name)?.trim();
    let value = value
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .unwrap_or(value);
    Some(value.to_owned()).filter(|value| !value.is_empty())
}

fn written_reason(doc: &Document) -> Option<String> {
    field(doc, "reason").or_else(|| section(&doc.raw, "## Context"))
}

fn section(raw: &str, heading: &str) -> Option<String> {
    let mut lines = raw.lines().skip_while(|line| line.trim_end() != heading);
    lines.next()?;
    let mut body = lines
        .take_while(|line| !line.starts_with("## "))
        .collect::<Vec<_>>()
        .join("\n");
    while let Some(start) = body.find("<!--") {
        let end = body[start..]
            .find("-->")
            .map_or(body.len(), |end| start + end + 3);
        body.replace_range(start..end, "");
    }
    Some(body.trim().to_owned()).filter(|body| !body.is_empty())
}

/// A record whose project cannot be told stays listed in every scope.
pub(super) fn in_scope(scope: &BTreeSet<String>, project: Option<&str>) -> bool {
    project.is_none_or(|project| scope.contains(project))
}

pub(super) fn project_line(l: Lang, w: &SolutionView, project: Option<&str>) -> String {
    let name = project.map_or_else(
        || {
            l.t("not told by this read", "ten odczyt go nie podaje")
                .to_owned()
        },
        |id| {
            w.manifest
                .nodes
                .iter()
                .find(|node| node.id == id)
                .map_or_else(|| id.to_owned(), |node| node.name.clone())
        },
    );
    format!("{}: {name}", l.t("Project", "Projekt"))
}

pub(super) fn decision_word(l: Lang, decision: Decision) -> &'static str {
    match decision {
        Decision::Accept => l.t("Accepted", "Przyjęte"),
        Decision::Dismiss => l.t("Dismissed", "Odrzucone"),
    }
}

pub(super) fn observation_line(l: Lang, observation: &Observation) -> String {
    let (value, limit) = figures::observed(observation);
    let value = value.unwrap_or_else(|| l.t("no value", "brak wartości").into());
    let result = match observation.result {
        CheckResult::AboveThreshold => l.t("Over the limit", "Ponad granicą"),
        CheckResult::AtOrBelowThreshold => l.t("Within the limit", "W granicy"),
        CheckResult::Unavailable => l.t("Cannot be calculated", "Nie da się policzyć"),
    };
    format!("{result} · {value} · {} {limit}", l.t("limit", "granica"))
}
