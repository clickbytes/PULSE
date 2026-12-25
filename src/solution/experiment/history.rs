//! Authored history attached to one exact evaluated bundle.
use super::{ExperimentRef, Readout};
use crate::{
    rules::Evaluation,
    solution::{digest, manifest::safe, Error, Result},
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

const PAYLOAD_LIMIT: u64 = 64 * 1024;
const ROW_LIMIT: usize = 128;
/// Made-up test data only: the file must say so.
const SEED_FORMAT: &str = "seed-history-v1";
/// The same fields; the file says itself whether its data are made up.
const RESEARCH_FORMAT: &str = "research-history-v1";

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct HistoryBinding {
    pub format: String,
    pub path: String,
    pub sha256: String,
    pub contract_sha256: String,
    pub dataset_sha256: String,
    pub artifact_experiment: String,
}

impl HistoryBinding {
    pub(in crate::solution) fn validate(&self) -> Result<()> {
        if ![SEED_FORMAT, RESEARCH_FORMAT].contains(&self.format.as_str()) {
            return Err(Error("unknown experiment history format".into()));
        }
        if !safe(&self.path)
            || !self.path.ends_with(".json")
            || !identifier(&self.artifact_experiment)
        {
            return Err(Error(
                "invalid experiment history path or artifact identity".into(),
            ));
        }
        if [&self.sha256, &self.contract_sha256, &self.dataset_sha256]
            .into_iter()
            .any(|hash| {
                hash.len() != 64
                    || !hash
                        .bytes()
                        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            })
        {
            return Err(Error(
                "experiment history requires three raw SHA-256 digests".into(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Serialize)]
#[serde(tag = "status", content = "detail", rename_all = "snake_case")]
pub enum HistoryProjection {
    Available(Box<AuthoredHistory>),
    Unavailable {
        reason: String,
        /// The history file itself is intact and says its data are made up. Not part of the output.
        #[serde(skip)]
        synthetic: bool,
    },
}

impl HistoryProjection {
    /// Whether the declared history says the data are made up, also when it no longer fits them.
    pub fn says_synthetic(&self) -> bool {
        match self {
            Self::Available(history) => history.synthetic,
            Self::Unavailable { synthetic, .. } => *synthetic,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct AuthoredHistory {
    pub synthetic: bool,
    pub artifact_experiment: String,
    pub claim: String,
    pub provenance: HistoryProvenance,
    pub milestones: Vec<Milestone>,
    pub revision_history: Vec<ClaimScopeRevision>,
    pub runs: Vec<AuthoredRun>,
    pub relations: Vec<AuthoredRelation>,
}

#[derive(Debug, Serialize)]
pub struct HistoryProvenance {
    pub history: HistoryArtifact,
    pub contract: HistoryArtifact,
    pub dataset: HistoryArtifact,
}

#[derive(Debug, Serialize)]
pub struct HistoryArtifact {
    pub path: String,
    pub sha256: String,
    pub stamp: String,
    pub bytes: u64,
}

#[derive(Debug, Serialize)]
pub struct Milestone {
    pub id: String,
    pub status: String,
    pub text: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ClaimScopeRevision {
    pub revision: i64,
    pub from: String,
    pub scope: String,
    /// What the claim speaks of, when the file records it. The wording of the scope never tells.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub covers: Option<ScopeCover>,
}

/// Whether a claim speaks of single points or of a whole range.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ScopeCover {
    Points,
    Range,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AuthoredRun {
    pub id: String,
    pub at: String,
    pub view: String,
    pub finding: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sample: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shared_inputs: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AuthoredRelation {
    pub source: String,
    pub role: String,
    pub target: String,
    pub qualification: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawHistory {
    synthetic: bool,
    claim: String,
    experiment: String,
    milestones: Vec<(String, String, String)>,
    revision_history: Vec<ClaimScopeRevision>,
    runs: Vec<AuthoredRun>,
    relations: Vec<(String, String, String, String)>,
}

fn identifier(text: &str) -> bool {
    (1..=128).contains(&text.len())
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn prose(text: &str) -> bool {
    !text.trim().is_empty() && text.len() <= 4096 && !text.chars().any(|c| c.is_control())
}

pub(super) fn project(
    reference: &ExperimentRef,
    binding: &HistoryBinding,
    readout: &Readout,
    evaluation: &Evaluation,
) -> HistoryProjection {
    match resolve(reference, binding, readout, evaluation) {
        Ok(history) => HistoryProjection::Available(Box::new(history)),
        Err(error) => HistoryProjection::Unavailable {
            reason: error.0,
            synthetic: intact_and_synthetic(binding, readout),
        },
    }
}

fn intact_and_synthetic(binding: &HistoryBinding, readout: &Readout) -> bool {
    readout
        .text
        .get(&binding.path)
        .filter(|raw| raw.len() as u64 <= PAYLOAD_LIMIT)
        .filter(|raw| digest(raw.as_bytes()) == binding.sha256)
        .and_then(|raw| serde_json::from_str::<RawHistory>(raw).ok())
        .is_some_and(|history| history.synthetic)
}

fn resolve(
    reference: &ExperimentRef,
    binding: &HistoryBinding,
    readout: &Readout,
    evaluation: &Evaluation,
) -> Result<AuthoredHistory> {
    let artifact = |path: &str, hash: &str| {
        let stamp = readout
            .files
            .get(path)
            .ok_or_else(|| Error(format!("captured history input unavailable: {path}")))?;
        Ok::<_, Error>(HistoryArtifact {
            path: path.into(),
            sha256: hash.into(),
            stamp: stamp.hash.clone(),
            bytes: stamp.bytes,
        })
    };
    let provenance = HistoryProvenance {
        history: artifact(&binding.path, &binding.sha256)?,
        contract: artifact(&reference.manifest, &binding.contract_sha256)?,
        dataset: artifact(&reference.dataset, &binding.dataset_sha256)?,
    };
    if provenance.history.bytes > PAYLOAD_LIMIT {
        return Err(Error("experiment history exceeds 64 KiB".into()));
    }
    let text = |path: &str| {
        readout
            .text
            .get(path)
            .ok_or_else(|| Error(format!("history input has no UTF-8 preview: {path}")))
    };
    if digest(text(&reference.manifest)?.as_bytes()) != binding.contract_sha256
        || evaluation.dataset.sha256 != binding.dataset_sha256
    {
        return Err(Error("experiment history bundle digest mismatch".into()));
    }
    let raw = text(&binding.path)?;
    if digest(raw.as_bytes()) != binding.sha256 {
        return Err(Error("experiment history artifact digest mismatch".into()));
    }
    let history: RawHistory = serde_json::from_str(raw)?;
    history.validate(binding, evaluation)?;
    Ok(AuthoredHistory {
        synthetic: history.synthetic,
        artifact_experiment: history.experiment,
        claim: history.claim,
        provenance,
        milestones: history
            .milestones
            .into_iter()
            .map(|(id, status, text)| Milestone { id, status, text })
            .collect(),
        revision_history: history.revision_history,
        runs: history.runs,
        relations: history
            .relations
            .into_iter()
            .map(|(source, role, target, qualification)| AuthoredRelation {
                source,
                role,
                target,
                qualification,
            })
            .collect(),
    })
}

impl RawHistory {
    fn validate(&self, binding: &HistoryBinding, evaluation: &Evaluation) -> Result<()> {
        if (binding.format == SEED_FORMAT && !self.synthetic)
            || self.experiment != binding.artifact_experiment
            || self.claim != evaluation.claim.alias
            || !identifier(&self.claim)
        {
            return Err(Error(
                "experiment history scope or synthetic label mismatch".into(),
            ));
        }
        if [
            self.milestones.len(),
            self.revision_history.len(),
            self.runs.len(),
            self.relations.len(),
        ]
        .into_iter()
        .any(|len| !(1..=ROW_LIMIT).contains(&len))
        {
            return Err(Error(
                "experiment history collections must contain 1–128 rows".into(),
            ));
        }
        let mut milestones = BTreeMap::new();
        for (index, (id, status, text)) in self.milestones.iter().enumerate() {
            if !identifier(id)
                || !matches!(
                    status.as_str(),
                    "Proposed"
                        | "Formalized"
                        | "Preliminary"
                        | "Supported"
                        | "Contested"
                        | "Revised"
                )
                || !prose(text)
                || milestones.insert(id.as_str(), index).is_some()
            {
                return Err(Error("invalid or duplicate history milestone".into()));
            }
        }
        let mut revisions = BTreeSet::new();
        let mut claim_targets = BTreeSet::new();
        for r in &self.revision_history {
            if r.revision < 1
                || !milestones.contains_key(r.from.as_str())
                || !prose(&r.scope)
                || !revisions.insert(r.revision)
            {
                return Err(Error(
                    "invalid or duplicate history claim scope revision".into(),
                ));
            }
            claim_targets.insert(format!("{}@{}", self.claim, r.revision));
        }
        if !revisions.contains(&evaluation.claim.revision) {
            return Err(Error(
                "history does not contain the exact published claim revision".into(),
            ));
        }
        let mut runs = BTreeMap::new();
        let mut findings = BTreeSet::new();
        for r in &self.runs {
            let milestone = milestones
                .get(r.at.as_str())
                .ok_or_else(|| Error("history run has unknown milestone".into()))?;
            let view = evaluation
                .views
                .get(&r.view)
                .ok_or_else(|| Error("history run has unknown experiment view".into()))?;
            if let Some(sample) = &r.sample {
                if !view.ids.contains(sample) {
                    return Err(Error("history sample is outside its run view".into()));
                }
            }
            if r.shared_inputs
                .as_deref()
                .is_some_and(|id| runs.get(id).is_none_or(|previous| previous >= milestone))
            {
                return Err(Error(
                    "history shared inputs must reference a prior run and milestone".into(),
                ));
            }
            if !identifier(&r.id)
                || !identifier(&r.finding)
                || milestones.contains_key(r.id.as_str())
                || milestones.contains_key(r.finding.as_str())
                || findings.contains(r.id.as_str())
                || runs.insert(r.id.as_str(), *milestone).is_some()
                || runs.contains_key(r.finding.as_str())
                || !findings.insert(r.finding.as_str())
            {
                return Err(Error("invalid or duplicate history run or finding".into()));
            }
        }
        let mut relations = BTreeSet::new();
        for (source, role, target, qualification) in &self.relations {
            let known = match role.as_str() {
                "supports" | "challenges" => {
                    findings.contains(source.as_str()) && claim_targets.contains(target)
                }
                "tests" => {
                    claim_targets.contains(source) && target.starts_with("H-") && identifier(target)
                }
                _ => false,
            };
            if !known || !prose(qualification) || !relations.insert((source, role, target)) {
                return Err(Error("invalid or duplicate history relation".into()));
            }
        }
        Ok(())
    }
}
