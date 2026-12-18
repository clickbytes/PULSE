//! Explicit, local exchange of an assessed sample observation between solution studies.
//! Disabling the policy blocks new proposals, approvals and deliveries. A delivery
//! remains readable and answerable by its exact recipient while its route stays valid.
use super::{
    read_task, required, storage, Assessment, Attempt, CheckResult, Decision, FrozenInput,
    FrozenSample, Observation, Result, Task, VerificationStore,
};
use crate::{
    git::Error,
    solution::{
        digest,
        relations::{Endpoint, EntityKind},
        Kind, Workspace,
    },
};
use rusqlite::{params, Connection, OptionalExtension, Transaction, TransactionBehavior};
use serde::{Deserialize, Serialize};

mod experiment;
pub use experiment::{ExperimentArtifacts, ExperimentComparison, ExperimentEvidence};

pub(super) fn initialize(tx: &Transaction<'_>) -> Result<()> {
    tx.execute_batch(
        "CREATE TABLE handoff_policy (lab TEXT NOT NULL, solution TEXT NOT NULL,
            enabled INTEGER NOT NULL, generation INTEGER NOT NULL, PRIMARY KEY(lab, solution));
         CREATE TABLE handoffs (id TEXT PRIMARY KEY NOT NULL, dedup TEXT UNIQUE NOT NULL, state TEXT NOT NULL);
         CREATE TABLE handoff_commands (id TEXT PRIMARY KEY NOT NULL, request TEXT NOT NULL, outcome TEXT NOT NULL);
         PRAGMA user_version = 2;",
    ).map_err(storage)?;
    Ok(())
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum HandoffAction {
    SetEnabled {
        enabled: bool,
        actor: String,
    },
    Propose {
        task: String,
        attempt: String,
        recipient: String,
        purpose: String,
        author: String,
        forward_from: Option<String>,
    },
    ProposeExperiment {
        task: String,
        attempt: String,
        recipient: Endpoint,
        purpose: String,
        author: String,
    },
    Approve {
        handoff: String,
        reviewer: String,
    },
    Deliver {
        handoff: String,
        approval: String,
        actor: String,
    },
    Respond {
        handoff: String,
        recipient: Endpoint,
        decision: RecipientDecision,
        actor: String,
        reason: String,
    },
    Withdraw {
        handoff: String,
        actor: String,
        reason: String,
    },
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RecipientDecision {
    Dismiss,
    Defer,
    RequestVerification,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct HandoffPayload {
    pub finding: String,
    pub assessment: String,
    pub sample: String,
    pub value: f64,
    pub unit: String,
    pub threshold: f64,
    pub result: CheckResult,
    pub input_hash: String,
    #[serde(flatten)]
    pub provenance: HandoffProvenance,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(untagged)]
pub enum HandoffProvenance {
    Measurement(MeasurementArtifacts),
    Experiment(Box<ExperimentArtifacts>),
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MeasurementArtifacts {
    pub document: FrozenInput,
    pub measurement: FrozenInput,
}

impl HandoffPayload {
    pub fn experiment(&self) -> Option<&ExperimentEvidence> {
        match &self.provenance {
            HandoffProvenance::Experiment(artifacts) => Some(&artifacts.experiment),
            HandoffProvenance::Measurement(_) => None,
        }
    }

    pub fn measurement(&self) -> Option<&MeasurementArtifacts> {
        match &self.provenance {
            HandoffProvenance::Measurement(artifacts) => Some(artifacts),
            HandoffProvenance::Experiment(_) => None,
        }
    }
}

#[derive(Clone, Copy)]
enum SourceKind {
    Measurement,
    Experiment,
}

impl HandoffProvenance {
    fn kind(&self) -> SourceKind {
        match self {
            Self::Measurement(_) => SourceKind::Measurement,
            Self::Experiment(_) => SourceKind::Experiment,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Approval {
    pub id: String,
    pub reviewer: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Delivery {
    pub id: String,
    pub actor: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct RecipientResponse {
    pub id: String,
    pub actor: String,
    pub decision: RecipientDecision,
    pub reason: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Withdrawal {
    pub id: String,
    pub actor: String,
    pub reason: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Handoff {
    pub id: String,
    pub lab: String,
    pub solution: String,
    pub task: String,
    pub attempt: String,
    pub policy_generation: i64,
    pub sender: Endpoint,
    pub recipient: Endpoint,
    pub route: Vec<Endpoint>,
    pub forward_from: Option<String>,
    pub purpose: String,
    pub author: String,
    pub payload: HandoffPayload,
    pub approval: Option<Approval>,
    pub delivery: Option<Delivery>,
    pub response: Option<RecipientResponse>,
    pub withdrawal: Option<Withdrawal>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum HandoffOutcome {
    Policy { enabled: bool, generation: i64 },
    Proposed { handoff: String },
    Approved { approval: Approval },
    Delivered { delivery: Delivery },
    Responded { response: RecipientResponse },
    Withdrawn { withdrawal: Withdrawal },
}

/// A local operator can inspect their own solution's entire audit history.
/// Recipient-facing clients must still use handoff_for.
#[derive(Debug, Serialize)]
pub struct Exchange {
    pub enabled: bool,
    pub generation: i64,
    pub records: Vec<Handoff>,
}
impl Exchange {
    pub fn fingerprint(&self) -> Result<String> {
        Ok(digest(&serde_json::to_vec(self)?))
    }
}
fn exchange(connection: &Connection, workspace: &Workspace) -> Result<Exchange> {
    let (enabled, generation) = policy(connection, workspace)?;
    let mut statement = connection
        .prepare("SELECT id, state FROM handoffs ORDER BY rowid DESC")
        .map_err(storage)?;
    let rows = statement
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })
        .map_err(storage)?;
    let mut records = Vec::new();
    for row in rows {
        let (id, state) = row.map_err(storage)?;
        let record: Handoff = serde_json::from_str(&state)?;
        if record.lab == workspace.manifest.lab_id
            && record.solution == workspace.manifest.solution_id
        {
            if record.id != id {
                return Err(Error("stored handoff identity mismatch".into()));
            }
            records.push(record)
        }
    }
    Ok(Exchange {
        enabled,
        generation,
        records,
    })
}
pub(super) fn read_inbox_exchange(
    connection: &Connection,
    workspace: &Workspace,
) -> Result<(
    Exchange,
    std::collections::BTreeMap<String, super::inbox::HandoffEligibility>,
)> {
    use super::inbox::{HandoffEligibility as Eligibility, HandoffPhase as Phase};
    let exchange = exchange(connection, workspace)?;
    let mut actions = std::collections::BTreeMap::new();
    let records: std::collections::BTreeMap<_, _> = exchange
        .records
        .iter()
        .map(|record| (record.id.as_str(), record))
        .collect();
    if exchange.generation < 0 {
        return Err(Error("invalid handoff policy generation".into()));
    }
    for record in &exchange.records {
        validate_recorded_source(connection, record)?;
        let unique: std::collections::BTreeSet<_> = record.route.iter().collect();
        let route_matches = match &record.forward_from {
            None => record.route.len() == 2,
            Some(id) => records.get(id.as_str()).is_some_and(|parent| {
                parent.delivery.is_some()
                    && parent.task == record.task
                    && parent.attempt == record.attempt
                    && parent.payload.matches_exactly(&record.payload)
                    && record
                        .route
                        .split_last()
                        .is_some_and(|(_, earlier)| earlier == parent.route)
            }),
        };
        if record.route.len() < 2
            || unique.len() != record.route.len()
            || !route_matches
            || record.route.last() != Some(&record.recipient)
            || record.route.get(record.route.len().saturating_sub(2)) != Some(&record.sender)
            || record.delivery.is_some() && record.approval.is_none()
            || record.response.is_some() && record.delivery.is_none()
            || record.policy_generation < 0
            || record.policy_generation > exchange.generation
        {
            return Err(Error(format!("inconsistent stored handoff {}", record.id)));
        }
        let eligibility = if record.withdrawal.is_some() || record.response.is_some() {
            Eligibility::Recorded
        } else {
            let (phase, gate) = if record.delivery.is_some() {
                (
                    Phase::Respond,
                    response_gate(connection, workspace, record, &record.recipient),
                )
            } else {
                (
                    if record.approval.is_some() {
                        Phase::Deliver
                    } else {
                        Phase::Approve
                    },
                    transfer_gate(
                        connection,
                        workspace,
                        record,
                        exchange.enabled,
                        exchange.generation,
                    ),
                )
            };
            match gate {
                Ok(()) => Eligibility::Available(phase),
                Err(error) => Eligibility::Blocked {
                    phase,
                    reason: error.to_string(),
                },
            }
        };
        actions.insert(record.id.clone(), eligibility);
    }
    Ok((exchange, actions))
}

impl VerificationStore {
    pub fn exchange(&self, workspace: &Workspace) -> Result<Exchange> {
        let tx = self.connection.unchecked_transaction().map_err(storage)?;
        let result = exchange(&tx, workspace)?;
        tx.commit().map_err(storage)?;
        Ok(result)
    }
    pub fn execute_handoff(
        &mut self,
        command_id: &str,
        workspace: &Workspace,
        action: &HandoffAction,
    ) -> Result<HandoffOutcome> {
        self.execute_handoff_checked(command_id, workspace, action, None)
    }
    pub fn execute_handoff_checked(
        &mut self,
        command_id: &str,
        workspace: &Workspace,
        action: &HandoffAction,
        expected: Option<&str>,
    ) -> Result<HandoffOutcome> {
        required(command_id, "handoff command ID")?;
        let scope = (&workspace.manifest.lab_id, &workspace.manifest.solution_id);
        let request = serde_json::to_string(&(scope, &workspace.receipt.manifest_hash, action))?;
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(storage)?;
        let prior: Option<(String, String)> = tx
            .query_row(
                "SELECT request, outcome FROM handoff_commands WHERE id = ?1",
                [command_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(storage)?;
        if let Some((previous, outcome)) = prior {
            if previous != request {
                return Err(Error("conflicting handoff command ID".into()));
            }
            let outcome = serde_json::from_str(&outcome)?;
            let source = match (action, &outcome) {
                (
                    HandoffAction::Propose { .. } | HandoffAction::ProposeExperiment { .. },
                    HandoffOutcome::Proposed { handoff },
                )
                | (HandoffAction::Approve { handoff, .. }, _)
                | (HandoffAction::Deliver { handoff, .. }, _)
                | (HandoffAction::Respond { handoff, .. }, _) => Some(handoff),
                _ => None,
            };
            if let Some(id) = source {
                let handoff = scoped(&tx, workspace, id)?;
                validate_recorded_source(&tx, &handoff)?;
            }
            return Ok(outcome);
        }
        if let Some(expected) = expected {
            if exchange(&tx, workspace)?.fingerprint()? != expected {
                return Err(Error(
                    "handoff history changed, reload before deciding".into(),
                ));
            }
        }
        let outcome = apply(&tx, command_id, workspace, action)?;
        tx.execute(
            "INSERT INTO handoff_commands (id, request, outcome) VALUES (?1, ?2, ?3)",
            params![command_id, request, serde_json::to_string(&outcome)?],
        )
        .map_err(storage)?;
        tx.commit().map_err(storage)?;
        Ok(outcome)
    }

    /// Local audit view, including disabled or withdrawn handoffs.
    pub fn handoff(&self, id: &str) -> Result<Option<Handoff>> {
        read(&self.connection, id)
    }

    /// Recipient view. Auditable records remain in the local store if access later changes.
    pub fn handoff_for(
        &self,
        workspace: &Workspace,
        recipient: &Endpoint,
        id: &str,
    ) -> Result<Handoff> {
        let tx = self.connection.unchecked_transaction().map_err(storage)?;
        let handoff = scoped(&tx, workspace, id)?;
        recipient_access(workspace, &handoff, recipient)?;
        check_route(&tx, workspace, &handoff)?;
        validate_recorded_source(&tx, &handoff)?;
        tx.commit().map_err(storage)?;
        Ok(handoff)
    }
}

fn read(connection: &Connection, id: &str) -> Result<Option<Handoff>> {
    connection
        .query_row("SELECT state FROM handoffs WHERE id = ?1", [id], |row| {
            row.get::<_, String>(0)
        })
        .optional()
        .map_err(storage)?
        .map(|state| Ok(serde_json::from_str(&state)?))
        .transpose()
}

fn scoped(connection: &Connection, workspace: &Workspace, id: &str) -> Result<Handoff> {
    read(connection, id)?
        .filter(|item| {
            item.lab == workspace.manifest.lab_id && item.solution == workspace.manifest.solution_id
        })
        .ok_or_else(|| Error("handoff unavailable in this solution".into()))
}

/// Resolve a local destination against this exact manifest revision.
pub fn study(workspace: &Workspace, id: &str) -> Result<Endpoint> {
    if !workspace
        .manifest
        .nodes
        .iter()
        .any(|node| node.id == id && node.kind == Kind::Research)
    {
        return Err(Error(
            "handoff recipient or sender must be a research study in this solution".into(),
        ));
    }
    Ok(Endpoint {
        kind: EntityKind::Study,
        key: format!(
            "{}/{}/{id}",
            workspace.manifest.lab_id, workspace.manifest.solution_id
        ),
        revision: workspace.receipt.manifest_hash.clone(),
    })
}

fn policy(connection: &Connection, workspace: &Workspace) -> Result<(bool, i64)> {
    Ok(connection
        .query_row(
            "SELECT enabled, generation FROM handoff_policy WHERE lab = ?1 AND solution = ?2",
            params![workspace.manifest.lab_id, workspace.manifest.solution_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .map_err(storage)?
        .unwrap_or((false, 0)))
}

fn source(
    connection: &Connection,
    workspace: &Workspace,
    task: &str,
    attempt: &str,
    kind: SourceKind,
) -> Result<(Endpoint, HandoffPayload)> {
    let task = read_task(connection, task)?
        .ok_or_else(|| Error("handoff source task unavailable".into()))?;
    match kind {
        SourceKind::Measurement => measurement_source(workspace, &task, attempt),
        SourceKind::Experiment => experiment::source(workspace, &task, attempt),
    }
}

fn measurement_source(
    workspace: &Workspace,
    task: &Task,
    attempt: &str,
) -> Result<(Endpoint, HandoffPayload)> {
    let target = &task.target;
    let inputs = target
        .measurement()
        .ok_or_else(|| Error("document handoff payloads are unavailable for experiment checks. Use propose_experiment.".into()))?;
    let pins_match = |input: &FrozenInput| {
        workspace
            .receipt
            .versions
            .get(&input.repository)
            .is_some_and(|version| {
                version.revision == input.revision
                    && version
                        .files
                        .get(&input.path)
                        .is_some_and(|stamp| stamp.hash == input.hash && stamp.bytes == input.bytes)
            })
    };
    let doc = workspace
        .view
        .documents
        .get(target.document())
        .filter(|doc| {
            doc.measurement.as_deref().is_some_and(|key| {
                key == format!(
                    "{}/{}",
                    inputs.measurement.repository, inputs.measurement.path
                ) && workspace.view.series.contains_key(key)
            })
        })
        .ok_or_else(|| Error("handoff source document or sample unavailable".into()))?;
    if target.lab() != workspace.manifest.lab_id
        || target.solution() != workspace.manifest.solution_id
        || inputs.manifest_hash != workspace.receipt.manifest_hash
        || !pins_match(&inputs.document_input)
        || !pins_match(&inputs.measurement)
    {
        return Err(Error(
            "handoff source pins changed or belong to another solution".into(),
        ));
    }
    let sender = study(workspace, &doc.node)?;
    let attempt = latest_attempt(task, attempt)?;
    Ok((sender, assessed_payload(target, attempt)?))
}

fn latest_attempt<'a>(task: &'a Task, id: &str) -> Result<&'a Attempt> {
    task.attempts
        .last()
        .filter(|item| item.id == id)
        .ok_or_else(|| Error("handoff source attempt stale".into()))
}

fn accepted_observation<'a>(
    target: &FrozenSample,
    attempt: &'a Attempt,
) -> Result<(&'a Assessment, &'a Observation)> {
    let assessment = attempt
        .assessment
        .as_ref()
        .filter(|item| {
            item.decision == Decision::Accept
                && attempt
                    .finding
                    .as_ref()
                    .is_some_and(|finding| finding.id == item.finding)
        })
        .ok_or_else(|| Error("handoff source needs an accepted finding".into()))?;
    let observation = attempt
        .observation
        .as_ref()
        .ok_or_else(|| Error("handoff observation unavailable".into()))?;
    target.validate_observation(observation)?;
    Ok((assessment, observation))
}

fn validate_recorded_source(connection: &Connection, handoff: &Handoff) -> Result<()> {
    let task = read_task(connection, &handoff.task)?
        .ok_or_else(|| Error("handoff source task unavailable".into()))?;
    handoff
        .recorded_attempt(&task)
        .map(|_| ())
        .ok_or_else(|| Error("handoff payload differs from the recorded source".into()))
}

fn assessed_payload(target: &FrozenSample, attempt: &Attempt) -> Result<HandoffPayload> {
    let inputs = target
        .measurement()
        .ok_or_else(|| Error("document handoff payloads are unavailable for experiment checks. Use propose_experiment.".into()))?;
    let (assessment, observation) = accepted_observation(target, attempt)?;
    let payload = HandoffPayload {
        finding: assessment.finding.clone(),
        assessment: assessment.id.clone(),
        sample: target.sample().into(),
        value: observation
            .value
            .ok_or_else(|| Error("handoff sample unavailable".into()))?,
        unit: observation.unit.clone(),
        threshold: observation.threshold,
        result: observation.result,
        input_hash: target.hash().into(),
        provenance: HandoffProvenance::Measurement(MeasurementArtifacts {
            document: inputs.document_input.clone(),
            measurement: inputs.measurement.clone(),
        }),
    };
    Ok(payload)
}

impl Handoff {
    /// Historical inspection remains available after a retry. Only the exact recorded
    /// attempt may explain this delivery, even if a newer attempt has the same value.
    pub fn recorded_attempt<'a>(&self, task: &'a Task) -> Option<&'a Attempt> {
        if self.task != task.id
            || self.lab != task.target.lab()
            || self.solution != task.target.solution()
        {
            return None;
        }
        let attempt = task.attempts.iter().find(|a| a.id == self.attempt)?;
        let payload = match self.payload.provenance.kind() {
            SourceKind::Measurement => assessed_payload(&task.target, attempt),
            SourceKind::Experiment => experiment::assessed_payload(&task.target, attempt),
        }
        .ok()?;
        if !self.payload.matches_exactly(&payload) {
            return None;
        }
        Some(attempt)
    }

    pub fn recipient_study<'a>(&'a self, w: &Workspace) -> Option<&'a str> {
        let (_, id) = self.recipient.key.rsplit_once('/')?;
        (self.lab == w.manifest.lab_id
            && self.solution == w.manifest.solution_id
            && study(w, id).ok()? == self.recipient)
            .then_some(id)
    }
}

impl HandoffPayload {
    fn matches_exactly(&self, other: &Self) -> bool {
        self == other
            && self.value.to_bits() == other.value.to_bits()
            && self.threshold.to_bits() == other.threshold.to_bits()
    }
}

fn check_route(connection: &Connection, workspace: &Workspace, handoff: &Handoff) -> Result<()> {
    let mut previous = handoff.forward_from.as_deref().map(str::to_owned);
    let mut visited = std::collections::BTreeSet::from([handoff.id.clone()]);
    if handoff.withdrawal.is_some() {
        return Err(Error("handoff withdrawn".into()));
    }
    while let Some(id) = previous {
        if !visited.insert(id.clone()) {
            return Err(Error("cyclic handoff history".into()));
        }
        let ancestor = scoped(connection, workspace, &id)?;
        if ancestor.withdrawal.is_some() || ancestor.delivery.is_none() {
            return Err(Error("handoff ancestor withdrawn or undelivered".into()));
        }
        previous = ancestor.forward_from;
    }
    Ok(())
}

fn recipient_access(workspace: &Workspace, handoff: &Handoff, recipient: &Endpoint) -> Result<()> {
    let id = handoff
        .recipient
        .key
        .rsplit_once('/')
        .map(|(_, node)| node)
        .ok_or_else(|| Error("invalid stored recipient".into()))?;
    if handoff.delivery.is_none()
        || recipient != &handoff.recipient
        || *recipient != study(workspace, id)?
    {
        return Err(Error(
            "handoff unavailable to this recipient at this revision".into(),
        ));
    }
    Ok(())
}

enum Destination<'a> {
    Measurement {
        study: &'a str,
        forward_from: Option<&'a str>,
    },
    Experiment(&'a Endpoint),
}

struct Proposal<'a> {
    task: &'a str,
    attempt: &'a str,
    destination: Destination<'a>,
    purpose: &'a str,
    author: &'a str,
}

fn propose(
    tx: &Transaction<'_>,
    command_id: &str,
    workspace: &Workspace,
    enabled: bool,
    generation: i64,
    proposal: Proposal<'_>,
) -> Result<HandoffOutcome> {
    if !enabled {
        return Err(Error("local handoff policy disabled".into()));
    }
    required(proposal.purpose, "handoff purpose")?;
    required(proposal.author, "handoff author")?;
    let (recipient, kind, forward_from) = match proposal.destination {
        Destination::Measurement {
            study: id,
            forward_from,
        } => (study(workspace, id)?, SourceKind::Measurement, forward_from),
        Destination::Experiment(exact) => {
            let current = exact
                .key
                .rsplit_once('/')
                .and_then(|(_, id)| study(workspace, id).ok())
                .filter(|recipient| recipient == exact)
                .ok_or_else(|| {
                    Error("experiment handoff recipient revision is unavailable".into())
                })?;
            (current, SourceKind::Experiment, None)
        }
    };
    let (origin, payload) = source(tx, workspace, proposal.task, proposal.attempt, kind)?;
    let (sender, mut route) = if let Some(parent) = forward_from {
        let parent = scoped(tx, workspace, parent)?;
        recipient_access(workspace, &parent, &parent.recipient)?;
        check_route(tx, workspace, &parent)?;
        if parent.task != proposal.task
            || parent.attempt != proposal.attempt
            || parent.payload != payload
        {
            return Err(Error("forwarded handoff source differs from parent".into()));
        }
        (parent.recipient, parent.route)
    } else {
        (origin.clone(), vec![origin])
    };
    if route.contains(&recipient) {
        return Err(Error("handoff route repeats a study".into()));
    }
    route.push(recipient.clone());
    let id = format!("handoff:{command_id}");
    let handoff = Handoff {
        id: id.clone(),
        lab: workspace.manifest.lab_id.clone(),
        solution: workspace.manifest.solution_id.clone(),
        task: proposal.task.into(),
        attempt: proposal.attempt.into(),
        policy_generation: generation,
        sender,
        recipient,
        route,
        forward_from: forward_from.map(str::to_owned),
        purpose: proposal.purpose.trim().into(),
        author: proposal.author.into(),
        payload,
        approval: None,
        delivery: None,
        response: None,
        withdrawal: None,
    };
    let dedup = digest(&serde_json::to_vec(&(
        &handoff.payload.finding,
        &handoff.recipient,
        &handoff.purpose,
    ))?);
    let count = tx.execute(
        "INSERT INTO handoffs(id, dedup, state) VALUES (?1, ?2, ?3) ON CONFLICT(dedup) DO NOTHING",
        params![id, dedup, serde_json::to_string(&handoff)?],
    ).map_err(storage)?;
    if count == 0 {
        return Err(Error(
            "handoff for this finding, recipient and purpose already exists".into(),
        ));
    }
    Ok(HandoffOutcome::Proposed { handoff: id })
}

fn transfer_gate(
    connection: &Connection,
    workspace: &Workspace,
    handoff: &Handoff,
    enabled: bool,
    generation: i64,
) -> Result<()> {
    if !enabled || handoff.policy_generation != generation {
        return Err(Error(
            "handoff policy disabled or approval generation stale".into(),
        ));
    }
    check_route(connection, workspace, handoff)?;
    if handoff.recipient_study(workspace).is_none() {
        return Err(Error("handoff recipient revision is unavailable".into()));
    }
    let (_, payload) = source(
        connection,
        workspace,
        &handoff.task,
        &handoff.attempt,
        handoff.payload.provenance.kind(),
    )?;
    if !handoff.payload.matches_exactly(&payload) {
        return Err(Error(
            "handoff payload differs from the original proposal".into(),
        ));
    }
    Ok(())
}

fn response_gate(
    connection: &Connection,
    workspace: &Workspace,
    handoff: &Handoff,
    recipient: &Endpoint,
) -> Result<()> {
    recipient_access(workspace, handoff, recipient)?;
    check_route(connection, workspace, handoff)?;
    validate_recorded_source(connection, handoff)
}

fn apply(
    tx: &Transaction<'_>,
    command_id: &str,
    workspace: &Workspace,
    action: &HandoffAction,
) -> Result<HandoffOutcome> {
    let (enabled, generation) = policy(tx, workspace)?;
    let id = match action {
        HandoffAction::SetEnabled {
            enabled: requested,
            actor,
        } => {
            required(actor, "policy actor")?;
            let generation = if *requested != enabled {
                generation
                    .checked_add(1)
                    .ok_or_else(|| Error("handoff policy generation exhausted".into()))?
            } else {
                generation
            };
            tx.execute(
                "INSERT INTO handoff_policy(lab, solution, enabled, generation) VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(lab, solution) DO UPDATE SET enabled = excluded.enabled, generation = excluded.generation",
                params![workspace.manifest.lab_id, workspace.manifest.solution_id, requested, generation],
            ).map_err(storage)?;
            return Ok(HandoffOutcome::Policy {
                enabled: *requested,
                generation,
            });
        }
        HandoffAction::Propose {
            task,
            attempt,
            recipient,
            purpose,
            author,
            forward_from,
        } => {
            let destination = Destination::Measurement {
                study: recipient,
                forward_from: forward_from.as_deref(),
            };
            return propose(
                tx,
                command_id,
                workspace,
                enabled,
                generation,
                Proposal {
                    task,
                    attempt,
                    destination,
                    purpose,
                    author,
                },
            );
        }
        HandoffAction::ProposeExperiment {
            task,
            attempt,
            recipient,
            purpose,
            author,
        } => {
            return propose(
                tx,
                command_id,
                workspace,
                enabled,
                generation,
                Proposal {
                    task,
                    attempt,
                    destination: Destination::Experiment(recipient),
                    purpose,
                    author,
                },
            );
        }
        HandoffAction::Approve { handoff, .. }
        | HandoffAction::Deliver { handoff, .. }
        | HandoffAction::Respond { handoff, .. }
        | HandoffAction::Withdraw { handoff, .. } => handoff,
    };
    let mut handoff = scoped(tx, workspace, id)?;
    if matches!(
        action,
        HandoffAction::Approve { .. } | HandoffAction::Deliver { .. }
    ) {
        transfer_gate(tx, workspace, &handoff, enabled, generation)?;
    }
    let outcome = match action {
        HandoffAction::Approve { reviewer, .. } => {
            required(reviewer, "handoff reviewer")?;
            if handoff.approval.is_some() {
                return Err(Error("handoff already approved".into()));
            }
            let approval = Approval {
                id: format!("approval:{command_id}"),
                reviewer: reviewer.clone(),
            };
            handoff.approval = Some(approval.clone());
            HandoffOutcome::Approved { approval }
        }
        HandoffAction::Deliver {
            approval, actor, ..
        } => {
            required(actor, "delivery actor")?;
            if handoff.delivery.is_some()
                || !handoff
                    .approval
                    .as_ref()
                    .is_some_and(|item| item.id == *approval)
            {
                return Err(Error(
                    "missing, stale or already used handoff approval".into(),
                ));
            }
            let delivery = Delivery {
                id: format!("delivery:{command_id}"),
                actor: actor.clone(),
            };
            handoff.delivery = Some(delivery.clone());
            HandoffOutcome::Delivered { delivery }
        }
        HandoffAction::Respond {
            recipient,
            decision,
            actor,
            reason,
            ..
        } => {
            response_gate(tx, workspace, &handoff, recipient)?;
            required(actor, "response actor")?;
            required(reason, "response reason")?;
            if handoff.response.is_some() {
                return Err(Error("handoff already answered".into()));
            }
            let response = RecipientResponse {
                id: format!("response:{command_id}"),
                actor: actor.clone(),
                decision: *decision,
                reason: reason.clone(),
            };
            handoff.response = Some(response.clone());
            HandoffOutcome::Responded { response }
        }
        HandoffAction::Withdraw { actor, reason, .. } => {
            required(actor, "withdrawal actor")?;
            required(reason, "withdrawal reason")?;
            if handoff.withdrawal.is_some() {
                return Err(Error("handoff already withdrawn".into()));
            }
            let withdrawal = Withdrawal {
                id: format!("withdrawal:{command_id}"),
                actor: actor.clone(),
                reason: reason.clone(),
            };
            handoff.withdrawal = Some(withdrawal.clone());
            HandoffOutcome::Withdrawn { withdrawal }
        }
        HandoffAction::SetEnabled { .. }
        | HandoffAction::Propose { .. }
        | HandoffAction::ProposeExperiment { .. } => {
            unreachable!("command already handled")
        }
    };
    tx.execute(
        "UPDATE handoffs SET state = ?2 WHERE id = ?1",
        params![id, serde_json::to_string(&handoff)?],
    )
    .map_err(storage)?;
    Ok(outcome)
}
