use super::Entry;
use crate::solution::board::{claim_compare as versions, workbench::ClaimKey, *};
use pulse::{solution::experiment::Experiment, verification::Task};

/// The history file's steps and links, then what the check database holds. Neither has dates.
pub(super) fn entries(
    experiment: Option<&Experiment>,
    claim: Option<&ClaimKey>,
    task: &Task,
    l: Lang,
) -> Vec<Entry> {
    let mut entries = Vec::new();
    if let Some((experiment, record)) = experiment.and_then(|e| Some((e, versions::declared(e)?))) {
        for step in &record.milestones {
            entries.push(Entry {
                text: format!(
                    "{} {} · {}: “{}” ({})",
                    l.t("Step", "Krok"),
                    step.id,
                    versions::status_word(l, &step.status, false),
                    step.text,
                    l.t(
                        "described in the history file; no date and no author",
                        "opisane w pliku historii; bez daty i autora"
                    )
                ),
                page: claim.cloned().map(Page::Claim),
            });
        }
        let revision = experiment.evaluation.claim.revision;
        for relation in versions::results_of(record, revision) {
            entries.push(Entry {
                text: format!(
                    "{} {} · {} · “{}” ({})",
                    l.t("Result", "Wynik"),
                    relation.finding,
                    versions::role_word(l, &relation.role),
                    relation.qualification,
                    l.t(
                        "link described in the history file; no date and no author",
                        "powiązanie opisane w pliku historii; bez daty i autora"
                    )
                ),
                page: claim
                    .cloned()
                    .map(|key| Page::Finding(key, relation.finding.clone())),
            });
        }
    }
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
        entries.push(Entry { text, page: None });
    }
    entries
}
