use super::*;
use crate::{
    rules::{Coverage, SampleInput},
    solution::{ExperimentReplay, ExperimentSelection},
};

const POLICY: &str = "experiment-rule/1";

/// Exact input and provenance for an experiment check. Raw floating-point cells are stored as bits
/// so serialization and repeated checks use the same operands.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FrozenExperiment {
    pub(super) lab: String,
    pub(super) solution: String,
    pub solution_manifest_hash: String,
    pub selection: ExperimentSelection,
    pub coverage: Coverage,
    pub claim_text: String,
    pub manifest_input: FrozenInput,
    pub dataset_input: FrozenInput,
    cells: Cells,
    threshold_bits: u64,
    policy: String,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum Cells {
    Exponential { s_bits: u64, observed_bits: u64 },
    Budget { latency_bits: u64, limit_bits: u64 },
}

impl From<SampleInput> for Cells {
    fn from(input: SampleInput) -> Self {
        match input {
            SampleInput::Exponential { s, observed } => Self::Exponential {
                s_bits: s.to_bits(),
                observed_bits: observed.to_bits(),
            },
            SampleInput::Budget {
                latency_ms,
                limit_ms,
            } => Self::Budget {
                latency_bits: latency_ms.to_bits(),
                limit_bits: limit_ms.to_bits(),
            },
        }
    }
}

impl FrozenExperiment {
    pub fn input(&self) -> SampleInput {
        match self.cells {
            Cells::Exponential {
                s_bits,
                observed_bits,
            } => SampleInput::Exponential {
                s: f64::from_bits(s_bits),
                observed: f64::from_bits(observed_bits),
            },
            Cells::Budget {
                latency_bits,
                limit_bits,
            } => SampleInput::Budget {
                latency_ms: f64::from_bits(latency_bits),
                limit_ms: f64::from_bits(limit_bits),
            },
        }
    }

    pub fn threshold(&self) -> f64 {
        f64::from_bits(self.threshold_bits)
    }

    pub(super) fn evaluate(&self) -> Result<f64> {
        self.input().evaluate(&self.selection.sample)
    }

    pub(super) fn validate(&self) -> Result<()> {
        let selection = &self.selection;
        if self.policy != POLICY
            || !self.threshold().is_finite()
            || self.coverage.samples == 0
            || !matches!(
                (selection.method, self.cells),
                (Method::ExpV1, Cells::Exponential { .. })
                    | (Method::BudgetV1, Cells::Budget { .. })
            )
            || !self.pins_match()
        {
            return Err(Error("invalid frozen experiment inputs".into()));
        }
        self.evaluate()?;
        Ok(())
    }

    fn pins_match(&self) -> bool {
        [
            (&self.manifest_input, &self.selection.manifest_hash),
            (&self.dataset_input, &self.selection.dataset_hash),
        ]
        .into_iter()
        .all(|(input, hash)| {
            input.repository == self.selection.repo
                && input.revision == self.selection.source_revision
                && &input.hash == hash
        })
    }
}

impl FrozenSample {
    pub fn from_experiment(
        workspace: &Workspace,
        experiment: &str,
        view: &str,
        sample: &str,
    ) -> Result<Self> {
        let selection = ExperimentSelection::from_workspace(workspace, experiment, view, sample)?;
        let item = &workspace.view.experiments[experiment];
        let evaluation = &item.evaluation;
        let frozen = FrozenExperiment {
            lab: workspace.manifest.lab_id.clone(),
            solution: workspace.manifest.solution_id.clone(),
            solution_manifest_hash: workspace.receipt.manifest_hash.clone(),
            selection,
            coverage: evaluation.views[view].coverage,
            claim_text: evaluation.claim.text.clone(),
            manifest_input: freeze_file(workspace, &item.repo, &item.manifest.path)?,
            dataset_input: freeze_file(workspace, &item.repo, &item.dataset.path)?,
            cells: evaluation.samples[sample].input.into(),
            threshold_bits: evaluation.threshold.to_bits(),
            policy: POLICY.into(),
        };
        frozen.validate()?;
        Self::new(FrozenInputs::Experiment(Box::new(frozen)))
    }

    /// Resolve a verified captured selection. An unavailable experiment never falls back to a
    /// document, another view, or a nearby sample.
    pub fn from_receipt(workspace: &Workspace) -> Result<Self> {
        if let Some(pin) = &workspace.receipt.experiment_selection {
            match &workspace.experiment_selection {
                Some(ExperimentReplay::Available { .. }) => {}
                Some(ExperimentReplay::Unavailable { reason }) => {
                    return Err(Error(format!(
                        "captured experiment sample unavailable: {reason}"
                    )));
                }
                None => return Err(Error("captured experiment sample was not replayed".into())),
            }
            let frozen = Self::from_experiment(workspace, &pin.experiment, &pin.view, &pin.sample)?;
            if !frozen
                .experiment()
                .is_some_and(|target| &target.selection == pin)
            {
                return Err(Error("captured experiment selection changed".into()));
            }
            return Ok(frozen);
        }
        let (Some(document), Some(sample)) =
            (&workspace.receipt.selected, &workspace.receipt.sample)
        else {
            return Err(Error(
                "capture a document sample or an experiment sample first".into(),
            ));
        };
        Self::from_workspace(workspace, document, sample)
    }

    pub fn matches_workspace(&self, workspace: &Workspace) -> bool {
        let current = match &self.inputs {
            FrozenInputs::Measurement(inputs) => {
                Self::from_workspace(workspace, &inputs.document, &inputs.sample)
            }
            FrozenInputs::Experiment(inputs) => {
                let pin = &inputs.selection;
                Self::from_experiment(workspace, &pin.experiment, &pin.view, &pin.sample)
            }
        };
        current.is_ok_and(|target| &target == self)
    }
}
