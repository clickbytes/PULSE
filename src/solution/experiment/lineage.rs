//! Read-only view and overlap summaries from a resolved, exact experiment bundle.
use super::{Experiment, ExperimentRef};
use crate::{
    git::{Error, Result},
    rules::{Coverage, Grid, Method, SampleInput, View},
    solution::{ExperimentRevision, Provider, Workspace},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const EXCEEDANCE_PREVIEW_LIMIT: usize = 32;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LineageNote {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub question: Option<AuthoredQuestion>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protocol: Option<AuthoredProtocol>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AuthoredQuestion {
    pub id: String,
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AuthoredProtocol {
    pub id: String,
    pub revision: i64,
    pub description: String,
}

#[derive(Debug, Serialize)]
pub struct BundleArtifact {
    pub path: String,
    pub hash: String,
    pub bytes: u64,
}

#[derive(Debug, Serialize)]
pub struct BundlePin {
    pub lab: String,
    pub solution: String,
    pub solution_manifest_hash: String,
    pub experiment: String,
    pub node: String,
    pub repo: String,
    pub provider: Provider,
    pub source_revision: String,
    pub bundle_lab: String,
    pub bundle_project: String,
    pub claim: ExperimentRevision,
    pub dataset_revision: ExperimentRevision,
    pub manifest: BundleArtifact,
    pub dataset: BundleArtifact,
    pub dataset_sha256: String,
    pub method: Method,
}

#[derive(Debug, Serialize)]
pub struct ProtocolSummary {
    pub method: Method,
    pub comparison: &'static str,
    pub unit: &'static str,
    pub formula: &'static str,
    pub threshold: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub declared_grid: Option<Grid>,
}

#[derive(Debug, Serialize)]
pub struct ViewSummary {
    pub name: String,
    /// Validated CSV population shared by every view of this bundle.
    pub bundle_rows: usize,
    pub coverage: Coverage,
    pub max_abs: f64,
    /// Exact denominator is coverage.samples, independently of the preview limit.
    pub exceedance_count: usize,
    pub exceedance_preview: Vec<String>,
    pub exceedance_preview_truncated: bool,
    /// Uniform stride in units of declared grid intervals, when applicable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grid_stride: Option<usize>,
}

#[derive(Debug, Serialize)]
pub struct ExperimentLineage {
    pub pin: BundlePin,
    pub claim_text: String,
    pub protocol: ProtocolSummary,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authored: Option<LineageNote>,
    pub views: Vec<ViewSummary>,
}

#[derive(Debug, Serialize)]
pub struct ExperimentView {
    pub pin: BundlePin,
    pub protocol: ProtocolSummary,
    pub view: ViewSummary,
}

#[derive(Debug, Serialize)]
pub struct ViewOverlap {
    pub pin: BundlePin,
    pub bundle_rows: usize,
    pub left: String,
    pub right: String,
    pub left_rows: usize,
    pub right_rows: usize,
    pub shared: usize,
    pub left_only: usize,
    pub right_only: usize,
}

impl Workspace {
    /// Project declared evaluation inputs and summaries without creating a run occurrence.
    pub fn experiment_lineage(&self, id: &str) -> Result<ExperimentLineage> {
        let (reference, experiment, pin) = self.lineage_input(id)?;
        let views = experiment
            .evaluation
            .views
            .iter()
            .map(|(name, view)| view_summary(experiment, name, view))
            .collect::<Result<_>>()?;
        Ok(ExperimentLineage {
            pin,
            claim_text: experiment.evaluation.claim.text.clone(),
            protocol: protocol(experiment),
            authored: reference.lineage.clone(),
            views,
        })
    }

    /// Compute one named view's statistics with provenance, without returning sample cells.
    pub fn experiment_view(&self, id: &str, name: &str) -> Result<ExperimentView> {
        let (_, experiment, pin) = self.lineage_input(id)?;
        let view = named_view(experiment, name)?;
        Ok(ExperimentView {
            pin,
            protocol: protocol(experiment),
            view: view_summary(experiment, name, view)?,
        })
    }

    /// Compare membership of only the requested pair, within the same exact dataset pin.
    pub fn experiment_overlap(&self, id: &str, left: &str, right: &str) -> Result<ViewOverlap> {
        let (_, experiment, pin) = self.lineage_input(id)?;
        let left_view = named_view(experiment, left)?;
        let right_view = named_view(experiment, right)?;
        let members: BTreeSet<_> = left_view.ids.iter().collect();
        let shared = right_view
            .ids
            .iter()
            .filter(|id| members.contains(id))
            .count();
        let left_rows = left_view.coverage.samples;
        let right_rows = right_view.coverage.samples;
        Ok(ViewOverlap {
            pin,
            bundle_rows: experiment.evaluation.samples.len(),
            left: left.into(),
            right: right.into(),
            left_rows,
            right_rows,
            shared,
            left_only: left_rows - shared,
            right_only: right_rows - shared,
        })
    }

    fn lineage_input(&self, id: &str) -> Result<(&ExperimentRef, &Experiment, BundlePin)> {
        let reference = self
            .manifest
            .experiments
            .iter()
            .find(|reference| reference.id == id)
            .ok_or_else(|| Error(format!("unknown experiment {id:?}")))?;
        let experiment = self.view.experiments.get(id).ok_or_else(|| {
            let reason = self
                .view
                .experiment_problems
                .get(id)
                .map_or("input unavailable", String::as_str);
            Error(format!("experiment {id:?} unavailable: {reason}"))
        })?;
        let invalid = || {
            Error(format!(
                "experiment {id:?} differs from its captured source"
            ))
        };
        let source = self
            .receipt
            .versions
            .get(&reference.repo)
            .ok_or_else(invalid)?;
        if experiment.id != reference.id
            || experiment.node != reference.node
            || experiment.repo != reference.repo
        {
            return Err(invalid());
        }
        let artifact = |path: &str, projected: &super::Artifact| {
            let stamp = source
                .files
                .get(path)
                .filter(|stamp| projected.path == path && stamp.hash == projected.hash)
                .ok_or_else(invalid)?;
            Ok::<_, Error>(BundleArtifact {
                path: path.into(),
                hash: stamp.hash.clone(),
                bytes: stamp.bytes,
            })
        };
        let evaluation = &experiment.evaluation;
        let pin = BundlePin {
            lab: self.manifest.lab_id.clone(),
            solution: self.manifest.solution_id.clone(),
            solution_manifest_hash: self.receipt.manifest_hash.clone(),
            experiment: reference.id.clone(),
            node: reference.node.clone(),
            repo: reference.repo.clone(),
            provider: source.provider,
            source_revision: source.revision.clone(),
            bundle_lab: evaluation.scope.lab.clone(),
            bundle_project: evaluation.scope.project.clone(),
            claim: ExperimentRevision {
                alias: evaluation.claim.alias.clone(),
                revision: evaluation.claim.revision,
            },
            dataset_revision: ExperimentRevision {
                alias: evaluation.dataset.alias.clone(),
                revision: evaluation.dataset.revision,
            },
            manifest: artifact(&reference.manifest, &experiment.manifest)?,
            dataset: artifact(&reference.dataset, &experiment.dataset)?,
            dataset_sha256: evaluation.dataset.sha256.clone(),
            method: evaluation.method,
        };
        Ok((reference, experiment, pin))
    }
}

fn protocol(experiment: &Experiment) -> ProtocolSummary {
    let evaluation = &experiment.evaluation;
    let method = evaluation.method;
    ProtocolSummary {
        method,
        comparison: method.comparison(),
        unit: method.unit(),
        formula: method.formula(),
        threshold: evaluation.threshold,
        declared_grid: evaluation.declared_grid,
    }
}

fn named_view<'a>(experiment: &'a Experiment, name: &str) -> Result<&'a View> {
    experiment
        .evaluation
        .views
        .get(name)
        .ok_or_else(|| Error(format!("unknown experiment view {name:?}")))
}

fn view_summary(experiment: &Experiment, name: &str, view: &View) -> Result<ViewSummary> {
    let grid_stride = experiment
        .evaluation
        .declared_grid
        .map(|grid| {
            let mut positions = Vec::with_capacity(view.ids.len());
            for id in &view.ids {
                let SampleInput::Exponential { s, .. } = experiment.evaluation.samples[id].input
                else {
                    return Err(Error(
                        "declared grid does not match the sample method".into(),
                    ));
                };
                positions.push(grid.ordinal(s)?);
            }
            positions.sort_unstable();
            let mut gaps = positions.windows(2).map(|pair| pair[1] - pair[0]);
            Ok::<_, Error>(gaps.next().filter(|&first| gaps.all(|gap| gap == first)))
        })
        .transpose()?
        .flatten();
    Ok(ViewSummary {
        name: name.into(),
        bundle_rows: experiment.evaluation.samples.len(),
        coverage: view.coverage,
        max_abs: view.max_abs,
        exceedance_count: view.exceedances.len(),
        exceedance_preview: view
            .exceedances
            .iter()
            .take(EXCEEDANCE_PREVIEW_LIMIT)
            .map(|&position| view.ids[position].clone())
            .collect(),
        exceedance_preview_truncated: view.exceedances.len() > EXCEEDANCE_PREVIEW_LIMIT,
        grid_stride,
    })
}
