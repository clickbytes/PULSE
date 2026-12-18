//! Read-only claim authoring preview and explicit external export.
use super::{digest, Binding, Kind, Provider, Workspace};
use crate::{
    git::{Error, Result},
    record,
    rules::Method,
    verification::FrozenSample,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

mod destination;
mod render;
pub mod saved;

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ClaimDraft {
    pub study: String,
    pub id: String,
    pub title: String,
    pub statement: String,
    pub quantifier: String,
    pub scope: String,
    pub criterion: String,
    pub assumptions: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DraftTarget {
    pub lab: String,
    pub solution: String,
    pub study: String,
    pub repository: String,
    pub root: String,
    pub path: String,
    pub manifest_hash: String,
    pub provider: Option<Provider>,
    pub revision: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum DraftAvailability {
    Checked,
    Unchecked { repositories: Vec<String> },
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DraftContext {
    pub input_hash: String,
    pub policy: &'static str,
    pub comparison: &'static str,
    pub unit: String,
    pub source: DraftContextSource,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DraftContextSource {
    Document {
        key: String,
        repository: String,
        path: String,
        revision: String,
        artifact_hash: String,
        measurement_repository: String,
        measurement_path: String,
        measurement_revision: String,
        measurement_hash: String,
        sample: String,
    },
    Experiment {
        experiment: String,
        view: String,
        identity: String,
        repository: String,
        revision: String,
        manifest_path: String,
        manifest_hash: String,
        dataset_path: String,
        dataset_hash: String,
        dataset_sha256: String,
        sample: String,
        method: Method,
    },
}

#[derive(Clone, Debug, Serialize)]
pub struct ClaimDraftPreview {
    target: DraftTarget,
    availability: DraftAvailability,
    context: Option<DraftContext>,
    markdown: String,
    hash: String,
    confirmation: String,
    #[serde(skip)]
    draft: ClaimDraft,
    #[serde(skip)]
    frozen: Option<FrozenSample>,
}

impl ClaimDraft {
    pub fn preview(
        &self,
        workspace: &Workspace,
        context: Option<&FrozenSample>,
    ) -> Result<ClaimDraftPreview> {
        if !record::is_id(&self.id) || !self.id.starts_with('C') {
            return Err(Error("draft claim ID must use C-0000 format".into()));
        }
        let study = workspace
            .manifest
            .nodes
            .iter()
            .find(|node| node.id == self.study && node.kind == Kind::Research)
            .ok_or_else(|| Error("choose a research study for the draft".into()))?;
        let main = study
            .bindings
            .iter()
            .find(|binding| binding.role == super::Role::Main)
            .ok_or_else(|| Error("draft study has no main binding".into()))?;
        let file = format!("claims/{}.md", self.id);
        let path = if main.root == "." {
            file.clone()
        } else {
            format!("{}/{file}", main.root)
        };
        let revision = workspace.receipt.versions.get(&main.repo);
        let target = DraftTarget {
            lab: workspace.manifest.lab_id.clone(),
            solution: workspace.manifest.solution_id.clone(),
            study: study.id.clone(),
            repository: main.repo.clone(),
            root: main.root.clone(),
            path,
            manifest_hash: workspace.receipt.manifest_hash.clone(),
            provider: revision.map(|version| version.provider),
            revision: revision.map(|version| version.revision.clone()),
        };
        let inventories = inventory(
            workspace,
            study
                .bindings
                .iter()
                .filter(|binding| binding.role.records()),
            &file,
        )?;
        let unavailable = inventories
            .iter()
            .filter(|(_, revision)| revision.is_none())
            .map(|(repo, _)| repo.clone())
            .collect::<Vec<_>>();
        let availability = if unavailable.is_empty() {
            DraftAvailability::Checked
        } else {
            DraftAvailability::Unchecked {
                repositories: unavailable,
            }
        };
        let metadata = context
            .map(|frozen| context_metadata(workspace, &study.id, frozen))
            .transpose()?;
        let markdown = render::markdown(self, metadata.as_ref())?;
        let hash = digest(markdown.as_bytes());
        let confirmation = digest(&serde_json::to_vec(&(
            "claim-draft-preview/1",
            &target,
            &availability,
            &metadata,
            &hash,
            &inventories,
        ))?);
        Ok(ClaimDraftPreview {
            target,
            availability,
            context: metadata,
            hash,
            confirmation,
            markdown,
            draft: self.clone(),
            frozen: context.cloned(),
        })
    }
}

impl ClaimDraftPreview {
    pub fn target(&self) -> &DraftTarget {
        &self.target
    }
    pub fn availability(&self) -> &DraftAvailability {
        &self.availability
    }
    pub fn context(&self) -> Option<&DraftContext> {
        self.context.as_ref()
    }
    pub fn markdown(&self) -> &str {
        &self.markdown
    }
    pub fn hash(&self) -> &str {
        &self.hash
    }

    pub fn confirmation(&self) -> &str {
        &self.confirmation
    }

    /// Rebuild the current inputs, confirm the preview is still exact and create
    /// one external file. A file-backed caller also checks its manifest path.
    pub fn export(&self, workspace: &Workspace, path: &Path, protected: &[PathBuf]) -> Result<()> {
        if self.availability != DraftAvailability::Checked {
            return Err(Error(
                "draft export requires checked claim inventories".into(),
            ));
        }
        if self.target.manifest_hash != workspace.receipt.manifest_hash {
            return Err(Error(
                "draft workspace changed; preview the claim again".into(),
            ));
        }
        let destination = destination::check(path, &self.draft.id, &workspace.mapping, protected)?;
        let live = Workspace::load(workspace.receipt.manifest.clone(), &workspace.mapping)?;
        let current = self.draft.preview(&live, self.frozen.as_ref())?;
        if self.confirmation != current.confirmation {
            return Err(Error(
                "draft inputs changed; preview the claim again".into(),
            ));
        }
        if destination != destination::check(path, &self.draft.id, &workspace.mapping, protected)? {
            return Err(Error("draft export destination changed".into()));
        }
        super::create(&destination, self.markdown.as_bytes())
    }
}

fn inventory<'a>(
    w: &Workspace,
    bindings: impl Iterator<Item = &'a Binding>,
    file: &str,
) -> Result<BTreeMap<String, Option<String>>> {
    let mut inventories = BTreeMap::new();
    for binding in bindings {
        let version = w
            .receipt
            .versions
            .get(&binding.repo)
            .filter(|_| !w.view.unavailable.contains_key(&binding.repo));
        if version.is_some_and(|version| {
            version.files.keys().any(|path| {
                let relative = if binding.root == "." {
                    Some(path.as_str())
                } else {
                    path.get(..binding.root.len())
                        .filter(|root| root.eq_ignore_ascii_case(&binding.root))
                        .and_then(|_| path.get(binding.root.len()..)?.strip_prefix('/'))
                };
                relative.is_some_and(|path| path.eq_ignore_ascii_case(file))
            })
        }) {
            return Err(Error("claim ID already exists in this study".into()));
        }
        inventories.insert(
            binding.repo.clone(),
            version.map(|version| version.revision.clone()),
        );
    }
    Ok(inventories)
}

fn context_metadata(w: &Workspace, study: &str, frozen: &FrozenSample) -> Result<DraftContext> {
    let mismatched = || Error("draft context is unavailable or outside the selected study".into());
    if !frozen.matches_workspace(w) {
        return Err(mismatched());
    }
    let (source, policy, comparison) = if let Some(experiment) = frozen.experiment() {
        let pin = &experiment.selection;
        if pin.node != study {
            return Err(mismatched());
        }
        (
            DraftContextSource::Experiment {
                experiment: pin.experiment.clone(),
                view: pin.view.clone(),
                identity: pin.identity.clone(),
                repository: pin.repo.clone(),
                revision: pin.source_revision.clone(),
                manifest_path: experiment.manifest_input.path.clone(),
                manifest_hash: pin.manifest_hash.clone(),
                dataset_path: experiment.dataset_input.path.clone(),
                dataset_hash: pin.dataset_hash.clone(),
                dataset_sha256: pin.dataset_sha256.clone(),
                sample: pin.sample.clone(),
                method: pin.method,
            },
            pin.method.id(),
            pin.method.comparison(),
        )
    } else {
        let document = w
            .view
            .documents
            .get(frozen.document())
            .filter(|doc| doc.node == study)
            .ok_or_else(mismatched)?;
        let version = w
            .receipt
            .versions
            .get(&document.repo)
            .ok_or_else(mismatched)?;
        let file = version.files.get(&document.path).ok_or_else(mismatched)?;
        let (measurement_repository, measurement_path) = document
            .measurement
            .as_deref()
            .and_then(|key| key.split_once('/'))
            .ok_or_else(mismatched)?;
        let measurements = w
            .receipt
            .versions
            .get(measurement_repository)
            .ok_or_else(mismatched)?;
        let measurement = measurements
            .files
            .get(measurement_path)
            .ok_or_else(mismatched)?;
        (
            DraftContextSource::Document {
                key: frozen.document().into(),
                repository: document.repo.clone(),
                path: document.path.clone(),
                revision: version.revision.clone(),
                artifact_hash: file.hash.clone(),
                measurement_repository: measurement_repository.into(),
                measurement_path: measurement_path.into(),
                measurement_revision: measurements.revision.clone(),
                measurement_hash: measurement.hash.clone(),
                sample: frozen.sample().into(),
            },
            "sample-threshold/1",
            "upper",
        )
    };
    Ok(DraftContext {
        input_hash: frozen.hash().into(),
        policy,
        comparison,
        unit: frozen.unit().into(),
        source,
    })
}
