use super::{Entry, Mark};
use crate::solution::board::{claim_compare as versions, workbench::ClaimKey, *};
use pulse::{solution::experiment::Experiment, verification::Task};

/// The history file's steps and links, then what the check database holds. Neither has dates.
/// What bears on the judged point is marked `first`; all of it when no run names that point.
pub(super) fn entries(
    experiment: Option<&Experiment>,
    claim: Option<&ClaimKey>,
    task: &Task,
    judged: &str,
    l: Lang,
) -> Vec<Entry> {
    let mut entries = Vec::new();
    let sample = task.target.sample();
    let declared = experiment.and_then(|e| Some((e, versions::declared(e)?)));
    let runs: Vec<_> = declared
        .iter()
        .flat_map(|(_, record)| &record.runs)
        .filter(|run| run.sample.as_deref() == Some(sample))
        .collect();
    let all = runs.is_empty();
    if let Some((experiment, record)) = declared {
        for step in &record.milestones {
            entries.push(Entry {
                text: format!(
                    "{} {} · {}: “{}”",
                    l.t("Step", "Krok"),
                    step.id,
                    versions::status_word(l, &step.status, false),
                    step.text
                ),
                page: claim.cloned().map(Page::Claim),
                mark: Mark::Described,
                first: all || runs.iter().any(|run| run.at == step.id),
            });
        }
        let revision = experiment.evaluation.claim.revision;
        for relation in versions::results_of(record, revision) {
            entries.push(Entry {
                text: format!(
                    "{} {} · {} · “{}”",
                    l.t("Result", "Wynik"),
                    relation.finding,
                    versions::role_word(l, &relation.role),
                    relation.qualification
                ),
                first: all || runs.iter().any(|run| run.finding == relation.finding),
                page: claim
                    .cloned()
                    .map(|key| Page::Finding(key, relation.finding.clone())),
                mark: Mark::Described,
            });
        }
    }
    let mut unjudged = false;
    for (index, attempt) in task.attempts.iter().enumerate() {
        let mut text = format!(
            "{} {} · {} {}",
            l.t("Local check, attempt", "Lokalne sprawdzenie, próba"),
            index + 1,
            l.t("requested by", "zlecił(a)"),
            attempt.requested_by
        );
        if let Some(finding) = &attempt.finding {
            text.push_str(&format!(
                " · {} {}",
                l.t("finding proposed by", "wynik zaproponował(a)"),
                finding.author
            ));
        }
        match &attempt.assessment {
            Some(assessment) => text.push_str(&format!(
                " · {} {}: {} — {}",
                l.t("judged by", "ocenił(a)"),
                assessment.reviewer,
                decisions::decision_word(l, assessment.decision),
                assessment.reason
            )),
            None => {
                text.push_str(" · ");
                text.push_str(l.t("no judgement", "bez oceny"));
            }
        }
        text.push_str(&format!(
            " ({})",
            l.t(
                "local check database; no date is stored",
                "lokalna baza sprawdzeń; data nie jest zapisywana"
            )
        ));
        let this = attempt.id == judged;
        unjudged |= this && attempt.assessment.is_none();
        entries.push(Entry {
            text,
            page: None,
            mark: Mark::Stored,
            first: all || (this && attempt.assessment.is_some()),
        });
    }
    if unjudged {
        entries.push(Entry {
            text: l
                .t(
                    "No judgement of this item is saved in the check database.",
                    "W bazie sprawdzeń nie ma zapisanej oceny tej pozycji.",
                )
                .into(),
            page: None,
            mark: Mark::Missing,
            first: true,
        });
    }
    entries
}
