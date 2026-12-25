//! The declared steps of one claim in the order its history file lists them,
//! and the claim as the records up to a chosen step describe it.
use super::{
    claim_compare::{self as versions, Relation},
    workbench::ClaimKey,
    *,
};
use pulse::{
    command::Location,
    solution::experiment::{history::AuthoredHistory, Experiment},
    verification::{Decision, Task},
};

mod chosen;
mod judgements;
mod steps;
#[cfg(test)]
mod tests;
mod view;

pub(super) use view::show;

/// What the parts of the page are drawn from.
struct Shown<'a> {
    key: ClaimKey,
    experiment: &'a Experiment,
    axis: Axis,
    index: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Version {
    pub revision: i64,
    pub scope: String,
    pub since: String,
}

/// A declared run and its finding; `bearing` pairs a relation with the version it names.
#[derive(Debug)]
pub(super) struct Found {
    pub run: String,
    pub finding: String,
    pub sample: Option<String>,
    pub shared_with: Option<String>,
    pub bearing: Vec<(i64, Relation)>,
}

#[derive(Debug)]
pub(super) struct Step {
    pub id: String,
    pub status: String,
    pub text: String,
    pub begins: Vec<Version>,
    pub runs: Vec<Found>,
}

/// A declared relation that carries no step of its own.
#[derive(Debug)]
pub(super) struct Unplaced {
    pub source: String,
    pub target: String,
    pub qualification: String,
}

#[derive(Debug)]
pub(super) struct Axis {
    pub steps: Vec<Step>,
    pub tests: Vec<Unplaced>,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Counted {
    pub run: String,
    pub shared_with: Option<String>,
    pub relation: Relation,
}

#[derive(Debug)]
pub(super) struct At {
    pub status: String,
    pub version: Option<Version>,
    pub supporting: Vec<Counted>,
    pub disagreeing: Vec<Counted>,
    /// Results recorded by this step that name a version other than the one in force.
    pub elsewhere: Vec<(i64, Counted)>,
    pub unlinked: Vec<String>,
}

#[derive(Debug)]
pub(super) struct Delta {
    pub added: Vec<Counted>,
    pub dropped: Vec<Counted>,
    pub later_steps: Vec<String>,
}

#[derive(Debug)]
pub(super) struct Judged {
    pub revision: i64,
    pub decision: Decision,
    pub reviewer: String,
    pub reason: String,
    pub task: String,
    pub attempt: String,
}

pub(super) fn axis(record: &AuthoredHistory) -> Axis {
    let named: Vec<_> = record
        .revision_history
        .iter()
        .map(|entry| (entry, format!("{}@{}", record.claim, entry.revision)))
        .collect();
    let steps = record
        .milestones
        .iter()
        .map(|milestone| {
            let mut begins: Vec<_> = named
                .iter()
                .filter(|(entry, _)| entry.from == milestone.id)
                .map(|(entry, _)| Version {
                    revision: entry.revision,
                    scope: entry.scope.clone(),
                    since: entry.from.clone(),
                })
                .collect();
            begins.sort_by_key(|version| version.revision);
            let runs = record
                .runs
                .iter()
                .filter(|run| run.at == milestone.id)
                .map(|run| Found {
                    run: run.id.clone(),
                    finding: run.finding.clone(),
                    sample: run.sample.clone(),
                    shared_with: run.shared_inputs.clone(),
                    bearing: record
                        .relations
                        .iter()
                        .filter(|relation| relation.source == run.finding)
                        .filter_map(|relation| {
                            let (entry, _) =
                                named.iter().find(|(_, name)| *name == relation.target)?;
                            Some((
                                entry.revision,
                                Relation {
                                    finding: relation.source.clone(),
                                    role: relation.role.clone(),
                                    qualification: relation.qualification.clone(),
                                },
                            ))
                        })
                        .collect(),
                })
                .collect();
            Step {
                id: milestone.id.clone(),
                status: milestone.status.clone(),
                text: milestone.text.clone(),
                begins,
                runs,
            }
        })
        .collect();
    let tests = record
        .relations
        .iter()
        .filter(|relation| relation.role == "tests")
        .map(|relation| Unplaced {
            source: relation.source.clone(),
            target: relation.target.clone(),
            qualification: relation.qualification.clone(),
        })
        .collect();
    Axis { steps, tests }
}

/// Nothing listed after `index` is read.
pub(super) fn state(axis: &Axis, index: usize) -> Option<At> {
    let steps = axis.steps.get(..=index)?;
    let version = steps.iter().flat_map(|step| &step.begins).next_back();
    let mut at = At {
        status: steps.last()?.status.clone(),
        version: version.cloned(),
        supporting: Vec::new(),
        disagreeing: Vec::new(),
        elsewhere: Vec::new(),
        unlinked: Vec::new(),
    };
    for found in steps.iter().flat_map(|step| &step.runs) {
        if found.bearing.is_empty() {
            at.unlinked.push(found.finding.clone());
        }
        for (revision, relation) in &found.bearing {
            let counted = Counted {
                run: found.run.clone(),
                shared_with: found.shared_with.clone(),
                relation: relation.clone(),
            };
            if version.is_none_or(|current| current.revision != *revision) {
                at.elsewhere.push((*revision, counted));
            } else if relation.role == "supports" {
                at.supporting.push(counted);
            } else {
                at.disagreeing.push(counted);
            }
        }
    }
    Some(at)
}

fn missing_from(rows: &At, other: &At) -> Vec<Counted> {
    rows.supporting
        .iter()
        .chain(&rows.disagreeing)
        .filter(|row| {
            !other
                .supporting
                .iter()
                .chain(&other.disagreeing)
                .any(|o| o == *row)
        })
        .cloned()
        .collect()
}

/// What differs between a chosen step and the last listed one.
pub(super) fn since_then(axis: &Axis, index: usize) -> Option<Delta> {
    let then = state(axis, index)?;
    let now = state(axis, axis.steps.len().checked_sub(1)?)?;
    Some(Delta {
        added: missing_from(&now, &then),
        dropped: missing_from(&then, &now),
        later_steps: axis.steps[index + 1..]
            .iter()
            .map(|step| step.id.clone())
            .collect(),
    })
}

/// Wording of a version: the published text for the current one, otherwise only
/// what local checks saved for it.
pub(super) fn wording(
    w: &SolutionView,
    experiment: &Experiment,
    tasks: &[Task],
    revision: i64,
) -> Vec<String> {
    let claim = &experiment.evaluation.claim;
    if revision == claim.revision {
        return vec![claim.text.clone()];
    }
    let mut texts: Vec<String> = Vec::new();
    for frozen in versions::checks(w, experiment, tasks)
        .into_iter()
        .filter_map(|task| task.target.experiment())
    {
        if frozen.selection.claim.revision == revision && !texts.contains(&frozen.claim_text) {
            texts.push(frozen.claim_text.clone());
        }
    }
    texts
}

/// Judgements of local checks of this claim. They name a version but no history step.
pub(super) fn judged(w: &SolutionView, experiment: &Experiment, tasks: &[Task]) -> Vec<Judged> {
    let mut rows = Vec::new();
    for task in versions::checks(w, experiment, tasks) {
        let Some(frozen) = task.target.experiment() else {
            continue;
        };
        for attempt in &task.attempts {
            if let Some(assessment) = &attempt.assessment {
                rows.push(Judged {
                    revision: frozen.selection.claim.revision,
                    decision: assessment.decision,
                    reviewer: assessment.reviewer.clone(),
                    reason: assessment.reason.clone(),
                    task: task.id.clone(),
                    attempt: attempt.id.clone(),
                });
            }
        }
    }
    rows
}

/// Experiments of a lab or project node, including its descendants.
pub(super) fn here<'a>(w: &'a SolutionView, node: &str) -> Vec<&'a Experiment> {
    let scope = w.manifest.scope(node);
    w.view
        .experiments
        .values()
        .filter(|experiment| scope.contains(&experiment.node))
        .collect()
}

/// The named experiment, or the only one with a history under the node.
pub(super) fn subject<'a>(w: &'a SolutionView, loc: &Location) -> Option<&'a Experiment> {
    if let Some(focus) = &loc.experiment {
        return w.view.experiments.get(&focus.id);
    }
    let mut listed = here(w, &loc.node)
        .into_iter()
        .filter(|experiment| experiment.history.is_some());
    let first = listed.next()?;
    listed.next().is_none().then_some(first)
}
