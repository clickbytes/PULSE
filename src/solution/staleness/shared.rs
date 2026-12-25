//! Findings that rest on the same data are not separate confirmations.
use crate::verification::Task;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SharedKey {
    /// The same named sample of the same file, in whatever version each check froze.
    Point {
        repository: String,
        path: String,
        sample: String,
    },
    /// Byte-identical data files, wherever they are kept.
    Data { hash: String },
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct FindingRef {
    pub task: String,
    pub attempt: String,
    pub finding: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct SharedInput {
    pub key: SharedKey,
    /// Two or more. Attempts of one check appear too; compare `task` to tell them apart.
    pub findings: Vec<FindingRef>,
}

/// Which findings of these tasks share a sample point or a data file.
pub fn shared_inputs(tasks: &[Task]) -> Vec<SharedInput> {
    of(tasks.iter())
}

pub(super) fn of<'a>(tasks: impl Iterator<Item = &'a Task>) -> Vec<SharedInput> {
    let mut groups: BTreeMap<SharedKey, BTreeSet<FindingRef>> = BTreeMap::new();
    for task in tasks {
        let data = task.target.files().data;
        for attempt in &task.attempts {
            let Some(finding) = &attempt.finding else {
                continue;
            };
            let reference = FindingRef {
                task: task.id.clone(),
                attempt: attempt.id.clone(),
                finding: finding.id.clone(),
            };
            for key in [
                SharedKey::Point {
                    repository: data.repository.clone(),
                    path: data.path.clone(),
                    sample: task.target.sample().into(),
                },
                SharedKey::Data {
                    hash: data.hash.clone(),
                },
            ] {
                groups.entry(key).or_default().insert(reference.clone());
            }
        }
    }
    groups
        .into_iter()
        .filter(|(_, findings)| findings.len() > 1)
        .map(|(key, findings)| SharedInput {
            key,
            findings: findings.into_iter().collect(),
        })
        .collect()
}
