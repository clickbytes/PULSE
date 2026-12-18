//! Explicit local roles for an accepted observation and its own pinned claim.
mod store;

use super::{
    read_task, required, CheckResult, Decision, Error, FrozenInput, FrozenInputs, FrozenSample,
    Result, Task, Workspace,
};
use crate::{
    record,
    solution::{relations::EvidenceRole, ExperimentRevision},
};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

pub(super) use store::initialize;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EditorialScope {
    pub lab: String,
    pub solution: String,
}

impl EditorialScope {
    pub fn from_workspace(workspace: &Workspace) -> Self {
        Self {
            lab: workspace.manifest.lab_id.clone(),
            solution: workspace.manifest.solution_id.clone(),
        }
    }

    fn validate(&self) -> Result<()> {
        required(&self.lab, "editorial lab")?;
        required(&self.solution, "editorial solution")
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AcceptedFindingRef {
    pub task: String,
    pub attempt: String,
    pub finding: String,
    pub assessment: String,
    pub input_hash: String,
    pub record_hash: String,
}

impl AcceptedFindingRef {
    pub fn from_task(task: &Task, attempt: &str) -> Result<Self> {
        let mut attempts = task.attempts.iter().filter(|item| item.id == attempt);
        let attempt = attempts
            .next()
            .ok_or_else(|| Error("editorial finding attempt unavailable".into()))?;
        if attempts.next().is_some() {
            return Err(Error("duplicate editorial finding attempt ID".into()));
        }
        let finding = attempt
            .finding
            .as_ref()
            .ok_or_else(|| Error("editorial link requires an accepted finding".into()))?;
        let assessment = attempt
            .assessment
            .as_ref()
            .filter(|item| item.decision == Decision::Accept && item.finding == finding.id)
            .ok_or_else(|| Error("editorial link requires an accepted finding".into()))?;
        let observation = attempt
            .observation
            .as_ref()
            .filter(|item| {
                item.input_hash == task.target.hash()
                    && item.value.is_some_and(f64::is_finite)
                    && item.result != CheckResult::Unavailable
                    && item.unit == task.target.unit()
                    && item.threshold.to_bits() == task.target.threshold().to_bits()
                    && item.method == task.target.method()
            })
            .ok_or_else(|| {
                Error("accepted finding is missing its exact recorded observation".into())
            })?;
        let value = observation.value.expect("validated observation value");
        let exceeds = match observation.method {
            Some(method) => method.exceeds(value, observation.threshold),
            None => value > observation.threshold,
        };
        if exceeds != (observation.result == CheckResult::AboveThreshold)
            || matches!(&task.target.inputs, FrozenInputs::Measurement(_)
                if task.target.value().map(f64::to_bits) != Some(value.to_bits()))
        {
            return Err(Error(
                "accepted finding disagrees with its recorded input or policy".into(),
            ));
        }
        Ok(Self {
            task: task.id.clone(),
            attempt: attempt.id.clone(),
            finding: finding.id.clone(),
            assessment: assessment.id.clone(),
            input_hash: observation.input_hash.clone(),
            record_hash: crate::solution::digest(&serde_json::to_vec(&(
                &task.id,
                task.target.hash(),
                attempt,
            ))?),
        })
    }

    fn load(&self, connection: &Connection, scope: &EditorialScope) -> Result<Task> {
        let task = read_task(connection, &self.task)?
            .filter(|task| task.id == self.task)
            .ok_or_else(|| Error("editorial source task unavailable or inconsistent".into()))?;
        if task.target.lab() != scope.lab
            || task.target.solution() != scope.solution
            || *self != Self::from_task(&task, &self.attempt)?
        {
            return Err(Error(
                "editorial accepted finding reference differs from the stored attempt".into(),
            ));
        }
        Ok(task)
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum EditorialClaim {
    Document {
        key: String,
        alias: String,
        source: FrozenInput,
        statement: String,
    },
    Experiment {
        experiment: String,
        node: String,
        bundle_lab: String,
        bundle_project: String,
        claim: ExperimentRevision,
        source: FrozenInput,
        statement: String,
    },
}

impl EditorialClaim {
    /// Resolve the exact checked claim for an explicit, read-only preview.
    pub fn preview(task: &Task, workspace: &Workspace) -> Result<Self> {
        Self::matching(task, Some(workspace))
    }

    fn matching(task: &Task, workspace: Option<&Workspace>) -> Result<Self> {
        let workspace = workspace
            .ok_or_else(|| Error("editorial authoring requires the matched workspace".into()))?;
        if !task.target.matches_workspace(workspace) {
            return Err(Error(
                "editorial claim or finding inputs differ from the frozen workspace".into(),
            ));
        }
        match &task.target.inputs {
            FrozenInputs::Measurement(input) => {
                let document = &workspace.view.documents[&input.document];
                let statement = record::parse("claims", &document.id, &document.raw)
                    .ok()
                    .filter(|_| document.kind == "claims")
                    .and_then(|claim| claim.statement())
                    .filter(|text| !text.trim().is_empty())
                    .ok_or_else(|| {
                        Error(
                            "the checked document requires a parsed claim with a Statement section"
                                .into(),
                        )
                    })?;
                Ok(Self::Document {
                    key: input.document.clone(),
                    alias: document.id.clone(),
                    source: input.document_input.clone(),
                    statement,
                })
            }
            FrozenInputs::Experiment(input) => Ok(Self::Experiment {
                experiment: input.selection.experiment.clone(),
                node: input.selection.node.clone(),
                bundle_lab: input.selection.bundle_lab.clone(),
                bundle_project: input.selection.bundle_project.clone(),
                claim: input.selection.claim.clone(),
                source: input.manifest_input.clone(),
                statement: input.claim_text.clone(),
            }),
        }
    }

    fn matches_target(&self, target: &FrozenSample) -> bool {
        match (self, &target.inputs) {
            (
                Self::Document {
                    key,
                    alias,
                    source,
                    statement,
                },
                FrozenInputs::Measurement(input),
            ) => {
                key == &input.document
                    && source == &input.document_input
                    && source
                        .path
                        .rsplit('/')
                        .next()
                        .and_then(|name| name.strip_suffix(".md"))
                        == Some(alias)
                    && !statement.trim().is_empty()
            }
            (
                Self::Experiment {
                    experiment,
                    node,
                    bundle_lab,
                    bundle_project,
                    claim,
                    source,
                    statement,
                },
                FrozenInputs::Experiment(input),
            ) => {
                let pin = &input.selection;
                experiment == &pin.experiment
                    && node == &pin.node
                    && bundle_lab == &pin.bundle_lab
                    && bundle_project == &pin.bundle_project
                    && claim == &pin.claim
                    && source == &input.manifest_input
                    && statement == &input.claim_text
            }
            _ => false,
        }
    }
}

/// Safe caller input: a command can name a stored ref/head, not supply claim bytes.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum EditorialAction {
    Link {
        finding: AcceptedFindingRef,
        role: EvidenceRole,
        editor: String,
        reason: String,
        occurred_at: Option<i64>,
    },
    Correct {
        head: String,
        role: EvidenceRole,
        editor: String,
        reason: String,
        occurred_at: Option<i64>,
    },
    Withdraw {
        head: String,
        editor: String,
        reason: String,
        occurred_at: Option<i64>,
    },
}

impl EditorialAction {
    fn annotation(&self) -> (&str, &str, Option<i64>) {
        match self {
            Self::Link {
                editor,
                reason,
                occurred_at,
                ..
            }
            | Self::Correct {
                editor,
                reason,
                occurred_at,
                ..
            }
            | Self::Withdraw {
                editor,
                reason,
                occurred_at,
                ..
            } => (editor, reason, *occurred_at),
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EditorialEvent {
    pub id: String,
    pub link: String,
    pub store_id: String,
    pub scope: EditorialScope,
    pub sequence: u64,
    /// UTC seconds since the Unix epoch when the local event was persisted.
    pub recorded_at: i64,
    /// Optional UTC seconds of the editorial action itself.
    pub occurred_at: Option<i64>,
    pub editor: String,
    pub reason: String,
    pub change: EditorialChange,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum EditorialChange {
    Link {
        finding: Box<AcceptedFindingRef>,
        claim: Box<EditorialClaim>,
        role: EvidenceRole,
    },
    Correct {
        supersedes: String,
        role: EvidenceRole,
    },
    Withdraw {
        supersedes: String,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EditorialLink {
    pub link: String,
    pub head: String,
    pub sequence: u64,
    pub finding: AcceptedFindingRef,
    pub claim: EditorialClaim,
    pub role: EvidenceRole,
    pub editor: String,
    pub reason: String,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct EditorialProjection {
    pub store_id: Option<String>,
    pub scope: EditorialScope,
    pub through: u64,
    pub recorded_through: u64,
    pub events: Vec<EditorialEvent>,
    pub active: Vec<EditorialLink>,
}
