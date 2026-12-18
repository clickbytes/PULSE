//! Validate the complete retained archive while projecting two scoped document keys at most.
use crate::solution::{
    projection::{decode_document, decode_series, measurement_bound},
    snapshot::{archive, check_selection, document_key},
    source, Manifest, Projection, Provider, Receipt, Result,
};
use std::{collections::BTreeSet, path::Path};

struct SelectedDocument<'a> {
    key: &'a str,
    node: &'a str,
    repo: &'a str,
    path: &'a str,
    relative: &'a str,
}

impl<'a> SelectedDocument<'a> {
    fn new(manifest: &Manifest, key: &'a str) -> Option<Self> {
        let (lab, node, repo, path) = document_key(key)?;
        if lab != manifest.lab_id {
            return None;
        }
        let relative = manifest.uses(repo).find_map(|(study, binding)| {
            (study.id == node && binding.role.records())
                .then(|| binding.relative(path))
                .flatten()
        })?;
        Some(Self {
            key,
            node,
            repo,
            path,
            relative,
        })
    }
}

pub(super) fn supported(receipt: &Receipt) -> bool {
    receipt.retained
        && receipt.experiment_selection.is_none()
        && receipt
            .versions
            .values()
            .all(|version| version.provider == Provider::Folder)
}

pub(super) fn project(
    path: &Path,
    manifest: &Manifest,
    receipt: &Receipt,
    key: &str,
) -> Result<Projection> {
    let requested = std::iter::once(key)
        .chain(receipt.selected.as_deref())
        .collect::<BTreeSet<_>>();
    let picks: Vec<_> = requested
        .into_iter()
        .filter_map(|key| SelectedDocument::new(manifest, key))
        .collect();
    let directory = archive(path);
    let mut view = Projection::default();
    for repo in &manifest.repositories {
        let id = &repo.id;
        if let Some(reason) = receipt.missing.get(id) {
            view.unavailable.insert(id.clone(), reason.clone());
            continue;
        }
        let version = &receipt.versions[id];
        let wants_text = |path: &str| {
            picks
                .iter()
                .any(|pick| pick.repo == id && pick.path == path)
        };
        match source::archived_selected(&directory, version, wants_text) {
            Ok(out) => {
                for pick in picks.iter().filter(|pick| pick.repo == id) {
                    if let Some(text) = out.text.get(pick.path) {
                        let (document, _) =
                            decode_document(pick.node, id, pick.path, pick.relative, text.clone());
                        view.documents.insert(pick.key.into(), document);
                    }
                }
            }
            Err(error) => {
                view.unavailable.insert(id.clone(), error.0);
            }
        }
    }
    resolve_measurements(&directory, manifest, receipt, &mut view);
    check_selection(receipt, manifest, &mut view)?;
    Ok(view)
}

fn resolve_measurements(
    directory: &Path,
    manifest: &Manifest,
    receipt: &Receipt,
    view: &mut Projection,
) {
    let measurements: BTreeSet<_> = view
        .documents
        .values()
        .filter_map(|document| {
            document
                .fields
                .get("measurement")
                .filter(|key| {
                    key.ends_with(".samples.json")
                        && measurement_bound(manifest, &document.node, key)
                })
                .cloned()
        })
        .collect();
    for key in measurements {
        let Some((repo, path)) = key.split_once('/') else {
            continue;
        };
        if view.unavailable.contains_key(repo) {
            continue;
        }
        let stamp = receipt
            .versions
            .get(repo)
            .and_then(|version| version.files.get(path));
        if let Some(stamp) = stamp {
            match source::archived_preview(directory, path, stamp) {
                Ok(text) => {
                    if let Some(series) = text.as_deref().and_then(decode_series) {
                        view.series.insert(key, series);
                    }
                }
                Err(error) => {
                    view.unavailable.insert(repo.into(), error.0);
                }
            }
        }
    }
    // A selected blob can disappear between the inventory pass and its preview.
    // Keep that repository unavailable, including any previews already collected.
    view.documents
        .retain(|_, doc| !view.unavailable.contains_key(&doc.repo));
    view.series.retain(|key, _| {
        key.split_once('/')
            .is_some_and(|(repo, _)| !view.unavailable.contains_key(repo))
    });
    for document in view.documents.values_mut() {
        document.measurement = document
            .fields
            .get("measurement")
            .filter(|key| {
                view.series.contains_key(*key) && measurement_bound(manifest, &document.node, key)
            })
            .cloned();
    }
}
