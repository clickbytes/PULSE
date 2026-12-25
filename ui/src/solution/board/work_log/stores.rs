//! The lines that come from the two stores: the check database and the review journal.
use super::super::decisions::{
    circular_word, decision_word, endpoint_project, in_scope, journal, journal_loaded,
    observation_line, role_word, utc,
};
use super::super::todo::{check_place, subject};
use super::*;

pub(super) fn store(l: Lang, from: &Sources<'_>, lines: &mut Vec<Line>) {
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

pub(super) fn recorded(l: Lang, from: &Sources<'_>, lines: &mut Vec<Line>) {
    if !journal_loaded(from.w, from.graph) {
        return;
    }
    for (claim, entry) in journal(from.graph) {
        let project = endpoint_project(from.w, &claim);
        if !in_scope(from.scope, project.as_deref()) {
            continue;
        }
        let target = TreeTarget::Document(claim.key.clone());
        let mut role = role_word(l, entry.role).to_owned();
        if !entry.circular_basis.is_empty() {
            role = format!("{role}, {}", circular_word(l));
        }
        lines.push(
            Line::new(
                Tag::Journal,
                format!(
                    "#{} · {} · {} · {role} · {}",
                    entry.sequence,
                    utc(entry.occurred_at),
                    entry.reviewer,
                    entry.reason
                ),
                format!("{} · {}", entry.id, claim.key),
            )
            .at(&claim.revision)
            .open(explorer::open_page(from.w, &target)),
        );
    }
}
