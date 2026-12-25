use super::{
    claim_compare as versions,
    claim_page::{self, Summary},
    workbench::ClaimKey,
    *,
};
use pulse::{
    rules::SampleInput,
    solution::{
        experiment::Experiment,
        staleness::{Freshness, InputState, Recomputed, Recorded, SharedInput, Staleness, Subject},
    },
    verification::{Decision, Observation, Task},
};

mod narrow;
mod saved_checks;
#[cfg(test)]
mod tests;
mod view;

pub(super) use view::show;

/// A sample and its position in the range, when its kind of data has one.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Point {
    pub id: String,
    pub at: Option<f64>,
}

/// A result linked to the present version and the points it used.
#[derive(Debug)]
pub(super) struct Link {
    pub finding: String,
    pub role: String,
    pub qualification: String,
    pub points: Vec<Point>,
    /// For a disagreeing result: the points over the limit that make it disagree.
    pub decisive: Vec<Point>,
}

#[derive(Debug, PartialEq)]
pub(super) enum Rest {
    Finding(String),
    Assessment {
        reviewer: String,
        decision: Decision,
    },
}

/// One saved check whose inputs are not as recorded, and what rests on it.
#[derive(Debug)]
pub(super) struct Stale {
    pub task: String,
    pub freshness: Freshness,
    pub inputs: Vec<InputState>,
    pub recorded: Option<Observation>,
    pub recomputed: Recomputed,
    pub differs: Option<bool>,
    pub rests: Vec<Rest>,
}

#[derive(Debug)]
pub(super) enum Inputs {
    /// No check database was read.
    NotRead,
    NoChecks,
    Compared {
        checks: usize,
        stale: Vec<Stale>,
    },
}

#[derive(Debug, PartialEq)]
pub(super) struct Neighbour {
    pub project: String,
    pub statement: String,
}

#[derive(Debug)]
pub(super) struct Impact {
    pub summary: Summary,
    pub links: Vec<Link>,
    /// The present range of positions; `None` when points have no position.
    pub range: Option<(f64, f64)>,
    pub check_points: Vec<Point>,
    pub inputs: Inputs,
    /// Findings on the same data that include a check of this claim.
    pub shared: Vec<SharedInput>,
    /// Claims of the same name in other projects. They are not dependents.
    pub neighbours: Vec<Neighbour>,
}

fn position(input: SampleInput) -> Option<f64> {
    match input {
        SampleInput::Exponential { s, .. } => Some(s),
        SampleInput::Budget { .. } => None,
    }
}

fn points<'a>(experiment: &Experiment, ids: impl IntoIterator<Item = &'a String>) -> Vec<Point> {
    ids.into_iter()
        .map(|id| Point {
            id: id.clone(),
            at: experiment
                .evaluation
                .samples
                .get(id)
                .and_then(|sample| position(sample.input)),
        })
        .collect()
}

fn links(experiment: &Experiment, summary: &Summary) -> Vec<Link> {
    let record = versions::declared(experiment);
    summary
        .findings
        .iter()
        .map(|finding| {
            let view = experiment.evaluation.views.get(&finding.view);
            let named = record
                .and_then(|record| {
                    record
                        .runs
                        .iter()
                        .find(|run| run.finding == finding.relation.finding)
                })
                .and_then(|run| run.sample.as_ref());
            let decisive = match (finding.relation.role.as_str(), view) {
                ("challenges", Some(view)) => match named {
                    Some(sample) => points(experiment, [sample]),
                    None => points(
                        experiment,
                        view.exceedances.iter().filter_map(|at| view.ids.get(*at)),
                    ),
                },
                _ => Vec::new(),
            };
            Link {
                finding: finding.relation.finding.clone(),
                role: finding.relation.role.clone(),
                qualification: finding.relation.qualification.clone(),
                points: view.map_or_else(Vec::new, |view| points(experiment, &view.ids)),
                decisive,
            }
        })
        .collect()
}

fn range(experiment: &Experiment) -> Option<(f64, f64)> {
    let evaluation = &experiment.evaluation;
    let positions: Option<Vec<f64>> = evaluation
        .samples
        .values()
        .map(|sample| position(sample.input))
        .collect();
    let positions = positions.filter(|positions| !positions.is_empty())?;
    Some(match evaluation.declared_grid {
        Some(grid) => (grid.start, grid.end),
        None => positions
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), at| {
                (low.min(*at), high.max(*at))
            }),
    })
}

fn stale(staleness: &Staleness, task: &Task) -> Option<Stale> {
    let mut found: Option<Stale> = None;
    let mut rests = Vec::new();
    for item in staleness.for_task(&task.id) {
        match (&item.subject, &item.recorded) {
            (Subject::Check { .. }, recorded) => {
                found = Some(Stale {
                    task: task.id.clone(),
                    freshness: item.freshness,
                    inputs: item.inputs.clone(),
                    recorded: recorded.observation().cloned(),
                    recomputed: item.recomputed.clone(),
                    differs: item.answer_differs(),
                    rests: Vec::new(),
                });
            }
            (_, Recorded::Finding { finding, .. }) => {
                rests.push(Rest::Finding(finding.id.clone()));
            }
            (_, Recorded::Assessment { assessment, .. }) => rests.push(Rest::Assessment {
                reviewer: assessment.reviewer.clone(),
                decision: assessment.decision,
            }),
            _ => {}
        }
    }
    found.map(|stale| Stale { rests, ..stale })
}

pub(super) fn collect(
    w: &SolutionView,
    tasks: Option<&[Task]>,
    staleness: Option<&Staleness>,
    key: &ClaimKey,
) -> Option<Impact> {
    let experiment = key.resolve(w)?;
    let summary = claim_page::summary(w, tasks, key)?;
    let own = tasks.map(|tasks| versions::checks(w, experiment, tasks));
    let inputs = match (&own, staleness) {
        (Some(own), Some(_)) if own.is_empty() => Inputs::NoChecks,
        (Some(own), Some(staleness)) => Inputs::Compared {
            checks: own.len(),
            stale: own
                .iter()
                .filter_map(|task| stale(staleness, task))
                .collect(),
        },
        _ => Inputs::NotRead,
    };
    let own = own.unwrap_or_default();
    let mut check_points: Vec<Point> = Vec::new();
    for frozen in own.iter().filter_map(|task| task.target.experiment()) {
        let point = Point {
            id: frozen.selection.sample.clone(),
            at: position(frozen.input()),
        };
        if frozen.selection.claim.revision == summary.revision && !check_points.contains(&point) {
            check_points.push(point);
        }
    }
    let shared = staleness.map_or_else(Vec::new, |staleness| {
        staleness
            .shared
            .iter()
            .filter(|group| {
                let mine = group
                    .findings
                    .iter()
                    .any(|finding| own.iter().any(|task| task.id == finding.task));
                let checks: BTreeSet<_> = group.findings.iter().map(|f| &f.task).collect();
                mine && checks.len() > 1
            })
            .cloned()
            .collect()
    });
    let neighbours = w
        .view
        .experiments
        .values()
        .filter(|other| {
            other.node != experiment.node && other.evaluation.claim.alias == summary.alias
        })
        .map(|other| Neighbour {
            project: w
                .manifest
                .nodes
                .iter()
                .find(|node| node.id == other.node)
                .map_or_else(|| other.node.clone(), |node| node.name.clone()),
            statement: other.evaluation.claim.text.clone(),
        })
        .collect();
    Some(Impact {
        links: links(experiment, &summary),
        range: range(experiment),
        check_points,
        inputs,
        shared,
        neighbours,
        summary,
    })
}
