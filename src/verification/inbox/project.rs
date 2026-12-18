//! Current local work derived from one explicitly loaded store snapshot.
use super::{HandoffEligibility, HandoffPhase, InboxSnapshot};
use crate::{
    git::Error,
    solution::{digest, relations::EvidenceRole, Kind, Workspace},
    verification::{
        editorial::{AcceptedFindingRef, EditorialClaim, EditorialLink, EditorialScope},
        handoff::Handoff,
        Attempt, CheckResult, Decision, FrozenSample, Result, Task,
    },
};
use std::collections::{BTreeMap, BTreeSet};

mod editorial;
pub use editorial::EditorialSelection;

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum InboxKey {
    Check(String),
    Handoff(String),
    Editorial(String),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InboxStatus {
    Work,
    Decision,
    Blocked,
    Recorded,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SourceAvailability {
    Exact,
    Missing,
    Changed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CheckPhase {
    Run,
    Propose,
    Review,
    Assessed(Decision),
    Unavailable,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InboxHandoffPhase {
    Pending(HandoffPhase),
    Responded,
    Withdrawn,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum InboxReason {
    ObservationUnavailable,
    HandoffBlocked(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InboxCheckRef {
    pub task: String,
    pub attempt: String,
    pub finding: Option<String>,
    pub assessment: Option<String>,
    pub input_hash: String,
    pub record_hash: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InboxHandoffRef {
    pub handoff: String,
    pub task: String,
    pub attempt: String,
    pub input_hash: String,
    pub record_hash: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InboxEditorialRef {
    pub link: String,
    pub head: String,
    pub sequence: u64,
    pub finding: AcceptedFindingRef,
    pub record_hash: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum InboxItem {
    Check {
        reference: InboxCheckRef,
        phase: CheckPhase,
    },
    Handoff {
        reference: InboxHandoffRef,
        phase: InboxHandoffPhase,
    },
    Editorial {
        reference: InboxEditorialRef,
        role: EvidenceRole,
    },
}

#[derive(Debug)]
pub struct InboxRow {
    pub key: InboxKey,
    pub status: InboxStatus,
    pub source: SourceAvailability,
    pub reason: Option<InboxReason>,
    pub item: InboxItem,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct InboxCounts {
    pub work: usize,
    pub decisions: usize,
    pub blocked: usize,
    pub recorded: usize,
}

impl InboxCounts {
    fn add(&mut self, status: InboxStatus) {
        match status {
            InboxStatus::Work => self.work += 1,
            InboxStatus::Decision => self.decisions += 1,
            InboxStatus::Blocked => self.blocked += 1,
            InboxStatus::Recorded => self.recorded += 1,
        }
    }
}

#[derive(Debug)]
pub struct InboxGroup {
    pub study: Option<String>,
    pub rows: Vec<InboxRow>,
    pub counts: InboxCounts,
}

/// Scope and store identity come from the verified read. Callers must also bind
/// their view to the lifetime of that read, especially for identity-less legacy stores.
#[derive(Debug)]
pub struct Inbox {
    pub scope: EditorialScope,
    pub store_id: Option<String>,
    pub exchange_available: bool,
    pub editorial_available: bool,
    pub groups: Vec<InboxGroup>,
    pub counts: InboxCounts,
    index: BTreeMap<InboxKey, (usize, usize, RecordIndex)>,
    editorial_context: editorial::Context,
}

#[derive(Clone, Copy, Debug)]
enum RecordIndex {
    Check(usize),
    Handoff(usize),
    Editorial(usize),
}

/// The owning desk receives an exact record after a caller selects a row.
pub enum InboxRecord<'a> {
    Check(&'a Task, &'a Attempt),
    Handoff(&'a Handoff),
    Editorial(&'a EditorialLink),
}

impl Inbox {
    pub fn project(w: &Workspace, snapshot: &InboxSnapshot) -> Result<Self> {
        if snapshot.scope != EditorialScope::from_workspace(w) {
            return Err(Error("inbox snapshot belongs to another solution".into()));
        }
        let project = Projection::new(w, snapshot);
        let mut rows = project.build()?;
        let mut inbox = Self {
            scope: snapshot.scope.clone(),
            store_id: snapshot.store_id.clone(),
            exchange_available: snapshot.exchange_available,
            editorial_available: snapshot.editorial.is_some(),
            groups: Vec::new(),
            counts: InboxCounts::default(),
            index: BTreeMap::new(),
            editorial_context: editorial::Context::capture(w, snapshot),
        };
        for study in project
            .studies
            .iter()
            .map(|id| Some((*id).to_owned()))
            .chain([None])
        {
            let Some(mut pending) = rows.remove(&study) else {
                continue;
            };
            pending.sort_by_key(|(row, _)| match row.status {
                InboxStatus::Decision => 0,
                InboxStatus::Work => 1,
                InboxStatus::Blocked => 2,
                InboxStatus::Recorded => 3,
            });
            let mut group = InboxGroup {
                study,
                rows: Vec::with_capacity(pending.len()),
                counts: InboxCounts::default(),
            };
            for (row, record) in pending {
                inbox.counts.add(row.status);
                group.counts.add(row.status);
                if inbox
                    .index
                    .insert(
                        row.key.clone(),
                        (inbox.groups.len(), group.rows.len(), record),
                    )
                    .is_some()
                {
                    return Err(Error("duplicate inbox row identity".into()));
                }
                group.rows.push(row);
            }
            inbox.groups.push(group);
        }
        Ok(inbox)
    }

    pub fn row(&self, key: &InboxKey) -> Option<&InboxRow> {
        let &(group, row, _) = self.index.get(key)?;
        self.groups.get(group)?.rows.get(row)
    }

    /// O(log rows) lookup followed by validation of only the selected record.
    /// The caller passes the snapshot from the same explicit read as this inbox.
    pub fn record<'a>(
        &self,
        snapshot: &'a InboxSnapshot,
        key: &InboxKey,
    ) -> Option<InboxRecord<'a>> {
        if self.store_id != snapshot.store_id || self.scope != snapshot.scope {
            return None;
        }
        let &(_, _, index) = self.index.get(key)?;
        match (&self.row(key)?.item, index) {
            (InboxItem::Check { reference, .. }, RecordIndex::Check(index)) => {
                let task = snapshot.tasks.get(index)?;
                let attempt = task.attempts.last()?;
                (task.id == reference.task
                    && attempt.id == reference.attempt
                    && task.target.hash() == reference.input_hash
                    && fingerprint(attempt).ok()? == reference.record_hash)
                    .then_some(InboxRecord::Check(task, attempt))
            }
            (InboxItem::Handoff { reference, .. }, RecordIndex::Handoff(index)) => {
                let record = snapshot.exchange.records.get(index)?;
                (record.id == reference.handoff
                    && fingerprint(record).ok()? == reference.record_hash)
                    .then_some(InboxRecord::Handoff(record))
            }
            (InboxItem::Editorial { reference, .. }, RecordIndex::Editorial(index)) => {
                let link = snapshot.editorial.as_ref()?.active.get(index)?;
                (link.link == reference.link
                    && link.head == reference.head
                    && link.sequence == reference.sequence
                    && link.finding == reference.finding
                    && fingerprint(link).ok()? == reference.record_hash)
                    .then_some(InboxRecord::Editorial(link))
            }
            _ => None,
        }
    }
}

fn fingerprint(record: &impl serde::Serialize) -> Result<String> {
    Ok(digest(&serde_json::to_vec(record)?))
}

type Groups = BTreeMap<Option<String>, Vec<(InboxRow, RecordIndex)>>;

struct Projection<'a> {
    snapshot: &'a InboxSnapshot,
    studies: BTreeSet<&'a str>,
    tasks: BTreeMap<&'a str, (&'a Task, SourceAvailability)>,
}

impl<'a> Projection<'a> {
    fn new(workspace: &'a Workspace, snapshot: &'a InboxSnapshot) -> Self {
        let studies = workspace
            .manifest
            .nodes
            .iter()
            .filter(|node| node.kind == Kind::Research)
            .map(|node| node.id.as_str())
            .collect();
        let mut sources = BTreeMap::new();
        let tasks = snapshot
            .tasks
            .iter()
            .map(|task| {
                let source = *sources
                    .entry(task.target.hash())
                    .or_insert_with(|| availability(workspace, &task.target));
                (task.id.as_str(), (task, source))
            })
            .collect();
        Self {
            snapshot,
            studies,
            tasks,
        }
    }

    fn build(&self) -> Result<Groups> {
        let mut groups = Groups::new();
        for (index, task) in self.snapshot.tasks.iter().enumerate() {
            let (study, row) = self.check(task)?;
            groups
                .entry(study)
                .or_default()
                .push((row, RecordIndex::Check(index)));
        }
        for (index, handoff) in self.snapshot.exchange.records.iter().enumerate() {
            let (study, row) = self.handoff(handoff)?;
            groups
                .entry(study)
                .or_default()
                .push((row, RecordIndex::Handoff(index)));
        }
        if let Some(editorial) = &self.snapshot.editorial {
            if editorial.scope != self.snapshot.scope
                || editorial.store_id != self.snapshot.store_id
            {
                return Err(Error("inbox editorial snapshot identity mismatch".into()));
            }
            for (index, link) in editorial.active.iter().enumerate() {
                let (study, row) = self.editorial(link)?;
                groups
                    .entry(study)
                    .or_default()
                    .push((row, RecordIndex::Editorial(index)));
            }
        }
        Ok(groups)
    }

    fn mounted_study(&self, study: &str) -> Option<String> {
        self.studies.contains(study).then(|| study.to_owned())
    }

    fn document_study(&self, key: &str) -> Option<String> {
        let (lab, tail) = key.split_once('/')?;
        let (node, _) = tail.split_once('/')?;
        (lab == self.snapshot.scope.lab)
            .then(|| self.mounted_study(node))
            .flatten()
    }

    fn check(&self, task: &Task) -> Result<(Option<String>, InboxRow)> {
        let attempt = task
            .attempts
            .last()
            .ok_or_else(|| Error("inbox verification task has no attempt".into()))?;
        let study = match task.target.experiment() {
            Some(frozen) => self.mounted_study(&frozen.selection.node),
            None => self.document_study(task.target.document()),
        };
        let (status, phase, reason) = if let Some(assessment) = &attempt.assessment {
            (
                InboxStatus::Recorded,
                CheckPhase::Assessed(assessment.decision),
                None,
            )
        } else if attempt.finding.is_some() {
            (InboxStatus::Decision, CheckPhase::Review, None)
        } else {
            match &attempt.observation {
                None => (InboxStatus::Work, CheckPhase::Run, None),
                Some(obs) if obs.result == CheckResult::Unavailable => (
                    InboxStatus::Blocked,
                    CheckPhase::Unavailable,
                    Some(InboxReason::ObservationUnavailable),
                ),
                Some(_) => (InboxStatus::Work, CheckPhase::Propose, None),
            }
        };
        let reference = InboxCheckRef {
            task: task.id.clone(),
            attempt: attempt.id.clone(),
            finding: attempt.finding.as_ref().map(|finding| finding.id.clone()),
            assessment: attempt
                .assessment
                .as_ref()
                .map(|assessment| assessment.id.clone()),
            input_hash: task.target.hash().into(),
            record_hash: fingerprint(attempt)?,
        };
        Ok((
            study,
            InboxRow {
                key: InboxKey::Check(task.id.clone()),
                status,
                source: self.tasks[task.id.as_str()].1,
                reason,
                item: InboxItem::Check { reference, phase },
            },
        ))
    }

    fn handoff(&self, handoff: &Handoff) -> Result<(Option<String>, InboxRow)> {
        let eligibility = self
            .snapshot
            .handoff_actions
            .get(&handoff.id)
            .ok_or_else(|| Error("inbox handoff eligibility is unavailable".into()))?;
        let (status, phase, reason) = match eligibility {
            HandoffEligibility::Available(phase) => (
                InboxStatus::Decision,
                InboxHandoffPhase::Pending(*phase),
                None,
            ),
            HandoffEligibility::Blocked { phase, reason } => (
                InboxStatus::Blocked,
                InboxHandoffPhase::Pending(*phase),
                Some(InboxReason::HandoffBlocked(reason.clone())),
            ),
            HandoffEligibility::Recorded if handoff.withdrawal.is_some() => {
                (InboxStatus::Recorded, InboxHandoffPhase::Withdrawn, None)
            }
            HandoffEligibility::Recorded => {
                (InboxStatus::Recorded, InboxHandoffPhase::Responded, None)
            }
        };
        let owner = if handoff.delivery.is_some() {
            &handoff.recipient
        } else {
            &handoff.sender
        };
        let prefix = format!(
            "{}/{}/",
            self.snapshot.scope.lab, self.snapshot.scope.solution
        );
        let study = owner
            .key
            .strip_prefix(&prefix)
            .and_then(|id| self.mounted_study(id));
        let source = self
            .tasks
            .get(handoff.task.as_str())
            .filter(|(task, _)| task.target.hash() == handoff.payload.input_hash)
            .map_or(SourceAvailability::Missing, |(_, source)| *source);
        Ok((
            study,
            InboxRow {
                key: InboxKey::Handoff(handoff.id.clone()),
                status,
                source,
                reason,
                item: InboxItem::Handoff {
                    reference: InboxHandoffRef {
                        handoff: handoff.id.clone(),
                        task: handoff.task.clone(),
                        attempt: handoff.attempt.clone(),
                        input_hash: handoff.payload.input_hash.clone(),
                        record_hash: fingerprint(handoff)?,
                    },
                    phase,
                },
            },
        ))
    }

    fn editorial(&self, link: &EditorialLink) -> Result<(Option<String>, InboxRow)> {
        let study = match &link.claim {
            EditorialClaim::Document { key, .. } => self.document_study(key),
            EditorialClaim::Experiment { node, .. } => self.mounted_study(node),
        };
        let source = self
            .tasks
            .get(link.finding.task.as_str())
            .filter(|(task, _)| task.target.hash() == link.finding.input_hash)
            .map_or(SourceAvailability::Missing, |(_, source)| *source);
        Ok((
            study,
            InboxRow {
                key: InboxKey::Editorial(link.link.clone()),
                status: InboxStatus::Recorded,
                source,
                reason: None,
                item: InboxItem::Editorial {
                    reference: InboxEditorialRef {
                        link: link.link.clone(),
                        head: link.head.clone(),
                        sequence: link.sequence,
                        finding: link.finding.clone(),
                        record_hash: fingerprint(link)?,
                    },
                    role: link.role,
                },
            },
        ))
    }
}

fn availability(w: &Workspace, target: &FrozenSample) -> SourceAvailability {
    let present = if let Some(experiment) = target.experiment() {
        let pin = &experiment.selection;
        w.view.experiments.get(&pin.experiment).is_some_and(|e| {
            e.evaluation.views.contains_key(&pin.view)
                && e.evaluation.samples.contains_key(&pin.sample)
        })
    } else {
        w.view
            .documents
            .get(target.document())
            .and_then(|document| document.measurement.as_ref())
            .and_then(|id| w.view.series.get(id))
            .is_some_and(|series| series.samples.contains_key(target.sample()))
    };
    if !present {
        SourceAvailability::Missing
    } else if target.matches_workspace(w) {
        SourceAvailability::Exact
    } else {
        SourceAvailability::Changed
    }
}
