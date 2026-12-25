//! What was decided, by whom, why and where that is written down.
use super::todo::{check_place, subject};
use super::*;
#[cfg(test)]
pub(super) mod tests;
use pulse::solution::evidence::RecordedAssessment;
use pulse::solution::relations::{
    Direction, Endpoint, EntityKind, EvidenceRole, Origin, RelationKind, RelationshipIndex,
};
use pulse::verification::{CheckResult, Decision, FrozenSample, Observation, Task};

const LONG_REASON: usize = 400;

/// One record with the place it is written in. To do rows share this shape.
pub(super) struct Row<'t> {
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
    pub check: Option<&'t FrozenSample>,
}

pub(super) fn collect<'t>(
    l: Lang,
    w: &SolutionView,
    graph: &RelationshipIndex,
    tasks: &'t [Task],
    scope: &BTreeSet<String>,
) -> Vec<Row<'t>> {
    let mut rows: Vec<Row<'t>> = w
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
                check: Some(&task.target),
            });
        }
    }
    for (claim, entry) in journal(graph) {
        let project = endpoint_project(w, &claim);
        if !in_scope(scope, project.as_deref()) {
            continue;
        }
        rows.push(journal_row(l, w, &claim, &entry, project.as_deref()));
    }
    rows
}

pub(super) fn show(b: &mut Board<'_>, ui: &mut Ui) {
    let (l, w, graph) = (b.l, b.w, b.graph);
    let tasks = b.tasks.map(|tasks| tasks.all());
    let rows = collect(l, w, graph, tasks.unwrap_or_default(), &b.scope);
    let waiting = todo::collect(l, w, tasks.unwrap_or_default(), &b.scope)
        .iter()
        .filter(|item| item.group == todo::Group::Yours && item.row.check.is_some())
        .count();
    if waiting > 0 {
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
        );
    }
    if tasks.is_none() {
        ui.weak(l.t(
            "No check database is open, so assessments of checks are not listed. Open one in the Checks panel.",
            "Nie otwarto bazy sprawdzeń, więc brakuje ocen sprawdzeń. Otwórz ją w panelu Sprawdzenia.",
        ));
    }
    if rows.is_empty() {
        ui.label(l.t(
            "No decision is written down in what was read here.",
            "W odczytanym materiale nie zapisano tu żadnej decyzji.",
        ));
    } else {
        ui.weak(l.t(
            "From the review journal only entries in force with all their inputs are listed. Corrections and withdrawals are in the journal itself.",
            "Z dziennika ocen widać tylko obowiązujące wpisy z kompletem wejść. Korekty i wycofania są w samym dzienniku.",
        ));
    }
    let range = widgets::page(ui, l, "decision-rows", rows.len());
    for row in &rows[range] {
        draw(b, ui, Panel::Decisions, row, true);
    }
}

pub(super) fn draw(b: &mut Board<'_>, ui: &mut Ui, panel: Panel, row: &Row<'_>, reason: bool) {
    let l = b.l;
    ui.push_id(&row.key, |ui| {
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            ui.strong(&row.title);
            ui.label(&row.status);
        });
        if let Some(who) = &row.who {
            ui.label(who);
        }
        for line in &row.concerns {
            ui.label(line);
        }
        if reason {
            match &row.reason {
                Some(text) if text.chars().count() > LONG_REASON => {
                    ui.collapsing(l.t("Reason, as written", "Uzasadnienie, dosłownie"), |ui| {
                        ui.label(text)
                    });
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
    });
}

fn source(b: &mut Board<'_>, ui: &mut Ui, panel: Panel, row: &Row<'_>) {
    let l = b.l;
    if let Some(target) = row.check {
        if pinned_matches(ui, b.w, target) {
            let button = ui.button(l.t("Show pinned sample", "Pokaż przypiętą próbkę"));
            if widgets::reveal_focus(button).clicked() {
                b.out = Some(crate::solution::pins::source(target));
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

pub(super) fn document_row(l: Lang, w: &SolutionView, key: &str, doc: &Document) -> Row<'static> {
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
    let unit = &observation.unit;
    let value = observation
        .value
        .map_or_else(|| l.t("no value", "brak wartości").into(), number);
    let result = match observation.result {
        CheckResult::AboveThreshold => l.t("Over the limit", "Ponad granicą"),
        CheckResult::AtOrBelowThreshold => l.t("Within the limit", "W granicy"),
        CheckResult::Unavailable => l.t("Cannot be calculated", "Nie da się policzyć"),
    };
    format!(
        "{result} · {value} {unit} · {} {} {unit}",
        l.t("limit", "granica"),
        number(observation.threshold)
    )
}

/// Six decimals without trailing zeros. A value too small for that keeps its exponent form.
pub(super) fn number(value: f64) -> String {
    if value != 0. && value.abs() < 1e-6 {
        return format!("{value:e}");
    }
    let text = format!("{value:.6}");
    if text.contains('.') {
        text.trim_end_matches('0').trim_end_matches('.').to_owned()
    } else {
        text
    }
}

/// Assessments the graph holds, once each, in the journal's recorded sequence.
pub(super) fn journal(
    graph: &RelationshipIndex,
) -> Vec<(Endpoint, std::sync::Arc<RecordedAssessment>)> {
    let mut entries = std::collections::BTreeMap::new();
    for node in graph.nodes() {
        let Some(summary) = graph.neighbors(node, None, 0, 0) else {
            continue;
        };
        let categories = summary.categories.iter().map(|page| page.category);
        for category in categories.filter(|category| {
            category.direction == Direction::Incoming
                && matches!(
                    category.kind,
                    RelationKind::Evidence(_) | RelationKind::CircularEvidence(_)
                )
        }) {
            let mut offset = 0;
            while let Some(page) = graph.neighbors(
                node,
                Some(category),
                offset,
                RelationshipIndex::MAX_ROWS_PER_CATEGORY,
            ) {
                let Some(found) = page
                    .categories
                    .into_iter()
                    .find(|page| page.category == category)
                    .filter(|page| !page.rows.is_empty())
                else {
                    break;
                };
                offset += found.rows.len();
                for edge in found.rows {
                    if let Origin::Journal { entry } = &edge.origin {
                        entries
                            .entry((entry.sequence, entry.id.clone()))
                            .or_insert_with(|| (edge.target.clone(), entry.clone()));
                    }
                }
            }
        }
    }
    entries.into_values().collect()
}

pub(super) fn endpoint_project(w: &SolutionView, endpoint: &Endpoint) -> Option<String> {
    match endpoint.kind {
        EntityKind::Document => w
            .view
            .documents
            .get(&endpoint.key)
            .map(|doc| doc.node.clone()),
        EntityKind::Study => endpoint.key.rsplit('/').next().map(str::to_owned),
        EntityKind::Measurement => None,
    }
}

pub(super) fn role_word(l: Lang, role: EvidenceRole) -> &'static str {
    match role {
        EvidenceRole::Supports => l.t("Supports", "Wspiera"),
        EvidenceRole::Challenges => l.t("Challenges", "Podważa"),
        EvidenceRole::Inconclusive => l.t("Inconclusive", "Nierozstrzygające"),
        EvidenceRole::OutsideScope => l.t("Outside scope", "Poza zakresem"),
    }
}

fn journal_row(
    l: Lang,
    w: &SolutionView,
    claim: &Endpoint,
    entry: &RecordedAssessment,
    project: Option<&str>,
) -> Row<'static> {
    let target = TreeTarget::Document(claim.key.clone());
    let document = claim.kind == EntityKind::Document;
    let title = if document {
        explorer::title(l, w, &target)
    } else {
        claim.key.clone()
    };
    let inputs: Vec<_> = entry.basis.iter().map(|input| input.key.as_str()).collect();
    Row {
        key: format!("journal:{}", entry.id),
        title: format!(
            "{} · {title}",
            l.t("Review journal entry", "Wpis dziennika ocen")
        ),
        status: role_word(l, entry.role).into(),
        who: Some(format!(
            "{}: {} · {}: {}",
            l.t("Reviewer", "Oceniający"),
            entry.reviewer,
            l.t("Author", "Autor"),
            entry.author
        )),
        date: Some(utc(entry.occurred_at)),
        concerns: vec![
            project_line(l, w, project),
            format!("{}: {}", l.t("Based on", "Na podstawie"), inputs.join(", ")),
        ],
        written: format!(
            "{} · #{} · {}",
            l.t("review journal", "dziennik ocen"),
            entry.sequence,
            entry.id
        ),
        revision: Some(claim.revision.clone()),
        reason: Some(entry.reason.clone()).filter(|r| !r.trim().is_empty()),
        page: document.then(|| explorer::open_page(w, &target)).flatten(),
        check: None,
    }
}

/// Proleptic Gregorian date of a Unix time, by 400-year eras starting on 1 March.
pub(super) fn utc(seconds: i64) -> String {
    let days = seconds.div_euclid(86_400);
    let time = seconds.rem_euclid(86_400);
    let shifted = i128::from(days) + 719_468;
    let era = shifted.div_euclid(146_097);
    let day = shifted.rem_euclid(146_097);
    let year = (day - day / 1460 + day / 36524 - day / 146_096) / 365;
    let day_of_year = day - (365 * year + year / 4 - year / 100);
    let month_from_march = (5 * day_of_year + 2) / 153;
    let day_of_month = day_of_year - (153 * month_from_march + 2) / 5 + 1;
    let month = if month_from_march < 10 {
        month_from_march + 3
    } else {
        month_from_march - 9
    };
    let year = year + era * 400 + i128::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day_of_month:02} {:02}:{:02} UTC",
        time / 3600,
        time % 3600 / 60
    )
}
