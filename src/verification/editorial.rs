//! Explicit local roles for an accepted observation and its own pinned claim.
pub mod challenges;
mod store;
pub mod wording;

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
    pub store_id: String,
    pub task: String,
    pub attempt: String,
    pub finding: String,
    pub assessment: String,
    pub input_hash: String,
    pub record_hash: String,
}

impl AcceptedFindingRef {
    fn from_task(store_id: &str, task: &Task, attempt: &str) -> Result<Self> {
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
            .filter(|item| item.result != CheckResult::Unavailable)
            .ok_or_else(|| {
                Error("accepted finding is missing its exact recorded observation".into())
            })?;
        task.target.validate_observation(observation)?;
        Ok(Self {
            store_id: store_id.into(),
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

    fn in_store(&self, store_id: &str) -> Result<()> {
        if self.store_id != store_id {
            return Err(Error(
                "editorial accepted finding belongs to a different store".into(),
            ));
        }
        Ok(())
    }

    fn load(
        &self,
        connection: &Connection,
        scope: &EditorialScope,
        store_id: &str,
    ) -> Result<Task> {
        self.in_store(store_id)?;
        let task = scoped_task(connection, scope, &self.task)?;
        self.check_attempt(&task, store_id)?;
        Ok(task)
    }

    fn check_attempt(&self, task: &Task, store_id: &str) -> Result<()> {
        if *self != Self::from_task(store_id, task, &self.attempt)? {
            return Err(Error(
                "editorial accepted finding reference differs from the stored attempt".into(),
            ));
        }
        Ok(())
    }
}

fn check_task_scope(task: &Task, scope: &EditorialScope) -> Result<()> {
    if task.target.lab() != scope.lab || task.target.solution() != scope.solution {
        return Err(Error(
            "editorial source task unavailable in this solution".into(),
        ));
    }
    Ok(())
}

fn scoped_task(connection: &Connection, scope: &EditorialScope, id: &str) -> Result<Task> {
    let task = read_task(connection, id)?
        .filter(|task| task.id == id)
        .ok_or_else(|| Error("editorial source task unavailable or inconsistent".into()))?;
    check_task_scope(&task, scope)?;
    Ok(task)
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

impl EditorialProjection {
    /// Forms a candidate for a task already read from the same store as this projection.
    /// Writable commands re-read the accepted finding and verify the store identity.
    pub fn candidate(&self, task: &Task, attempt: &str) -> Result<AcceptedFindingRef> {
        let store_id = store::require_identity(self.store_id.as_deref())?;
        check_task_scope(task, &self.scope)?;
        AcceptedFindingRef::from_task(store_id, task, attempt)
    }
}
