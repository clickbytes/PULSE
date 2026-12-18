use super::*;
use crate::{
    rules::{Coverage, Method},
    solution::ExperimentSelection,
};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ExperimentComparison {
    Absolute,
    Upper,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ExperimentEvidence {
    pub selection: ExperimentSelection,
    pub coverage: Coverage,
    pub comparison: ExperimentComparison,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ExperimentArtifacts {
    pub experiment: ExperimentEvidence,
}

pub(super) fn source(
    workspace: &Workspace,
    task: &Task,
    attempt: &str,
) -> Result<(Endpoint, HandoffPayload)> {
    let target = &task.target;
    let experiment = target
        .experiment()
        .ok_or_else(|| Error("experiment handoffs require a frozen experiment check".into()))?;
    if !target.matches_workspace(workspace) {
        return Err(Error(
            "handoff experiment inputs changed or are unavailable".into(),
        ));
    }
    let sender = study(workspace, &experiment.selection.node)?;
    let attempt = latest_attempt(task, attempt)?;
    Ok((sender, assessed_payload(target, attempt)?))
}

pub(super) fn assessed_payload(target: &FrozenSample, attempt: &Attempt) -> Result<HandoffPayload> {
    let frozen = target
        .experiment()
        .ok_or_else(|| Error("experiment handoffs require a frozen experiment check".into()))?;
    let (assessment, observation) = accepted_observation(target, attempt)?;
    let method = frozen.selection.method;
    let value = observation
        .value
        .ok_or_else(|| Error("handoff experiment observation unavailable".into()))?;
    let comparison = match method {
        Method::ExpV1 => ExperimentComparison::Absolute,
        Method::BudgetV1 => ExperimentComparison::Upper,
    };
    Ok(HandoffPayload {
        finding: assessment.finding.clone(),
        assessment: assessment.id.clone(),
        sample: frozen.selection.sample.clone(),
        value,
        unit: observation.unit.clone(),
        threshold: observation.threshold,
        result: observation.result,
        input_hash: target.hash().into(),
        provenance: HandoffProvenance::Experiment(Box::new(ExperimentArtifacts {
            experiment: ExperimentEvidence {
                selection: frozen.selection.clone(),
                coverage: frozen.coverage,
                comparison,
            },
        })),
    })
}
