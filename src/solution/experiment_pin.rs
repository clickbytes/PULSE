//! Identity of one sample selected from an exact, pinned rule bundle.
use super::{
    experiment::Experiment, Error, Manifest, Projection, Provider, Receipt, Result, Workspace,
};
use crate::rules::{Method, Sample, SampleInput};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ExperimentRevision {
    pub alias: String,
    pub revision: i64,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ExperimentSelection {
    pub experiment: String,
    pub node: String,
    pub repo: String,
    pub source_revision: String,
    pub view: String,
    pub sample: String,
    pub identity: String,
    pub bundle_lab: String,
    pub bundle_project: String,
    pub claim: ExperimentRevision,
    pub dataset: ExperimentRevision,
    pub manifest_hash: String,
    pub dataset_hash: String,
    pub dataset_sha256: String,
    pub method: Method,
}

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum ExperimentReplay {
    Available {
        input: SampleInput,
        value: f64,
        exceeds: bool,
    },
    Unavailable {
        reason: String,
    },
}

fn select<'a>(experiment: &'a Experiment, view: &str, sample: &str) -> Result<&'a Sample> {
    let evaluation = &experiment.evaluation;
    let selected_view = evaluation
        .views
        .get(view)
        .filter(|_| !view.trim().is_empty())
        .ok_or_else(|| Error(format!("unknown experiment view {view:?}")))?;
    let observation = evaluation
        .samples
        .get(sample)
        .ok_or_else(|| Error(format!("unknown experiment sample {sample:?}")))?;
    if !selected_view.ids.iter().any(|id| id == sample) {
        return Err(Error(format!(
            "experiment sample {sample:?} is absent from view {view:?}"
        )));
    }
    Ok(observation)
}

impl ExperimentSelection {
    pub fn from_workspace(
        workspace: &Workspace,
        experiment: &str,
        view: &str,
        sample: &str,
    ) -> Result<Self> {
        let projected = workspace.view.experiments.get(experiment).ok_or_else(|| {
            let reason = workspace
                .view
                .experiment_problems
                .get(experiment)
                .map_or("unknown experiment", String::as_str);
            Error(format!("experiment {experiment:?} unavailable: {reason}"))
        })?;
        let pin = Self::derive(projected, &workspace.receipt, view, sample)?;
        pin.validate(&workspace.manifest, &workspace.receipt)?;
        Ok(pin)
    }

    fn derive(
        experiment: &Experiment,
        receipt: &Receipt,
        view: &str,
        sample: &str,
    ) -> Result<Self> {
        let observation = select(experiment, view, sample)?;
        let evaluation = &experiment.evaluation;
        let version = receipt
            .versions
            .get(&experiment.repo)
            .ok_or_else(|| Error("experiment source is not pinned".into()))?;
        Ok(Self {
            experiment: experiment.id.clone(),
            node: experiment.node.clone(),
            repo: experiment.repo.clone(),
            source_revision: version.revision.clone(),
            view: view.into(),
            sample: sample.into(),
            identity: observation.identity.clone(),
            bundle_lab: evaluation.scope.lab.clone(),
            bundle_project: evaluation.scope.project.clone(),
            claim: ExperimentRevision {
                alias: evaluation.claim.alias.clone(),
                revision: evaluation.claim.revision,
            },
            dataset: ExperimentRevision {
                alias: evaluation.dataset.alias.clone(),
                revision: evaluation.dataset.revision,
            },
            manifest_hash: experiment.manifest.hash.clone(),
            dataset_hash: experiment.dataset.hash.clone(),
            dataset_sha256: evaluation.dataset.sha256.clone(),
            method: evaluation.method,
        })
    }

    pub(super) fn validate(&self, manifest: &Manifest, receipt: &Receipt) -> Result<()> {
        let invalid = || {
            Error(format!(
                "invalid pinned experiment selection {:?}",
                self.experiment
            ))
        };
        let reference = manifest
            .experiments
            .iter()
            .find(|item| {
                item.id == self.experiment && item.node == self.node && item.repo == self.repo
            })
            .ok_or_else(invalid)?;
        let version = receipt.versions.get(&self.repo).ok_or_else(invalid)?;
        if self.source_revision != version.revision
            || !version
                .files
                .get(&reference.manifest)
                .is_some_and(|stamp| stamp.hash == self.manifest_hash)
            || !version
                .files
                .get(&reference.dataset)
                .is_some_and(|stamp| stamp.hash == self.dataset_hash)
            || !super::snapshot::lower_hex(&self.dataset_sha256, 64)
            || (version.provider == Provider::Folder && self.dataset_hash != self.dataset_sha256)
            || self.claim.revision < 0
            || self.dataset.revision < 0
            || self.view.trim().is_empty()
            || [
                &self.bundle_lab,
                &self.bundle_project,
                &self.claim.alias,
                &self.dataset.alias,
                &self.sample,
            ]
            .iter()
            .any(|value| !crate::rules::valid_identity(value))
            || self.identity
                != format!(
                    "{}/{}/{}@{}#{}",
                    self.bundle_lab,
                    self.bundle_project,
                    self.dataset.alias,
                    self.dataset.revision,
                    self.sample
                )
        {
            return Err(invalid());
        }
        Ok(())
    }

    pub(super) fn replay(&self, view: &Projection, receipt: &Receipt) -> Result<ExperimentReplay> {
        let Some(experiment) = view.experiments.get(&self.experiment) else {
            let reason = view
                .experiment_problems
                .get(&self.experiment)
                .cloned()
                .ok_or_else(|| Error("pinned experiment missing from source projection".into()))?;
            return Ok(ExperimentReplay::Unavailable { reason });
        };
        let reconstructed = Self::derive(experiment, receipt, &self.view, &self.sample)?;
        if self != &reconstructed {
            return Err(Error(format!(
                "pinned experiment metadata differs from captured inputs: {}",
                self.experiment
            )));
        }
        let sample = &experiment.evaluation.samples[&self.sample];
        Ok(ExperimentReplay::Available {
            input: sample.input,
            value: sample.value,
            exceeds: sample.exceeds,
        })
    }
}
