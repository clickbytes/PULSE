//! Journal reviews pin a repository revision, not file bytes. The bytes at that revision come
//! from the earlier reading, or from a check frozen at the same revision.
use super::{
    inputs::{self, Bytes},
    Absent, Affected, InputChange, InputRef, InputState, Pin, Recomputed, Recorded, Sources,
    Subject, Unknown,
};
use crate::{
    solution::{
        relations::{Endpoint, EntityKind},
        snapshot::document_key,
        timeline::ReviewJournal,
        Result,
    },
    verification::Task,
};
use std::collections::{BTreeMap, BTreeSet};

type Known<'a> = BTreeMap<(&'a str, &'a str, &'a str), (&'a str, u64)>;

pub(super) fn affected(
    sources: &Sources<'_>,
    tasks: &[&Task],
    journal: &ReviewJournal,
    through: u64,
) -> Result<Vec<Affected>> {
    let manifest = &sources.current.manifest;
    let overlay = journal.overlay(
        &manifest.lab_id,
        &manifest.solution_id,
        through,
        through,
        &Default::default(),
    )?;
    let mut known = Known::new();
    for task in tasks {
        let files = task.target.files();
        for input in [files.claim, files.data] {
            known.insert(
                (
                    input.repository.as_str(),
                    input.revision.as_str(),
                    input.path.as_str(),
                ),
                (input.hash.as_str(), input.bytes),
            );
        }
    }
    if let Some(prior) = sources.prior {
        for (repository, version) in &prior.versions {
            for (path, stamp) in &version.files {
                known.insert(
                    (
                        repository.as_str(),
                        version.revision.as_str(),
                        path.as_str(),
                    ),
                    (stamp.hash.as_str(), stamp.bytes),
                );
            }
        }
    }
    let mut out = Vec::new();
    for event in overlay.current_active {
        let Some((_, basis, _)) = event.change.assessment() else {
            continue;
        };
        let mut seen = BTreeSet::new();
        let states = std::iter::once((&event.claim, false))
            .chain(basis.iter().map(|endpoint| (endpoint, true)))
            .filter(|(endpoint, _)| seen.insert(*endpoint))
            .filter_map(|(endpoint, basis)| {
                change(sources, &known, endpoint).map(|change| InputState {
                    input: InputRef::Endpoint {
                        endpoint: endpoint.clone(),
                        basis,
                    },
                    change,
                })
            })
            .collect();
        out.extend(Affected::new(
            Subject::Review {
                event: event.id.clone(),
                claim: event.claim.clone(),
            },
            document_key(&event.claim.key).map(|(_, node, _, _)| node.to_owned()),
            states,
            Recorded::Review {
                event: event.clone(),
            },
            Recomputed::NotComputed,
        ));
    }
    Ok(out)
}

fn change(sources: &Sources<'_>, known: &Known<'_>, endpoint: &Endpoint) -> Option<InputChange> {
    let current = sources.current;
    if current
        .relationships
        .endpoints(endpoint.kind, &endpoint.key)
        .any(|present| present == endpoint)
    {
        return None;
    }
    let manifest = &current.manifest;
    let unpinned = Pin {
        revision: endpoint.revision.clone(),
        hash: None,
        bytes: None,
    };
    let unknown = |before: Pin, after: Option<Pin>, unknown: Unknown| {
        Some(InputChange::Unknown {
            before,
            after,
            unknown,
        })
    };
    let (repository, path, shown) = match endpoint.kind {
        EntityKind::Study => {
            let prefix = format!("{}/{}/", manifest.lab_id, manifest.solution_id);
            let Some(node) = endpoint.key.strip_prefix(&prefix) else {
                return unknown(unpinned, None, Unknown::OtherSolution);
            };
            if !manifest.nodes.iter().any(|item| item.id == node) {
                return Some(InputChange::Missing {
                    before: unpinned,
                    absent: Absent::StudyAbsent,
                });
            }
            let hashed = |hash: &str| Pin {
                revision: hash.into(),
                hash: Some(hash.into()),
                bytes: None,
            };
            return Some(InputChange::Changed {
                before: hashed(&endpoint.revision),
                after: hashed(&current.receipt.manifest_hash),
            });
        }
        EntityKind::Document => match document_key(&endpoint.key) {
            Some((lab, _, repository, path)) if lab == manifest.lab_id => (
                repository,
                path,
                current.view.documents.contains_key(&endpoint.key),
            ),
            _ => return unknown(unpinned, None, Unknown::OtherSolution),
        },
        EntityKind::Measurement => match endpoint.key.split_once('/') {
            Some((repository, path)) => (
                repository,
                path,
                current.view.series.contains_key(&endpoint.key),
            ),
            None => return unknown(unpinned, None, Unknown::OtherSolution),
        },
    };
    let recorded = known
        .get(&(repository, endpoint.revision.as_str(), path))
        .copied();
    let before = match recorded {
        Some((hash, bytes)) => Pin {
            hash: Some(hash.into()),
            bytes: Some(bytes),
            ..unpinned
        },
        None => unpinned,
    };
    let (revision, stamp) = match inputs::read(current, repository, path) {
        Ok(found) => found,
        Err(absent) => return Some(InputChange::Missing { before, absent }),
    };
    let after = inputs::pin(revision, stamp);
    let unreadable = |reason: &str| Unknown::NotReadAsBefore {
        reason: reason.into(),
    };
    let Some((hash, length)) = recorded else {
        let why = if revision == endpoint.revision {
            unreadable("this reading does not show it under the recorded key")
        } else {
            Unknown::EarlierContentNotRecorded
        };
        return unknown(before, Some(after), why);
    };
    match inputs::bytes(hash, length, stamp) {
        Bytes::Different => Some(InputChange::Changed { before, after }),
        Bytes::Incomparable => unknown(before, Some(after), Unknown::DifferentHashKinds),
        Bytes::Equal if shown && revision != endpoint.revision => {
            Some(InputChange::SameBytes { before, after })
        }
        Bytes::Equal => unknown(
            before,
            Some(after),
            unreadable("this reading does not show it under the recorded key"),
        ),
    }
}
