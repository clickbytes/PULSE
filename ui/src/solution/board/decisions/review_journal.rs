//! The review journal's part of the decisions: the entries in force and what each one says.
use super::*;
use pulse::solution::evidence::RecordedAssessment;
use pulse::solution::relations::{
    Direction, Endpoint, EntityKind, EvidenceRole, Origin, RelationKind,
};

/// The window passes the workspace's own links until a review journal is opened.
pub(in crate::solution::board) fn journal_loaded(
    w: &SolutionView,
    graph: &RelationshipIndex,
) -> bool {
    !std::ptr::eq(graph, &w.relationships)
}

pub(in crate::solution::board) fn no_journal(l: Lang) -> &'static str {
    l.t(
        "No review journal is loaded, so its entries are not listed. It is opened next to the local copies, under Review journal.",
        "Nie wczytano dziennika ocen, więc brakuje jego wpisów. Otwiera się go obok lokalnych kopii, w karcie „Dziennik ocen”.",
    )
}

/// Assessments the graph holds, once each, in the journal's recorded sequence.
pub(in crate::solution::board) fn journal(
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

pub(in crate::solution::board) fn endpoint_project(
    w: &SolutionView,
    endpoint: &Endpoint,
) -> Option<String> {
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

pub(in crate::solution::board) fn role_word(l: Lang, role: EvidenceRole) -> &'static str {
    match role {
        EvidenceRole::Supports => l.t("Supports", "Wspiera"),
        EvidenceRole::Challenges => l.t("Challenges", "Podważa"),
        EvidenceRole::Inconclusive => l.t("Inconclusive", "Nierozstrzygające"),
        EvidenceRole::OutsideScope => l.t("Outside scope", "Poza zakresem"),
    }
}

pub(super) fn journal_row(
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
    let mut status = role_word(l, entry.role).to_owned();
    let mut concerns = vec![
        project_line(l, w, project),
        format!("{}: {}", l.t("Based on", "Na podstawie"), inputs.join(", ")),
        l.t(
            "Not compared with the current files.",
            "Nie porównano z bieżącymi plikami.",
        )
        .to_owned(),
    ];
    if !entry.circular_basis.is_empty() {
        let circular: Vec<_> = entry
            .circular_basis
            .iter()
            .map(|input| input.key.as_str())
            .collect();
        status.push_str(" · ");
        status.push_str(circular_word(l));
        concerns.push(format!(
            "{}: {}",
            l.t(
                "These inputs themselves rest on this claim, so they are not independent evidence",
                "Te wejścia same opierają się na tej tezie, więc nie są niezależnym dowodem"
            ),
            circular.join(", ")
        ));
    }
    Row {
        key: format!("journal:{}", entry.id),
        title: format!(
            "{} · {title}",
            l.t("Review journal entry", "Wpis dziennika ocen")
        ),
        status,
        who: Some(format!(
            "{}: {} · {}: {}",
            l.t("Reviewer", "Oceniający"),
            entry.reviewer,
            l.t("Author", "Autor"),
            entry.author
        )),
        date: Some(utc(entry.occurred_at)),
        concerns,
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

pub(in crate::solution::board) fn circular_word(l: Lang) -> &'static str {
    l.t("circular basis", "błędne koło w podstawie")
}

/// Proleptic Gregorian date of a Unix time, by 400-year eras starting on 1 March.
pub(in crate::solution::board) fn utc(seconds: i64) -> String {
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
