//! An authored run selects a view to recalculate. No attempt is executed or recorded.
use super::{experiment::history::HistoryProjection, Error, Result, Workspace};
use serde_json::{json, Value};

pub(super) fn project(w: &Workspace, id: &str, run: Option<&str>) -> Result<Value> {
    let reference = w
        .manifest
        .experiments
        .iter()
        .find(|r| r.id == id)
        .ok_or_else(|| Error(format!("unknown experiment {id:?}")))?;
    if let Some(reason) = w.view.unavailable.get(&reference.repo) {
        return Err(Error(format!(
            "history source {} unavailable: {reason}",
            reference.repo
        )));
    }
    let experiment = w.view.experiments.get(id).ok_or_else(|| {
        let reason = w
            .view
            .experiment_problems
            .get(id)
            .map_or("input unavailable", String::as_str);
        Error(format!("experiment {id:?} unavailable: {reason}"))
    })?;
    let Some(run_id) = run else {
        let lineage = w.experiment_lineage(id)?;
        let history = match &experiment.history {
            Some(history) => serde_json::to_value(history)?,
            None => json!({"status":"not_declared"}),
        };
        return Ok(json!({
            "pin":lineage.pin,
            "history":history,
            "recomputed":{"protocol":lineage.protocol,"views":lineage.views}
        }));
    };
    let history = match &experiment.history {
        Some(HistoryProjection::Available(history)) => history,
        Some(HistoryProjection::Unavailable { reason, .. }) => {
            return Err(Error(format!("authored history unavailable: {reason}")))
        }
        None => return Err(Error("no history declared for this experiment".into())),
    };
    let find = |name: &str| {
        history
            .runs
            .iter()
            .find(|r| r.id == name)
            .ok_or_else(|| Error(format!("unknown authored run {name:?}")))
    };
    let selected = find(run_id)?;
    let view = w.experiment_view(id, &selected.view)?;
    let sample = selected
        .sample
        .as_ref()
        .map(|name| {
            experiment
                .evaluation
                .samples
                .get(name)
                .filter(|_| {
                    experiment.evaluation.views[&selected.view]
                        .ids
                        .contains(name)
                })
                .ok_or_else(|| Error("declared sample is unavailable in this view".into()))
        })
        .transpose()?;
    let overlap = selected
        .shared_inputs
        .as_deref()
        .map(|other| w.experiment_overlap(id, &find(other)?.view, &selected.view))
        .transpose()?;
    let milestone = history
        .milestones
        .iter()
        .find(|m| m.id == selected.at)
        .ok_or_else(|| Error("missing authored milestone".into()))?;
    let relations: Vec<_> = history
        .relations
        .iter()
        .filter(|r| r.source == selected.finding)
        .collect();
    Ok(json!({
        "pin":view.pin,
        "authored":{
            "synthetic":history.synthetic,
            "artifact_experiment":history.artifact_experiment,
            "provenance":history.provenance,
            "milestone":milestone,
            "run":selected,
            "relations":relations
        },
        "recomputed":{
            "protocol":view.protocol,
            "view":view.view,
            "sample":sample,
            "overlap":overlap
        }
    }))
}
