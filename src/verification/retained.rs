//! Read-only reconstruction of a finding's observation from a retained receipt.
use super::{freeze_file, Error, FrozenInput, FrozenInputs, FrozenSample, Observation, Result};
use crate::solution::{Manifest, Mapping, Workspace};
use serde::Serialize;
use std::path::Path;

#[derive(Debug, Serialize)]
pub struct Report {
    pub session: String,
    pub manifest_hash: String,
    pub target: Target,
    pub primary: InputReport,
    pub data: InputReport,
    pub comparison: &'static str,
    pub observation: Option<Observation>,
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Target {
    Document {
        key: String,
        sample: String,
    },
    Experiment {
        id: String,
        node: String,
        view: String,
        sample: String,
        identity: String,
    },
}

#[derive(Debug, Serialize)]
pub struct InputReport {
    pub expected: FrozenInput,
    pub status: InputStatus,
    pub reason: Option<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum InputStatus {
    AvailableExact,
    Changed,
    Missing,
}

/// Reopen an explicitly chosen retained receipt using no live sources. The
/// finding's frozen target chooses what to reconstruct within that receipt.
pub fn inspect(target: &FrozenSample, receipt: &Path) -> Result<Report> {
    target.validate()?;
    let (manifest_hash, primary, data, selection) = match &target.inputs {
        FrozenInputs::Measurement(input) => (
            &input.manifest_hash,
            &input.document_input,
            &input.measurement,
            Target::Document {
                key: input.document.clone(),
                sample: input.sample.clone(),
            },
        ),
        FrozenInputs::Experiment(input) => {
            let pin = &input.selection;
            (
                &input.solution_manifest_hash,
                &input.manifest_input,
                &input.dataset_input,
                Target::Experiment {
                    id: pin.experiment.clone(),
                    node: pin.node.clone(),
                    view: pin.view.clone(),
                    sample: pin.sample.clone(),
                    identity: pin.identity.clone(),
                },
            )
        }
    };
    let empty = Mapping::default();
    let workspace = Workspace::reopen_with(receipt, |r| {
        if !r.retained {
            return Err(Error(
                "observation inspection requires a retained receipt".into(),
            ));
        }
        let manifest = Manifest::parse(&r.manifest)?;
        if manifest.lab_id != target.lab() || manifest.solution_id != target.solution() {
            return Err(Error(
                "retained receipt belongs to a different solution scope".into(),
            ));
        }
        if r.manifest_hash != *manifest_hash {
            return Err(Error(
                "retained receipt has a different solution manifest revision".into(),
            ));
        }
        Ok(&empty)
    })?;
    let primary = input(&workspace, primary);
    let data = input(&workspace, data);
    let (observation, reason) = if primary.status == InputStatus::AvailableExact
        && data.status == InputStatus::AvailableExact
    {
        let found = match &selection {
            Target::Document { key, sample } => {
                FrozenSample::from_workspace(&workspace, key, sample)
            }
            Target::Experiment {
                id, view, sample, ..
            } => FrozenSample::from_experiment(&workspace, id, view, sample),
        };
        match found {
            Ok(found) if &found == target => (Some(found.observe()?), None),
            Ok(_) => (
                None,
                Some("captured selection differs from the finding's frozen input".into()),
            ),
            Err(error) => (None, Some(error.0)),
        }
    } else {
        (
            None,
            Some("the receipt could not supply both exact inputs".into()),
        )
    };
    Ok(Report {
        session: workspace.receipt.session,
        manifest_hash: workspace.receipt.manifest_hash,
        target: selection,
        primary,
        data,
        comparison: target
            .method()
            .map_or("upper", |method| method.comparison()),
        observation,
        reason,
    })
}

fn input(workspace: &Workspace, expected: &FrozenInput) -> InputReport {
    let (status, reason) =
        if let Some(reason) = workspace.view.unavailable.get(&expected.repository) {
            (InputStatus::Missing, Some(reason.clone()))
        } else {
            match freeze_file(workspace, &expected.repository, &expected.path) {
                Ok(actual) if &actual == expected => (InputStatus::AvailableExact, None),
                Ok(actual) if actual.hash == expected.hash && actual.bytes == expected.bytes => (
                    InputStatus::Changed,
                    Some("captured source revision differs".into()),
                ),
                Ok(_) => (
                    InputStatus::Changed,
                    Some("captured file digest or byte count differs".into()),
                ),
                Err(error) => (InputStatus::Missing, Some(error.0)),
            }
        };
    InputReport {
        expected: expected.clone(),
        status,
        reason,
    }
}
