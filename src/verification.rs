//! Durable state for deterministic local sample checks.
use crate::{
    git::Error,
    rules::Method,
    solution::{digest, Workspace},
};
use rusqlite::{params, Connection, OptionalExtension, Transaction, TransactionBehavior};
use serde::{Deserialize, Serialize};
use std::{path::Path, time::Duration};

#[cfg(test)]
mod crash_tests;
pub mod editorial;
mod experiment;
mod frozen_files;
pub mod handoff;
pub mod inbox;
pub mod paths;
pub mod retained;
mod review;
pub use experiment::FrozenExperiment;
pub use review::{ReviewRecord, ReviewResult, ReviewedMaterial, SignatureMeaning};

type Result<T> = std::result::Result<T, Error>;
const POLICY: &str = "sample-threshold/1";
const APPLICATION_ID: u32 = 0x5055_4c53;

fn storage(error: rusqlite::Error) -> Error {
    Error(format!("verification store: {error}"))
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FrozenInput {
    pub repository: String,
    pub path: String,
    pub revision: String,
    pub hash: String,
    pub bytes: u64,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct MeasurementInputs {
    lab: String,
    solution: String,
    manifest_hash: String,
    document: String,
    document_input: FrozenInput,
    measurement: FrozenInput,
    sample: String,
    value_bits: Option<u64>,
    threshold_bits: u64,
    unit: String,
    policy: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(untagged)]
enum FrozenInputs {
    Measurement(Box<MeasurementInputs>),
    Experiment(Box<FrozenExperiment>),
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FrozenSample {
    inputs: FrozenInputs,
    hash: String,
}

fn freeze_file(workspace: &Workspace, repository: &str, path: &str) -> Result<FrozenInput> {
    let version = workspace
        .receipt
        .versions
        .get(repository)
        .ok_or_else(|| Error(format!("missing frozen revision for {repository}")))?;
    let stamp = version
        .files
        .get(path)
        .ok_or_else(|| Error(format!("missing frozen input {repository}/{path}")))?;
    Ok(FrozenInput {
        repository: repository.into(),
        path: path.into(),
        revision: version.revision.clone(),
        hash: stamp.hash.clone(),
        bytes: stamp.bytes,
    })
}

impl FrozenSample {
    fn new(inputs: FrozenInputs) -> Result<Self> {
        let hash = digest(&serde_json::to_vec(&inputs)?);
        Ok(Self { inputs, hash })
    }

    pub fn from_workspace(workspace: &Workspace, document: &str, sample: &str) -> Result<Self> {
        let doc = workspace
            .view
            .documents
            .get(document)
            .ok_or_else(|| Error("verification document unavailable".into()))?;
        let key = doc
            .measurement
            .as_deref()
            .ok_or_else(|| Error("verification measurement unavailable".into()))?;
        let (repository, path) = key
            .split_once('/')
            .ok_or_else(|| Error("invalid measurement path".into()))?;
        let series = workspace
            .view
            .series
            .get(key)
            .ok_or_else(|| Error("verification series unavailable".into()))?;
        let value = series
            .samples
            .get(sample)
            .ok_or_else(|| Error("verification sample unavailable".into()))?;
        let inputs = MeasurementInputs {
            lab: workspace.manifest.lab_id.clone(),
            solution: workspace.manifest.solution_id.clone(),
            manifest_hash: workspace.receipt.manifest_hash.clone(),
            document: document.into(),
            document_input: freeze_file(workspace, &doc.repo, &doc.path)?,
            measurement: freeze_file(workspace, repository, path)?,
            sample: sample.into(),
            value_bits: value.map(f64::to_bits),
            threshold_bits: series.threshold.to_bits(),
            unit: series.unit.clone(),
            policy: POLICY.into(),
        };
        Self::new(FrozenInputs::Measurement(Box::new(inputs)))
    }

    fn validate(&self) -> Result<()> {
        if self.hash != digest(&serde_json::to_vec(&self.inputs)?) {
            return Err(Error("invalid frozen verification inputs".into()));
        }
        match &self.inputs {
            FrozenInputs::Measurement(inputs)
                if inputs.policy == POLICY
                    && self.threshold().is_finite()
                    && self.value().is_none_or(f64::is_finite) =>
            {
                Ok(())
            }
            FrozenInputs::Measurement(_) => Err(Error("invalid frozen verification inputs".into())),
            FrozenInputs::Experiment(inputs) => inputs.validate(),
        }
    }

    pub fn lab(&self) -> &str {
        match &self.inputs {
            FrozenInputs::Measurement(inputs) => &inputs.lab,
            FrozenInputs::Experiment(inputs) => &inputs.lab,
        }
    }

    pub fn solution(&self) -> &str {
        match &self.inputs {
            FrozenInputs::Measurement(inputs) => &inputs.solution,
            FrozenInputs::Experiment(inputs) => &inputs.solution,
        }
    }

    /// The legacy document key, or an empty string for experiment targets.
    pub fn document(&self) -> &str {
        self.document_key().unwrap_or_default()
    }

    pub fn document_key(&self) -> Option<&str> {
        self.measurement().map(|inputs| inputs.document.as_str())
    }

    fn measurement(&self) -> Option<&MeasurementInputs> {
        match &self.inputs {
            FrozenInputs::Measurement(inputs) => Some(inputs),
            FrozenInputs::Experiment(_) => None,
        }
    }

    pub fn experiment(&self) -> Option<&FrozenExperiment> {
        match &self.inputs {
            FrozenInputs::Measurement(_) => None,
            FrozenInputs::Experiment(inputs) => Some(inputs),
        }
    }

    pub fn method(&self) -> Option<Method> {
        self.experiment().map(|inputs| inputs.selection.method)
    }

    pub fn sample(&self) -> &str {
        match &self.inputs {
            FrozenInputs::Measurement(inputs) => &inputs.sample,
            FrozenInputs::Experiment(inputs) => &inputs.selection.sample,
        }
    }

    pub fn hash(&self) -> &str {
        &self.hash
    }

    pub fn unit(&self) -> &str {
        match &self.inputs {
            FrozenInputs::Measurement(inputs) => &inputs.unit,
            FrozenInputs::Experiment(inputs) => inputs.selection.method.unit(),
        }
    }

    pub fn value(&self) -> Option<f64> {
        match &self.inputs {
            FrozenInputs::Measurement(inputs) => inputs.value_bits.map(f64::from_bits),
            FrozenInputs::Experiment(inputs) => inputs.evaluate().ok(),
        }
    }

    pub fn threshold(&self) -> f64 {
        match &self.inputs {
            FrozenInputs::Measurement(inputs) => f64::from_bits(inputs.threshold_bits),
            FrozenInputs::Experiment(inputs) => inputs.threshold(),
        }
    }

    fn observe(&self) -> Result<Observation> {
        self.validate()?;
        self.expected_observation()
    }

    pub(super) fn validate_observation(&self, observation: &Observation) -> Result<()> {
        observation.check_exact(&self.expected_observation()?)
    }

    fn expected_observation(&self) -> Result<Observation> {
        let threshold = self.threshold();
        let (value, result) = match &self.inputs {
            FrozenInputs::Measurement(inputs) => {
                let value = inputs.value_bits.map(f64::from_bits);
                let result = CheckResult::signed_upper(value, threshold);
                (value, result)
            }
            FrozenInputs::Experiment(inputs) => {
                let value = inputs.evaluate()?;
                let result = if inputs.selection.method.exceeds(value, threshold) {
                    CheckResult::AboveThreshold
                } else {
                    CheckResult::AtOrBelowThreshold
                };
                (Some(value), result)
            }
        };
        Ok(Observation {
            input_hash: self.hash.clone(),
            value,
            unit: self.unit().into(),
            threshold,
            result,
            method: self.method(),
        })
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckResult {
    AboveThreshold,
    AtOrBelowThreshold,
    Unavailable,
}

impl CheckResult {
    /// Compare a document measurement with its inclusive signed upper bound.
    pub fn signed_upper(value: Option<f64>, threshold: f64) -> Self {
        match value {
            Some(value) if value.is_finite() && threshold.is_finite() => {
                if value > threshold {
                    Self::AboveThreshold
                } else {
                    Self::AtOrBelowThreshold
                }
            }
            _ => Self::Unavailable,
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Observation {
    pub input_hash: String,
    pub value: Option<f64>,
    pub unit: String,
    pub threshold: f64,
    pub result: CheckResult,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<Method>,
}

impl Observation {
    fn check_exact(&self, expected: &Self) -> Result<()> {
        if self != expected
            || self.value.map(f64::to_bits) != expected.value.map(f64::to_bits)
            || self.threshold.to_bits() != expected.threshold.to_bits()
        {
            return Err(Error(
                "stored verification observation differs from its frozen inputs".into(),
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ProposedFinding {
    pub id: String,
    pub author: String,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    Accept,
    Dismiss,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Assessment {
    pub id: String,
    pub finding: String,
    pub decision: Decision,
    pub reviewer: String,
    pub reason: String,
    #[serde(flatten)]
    pub record: ReviewRecord,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Attempt {
    pub id: String,
    pub requested_by: String,
    pub observation: Option<Observation>,
    pub finding: Option<ProposedFinding>,
    pub assessment: Option<Assessment>,
}

impl Attempt {
    fn new(command_id: &str, requested_by: &str) -> Self {
        Self {
            id: format!("attempt:{command_id}"),
            requested_by: requested_by.into(),
            observation: None,
            finding: None,
            assessment: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Task {
    pub id: String,
    pub target: FrozenSample,
    pub attempts: Vec<Attempt>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Action {
    Queue {
        target: Box<FrozenSample>,
        requested_by: String,
    },
    Run {
        task: String,
        attempt: String,
    },
    Propose {
        task: String,
        attempt: String,
        author: String,
    },
    Assess {
        task: String,
        attempt: String,
        finding: String,
        decision: Decision,
        reviewer: String,
        reason: String,
        #[serde(flatten)]
        record: ReviewRecord,
    },
    Retry {
        task: String,
        attempt: String,
        requested_by: String,
    },
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Outcome {
    Queued { task: String, attempt: String },
    Finished { observation: Observation },
    Proposed { finding: ProposedFinding },
    Assessed { assessment: Assessment },
}

pub struct VerificationStore {
    connection: Connection,
}

impl VerificationStore {
    pub fn open(path: &Path) -> Result<Self> {
        let path = paths::database_path(path, &crate::solution::Mapping::new(), &[])?;
        let mut connection = Connection::open(path).map_err(storage)?;
        connection
            .busy_timeout(Duration::from_secs(5))
            .map_err(storage)?;
        let tx = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(storage)?;
        let version: u32 = tx
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .map_err(storage)?;
        let application: u32 = tx
            .query_row("PRAGMA application_id", [], |row| row.get(0))
            .map_err(storage)?;
        match (application, version) {
            (0, 0) => {
                let occupied: bool = tx
                    .query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema)", [], |row| {
                        row.get(0)
                    })
                    .map_err(storage)?;
                if occupied {
                    return Err(Error("file is already a different SQLite database".into()));
                }
                tx.execute_batch(
                    "CREATE TABLE verification_tasks (id TEXT PRIMARY KEY NOT NULL, state TEXT NOT NULL);
                 CREATE TABLE verification_commands (id TEXT PRIMARY KEY NOT NULL, request TEXT NOT NULL, outcome TEXT NOT NULL);
                 PRAGMA user_version = 1;",
                ).map_err(storage)?;
                tx.pragma_update(None, "application_id", APPLICATION_ID)
                    .map_err(storage)?;
            }
            (APPLICATION_ID, 1..=review::STORE_VERSION) => {}
            _ => return Err(Error("unsupported verification store version".into())),
        };
        if version < 2 {
            handoff::initialize(&tx)?;
        }
        if version < 3 {
            editorial::initialize(&tx)?;
        }
        tx.commit().map_err(storage)?;
        Ok(Self { connection })
    }

    pub fn open_read_only(path: &Path) -> Result<Self> {
        let path = paths::database_path(path, &crate::solution::Mapping::new(), &[])?;
        let connection =
            Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
                .map_err(storage)?;
        connection
            .busy_timeout(Duration::from_secs(5))
            .map_err(storage)?;
        let application: u32 = connection
            .query_row("PRAGMA application_id", [], |row| row.get(0))
            .map_err(storage)?;
        let version: u32 = connection
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .map_err(storage)?;
        if application != APPLICATION_ID || !(1..=review::STORE_VERSION).contains(&version) {
            return Err(Error("unsupported verification store version".into()));
        }
        Ok(Self { connection })
    }

    pub fn task(&self, id: &str) -> Result<Option<Task>> {
        read_task(&self.connection, id)
    }

    pub fn tasks(&self) -> Result<Vec<Task>> {
        read_tasks(&self.connection)
    }

    pub fn execute(&mut self, command_id: &str, action: &Action) -> Result<Outcome> {
        self.execute_checked(command_id, action, None)
    }

    /// Bind an interactive action to the exact input shown when its button was drawn.
    pub fn execute_checked(
        &mut self,
        command_id: &str,
        action: &Action,
        expected: Option<&str>,
    ) -> Result<Outcome> {
        required(command_id, "command ID")?;
        let request = serde_json::to_string(action)?;
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(storage)?;
        if let Some(hash) = expected {
            let matches = match action {
                Action::Queue { target, .. } => target.hash() == hash,
                Action::Run { task, .. }
                | Action::Assess { task, .. }
                | Action::Retry { task, .. }
                | Action::Propose { task, .. } => {
                    read_task(&tx, task)?.is_some_and(|t| t.id == *task && t.target.hash() == hash)
                }
            };
            if !matches {
                return Err(Error("verification inputs changed, reload tasks".into()));
            }
        }
        let prior: Option<(String, String)> = tx
            .query_row(
                "SELECT request, outcome FROM verification_commands WHERE id = ?1",
                [command_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(storage)?;
        if let Some((previous, outcome)) = prior {
            if previous != request {
                return Err(Error("conflicting verification command ID".into()));
            }
            let outcome = serde_json::from_str(&outcome)?;
            check_replay(&tx, command_id, action, &outcome)?;
            return Ok(outcome);
        }
        let outcome = apply(&tx, command_id, action)?;
        tx.execute(
            "INSERT INTO verification_commands (id, request, outcome) VALUES (?1, ?2, ?3)",
            params![command_id, request, serde_json::to_string(&outcome)?],
        )
        .map_err(storage)?;
        #[cfg(test)]
        crash_tests::abort_at("before commit", command_id);
        tx.commit().map_err(storage)?;
        #[cfg(test)]
        crash_tests::abort_at("after commit", command_id);
        Ok(outcome)
    }
}

fn check_replay(
    connection: &Connection,
    command_id: &str,
    action: &Action,
    outcome: &Outcome,
) -> Result<()> {
    let invalid = || Error("stored verification command differs from its task".into());
    let (task, attempt) = match action {
        Action::Queue { target, .. } => {
            let id = format!("task:{command_id}");
            let record = read_task(connection, &id)?.ok_or_else(invalid)?;
            let Outcome::Queued { task, attempt } = outcome else {
                return Err(invalid());
            };
            if task == &id
                && record.target == **target
                && record
                    .attempts
                    .first()
                    .is_some_and(|first| first.id == *attempt)
            {
                return Ok(());
            }
            return Err(invalid());
        }
        Action::Run { task, attempt }
        | Action::Propose { task, attempt, .. }
        | Action::Assess { task, attempt, .. }
        | Action::Retry { task, attempt, .. } => (task, attempt),
    };
    let task_record = read_task(connection, task)?.ok_or_else(invalid)?;
    let index = task_record
        .attempts
        .iter()
        .position(|record| record.id == *attempt)
        .ok_or_else(invalid)?;
    let record = &task_record.attempts[index];
    match (action, outcome) {
        (Action::Run { .. }, Outcome::Finished { observation }) => {
            observation.check_exact(record.observation.as_ref().ok_or_else(invalid)?)
        }
        (Action::Propose { .. }, Outcome::Proposed { finding })
            if record.finding.as_ref() == Some(finding) =>
        {
            Ok(())
        }
        (Action::Assess { .. }, Outcome::Assessed { assessment })
            if record.assessment.as_ref() == Some(assessment) =>
        {
            Ok(())
        }
        (
            Action::Retry { .. },
            Outcome::Queued {
                task: queued,
                attempt,
            },
        ) if task == queued
            && task_record
                .attempts
                .get(index + 1)
                .is_some_and(|next| next.id == *attempt) =>
        {
            Ok(())
        }
        _ => Err(invalid()),
    }
}

fn required(value: &str, label: &str) -> Result<()> {
    if value.trim().is_empty() {
        return Err(Error(format!("verification requires {label}")));
    }
    Ok(())
}

fn read_tasks(connection: &Connection) -> Result<Vec<Task>> {
    let mut statement = connection
        .prepare_cached("SELECT id, state FROM verification_tasks ORDER BY id")
        .map_err(storage)?;
    let rows = statement
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })
        .map_err(storage)?;
    rows.map(|row| {
        let (id, state) = row.map_err(storage)?;
        decode_task(&id, &state)
    })
    .collect()
}

fn read_task(connection: &Connection, id: &str) -> Result<Option<Task>> {
    connection
        .prepare_cached("SELECT state FROM verification_tasks WHERE id = ?1")
        .map_err(storage)?
        .query_row([id], |row| row.get::<_, String>(0))
        .optional()
        .map_err(storage)?
        .map(|state| decode_task(id, &state))
        .transpose()
}

fn decode_task(id: &str, data: &str) -> Result<Task> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct StoredTarget {
        inputs: FrozenInputs,
        hash: String,
    }

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct StoredTask {
        id: String,
        target: StoredTarget,
        attempts: Vec<Attempt>,
    }

    let stored: StoredTask = serde_json::from_str(data)?;
    if stored.id != id {
        return Err(Error("stored verification task identity mismatch".into()));
    }
    let target = FrozenSample {
        inputs: stored.target.inputs,
        hash: stored.target.hash,
    };
    target.validate()?;
    if stored.attempts.is_empty() {
        return Err(Error("stored verification task has no attempts".into()));
    }
    let mut expected = None;
    let mut ids = std::collections::BTreeSet::new();
    for (index, attempt) in stored.attempts.iter().enumerate() {
        required(&attempt.id, "stored attempt ID")?;
        required(&attempt.requested_by, "stored requester")?;
        if !ids.insert(&attempt.id) {
            return Err(Error("duplicate stored verification attempt ID".into()));
        }
        if let Some(observation) = &attempt.observation {
            let expected = match &expected {
                Some(observation) => observation,
                None => expected.insert(target.expected_observation()?),
            };
            observation.check_exact(expected)?;
        }
        if (attempt.finding.is_some() || attempt.assessment.is_some())
            && attempt
                .observation
                .as_ref()
                .is_none_or(|observation| observation.result == CheckResult::Unavailable)
        {
            return Err(Error(
                "stored verification finding has no available observation".into(),
            ));
        }
        if let Some(finding) = &attempt.finding {
            required(&finding.id, "stored finding ID")?;
            required(&finding.author, "stored finding author")?;
        }
        if let Some(assessment) = &attempt.assessment {
            required(&assessment.id, "stored assessment ID")?;
            required(&assessment.reviewer, "stored reviewer")?;
            required(&assessment.reason, "stored assessment reason")?;
            assessment.record.validate()?;
            if attempt
                .finding
                .as_ref()
                .is_none_or(|finding| finding.id != assessment.finding)
            {
                return Err(Error(
                    "stored verification assessment has no matching finding".into(),
                ));
            }
        }
        if index + 1 < stored.attempts.len()
            && (attempt.observation.is_none()
                || attempt.finding.is_some() && attempt.assessment.is_none())
        {
            return Err(Error(
                "stored verification retry follows an open attempt".into(),
            ));
        }
    }
    Ok(Task {
        id: stored.id,
        target,
        attempts: stored.attempts,
    })
}

fn apply(tx: &Transaction<'_>, command_id: &str, action: &Action) -> Result<Outcome> {
    let (task_id, attempt_id) = match action {
        Action::Queue {
            target,
            requested_by,
        } => {
            required(requested_by, "requester")?;
            target.validate()?;
            let id = format!("task:{command_id}");
            let attempt = Attempt::new(command_id, requested_by);
            let outcome = Outcome::Queued {
                task: id.clone(),
                attempt: attempt.id.clone(),
            };
            let state = Task {
                id,
                target: target.as_ref().clone(),
                attempts: vec![attempt],
            };
            tx.execute(
                "INSERT INTO verification_tasks (id, state) VALUES (?1, ?2)",
                params![state.id, serde_json::to_string(&state)?],
            )
            .map_err(storage)?;
            return Ok(outcome);
        }
        Action::Run { task, attempt }
        | Action::Propose { task, attempt, .. }
        | Action::Assess { task, attempt, .. }
        | Action::Retry { task, attempt, .. } => (task, attempt),
    };
    let mut task =
        read_task(tx, task_id)?.ok_or_else(|| Error("unknown verification task".into()))?;
    let attempt = task
        .attempts
        .last_mut()
        .filter(|attempt| attempt.id == *attempt_id)
        .ok_or_else(|| Error("stale verification attempt".into()))?;
    let outcome = match action {
        Action::Run { .. } => {
            if attempt.observation.is_some() {
                return Err(Error("verification attempt already finished".into()));
            }
            let observation = task.target.observe()?;
            attempt.observation = Some(observation.clone());
            Outcome::Finished { observation }
        }
        Action::Propose { author, .. } => {
            required(author, "finding author")?;
            if !attempt
                .observation
                .as_ref()
                .is_some_and(|item| item.result != CheckResult::Unavailable)
            {
                return Err(Error("verification observation unavailable".into()));
            }
            if attempt.finding.is_some() {
                return Err(Error("verification finding already proposed".into()));
            }
            let finding = ProposedFinding {
                id: format!("finding:{command_id}"),
                author: author.clone(),
            };
            attempt.finding = Some(finding.clone());
            Outcome::Proposed { finding }
        }
        Action::Assess {
            finding,
            decision,
            reviewer,
            reason,
            record,
            ..
        } => {
            required(reviewer, "reviewer")?;
            required(reason, "review reason")?;
            if !attempt
                .finding
                .as_ref()
                .is_some_and(|item| item.id == *finding)
            {
                return Err(Error("unknown verification finding for attempt".into()));
            }
            if attempt.assessment.is_some() {
                return Err(Error("verification finding already assessed".into()));
            }
            record.validate()?;
            record.mark_store(tx)?;
            let assessment = Assessment {
                id: format!("assessment:{command_id}"),
                finding: finding.clone(),
                decision: *decision,
                reviewer: reviewer.clone(),
                reason: reason.clone(),
                record: record.clone(),
            };
            attempt.assessment = Some(assessment.clone());
            Outcome::Assessed { assessment }
        }
        Action::Retry { requested_by, .. } => {
            required(requested_by, "requester")?;
            if attempt.observation.is_none()
                || (attempt.finding.is_some() && attempt.assessment.is_none())
            {
                return Err(Error("verification attempt still open".into()));
            }
            let retry = Attempt::new(command_id, requested_by);
            let outcome = Outcome::Queued {
                task: task.id.clone(),
                attempt: retry.id.clone(),
            };
            task.attempts.push(retry);
            outcome
        }
        Action::Queue { .. } => unreachable!("queue creates a task"),
    };
    tx.execute(
        "UPDATE verification_tasks SET state = ?2 WHERE id = ?1",
        params![task.id, serde_json::to_string(&task)?],
    )
    .map_err(storage)?;
    Ok(outcome)
}
