//! What the card says about one result, read from the check, the current files and the history file.
use super::{old_results::Cause, workbench::ClaimKey, *};
use pulse::{
    solution::staleness::Staleness,
    verification::{Assessment, CheckResult, Observation, Task},
};

mod changes;
mod data;
mod log;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Change {
    Unchanged,
    Added,
    Removed,
    /// What the check saved. It is neither new nor gone.
    Checked,
    /// It cannot be told.
    Unknown,
}

#[derive(Debug)]
pub(super) struct Line {
    pub change: Change,
    pub text: String,
    /// Exact values that do not belong in the visible sentence.
    pub detail: Option<String>,
}

#[derive(Debug)]
pub(super) struct Declared {
    pub finding: String,
    pub text: String,
}

#[derive(Debug)]
pub(super) struct PointRow {
    pub sample: String,
    pub text: String,
    pub here: bool,
    pub page: Option<Page>,
}

#[derive(Debug, Default)]
pub(super) struct Original {
    pub header: String,
    /// The current file's fingerprint.
    pub fingerprint: Option<String>,
    pub matches: Option<bool>,
    pub rows: Vec<PointRow>,
    pub problem: Option<String>,
}

#[derive(Debug)]
pub(super) struct Entry {
    pub text: String,
    pub page: Option<Page>,
}

#[derive(Debug)]
pub(super) struct Card {
    pub claim: Option<ClaimKey>,
    pub kind: String,
    pub title: String,
    pub why: String,
    pub over: bool,
    pub recorded: Observation,
    pub judged: Option<Assessment>,
    /// Why what was saved no longer stands on the current files.
    pub outdated: Option<Cause>,
    /// The inputs the check read, as saved with it. `None` when it holds no value.
    pub frozen: Option<String>,
    pub changes: Vec<Line>,
    pub declared: Vec<Declared>,
    pub original: Original,
    pub log: Vec<Entry>,
}

fn measure(l: Lang, observation: &Observation) -> String {
    figures::observed(observation)
        .0
        .unwrap_or_else(|| l.t("no value", "brak wartości").into())
}

pub(super) fn collect(
    w: &SolutionView,
    tasks: &[Task],
    staleness: Option<&Staleness>,
    key: &ReviewKey,
    l: Lang,
) -> Option<Card> {
    let task = tasks.iter().find(|task| {
        task.id == key.task
            && task.target.lab() == w.manifest.lab_id
            && task.target.solution() == w.manifest.solution_id
    })?;
    let attempt = task.attempts.iter().find(|a| a.id == key.attempt)?;
    let finding = attempt.finding.as_ref().filter(|f| f.id == key.finding)?;
    let recorded = attempt.observation.clone()?;
    let sample = task.target.sample();
    let frozen = task.target.experiment();
    let experiment = frozen.and_then(|f| w.view.experiments.get(&f.selection.experiment));
    let pinned_claim = frozen.map(|f| &f.selection.claim);
    let claim = experiment
        .filter(|e| {
            pinned_claim.is_some_and(|pin| {
                e.evaluation.claim.alias == pin.alias && e.evaluation.claim.revision == pin.revision
            })
        })
        .map(ClaimKey::new);
    let outdated = old_results::outdated(staleness, &task.id);
    let same_file = staleness.and(match outdated {
        Some(Cause::Data) => Some(false),
        Some(Cause::Missing | Cause::Unknown) => None,
        _ => Some(true),
    });
    let over = recorded.result == CheckResult::AboveThreshold;

    let mut kind = l.t("Local check", "Lokalne sprawdzenie").to_owned();
    if let Some(pin) = pinned_claim {
        kind.push_str(&format!(
            " · {} {}, {} {}",
            l.t("claim", "teza"),
            pin.alias,
            l.t("version", "wersja"),
            pin.revision
        ));
    }
    let title = format!(
        "{} {sample}: {}, {} {}",
        l.t("Point", "Punkt"),
        measure(l, &recorded),
        l.t("limit", "granica"),
        figures::observed(&recorded).1
    );
    let why = format!(
        "{} {sample} {}. {} {}.",
        l.t(
            "The local check found point",
            "Lokalne sprawdzenie uznało, że punkt"
        ),
        match recorded.result {
            CheckResult::AboveThreshold => l.t("over the limit", "jest ponad granicą"),
            CheckResult::AtOrBelowThreshold => l.t(
                "within the limit, which says nothing about other points",
                "mieści się w granicy, co nic nie mówi o innych punktach"
            ),
            CheckResult::Unavailable => l.t("could not be calculated", "nie dał się policzyć"),
        },
        l.t("Proposed by", "Zaproponował(a)"),
        finding.author
    );

    let (changes, declared) = changes::claim_lines(
        frozen,
        experiment,
        claim.as_ref(),
        sample,
        (w, tasks),
        staleness,
        (&task.id, &attempt.id),
        l,
    );
    Some(Card {
        kind,
        title,
        why,
        over,
        judged: attempt.assessment.clone(),
        outdated,
        frozen: data::saved(l, &task.target),
        changes,
        declared,
        original: match frozen {
            Some(_) => data::experiment_rows(w, &task.target, l),
            None => data::document_rows(w, &task.target, same_file, l),
        },
        log: log::entries(experiment, claim.as_ref(), task, l),
        claim,
        recorded,
    })
}
