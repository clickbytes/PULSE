use super::{Absent, FileRole, InputChange, InputRef, InputState, Pin, Unknown};
use crate::{
    solution::{source::Stamp, Workspace},
    verification::{FrozenInput, FrozenSample},
};

pub(super) enum Bytes {
    Equal,
    Different,
    Incomparable,
}

pub(super) fn bytes(hash: &str, length: u64, now: &Stamp) -> Bytes {
    let kind = |value: &str| value.split_once(':').map(|(kind, _)| kind.to_owned());
    if length != now.bytes {
        Bytes::Different
    } else if kind(hash) != kind(&now.hash) {
        Bytes::Incomparable
    } else if hash == now.hash {
        Bytes::Equal
    } else {
        Bytes::Different
    }
}

/// The file as `current` reads it, or why it does not.
pub(super) fn read<'a>(
    current: &'a Workspace,
    repository: &str,
    path: &str,
) -> Result<(&'a str, &'a Stamp), Absent> {
    let unavailable = |reason: &str| Absent::RepositoryUnavailable {
        reason: reason.into(),
    };
    // A reopened receipt keeps the pin of a source that cannot be read, so ask the view first.
    if let Some(reason) = current.view.unavailable.get(repository) {
        return Err(unavailable(reason));
    }
    let version = current
        .receipt
        .versions
        .get(repository)
        .ok_or_else(|| unavailable("not a repository of this solution"))?;
    let stamp = version.files.get(path).ok_or(Absent::FileAbsent)?;
    Ok((version.revision.as_str(), stamp))
}

pub(super) fn pin(revision: &str, stamp: &Stamp) -> Pin {
    Pin {
        revision: revision.into(),
        hash: Some(stamp.hash.clone()),
        bytes: Some(stamp.bytes),
    }
}

fn file(current: &Workspace, frozen: &FrozenInput) -> Option<InputChange> {
    let before = Pin {
        revision: frozen.revision.clone(),
        hash: Some(frozen.hash.clone()),
        bytes: Some(frozen.bytes),
    };
    let (revision, stamp) = match read(current, &frozen.repository, &frozen.path) {
        Ok(found) => found,
        Err(absent) => return Some(InputChange::Missing { before, absent }),
    };
    let after = pin(revision, stamp);
    match bytes(&frozen.hash, frozen.bytes, stamp) {
        Bytes::Equal if revision == frozen.revision => None,
        Bytes::Equal => Some(InputChange::SameBytes { before, after }),
        Bytes::Different => Some(InputChange::Changed { before, after }),
        Bytes::Incomparable => Some(InputChange::Unknown {
            before,
            after: Some(after),
            unknown: Unknown::DifferentHashKinds,
        }),
    }
}

pub(super) fn changed(
    current: &Workspace,
    target: &FrozenSample,
    rebuilt: &crate::git::Result<FrozenSample>,
) -> Vec<InputState> {
    if rebuilt.as_ref().is_ok_and(|now| now == target) {
        return Vec::new();
    }
    let files = target.files();
    let (claim_role, data_role) = if target.experiment().is_some() {
        (FileRole::RuleManifest, FileRole::Dataset)
    } else {
        (FileRole::ClaimDocument, FileRole::Measurement)
    };
    let reference = |role, frozen: &FrozenInput| InputRef::File {
        role,
        repository: frozen.repository.clone(),
        path: frozen.path.clone(),
    };
    let mut states: Vec<_> = [(claim_role, files.claim), (data_role, files.data)]
        .into_iter()
        .filter_map(|(role, frozen)| {
            file(current, frozen).map(|change| InputState {
                input: reference(role, frozen),
                change,
            })
        })
        .collect();
    let manifest = &current.receipt.manifest_hash;
    if files.solution_manifest_hash != manifest {
        let hashed = |hash: &str| Pin {
            revision: hash.into(),
            hash: Some(hash.into()),
            bytes: None,
        };
        states.push(InputState {
            input: InputRef::SolutionManifest,
            change: InputChange::Changed {
                before: hashed(files.solution_manifest_hash),
                after: hashed(manifest),
            },
        });
    }
    let only_moved = states
        .iter()
        .all(|state| matches!(state.change, InputChange::SameBytes { .. }));
    let unexplained = match rebuilt {
        Err(error) if only_moved => Some(error.0.clone()),
        Ok(_) if states.is_empty() => Some("the check built now differs".into()),
        _ => None,
    };
    if let Some(reason) = unexplained {
        let data = files.data;
        states.push(InputState {
            input: reference(data_role, data),
            change: InputChange::Unknown {
                before: Pin {
                    revision: data.revision.clone(),
                    hash: Some(data.hash.clone()),
                    bytes: Some(data.bytes),
                },
                after: read(current, &data.repository, &data.path)
                    .ok()
                    .map(|(revision, stamp)| pin(revision, stamp)),
                unknown: Unknown::NotReadAsBefore { reason },
            },
        });
    }
    states
}
