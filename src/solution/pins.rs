//! Explicit, receipt-backed navigation bookmarks.
use super::{digest, ExperimentSelection, Kind, Mapping, Receipt, Workspace};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeSet,
    fmt,
    fs::File,
    io::{self, Read},
    path::{Path, PathBuf},
};

const MAX_LOCATOR: usize = 32 * 1024;
const MAX_SELECTOR: usize = 8 * 1024;
const MAX_RECEIPT: u64 = 64 * 1024 * 1024;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum PinSelector {
    Study {
        study: String,
    },
    Document {
        key: String,
        sample: Option<String>,
    },
    Experiment {
        experiment: String,
        view: String,
        sample: String,
    },
}

/// Mapping explicitly associated with one pinned manifest by the caller.
pub struct PinMapping<'a> {
    pub manifest_hash: &'a str,
    pub mapping: &'a Mapping,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PinError {
    ReceiptMissing,
    ReceiptChanged,
    WrongMapping,
    SelectionChanged,
    Unavailable { source: String, reason: String },
    Invalid(String),
}

impl fmt::Display for PinError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ReceiptMissing => out.write_str("saved receipt moved or missing"),
            Self::ReceiptChanged => out.write_str("saved receipt bytes changed"),
            Self::WrongMapping => out.write_str("mapping belongs to a different solution manifest"),
            Self::SelectionChanged => {
                out.write_str("saved selection differs from the verified revision")
            }
            Self::Unavailable { source, reason } => {
                write!(out, "saved input {source} unavailable: {reason}")
            }
            Self::Invalid(reason) => write!(out, "invalid saved pin: {reason}"),
        }
    }
}

impl std::error::Error for PinError {}

type Result<T> = std::result::Result<T, PinError>;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PinData {
    version: u8,
    path: PathBuf,
    receipt_digest: String,
    lab: String,
    solution: String,
    manifest_hash: String,
    revision: String,
    selector: PinSelector,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "PinData")]
pub struct SavedPin(PinData);

impl TryFrom<PinData> for SavedPin {
    type Error = PinError;

    fn try_from(data: PinData) -> Result<Self> {
        if data.version != 1
            || !data.path.is_absolute()
            || !data
                .path
                .to_str()
                .is_some_and(|path| valid(path, MAX_LOCATOR))
            || !valid(&data.lab, MAX_SELECTOR)
            || !valid(&data.solution, MAX_SELECTOR)
            || [&data.receipt_digest, &data.manifest_hash, &data.revision]
                .iter()
                .any(|hash| !super::snapshot::lower_hex(hash, 64))
        {
            return Err(PinError::Invalid(
                "version, locator or identity is invalid".into(),
            ));
        }
        data.selector.validate()?;
        Ok(Self(data))
    }
}

impl PinSelector {
    fn validate(&self) -> Result<()> {
        let fields: [Option<&str>; 3] = match self {
            Self::Study { study } => [Some(study), None, None],
            Self::Document { key, sample } => [Some(key), sample.as_deref(), None],
            Self::Experiment {
                experiment,
                view,
                sample,
            } => [Some(experiment), Some(view), Some(sample)],
        };
        if fields
            .into_iter()
            .flatten()
            .all(|field| valid(field, MAX_SELECTOR))
        {
            Ok(())
        } else {
            Err(PinError::Invalid(
                "selector is empty or over its size limit".into(),
            ))
        }
    }
}

fn valid(text: &str, max: usize) -> bool {
    !text.trim().is_empty() && text.len() <= max && !text.contains('\0')
}

impl SavedPin {
    pub fn path(&self) -> &Path {
        &self.0.path
    }
    pub fn lab(&self) -> &str {
        &self.0.lab
    }
    pub fn solution(&self) -> &str {
        &self.0.solution
    }
    pub fn manifest_hash(&self) -> &str {
        &self.0.manifest_hash
    }
    pub fn receipt_digest(&self) -> &str {
        &self.0.receipt_digest
    }
    pub fn revision(&self) -> &str {
        &self.0.revision
    }
    pub fn selector(&self) -> &PinSelector {
        &self.0.selector
    }

    /// Validate the selection directly from the saved receipt and its exact sources.
    pub fn capture(
        path: &Path,
        selector: PinSelector,
        mapping: Option<PinMapping<'_>>,
    ) -> Result<Self> {
        selector.validate()?;
        let path = std::path::absolute(path).map_err(invalid)?;
        let (receipt, receipt_digest) = read_receipt(&path, None)?;
        let workspace = reopen(&path, receipt, mapping)?;
        Self::new(path, selector, receipt_digest, &workspace)
    }

    /// Bind an already displayed exact selection to a receipt with the same inventory.
    pub fn capture_displayed(
        path: &Path,
        selector: PinSelector,
        displayed: &Workspace,
    ) -> Result<Self> {
        selector.validate()?;
        let path = std::path::absolute(path).map_err(invalid)?;
        let (receipt, receipt_digest) = read_receipt(&path, None)?;
        if receipt.manifest_hash != displayed.receipt.manifest_hash
            || receipt.versions != displayed.receipt.versions
            || receipt.missing != displayed.receipt.missing
        {
            return Err(PinError::SelectionChanged);
        }
        Self::new(path, selector, receipt_digest, displayed)
    }

    fn new(
        path: PathBuf,
        selector: PinSelector,
        receipt_digest: String,
        workspace: &Workspace,
    ) -> Result<Self> {
        let revision = selected_revision(workspace, &selector)?;
        PinData {
            version: 1,
            path,
            receipt_digest,
            lab: workspace.manifest.lab_id.clone(),
            solution: workspace.manifest.solution_id.clone(),
            manifest_hash: workspace.receipt.manifest_hash.clone(),
            revision,
            selector,
        }
        .try_into()
    }

    /// Open the exact receipt and verify the referenced resources before returning the view.
    pub fn reopen(&self, mapping: Option<PinMapping<'_>>) -> Result<Workspace> {
        let (receipt, _) = read_receipt(self.path(), Some(self.receipt_digest()))?;
        let manifest = super::Manifest::parse(&receipt.manifest).map_err(invalid)?;
        if manifest.lab_id != self.lab()
            || manifest.solution_id != self.solution()
            || receipt.manifest_hash != self.manifest_hash()
        {
            return Err(PinError::SelectionChanged);
        }
        let workspace = reopen(self.path(), receipt, mapping)?;
        if selected_revision(&workspace, self.selector())? != self.revision() {
            return Err(PinError::SelectionChanged);
        }
        Ok(workspace)
    }
}

fn invalid(error: impl fmt::Display) -> PinError {
    PinError::Invalid(error.to_string())
}

fn read_receipt(path: &Path, expected: Option<&str>) -> Result<(Receipt, String)> {
    let file = File::open(path).map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound {
            PinError::ReceiptMissing
        } else {
            invalid(error)
        }
    })?;
    let mut bytes = Vec::new();
    file.take(MAX_RECEIPT + 1)
        .read_to_end(&mut bytes)
        .map_err(invalid)?;
    if bytes.len() as u64 > MAX_RECEIPT {
        return Err(PinError::Invalid("receipt exceeds the 64 MiB limit".into()));
    }
    let hash = digest(&bytes);
    if expected.is_some_and(|expected| expected != hash) {
        return Err(PinError::ReceiptChanged);
    }
    let receipt: Receipt = serde_json::from_slice(&bytes).map_err(invalid)?;
    receipt.validate().map_err(invalid)?;
    Ok((receipt, hash))
}

fn reopen(path: &Path, receipt: Receipt, mapping: Option<PinMapping<'_>>) -> Result<Workspace> {
    let empty = Mapping::new();
    let map = match mapping {
        Some(mapping) if mapping.manifest_hash == receipt.manifest_hash => mapping.mapping,
        Some(_) => return Err(PinError::WrongMapping),
        None => &empty,
    };
    Workspace::build(receipt, map, Some(path)).map_err(invalid)
}

fn version<'a>(workspace: &'a Workspace, repo: &str) -> Result<&'a super::source::Version> {
    if let Some(reason) = workspace.view.unavailable.get(repo) {
        return Err(PinError::Unavailable {
            source: repo.into(),
            reason: reason.clone(),
        });
    }
    workspace
        .receipt
        .versions
        .get(repo)
        .ok_or_else(|| PinError::Unavailable {
            source: repo.into(),
            reason: "no captured revision".into(),
        })
}

fn fingerprint(value: impl Serialize) -> Result<String> {
    Ok(digest(&serde_json::to_vec(&value).map_err(invalid)?))
}

fn selected_revision(workspace: &Workspace, selector: &PinSelector) -> Result<String> {
    let manifest = &workspace.receipt.manifest_hash;
    match selector {
        PinSelector::Study { study } => {
            let node = workspace
                .manifest
                .nodes
                .iter()
                .find(|node| node.id == *study && node.kind == Kind::Research)
                .ok_or_else(|| PinError::Invalid("unknown research study".into()))?;
            let repos = node
                .bindings
                .iter()
                .map(|binding| binding.repo.as_str())
                .collect::<BTreeSet<_>>();
            let sources = repos
                .into_iter()
                .map(|repo| {
                    version(workspace, repo)
                        .map(|version| (repo, version.provider, &version.revision))
                })
                .collect::<Result<Vec<_>>>()?;
            fingerprint((manifest, selector, sources))
        }
        PinSelector::Document { key, sample } => {
            let (_, _, repo, _) = super::snapshot::document_key(key)
                .ok_or_else(|| PinError::Invalid("invalid scoped document key".into()))?;
            version(workspace, repo)?;
            let document = workspace
                .view
                .documents
                .get(key)
                .ok_or_else(|| PinError::Invalid("unknown scoped document key".into()))?;
            let document_version = version(workspace, &document.repo)?;
            let document_stamp = document_version
                .files
                .get(&document.path)
                .ok_or_else(|| PinError::Invalid("document stamp unavailable".into()))?;
            let measurement = if let Some(sample) = sample {
                let key = document
                    .fields
                    .get("measurement")
                    .ok_or_else(|| PinError::Invalid("document has no measurement".into()))?;
                let (repo, path) = key
                    .split_once('/')
                    .ok_or_else(|| PinError::Invalid("invalid measurement key".into()))?;
                let measurement_version = version(workspace, repo)?;
                if !document
                    .measurement
                    .as_ref()
                    .and_then(|key| workspace.view.series.get(key))
                    .is_some_and(|series| series.samples.contains_key(sample))
                {
                    return Err(PinError::Invalid(
                        "sample unavailable in the captured document measurement".into(),
                    ));
                }
                let stamp = measurement_version
                    .files
                    .get(path)
                    .ok_or_else(|| PinError::Invalid("measurement stamp unavailable".into()))?;
                Some((key, &measurement_version.revision, stamp))
            } else {
                None
            };
            fingerprint((
                manifest,
                selector,
                &document_version.revision,
                document_stamp,
                measurement,
            ))
        }
        PinSelector::Experiment {
            experiment,
            view,
            sample,
        } => {
            let declared = workspace
                .manifest
                .experiments
                .iter()
                .find(|item| item.id == *experiment)
                .ok_or_else(|| PinError::Invalid("unknown experiment".into()))?;
            version(workspace, &declared.repo)?;
            let pin = ExperimentSelection::from_workspace(workspace, experiment, view, sample)
                .map_err(invalid)?;
            fingerprint((manifest, selector, pin))
        }
    }
}
