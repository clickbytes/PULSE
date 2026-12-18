//! Read-only projection of an explicitly identified rule bundle.
use super::{manifest::safe, source::Readout, Error, Result};
use crate::rules::{self, Evaluation};
use serde::{Deserialize, Serialize};

pub mod history;
pub mod lineage;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExperimentRef {
    pub id: String,
    pub node: String,
    pub repo: String,
    pub manifest: String,
    pub dataset: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lineage: Option<lineage::LineageNote>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub history: Option<history::HistoryBinding>,
}

#[derive(Debug, Serialize)]
pub struct Artifact {
    pub path: String,
    pub hash: String,
}

#[derive(Debug, Serialize)]
pub struct Experiment {
    pub id: String,
    pub node: String,
    pub repo: String,
    pub manifest: Artifact,
    pub dataset: Artifact,
    pub evaluation: Evaluation,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub history: Option<history::HistoryProjection>,
}

impl Experiment {
    pub(super) fn from_readout(reference: &ExperimentRef, source: &Readout) -> Result<Self> {
        let artifact = |path: &str| {
            let stamp = source.files.get(path).ok_or_else(|| {
                Error(format!(
                    "captured artifact unavailable: {}/{}",
                    reference.repo, path
                ))
            })?;
            Ok::<_, Error>(Artifact {
                path: path.into(),
                hash: stamp.hash.clone(),
            })
        };
        let manifest = artifact(&reference.manifest)?;
        let dataset = artifact(&reference.dataset)?;
        let text = |path: &str| {
            source.text.get(path).map(String::as_str).ok_or_else(|| {
                Error(format!(
                    "UTF-8 preview unavailable: {}/{}",
                    reference.repo, path
                ))
            })
        };
        let evaluation = rules::evaluate_captured(text(&manifest.path)?, |relative| {
            if !safe(relative) {
                return Err(Error("unsafe contract dataset path".into()));
            }
            let resolved = match manifest.path.rsplit_once('/') {
                Some((parent, _)) => format!("{parent}/{relative}"),
                None => relative.to_owned(),
            };
            if resolved != dataset.path {
                return Err(Error(format!(
                    "contract dataset {resolved:?} differs from the declared artifact"
                )));
            }
            text(&dataset.path)
        })?;
        let history = reference
            .history
            .as_ref()
            .map(|binding| history::project(reference, binding, source, &evaluation));
        Ok(Self {
            id: reference.id.clone(),
            node: reference.node.clone(),
            repo: reference.repo.clone(),
            manifest,
            dataset,
            evaluation,
            history,
        })
    }
}
