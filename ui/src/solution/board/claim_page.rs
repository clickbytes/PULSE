use super::{
    claim_compare::{self as versions, Relation, Step},
    review_page::ReviewKey,
    review_queue,
    workbench::{authored_scope, ClaimKey},
    *,
};
use pulse::{
    command::{ExperimentFocus, Location},
    rules::{Grid, Method, SampleInput},
    solution::experiment::{history::HistoryProjection, Experiment},
    verification::Task,
};

mod end;
mod sections;
#[cfg(test)]
mod tests;
mod text;
mod view;

pub(super) use view::show;

/// Said by the head of the claim page and by the list of its versions.
pub(super) fn changed_words(l: Lang, step: &str) -> String {
    let words = l.t(
        "Changed after a challenged step:",
        "Zmieniona po etapie z podważeniem:",
    );
    format!("{words} {step}")
}

#[derive(Debug, PartialEq)]
pub(super) enum History {
    Listed,
    Missing,
    Unavailable(String),
}

#[derive(Debug)]
pub(super) struct Finding {
    pub relation: Relation,
    pub run: String,
    pub view: String,
    pub points: usize,
    pub of: Option<usize>,
    pub shared_with: Option<String>,
}

#[derive(Debug)]
pub(super) struct ViewRow {
    pub name: String,
    pub points: usize,
    pub of: Option<usize>,
    pub over: usize,
    /// The largest difference PULSE calculates in the view, with its sign for a budget.
    pub largest: f64,
    /// The point it is at, when it is over the limit.
    pub largest_at: Option<String>,
}

#[derive(Debug)]
pub(super) struct Summary {
    pub experiment: String,
    pub node: String,
    pub alias: String,
    pub revision: i64,
    pub statement: String,
    pub history: History,
    pub step: Option<Step>,
    pub since: Option<String>,
    pub scope: Option<String>,
    pub grid: Option<Grid>,
    pub method: Method,
    pub threshold: f64,
    pub findings: Vec<Finding>,
    pub no_separate: Option<Unconfirmed>,
    pub changed_after: Option<String>,
    pub previous: Option<i64>,
    pub views: Vec<ViewRow>,
    pub over: Vec<(String, f64)>,
    pub dataset: String,
    pub dataset_revision: i64,
    pub dataset_file: String,
    pub dataset_sha256: String,
    pub contract_file: String,
    pub source_revision: Option<String>,
    pub rows: usize,
    /// Points in local checks of this revision and how many a person assessed;
    /// `None` when no check database is open.
    pub checks: Option<(usize, usize)>,
    pub other_wording: bool,
    /// Assessments of checks of this revision, as "Who judged it?" reads them; `None` when no
    /// check database is open.
    pub judgements: Option<usize>,
    /// A check of this revision that waits for a judgement.
    pub waiting: Option<ReviewKey>,
    /// Declared `tests` relations: target, qualification, whether it has a record.
    pub tests: Vec<(String, String, bool)>,
    /// How many steps the history file lists.
    pub steps: usize,
    /// The revisions the history file lists: number, where it applies, first step.
    pub versions: Vec<(i64, String, String)>,
    /// Each step saying "Supported" that is older than a result that disagrees, and that result.
    pub older: Vec<(String, String, String)>,
}

impl Summary {
    pub fn disagrees(&self) -> bool {
        self.findings
            .iter()
            .any(|finding| finding.relation.role == "challenges")
    }
}

fn names(text: &str, alias: &str) -> bool {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
        .any(|word| word == alias)
}

fn findings(experiment: &Experiment) -> Vec<Finding> {
    let Some(record) = versions::declared(experiment) else {
        return Vec::new();
    };
    versions::results_of(record, experiment.evaluation.claim.revision)
        .into_iter()
        .filter_map(|relation| {
            let run = record
                .runs
                .iter()
                .find(|run| run.finding == relation.finding)?;
            let view = experiment.evaluation.views.get(&run.view)?;
            Some(Finding {
                relation,
                run: run.id.clone(),
                view: run.view.clone(),
                points: view
                    .coverage
                    .grid_points_in_view
                    .unwrap_or(view.coverage.samples),
                of: view.coverage.grid_points_declared,
                shared_with: run.shared_inputs.clone(),
            })
        })
        .collect()
}

/// Why the supporting results do not confirm the claim separately.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Unconfirmed {
    OneResult,
    SameAsDisagreeing,
    SameData,
}

impl Unconfirmed {
    pub fn text(self, l: Lang) -> &'static str {
        match self {
            Self::OneResult => l.t(
                "Only one result speaks for the claim, so nothing confirms it separately.",
                "Za tezą przemawia tylko jeden wynik, więc nic go osobno nie potwierdza.",
            ),
            Self::SameAsDisagreeing => l.t(
                "Each supporting result uses the same input data as a disagreeing one, so they are not separate confirmations.",
                "Każdy wynik za tezą korzysta z tych samych danych co któryś wynik przeciw, więc nie są osobnymi potwierdzeniami.",
            ),
            Self::SameData => l.t(
                "The supporting results use the same input data, so they are not separate confirmations.",
                "Wyniki za tezą korzystają z tych samych danych, więc nie są osobnymi potwierdzeniami.",
            ),
        }
    }
}

/// Whether two results rest on the same input data, as the history file says.
fn shares(a: &Finding, b: &Finding) -> bool {
    a.shared_with.as_ref() == Some(&b.run)
        || b.shared_with.as_ref() == Some(&a.run)
        || (a.shared_with.is_some() && a.shared_with == b.shared_with)
}

/// Every two results that share data, at least one of them for the claim.
fn sharing(findings: &[Finding]) -> Vec<(&Finding, &Finding)> {
    let supports = |finding: &Finding| finding.relation.role == "supports";
    findings
        .iter()
        .enumerate()
        .flat_map(|(at, a)| findings[at + 1..].iter().map(move |b| (a, b)))
        .filter(|(a, b)| (supports(a) || supports(b)) && shares(a, b))
        .collect()
}

/// `None` when nothing supports the claim, or two supporting results declare no shared inputs
/// and not each of them shares inputs with a disagreeing one.
fn unconfirmed(findings: &[Finding]) -> Option<Unconfirmed> {
    let supports: Vec<_> = findings
        .iter()
        .filter(|finding| finding.relation.role == "supports")
        .collect();
    if supports.is_empty() {
        return None;
    }
    let challenged = supports.iter().all(|support| {
        findings
            .iter()
            .any(|other| other.relation.role == "challenges" && shares(support, other))
    });
    let separate = supports
        .iter()
        .enumerate()
        .any(|(i, a)| supports[i + 1..].iter().any(|b| !shares(a, b)));
    if challenged {
        Some(Unconfirmed::SameAsDisagreeing)
    } else if supports.len() == 1 {
        Some(Unconfirmed::OneResult)
    } else if !separate {
        Some(Unconfirmed::SameData)
    } else {
        None
    }
}

pub(super) fn summary(w: &SolutionView, tasks: Option<&[Task]>, key: &ClaimKey) -> Option<Summary> {
    let experiment = key.resolve(w)?;
    let evaluation = &experiment.evaluation;
    let claim = &evaluation.claim;
    let record = versions::declared(experiment);
    let recorded = versions::checks(w, experiment, tasks.unwrap_or_default());
    let previous = versions::previous_revision(experiment, &recorded);
    let current: Vec<_> = recorded
        .iter()
        .filter_map(|task| Some((*task, task.target.experiment()?)))
        .filter(|(_, frozen)| frozen.selection.claim.revision == claim.revision)
        .collect();
    let findings = findings(experiment);
    let target = format!("{}@{}", claim.alias, claim.revision);
    let older = record.map_or_else(Vec::new, |record| {
        problems::older_supports(experiment, record)
            .into_iter()
            .map(|(step, run)| (step.status.clone(), step.id.clone(), run.finding.clone()))
            .collect()
    });
    Some(Summary {
        experiment: experiment.id.clone(),
        node: experiment.node.clone(),
        alias: claim.alias.clone(),
        revision: claim.revision,
        statement: claim.text.clone(),
        history: match experiment.history.as_ref() {
            Some(HistoryProjection::Available(_)) => History::Listed,
            Some(HistoryProjection::Unavailable { reason, .. }) => {
                History::Unavailable(reason.clone())
            }
            None => History::Missing,
        },
        step: record.and_then(|record| versions::latest_step(record, claim.revision)),
        since: record
            .and_then(|record| versions::since(record, claim.revision))
            .map(|step| step.id),
        scope: authored_scope(experiment).map(str::to_owned),
        grid: evaluation.declared_grid,
        method: evaluation.method,
        threshold: evaluation.threshold,
        no_separate: unconfirmed(&findings),
        findings,
        changed_after: record
            .zip(previous)
            .and_then(|(record, previous)| {
                versions::contested_between(record, previous, claim.revision)
            })
            .map(|step| step.id),
        previous,
        views: evaluation
            .views
            .iter()
            .map(|(name, view)| ViewRow {
                name: name.clone(),
                points: view
                    .coverage
                    .grid_points_in_view
                    .unwrap_or(view.coverage.samples),
                of: view.coverage.grid_points_declared,
                over: view.exceedances.len(),
                largest: match evaluation.method {
                    Method::ExpV1 => view.max_abs,
                    Method::BudgetV1 => view
                        .ids
                        .iter()
                        .filter_map(|id| evaluation.samples.get(id))
                        .map(|sample| sample.value)
                        .fold(f64::NEG_INFINITY, f64::max),
                },
                // Only the points over the limit are looked up: this runs in every frame, and
                // more than once.
                largest_at: view
                    .exceedances
                    .iter()
                    .filter_map(|at| view.ids.get(*at))
                    .filter_map(|id| Some((id, evaluation.samples.get(id)?)))
                    .max_by(|a, b| a.1.value.abs().total_cmp(&b.1.value.abs()))
                    .map(|(id, _)| id.clone()),
            })
            .collect(),
        over: evaluation
            .samples
            .iter()
            .filter(|(_, sample)| sample.exceeds)
            .map(|(id, sample)| (id.clone(), sample.value))
            .collect(),
        dataset: evaluation.dataset.alias.clone(),
        dataset_revision: evaluation.dataset.revision,
        dataset_file: format!("{}/{}", experiment.repo, experiment.dataset.path),
        dataset_sha256: evaluation.dataset.sha256.clone(),
        contract_file: format!("{}/{}", experiment.repo, experiment.manifest.path),
        source_revision: w
            .receipt
            .versions
            .get(&experiment.repo)
            .map(|version| version.revision.clone()),
        rows: evaluation.samples.len(),
        steps: record.map_or(0, |record| record.milestones.len()),
        versions: record
            .into_iter()
            .flat_map(|record| &record.revision_history)
            .map(|entry| (entry.revision, entry.scope.clone(), entry.from.clone()))
            .collect(),
        older,
        checks: tasks.map(|_| {
            let assessed = current
                .iter()
                .filter(|(task, _)| {
                    task.attempts
                        .last()
                        .is_some_and(|attempt| attempt.assessment.is_some())
                })
                .count();
            (current.len(), assessed)
        }),
        judgements: tasks.map(|_| {
            current
                .iter()
                .flat_map(|(task, _)| &task.attempts)
                .filter(|attempt| attempt.assessment.is_some())
                .count()
        }),
        waiting: current.iter().find_map(|(task, _)| {
            let attempt = review_queue::reviewable(task)?;
            let finding = attempt.finding.as_ref()?;
            attempt.assessment.is_none().then(|| ReviewKey {
                node: experiment.node.clone(),
                task: task.id.clone(),
                attempt: attempt.id.clone(),
                finding: finding.id.clone(),
                sample: task.target.sample().to_owned(),
            })
        }),
        other_wording: current
            .iter()
            .any(|(_, frozen)| frozen.claim_text != claim.text),
        tests: record
            .into_iter()
            .flat_map(|record| &record.relations)
            .filter(|relation| relation.role == "tests" && relation.source == target)
            .map(|relation| {
                let written = w
                    .view
                    .documents
                    .values()
                    .any(|doc| doc.node == experiment.node && doc.id == relation.target);
                (
                    relation.target.clone(),
                    relation.qualification.clone(),
                    written,
                )
            })
            .collect(),
    })
}

/// The values of every view over the points that have a place along one axis.
#[derive(Debug)]
pub(super) struct Drawing {
    pub xs: Vec<f64>,
    /// The point at each x.
    pub ids: Vec<String>,
    /// View and its value at each x; `NaN` where the view does not hold the point. The view with
    /// most points first.
    pub lines: Vec<(String, Vec<f64>)>,
    pub over: Vec<bool>,
}

/// `None` when the points have no such axis. Reads every point of every view: keep the answer.
pub(super) fn drawing(w: &SolutionView, key: &ClaimKey) -> Option<Drawing> {
    let e = &key.resolve(w)?.evaluation;
    if e.method != Method::ExpV1 {
        return None;
    }
    let mut places = e
        .samples
        .iter()
        .map(|(id, sample)| match sample.input {
            SampleInput::Exponential { s, .. } => Some((id, s)),
            SampleInput::Budget { .. } => None,
        })
        .collect::<Option<Vec<_>>>()
        .filter(|places| !places.is_empty())?;
    places.sort_by(|a, b| a.1.total_cmp(&b.1));
    let mut views: Vec<_> = e.views.iter().collect();
    views.sort_by_key(|(_, view)| std::cmp::Reverse(view.ids.len()));
    Some(Drawing {
        xs: places.iter().map(|(_, s)| *s).collect(),
        ids: places.iter().map(|(id, _)| (*id).clone()).collect(),
        over: places
            .iter()
            .map(|(id, _)| e.samples[*id].exceeds)
            .collect(),
        lines: views
            .into_iter()
            .map(|(name, view)| {
                let held: std::collections::HashSet<_> = view.ids.iter().collect();
                let values = places
                    .iter()
                    .map(|(id, _)| match held.contains(id) {
                        true => e.samples[*id].value,
                        false => f64::NAN,
                    })
                    .collect();
                (name.clone(), values)
            })
            .collect(),
    })
}

/// Keys of the project's records that name the claim. Reads every document: keep the answer.
pub(super) fn mentions(w: &SolutionView, node: &str, alias: &str) -> Vec<String> {
    w.view
        .documents
        .iter()
        .filter(|(_, doc)| doc.node == node && names(&doc.raw, alias))
        .map(|(key, _)| key.clone())
        .collect()
}
