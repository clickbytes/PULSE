use super::{figures, workbench::ClaimKey, *};
use pulse::{
    command::{ExperimentFocus, Location},
    rules::Method,
    solution::experiment::{
        history::{AuthoredHistory, HistoryProjection},
        Experiment,
    },
    verification::Task,
};

#[cfg(test)]
mod tests;
mod view;

pub(super) use view::{
    calculated, described, finding_token, link, missing, role_pill, show, status_ink,
};

/// Above this many word pairs a difference is shown as two whole blocks.
const WORD_PAIR_LIMIT: usize = 250_000;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Step {
    pub id: String,
    pub status: String,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Relation {
    pub finding: String,
    pub role: String,
    pub qualification: String,
}

/// What is recorded for one revision; an empty field means nothing is recorded.
#[derive(Debug)]
pub(super) struct Side {
    pub revision: i64,
    pub statements: Vec<String>,
    pub scope: Option<String>,
    pub step: Option<Step>,
    /// The last step listed while this version was current; its status is the one to show.
    pub last: Option<Step>,
    pub criteria: Vec<(Method, f64)>,
    pub results: Option<Vec<Relation>>,
    pub checked_points: usize,
}

#[derive(Debug)]
pub(super) struct Comparison {
    pub alias: String,
    pub current: Side,
    pub previous: Option<Side>,
    pub changed_after: Option<String>,
    pub added: Vec<Relation>,
    pub lost: Vec<Relation>,
    pub history_problem: Option<String>,
}

#[derive(Debug, PartialEq)]
pub(super) enum Part {
    Same(String),
    Removed(String),
    Added(String),
}

pub(super) fn declared(experiment: &Experiment) -> Option<&AuthoredHistory> {
    match experiment.history.as_ref()? {
        HistoryProjection::Available(record) => Some(record),
        HistoryProjection::Unavailable { .. } => None,
    }
}

/// Local checks frozen on this claim of this experiment, at any revision.
pub(super) fn checks<'a>(
    w: &SolutionView,
    experiment: &Experiment,
    tasks: &'a [Task],
) -> Vec<&'a Task> {
    tasks
        .iter()
        .filter(|task| {
            task.target.lab() == w.manifest.lab_id
                && task.target.solution() == w.manifest.solution_id
                && task.target.experiment().is_some_and(|frozen| {
                    let selection = &frozen.selection;
                    selection.experiment == experiment.id
                        && selection.node == experiment.node
                        && selection.bundle_lab == experiment.evaluation.scope.lab
                        && selection.bundle_project == experiment.evaluation.scope.project
                        && selection.claim.alias == experiment.evaluation.claim.alias
                })
        })
        .collect()
}

fn revision_of(task: &Task) -> Option<i64> {
    Some(task.target.experiment()?.selection.claim.revision)
}

pub(super) fn previous_revision(experiment: &Experiment, checks: &[&Task]) -> Option<i64> {
    let current = experiment.evaluation.claim.revision;
    declared(experiment)
        .into_iter()
        .flat_map(|record| record.revision_history.iter().map(|entry| entry.revision))
        .chain(checks.iter().filter_map(|task| revision_of(task)))
        .filter(|revision| *revision < current)
        .max()
        .or_else(|| (current > 1).then(|| current - 1))
}

fn position(record: &AuthoredHistory, step: &str) -> Option<usize> {
    record.milestones.iter().position(|row| row.id == step)
}

fn step_at(record: &AuthoredHistory, index: usize) -> Option<Step> {
    record.milestones.get(index).map(|row| Step {
        id: row.id.clone(),
        status: row.status.clone(),
        text: row.text.clone(),
    })
}

fn introduced(record: &AuthoredHistory, revision: i64) -> Option<usize> {
    let entry = record
        .revision_history
        .iter()
        .find(|entry| entry.revision == revision)?;
    position(record, &entry.from)
}

/// The step from which a revision applies, as the history file declares it.
pub(super) fn since(record: &AuthoredHistory, revision: i64) -> Option<Step> {
    step_at(record, introduced(record, revision)?)
}

/// The last listed step before any later revision of the claim begins.
pub(super) fn latest_step(record: &AuthoredHistory, revision: i64) -> Option<Step> {
    let from = introduced(record, revision)?;
    let end = record
        .revision_history
        .iter()
        .filter(|entry| entry.revision > revision)
        .filter_map(|entry| position(record, &entry.from))
        .filter(|index| *index > from)
        .min()
        .unwrap_or(record.milestones.len());
    step_at(record, end.checked_sub(1)?)
}

/// A contested step listed between the starts of two revisions.
pub(super) fn contested_between(record: &AuthoredHistory, before: i64, after: i64) -> Option<Step> {
    let start = introduced(record, before)?;
    let end = introduced(record, after)?;
    (start + 1..end)
        .rev()
        .find(|index| record.milestones[*index].status == "Contested")
        .and_then(|index| step_at(record, index))
}

/// Declared supporting and challenging results of one revision, in run order.
pub(super) fn results_of(record: &AuthoredHistory, revision: i64) -> Vec<Relation> {
    let target = format!("{}@{revision}", record.claim);
    record
        .runs
        .iter()
        .flat_map(|run| {
            record
                .relations
                .iter()
                .filter(|relation| relation.source == run.finding && relation.target == target)
        })
        .map(|relation| Relation {
            finding: relation.source.clone(),
            role: relation.role.clone(),
            qualification: relation.qualification.clone(),
        })
        .collect()
}

fn frozen_side(experiment: &Experiment, revision: i64, checks: &[&Task]) -> Side {
    let mut statements: Vec<String> = Vec::new();
    let mut criteria: Vec<(Method, f64)> = Vec::new();
    let mut checked_points = 0;
    for frozen in checks
        .iter()
        .filter(|task| revision_of(task) == Some(revision))
        .filter_map(|task| task.target.experiment())
    {
        checked_points += 1;
        if !statements.contains(&frozen.claim_text) {
            statements.push(frozen.claim_text.clone());
        }
        let criterion = (frozen.selection.method, frozen.threshold());
        if !criteria.contains(&criterion) {
            criteria.push(criterion);
        }
    }
    let record = declared(experiment);
    let entry = record.and_then(|record| {
        record
            .revision_history
            .iter()
            .find(|entry| entry.revision == revision)
    });
    Side {
        revision,
        statements,
        scope: entry.map(|entry| entry.scope.clone()),
        step: record.and_then(|record| since(record, revision)),
        last: record.and_then(|record| latest_step(record, revision)),
        criteria,
        results: record
            .filter(|_| entry.is_some())
            .map(|record| results_of(record, revision)),
        checked_points,
    }
}

fn missing_from(rows: &[Relation], other: &[Relation]) -> Vec<Relation> {
    rows.iter()
        .filter(|row| {
            !other
                .iter()
                .any(|o| o.finding == row.finding && o.role == row.role)
        })
        .cloned()
        .collect()
}

pub(super) fn compare(
    w: &SolutionView,
    tasks: Option<&[Task]>,
    key: &ClaimKey,
) -> Option<Comparison> {
    let experiment = key.resolve(w)?;
    let claim = &experiment.evaluation.claim;
    let checks = checks(w, experiment, tasks.unwrap_or_default());
    let mut current = frozen_side(experiment, claim.revision, &checks);
    current.statements = vec![claim.text.clone()];
    current.criteria = vec![(
        experiment.evaluation.method,
        experiment.evaluation.threshold,
    )];
    let previous = previous_revision(experiment, &checks)
        .map(|revision| frozen_side(experiment, revision, &checks));
    let (mut added, mut lost) = (Vec::new(), Vec::new());
    let earlier = previous.as_ref().and_then(|side| side.results.as_ref());
    if let Some((now, before)) = current.results.as_ref().zip(earlier) {
        added = missing_from(now, before);
        lost = missing_from(before, now);
    }
    Some(Comparison {
        alias: claim.alias.clone(),
        changed_after: declared(experiment)
            .zip(previous.as_ref())
            .and_then(|(record, previous)| {
                contested_between(record, previous.revision, claim.revision)
            })
            .map(|step| step.id),
        history_problem: match experiment.history.as_ref() {
            Some(HistoryProjection::Unavailable { reason, .. }) => Some(reason.clone()),
            _ => None,
        },
        current,
        previous,
        added,
        lost,
    })
}

fn push(parts: &mut Vec<Part>, next: Part) {
    match (parts.last_mut(), next) {
        (Some(Part::Same(text)), Part::Same(word))
        | (Some(Part::Removed(text)), Part::Removed(word))
        | (Some(Part::Added(text)), Part::Added(word)) => {
            text.push(' ');
            text.push_str(&word);
        }
        (_, next) => parts.push(next),
    }
}

/// Word difference by longest common subsequence; removals precede additions.
pub(super) fn words(before: &str, after: &str) -> Vec<Part> {
    let a: Vec<_> = before.split_whitespace().collect();
    let b: Vec<_> = after.split_whitespace().collect();
    if a.len().saturating_mul(b.len()) > WORD_PAIR_LIMIT {
        return vec![Part::Removed(before.into()), Part::Added(after.into())];
    }
    let width = b.len() + 1;
    let mut common = vec![0usize; (a.len() + 1) * width];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            common[i * width + j] = if a[i] == b[j] {
                common[(i + 1) * width + j + 1] + 1
            } else {
                common[(i + 1) * width + j].max(common[i * width + j + 1])
            };
        }
    }
    let mut parts = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < a.len() || j < b.len() {
        if i < a.len() && j < b.len() && a[i] == b[j] {
            push(&mut parts, Part::Same(a[i].into()));
            i += 1;
            j += 1;
        } else if i < a.len()
            && (j == b.len() || common[(i + 1) * width + j] >= common[i * width + j + 1])
        {
            push(&mut parts, Part::Removed(a[i].into()));
            i += 1;
        } else {
            push(&mut parts, Part::Added(b[j].into()));
            j += 1;
        }
    }
    parts
}

pub(super) fn number(value: f64) -> String {
    let text = format!("{value:.4}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" {
        "0".into()
    } else {
        text.into()
    }
}

pub(super) fn amount(method: Method, value: f64) -> String {
    match method {
        Method::ExpV1 => format!("{}%", number(value)),
        Method::BudgetV1 => format!("{} ms", number(value)),
    }
}

pub(super) fn criterion(l: Lang, method: Method, threshold: f64) -> String {
    let limit = figures::limit(method, threshold);
    match method {
        Method::ExpV1 => format!(
            "{} {limit}.",
            l.t(
                "The difference from exp(s), in either direction, is at most",
                "Różnica od exp(s), w dowolną stronę, wynosi najwyżej"
            )
        ),
        Method::BudgetV1 => format!(
            "{} {limit}.",
            l.t(
                "Measured latency minus its budget is at most",
                "Zmierzone opóźnienie minus budżet wynosi najwyżej"
            )
        ),
    }
}

pub(super) fn status_word(l: Lang, status: &str, disagrees: bool) -> &str {
    match status {
        "Proposed" => l.t("Proposed", "Zaproponowana"),
        "Formalized" => l.t("Written down precisely", "Zapisana ściśle"),
        "Preliminary" => l.t("Preliminary", "Wstępna"),
        "Supported" => l.t("Supported by results", "Wsparta wynikami"),
        "Contested" if disagrees => l.t(
            "Challenged: a result disagrees",
            "Podważona: wynik się nie zgadza",
        ),
        "Contested" => l.t("Challenged", "Podważona"),
        "Revised" => l.t("Rewritten", "Przepisana"),
        other => other,
    }
}

pub(super) fn role_word(l: Lang, role: &str) -> &str {
    match role {
        "supports" => l.t("Supports", "Wspiera"),
        "challenges" => l.t("Disagrees", "Nie zgadza się"),
        other => other,
    }
}

pub(super) fn version(l: Lang, revision: i64) -> String {
    format!("{} {revision}", l.t("Version", "Wersja"))
}

/// The page that shows what a change of this claim could touch.
pub(super) fn consequences(w: &SolutionView, key: &ClaimKey) -> Option<Page> {
    key.resolve(w)?;
    Some(Page::ClaimImpact(key.clone()))
}

/// Identifies one read of the workspace; an address alone can be reused by a later read.
pub(super) fn read_of(w: &SolutionView) -> (usize, String) {
    let mut digests = w.receipt.manifest_hash.clone();
    for version in w.receipt.versions.values() {
        digests.push_str(&version.revision);
    }
    (std::ptr::from_ref(w) as usize, digests)
}

/// `read`, told apart by the reads of the check database and of the review journal too.
pub(super) fn with_records(
    (address, mut digests): (usize, String),
    (checks, journal): (u64, u64),
    open: bool,
) -> (usize, String) {
    digests.push_str(&format!("/{checks}/{journal}/{open}"));
    (address, digests)
}

pub(super) fn read_with_records(b: &Board<'_>) -> (usize, String) {
    with_records(read_of(b.w), b.reads, b.tasks.is_some())
}

/// `make` runs once for a key and a read; a later read makes the value again.
pub(super) fn kept<V: Send + Sync + 'static>(
    ctx: &egui::Context,
    read: (usize, String),
    key: impl std::hash::Hash + std::fmt::Debug,
    make: impl FnOnce() -> V,
) -> std::sync::Arc<V> {
    type Kept<V> = ((usize, String), std::sync::Arc<V>);
    let id = egui::Id::unique(("claim-kept", key));
    if let Some((of, value)) = ctx.data(|data| data.get_temp::<Kept<V>>(id)) {
        if of == read {
            return value;
        }
    }
    let value = std::sync::Arc::new(make());
    ctx.data_mut(|data| data.insert_temp(id, (read, value.clone())));
    value
}

pub(super) fn location(experiment: &Experiment) -> Location {
    Location {
        node: experiment.node.clone(),
        experiment: Some(ExperimentFocus {
            id: experiment.id.clone(),
            ..Default::default()
        }),
        ..Default::default()
    }
}
