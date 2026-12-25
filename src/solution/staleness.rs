//! What a changed, missing or moved input affects. A read-only projection: it records nothing,
//! keeps every recorded answer and puts a newly computed one next to it.
use super::{
    relations::Endpoint,
    timeline::{ReviewEvent, ReviewJournal},
    Error, Manifest, Receipt, Result, Workspace,
};
use crate::verification::{Assessment, Attempt, FrozenSample, Observation, ProposedFinding, Task};
use serde::Serialize;
use std::collections::BTreeMap;

mod inputs;
mod reviews;
mod shared;
#[cfg(test)]
mod tests;

pub use shared::{shared_inputs, FindingRef, SharedInput, SharedKey};

pub struct Sources<'a> {
    pub current: &'a Workspace,
    /// An earlier reading. Only journal reviews use it: a check carries its own pins.
    pub prior: Option<&'a Receipt>,
    pub tasks: &'a [Task],
    /// The review journal and the sequence through which its entries count.
    pub journal: Option<(&'a ReviewJournal, u64)>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Pin {
    pub revision: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hash: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bytes: Option<u64>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FileRole {
    ClaimDocument,
    Measurement,
    RuleManifest,
    Dataset,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum InputRef {
    File {
        role: FileRole,
        repository: String,
        path: String,
    },
    SolutionManifest,
    /// The claim of a journal review, or one entry of its basis.
    Endpoint {
        endpoint: Endpoint,
        basis: bool,
    },
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Absent {
    RepositoryUnavailable { reason: String },
    FileAbsent,
    StudyAbsent,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Unknown {
    /// No earlier reading or check holds the content at the recorded revision.
    EarlierContentNotRecorded,
    /// A folder digest and a Git object id cannot be compared.
    DifferentHashKinds,
    /// The bytes are not shown to differ, yet this reading cannot use them as before.
    NotReadAsBefore {
        reason: String,
    },
    OtherSolution,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum InputChange {
    Changed {
        before: Pin,
        after: Pin,
    },
    Missing {
        before: Pin,
        absent: Absent,
    },
    /// Pinned to another version of the repository, and the bytes are equal.
    SameBytes {
        before: Pin,
        after: Pin,
    },
    Unknown {
        before: Pin,
        after: Option<Pin>,
        unknown: Unknown,
    },
}

/// Ordered from the least to the most serious.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Freshness {
    SameBytes,
    Unknown,
    Changed,
    Missing,
}

impl InputChange {
    pub fn freshness(&self) -> Freshness {
        match self {
            Self::Changed { .. } => Freshness::Changed,
            Self::Missing { .. } => Freshness::Missing,
            Self::SameBytes { .. } => Freshness::SameBytes,
            Self::Unknown { .. } => Freshness::Unknown,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct InputState {
    pub input: InputRef,
    pub change: InputChange,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Subject {
    Check {
        task: String,
        attempt: String,
    },
    Finding {
        task: String,
        attempt: String,
        finding: String,
    },
    Assessment {
        task: String,
        attempt: String,
        finding: String,
        assessment: String,
    },
    Review {
        event: String,
        claim: Endpoint,
    },
}

/// The record as it was saved.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Recorded {
    Check {
        observation: Option<Observation>,
    },
    Finding {
        observation: Option<Observation>,
        finding: ProposedFinding,
    },
    Assessment {
        observation: Option<Observation>,
        assessment: Assessment,
    },
    Review {
        event: ReviewEvent,
    },
}

impl Recorded {
    pub fn observation(&self) -> Option<&Observation> {
        match self {
            Self::Check { observation }
            | Self::Finding { observation, .. }
            | Self::Assessment { observation, .. } => observation.as_ref(),
            Self::Review { .. } => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Recomputed {
    Computed {
        observation: Observation,
    },
    Unavailable {
        reason: String,
    },
    /// A journal review holds a judgement, not a number.
    NotComputed,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Affected {
    pub subject: Subject,
    pub study: Option<String>,
    /// The most serious state among `inputs`.
    pub freshness: Freshness,
    /// Only the inputs that are not as recorded.
    pub inputs: Vec<InputState>,
    pub recorded: Recorded,
    pub recomputed: Recomputed,
}

impl Affected {
    /// Whether the newly computed answer differs from the recorded one. `None` when either is
    /// absent, so nothing can be said.
    pub fn answer_differs(&self) -> Option<bool> {
        let before = self.recorded.observation()?;
        let Recomputed::Computed { observation: after } = &self.recomputed else {
            return None;
        };
        Some(
            before.value.map(f64::to_bits) != after.value.map(f64::to_bits)
                || before.threshold.to_bits() != after.threshold.to_bits()
                || before.unit != after.unit
                || before.result != after.result
                || before.method != after.method,
        )
    }

    fn new(
        subject: Subject,
        study: Option<String>,
        inputs: Vec<InputState>,
        recorded: Recorded,
        recomputed: Recomputed,
    ) -> Option<Self> {
        let freshness = inputs.iter().map(|state| state.change.freshness()).max()?;
        Some(Self {
            subject,
            study,
            freshness,
            inputs,
            recorded,
            recomputed,
        })
    }
}

#[derive(Debug, Default, PartialEq, Serialize)]
pub struct Staleness {
    /// Checks and what rests on them in task order, then journal reviews.
    pub affected: Vec<Affected>,
    /// Findings that rest on the same data, whether or not anything changed.
    pub shared: Vec<SharedInput>,
}

impl Staleness {
    pub fn project(sources: &Sources<'_>) -> Result<Self> {
        let manifest = &sources.current.manifest;
        if let Some(prior) = sources.prior {
            prior.validate()?;
            let earlier = Manifest::parse(&prior.manifest)?;
            if earlier.lab_id != manifest.lab_id || earlier.solution_id != manifest.solution_id {
                return Err(Error("different solution identity".into()));
            }
        }
        let tasks: Vec<&Task> = sources
            .tasks
            .iter()
            .filter(|task| {
                task.target.lab() == manifest.lab_id
                    && task.target.solution() == manifest.solution_id
            })
            .collect();
        let mut affected = Vec::new();
        let mut targets = BTreeMap::new();
        for task in &tasks {
            let (inputs, recomputed) = targets
                .entry(task.target.hash())
                .or_insert_with(|| check_inputs(sources.current, &task.target));
            if !inputs.is_empty() {
                check(task, inputs, recomputed, &mut affected);
            }
        }
        if let Some((journal, through)) = sources.journal {
            affected.extend(reviews::affected(sources, &tasks, journal, through)?);
        }
        Ok(Self {
            affected,
            shared: shared::of(tasks.iter().copied()),
        })
    }

    pub fn for_task<'a>(&'a self, task: &'a str) -> impl Iterator<Item = &'a Affected> {
        self.affected
            .iter()
            .filter(move |item| match &item.subject {
                Subject::Check { task: id, .. }
                | Subject::Finding { task: id, .. }
                | Subject::Assessment { task: id, .. } => id == task,
                Subject::Review { .. } => false,
            })
    }
}

/// The inputs of one check that differ from `current`, and the answer they give now.
pub fn check_inputs(current: &Workspace, target: &FrozenSample) -> (Vec<InputState>, Recomputed) {
    let rebuilt = target.rebuild(current);
    let states = inputs::changed(current, target, &rebuilt);
    let recomputed = match rebuilt.and_then(|now| now.preview()) {
        Ok(observation) => Recomputed::Computed { observation },
        Err(error) => Recomputed::Unavailable { reason: error.0 },
    };
    (states, recomputed)
}

fn check(task: &Task, inputs: &[InputState], recomputed: &Recomputed, out: &mut Vec<Affected>) {
    let study = task.target.files().study.map(str::to_owned);
    let mut add = |subject, recorded| {
        out.extend(Affected::new(
            subject,
            study.clone(),
            inputs.to_vec(),
            recorded,
            recomputed.clone(),
        ));
    };
    // A retry without a run has no answer yet: the last computed one is the value to keep.
    let answered = |attempt: &&Attempt| attempt.observation.is_some();
    if let Some(attempt) = task
        .attempts
        .iter()
        .rev()
        .find(answered)
        .or(task.attempts.last())
    {
        add(
            Subject::Check {
                task: task.id.clone(),
                attempt: attempt.id.clone(),
            },
            Recorded::Check {
                observation: attempt.observation.clone(),
            },
        );
    }
    for attempt in &task.attempts {
        if let Some(finding) = &attempt.finding {
            add(
                Subject::Finding {
                    task: task.id.clone(),
                    attempt: attempt.id.clone(),
                    finding: finding.id.clone(),
                },
                Recorded::Finding {
                    observation: attempt.observation.clone(),
                    finding: finding.clone(),
                },
            );
        }
        if let Some(assessment) = &attempt.assessment {
            add(
                Subject::Assessment {
                    task: task.id.clone(),
                    attempt: attempt.id.clone(),
                    finding: assessment.finding.clone(),
                    assessment: assessment.id.clone(),
                },
                Recorded::Assessment {
                    observation: attempt.observation.clone(),
                    assessment: assessment.clone(),
                },
            );
        }
    }
}
