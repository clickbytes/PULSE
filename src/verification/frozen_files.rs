//! The files one frozen check was computed from, and the same check built from another reading.
use super::{FrozenInput, FrozenInputs, FrozenSample, Observation, Result};
use crate::solution::Workspace;

pub(crate) struct FrozenFiles<'a> {
    pub study: Option<&'a str>,
    /// The claim document, or the rule bundle manifest of an experiment check.
    pub claim: &'a FrozenInput,
    /// The measurement series, or the dataset of an experiment check.
    pub data: &'a FrozenInput,
    pub solution_manifest_hash: &'a str,
}

impl FrozenSample {
    pub(crate) fn files(&self) -> FrozenFiles<'_> {
        match &self.inputs {
            FrozenInputs::Measurement(inputs) => FrozenFiles {
                study: inputs.document.split('/').nth(1),
                claim: &inputs.document_input,
                data: &inputs.measurement,
                solution_manifest_hash: &inputs.manifest_hash,
            },
            FrozenInputs::Experiment(inputs) => FrozenFiles {
                study: Some(&inputs.selection.node),
                claim: &inputs.manifest_input,
                data: &inputs.dataset_input,
                solution_manifest_hash: &inputs.solution_manifest_hash,
            },
        }
    }

    /// The check of the same sample as `workspace` would freeze it now.
    pub(crate) fn rebuild(&self, workspace: &Workspace) -> Result<Self> {
        match &self.inputs {
            FrozenInputs::Measurement(inputs) => {
                Self::from_workspace(workspace, &inputs.document, &inputs.sample)
            }
            FrozenInputs::Experiment(inputs) => {
                let pin = &inputs.selection;
                Self::from_experiment(workspace, &pin.experiment, &pin.view, &pin.sample)
            }
        }
    }

    /// What running this check would answer. Nothing is stored.
    pub(crate) fn preview(&self) -> Result<Observation> {
        self.observe()
    }
}
