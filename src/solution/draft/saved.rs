//! A claim draft kept in the window's own state file, so it survives a restart. It is never
//! written to a research repository or a research source. The saved form is versioned. A newer or
//! malformed entry does not parse here: the caller keeps it as raw JSON and writes it back
//! unchanged, as saved pins do.
//!
//! The saved sample is a reference, not the frozen values: the kind, the identifiers and the hash
//! of the frozen input. `restore` freezes the same sample again from the loaded workspace and keeps
//! it only if the hash is the same. It never picks another sample or revision.
use super::ClaimDraft;
use crate::{
    solution::{snapshot::lower_hex, Kind, Workspace},
    verification::FrozenSample,
};
use serde::{Deserialize, Serialize};
use std::fmt;

/// The only saved version this build reads and writes.
pub const SAVED_DRAFT_VERSION: u8 = 1;

/// The exact evidence pin of a draft: which sample, and the hash of its frozen input.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum SavedSample {
    Document {
        document: String,
        sample: String,
        input_hash: String,
    },
    Experiment {
        experiment: String,
        view: String,
        sample: String,
        input_hash: String,
    },
}

impl SavedSample {
    pub fn of(frozen: &FrozenSample) -> SavedSample {
        match frozen.experiment() {
            Some(e) => SavedSample::Experiment {
                experiment: e.selection.experiment.clone(),
                view: e.selection.view.clone(),
                sample: e.selection.sample.clone(),
                input_hash: frozen.hash().into(),
            },
            None => SavedSample::Document {
                document: frozen.document().into(),
                sample: frozen.sample().into(),
                input_hash: frozen.hash().into(),
            },
        }
    }

    pub fn input_hash(&self) -> &str {
        match self {
            SavedSample::Document { input_hash, .. }
            | SavedSample::Experiment { input_hash, .. } => input_hash,
        }
    }

    /// The sample's own name, for messages.
    pub fn sample(&self) -> &str {
        match self {
            SavedSample::Document { sample, .. } | SavedSample::Experiment { sample, .. } => sample,
        }
    }

    /// Where the sample comes from: a document key, or an experiment and view.
    pub fn source(&self) -> String {
        match self {
            SavedSample::Document { document, .. } => document.clone(),
            SavedSample::Experiment {
                experiment, view, ..
            } => format!("{experiment} / {view}"),
        }
    }

    /// Freezes the same sample again from `w`.
    fn freeze(&self, w: &Workspace) -> crate::git::Result<FrozenSample> {
        match self {
            SavedSample::Document {
                document, sample, ..
            } => FrozenSample::from_workspace(w, document, sample),
            SavedSample::Experiment {
                experiment,
                view,
                sample,
                ..
            } => FrozenSample::from_experiment(w, experiment, view, sample),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SavedDraftData {
    version: u8,
    /// The window's key for this draft buffer (the manifest, its file and its applied sources).
    key: String,
    /// The same without the manifest content and applied sources: the manifest file, or the
    /// solution identity. A draft saved under another key but this origin is offered again, with a
    /// problem that says the sources changed.
    origin: String,
    manifest_hash: String,
    claim: ClaimDraft,
    sample: Option<SavedSample>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "SavedDraftData")]
pub struct SavedDraft(SavedDraftData);

impl TryFrom<SavedDraftData> for SavedDraft {
    type Error = String;

    fn try_from(data: SavedDraftData) -> Result<Self, String> {
        if data.version != SAVED_DRAFT_VERSION {
            return Err(format!("saved draft version {} is not known", data.version));
        }
        if data.key.is_empty() || data.origin.is_empty() || !lower_hex(&data.manifest_hash, 64) {
            return Err("saved draft has no valid key, origin or manifest hash".into());
        }
        if let Some(sample) = &data.sample {
            if !lower_hex(sample.input_hash(), 64) {
                return Err("saved draft has an invalid sample hash".into());
            }
        }
        Ok(SavedDraft(data))
    }
}

/// What could not be brought back exactly. The text of the draft is kept in every case.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DraftProblem {
    /// The manifest, or the sources applied to it, differ from those the draft was saved under:
    /// the manifest hash differs, or the draft is restored under another buffer key (the same
    /// manifest file with other applied sources).
    SourcesChanged,
    /// The draft's study is not a research study of this manifest.
    StudyMissing { study: String },
    /// The pinned sample, or its document or experiment, cannot be found in the sources.
    SampleMissing { sample: SavedSample, reason: String },
    /// The pinned sample exists, but its frozen input is not the one that was pinned.
    SampleChanged { sample: SavedSample, now: String },
}

impl fmt::Display for DraftProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DraftProblem::SourcesChanged => write!(
                f,
                "the manifest or its applied sources changed since the draft was saved"
            ),
            DraftProblem::StudyMissing { study } => {
                write!(f, "study {study} is not in this manifest")
            }
            DraftProblem::SampleMissing { sample, reason } => write!(
                f,
                "sample {} of {} is missing: {reason}",
                sample.sample(),
                sample.source()
            ),
            DraftProblem::SampleChanged { sample, now } => write!(
                f,
                "sample {} of {} changed: it was pinned at input {}, it is now {}",
                sample.sample(),
                sample.source(),
                short(sample.input_hash()),
                short(now)
            ),
        }
    }
}

fn short(hash: &str) -> &str {
    hash.get(..12).unwrap_or(hash)
}

/// A saved draft read back against a loaded workspace.
#[derive(Clone, Debug)]
pub struct Restored {
    /// The text as saved, always.
    pub claim: ClaimDraft,
    /// The frozen sample, only when the same sample still has the pinned hash.
    pub sample: Option<FrozenSample>,
    /// The pin that could not be restored. Keep it: it is saved again unchanged, so a later load
    /// where the source is back restores it. Nothing else takes its place.
    pub lost_pin: Option<SavedSample>,
    pub problems: Vec<DraftProblem>,
}

impl SavedDraft {
    /// `key` and `origin` come from the window; `manifest_hash` is the receipt's. `pin` is the
    /// attached sample, or a pin that could not be restored (`Restored::lost_pin`).
    pub fn capture(
        key: &str,
        origin: &str,
        manifest_hash: &str,
        claim: &ClaimDraft,
        pin: Option<SavedSample>,
    ) -> SavedDraft {
        SavedDraft(SavedDraftData {
            version: SAVED_DRAFT_VERSION,
            key: key.into(),
            origin: origin.into(),
            manifest_hash: manifest_hash.into(),
            claim: claim.clone(),
            sample: pin,
        })
    }

    pub fn key(&self) -> &str {
        &self.0.key
    }

    pub fn origin(&self) -> &str {
        &self.0.origin
    }

    pub fn claim(&self) -> &ClaimDraft {
        &self.0.claim
    }

    pub fn sample(&self) -> Option<&SavedSample> {
        self.0.sample.as_ref()
    }

    /// A draft with no text and no pin is not worth keeping.
    pub fn is_blank(&self) -> bool {
        let c = &self.0.claim;
        self.0.sample.is_none()
            && [
                &c.id,
                &c.title,
                &c.statement,
                &c.quantifier,
                &c.scope,
                &c.criterion,
                &c.assumptions,
            ]
            .iter()
            .all(|t| t.is_empty())
    }

    /// `key` is the buffer key the window restores this draft under now. A draft found under the
    /// same origin but another key is reported as `SourcesChanged`, even with the same manifest.
    pub fn restore(&self, w: &Workspace, key: &str) -> Restored {
        let mut problems = Vec::new();
        if self.0.manifest_hash != w.receipt.manifest_hash || self.0.key != key {
            problems.push(DraftProblem::SourcesChanged);
        }
        let study = &self.0.claim.study;
        if !study.is_empty()
            && !w
                .manifest
                .nodes
                .iter()
                .any(|n| &n.id == study && n.kind == Kind::Research)
        {
            problems.push(DraftProblem::StudyMissing {
                study: study.clone(),
            });
        }
        let (mut sample, mut lost_pin) = (None, None);
        if let Some(pin) = &self.0.sample {
            match pin.freeze(w) {
                Ok(frozen) if frozen.hash() == pin.input_hash() => sample = Some(frozen),
                Ok(frozen) => {
                    problems.push(DraftProblem::SampleChanged {
                        sample: pin.clone(),
                        now: frozen.hash().into(),
                    });
                    lost_pin = Some(pin.clone());
                }
                Err(e) => {
                    problems.push(DraftProblem::SampleMissing {
                        sample: pin.clone(),
                        reason: e.0,
                    });
                    lost_pin = Some(pin.clone());
                }
            }
        }
        Restored {
            claim: self.0.claim.clone(),
            sample,
            lost_pin,
            problems,
        }
    }
}
