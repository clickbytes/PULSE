//! A local opt-in startup inventory check bound to one manifest locator.
use super::{digest, inventory::Inventory, Changes, Impact, Manifest, Mapping, Receipt, Workspace};
use crate::git::{Error, Result};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::Read,
    path::{Path, PathBuf},
};

mod paths;

const FORMAT: u8 = 1;
const MAX_RECEIPT: u64 = 64 * 1024 * 1024;
const MAX_MANIFEST: u64 = 4 * 1024 * 1024;

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Baseline {
    path: PathBuf,
    hash: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Registration {
    version: u8,
    locator: PathBuf,
    path: PathBuf,
    lab: String,
    solution: String,
    manifest_hash: String,
    mapping: Mapping,
    roots: BTreeMap<String, PathBuf>,
    baseline: Option<Baseline>,
}

impl PartialEq for Registration {
    fn eq(&self, other: &Self) -> bool {
        self.version == other.version
            && self.locator == other.locator
            && self.path == other.path
            && self.lab == other.lab
            && self.solution == other.solution
            && self.manifest_hash == other.manifest_hash
            && self.roots == other.roots
            && self.baseline == other.baseline
            && self.mapping.len() == other.mapping.len()
            && self.mapping.iter().all(|(id, local)| {
                other.mapping.get(id).is_some_and(|candidate| {
                    local.provider == candidate.provider && local.path == candidate.path
                })
            })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StartupStatus {
    First,
    Unchanged,
    Changed,
    Partial,
    Unavailable,
}

#[derive(Debug, Serialize)]
pub struct SourceRevisions {
    pub prior: Option<String>,
    pub current: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Summary {
    pub status: StartupStatus,
    pub changes: Option<Changes>,
    pub unavailable: BTreeMap<String, String>,
    pub problems: Vec<String>,
    pub revisions: BTreeMap<String, SourceRevisions>,
    pub manifest_hash: String,
    pub baseline_hash: Option<String>,
}

impl Registration {
    /// Approve exactly the manifest and live sources displayed by the caller.
    /// Registration and persistence remain explicit caller actions.
    pub fn approve(path: &Path, w: &Workspace, baseline: Option<&Path>) -> Result<Self> {
        complete(w)?;
        let locator = std::path::absolute(path)?;
        let path = locator.canonicalize()?;
        let raw = String::from_utf8(read_exact_path(&path, MAX_MANIFEST)?)?;
        if raw != w.receipt.manifest {
            return Err(Error(
                "startup manifest changed; reopen before approving it".into(),
            ));
        }
        let mut registration = Self {
            version: FORMAT,
            locator,
            path,
            lab: w.manifest.lab_id.clone(),
            solution: w.manifest.solution_id.clone(),
            manifest_hash: w.receipt.manifest_hash.clone(),
            mapping: w.mapping.clone(),
            roots: paths::approve_roots(&w.mapping)?,
            baseline: None,
        };
        registration.validate_shape()?;
        let map = registration.require_mapping()?;
        let current = Inventory::load(raw, &map)?;
        if !current.matches(w) || !current.problems.is_empty() {
            return Err(Error(
                "startup sources changed; reopen before approving them".into(),
            ));
        }
        registration.baseline = baseline
            .map(|path| Baseline::capture(path, w))
            .transpose()?;
        Ok(registration)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
    pub fn locator(&self) -> &Path {
        &self.locator
    }
    pub fn lab(&self) -> &str {
        &self.lab
    }
    pub fn solution(&self) -> &str {
        &self.solution
    }
    pub fn manifest_hash(&self) -> &str {
        &self.manifest_hash
    }
    pub fn baseline_path(&self) -> Option<&Path> {
        self.baseline
            .as_ref()
            .map(|baseline| baseline.path.as_path())
    }
    pub fn baseline_hash(&self) -> Option<&str> {
        self.baseline
            .as_ref()
            .map(|baseline| baseline.hash.as_str())
    }
    pub fn mapping(&self) -> &Mapping {
        &self.mapping
    }

    /// Use the actual file-backed origin of the displayed workspace.
    pub fn matches(&self, path: &Path, w: &Workspace) -> bool {
        self.validate_shape().is_ok()
            && path.canonicalize().is_ok_and(|path| path == self.path)
            && self
                .locator
                .canonicalize()
                .is_ok_and(|path| path == self.path)
            && self.matches_workspace(w)
            && self.mapping.iter().all(|(repo, local)| {
                local
                    .path
                    .canonicalize()
                    .is_ok_and(|root| self.roots.get(repo) == Some(&root))
            })
    }

    /// Callers establish the displayed origin with matches() before updating it.
    pub fn with_baseline(&self, w: &Workspace, file: &Path) -> Result<Self> {
        complete(w)?;
        self.checked_manifest()?;
        self.require_mapping()?;
        if !self.matches_workspace(w) {
            return Err(Error(
                "confirmed visit belongs to different startup inputs".into(),
            ));
        }
        Ok(Self {
            baseline: Some(Baseline::capture(file, w)?),
            ..self.clone()
        })
    }

    /// Read source inventories only. Unapproved roots never reach the provider.
    pub fn check(&self) -> Result<Summary> {
        let raw = self.checked_manifest()?;
        let baseline = self.read_baseline()?;
        let (map, unverified) = paths::checked_roots(&self.mapping, &self.roots);
        let inventory = Inventory::load(raw, &map)?;
        let changes = baseline
            .as_ref()
            .map(|prior| {
                inventory
                    .changes(prior)
                    .map(|changes| proved_paths(changes, &prior.versions, &inventory.versions))
            })
            .transpose()?;
        let mut unavailable = inventory.missing;
        unavailable.extend(unverified);
        let revisions = inventory
            .manifest
            .repositories
            .iter()
            .map(|repo| {
                let id = &repo.id;
                let prior = baseline.as_ref().and_then(|r| r.versions.get(id));
                let current = inventory.versions.get(id);
                (
                    id.clone(),
                    SourceRevisions {
                        prior: prior.map(|version| version.revision.clone()),
                        current: current.map(|version| version.revision.clone()),
                    },
                )
            })
            .collect();
        let status = if inventory.versions.is_empty() {
            StartupStatus::Unavailable
        } else if !unavailable.is_empty() || !inventory.problems.is_empty() {
            StartupStatus::Partial
        } else if let Some(changes) = &changes {
            if changes.manifest_changed
                || !changes.repositories.is_empty()
                || !changes.affected.is_empty()
            {
                StartupStatus::Changed
            } else {
                StartupStatus::Unchanged
            }
        } else {
            StartupStatus::First
        };
        Ok(Summary {
            status,
            changes,
            unavailable,
            problems: inventory.problems,
            revisions,
            manifest_hash: self.manifest_hash.clone(),
            baseline_hash: self.baseline_hash().map(str::to_owned),
        })
    }

    /// Open the currently verified source location as a new live workspace.
    /// The confirmed receipt is a comparison basis and is not required to open.
    pub fn open(&self) -> Result<Workspace> {
        let raw = self.checked_manifest()?;
        Workspace::load(raw, &self.require_mapping()?)
    }

    /// Open the exact confirmed receipt independently of the current manifest.
    /// A missing live root stays unavailable unless retained bytes can supply it.
    pub fn open_baseline(&self) -> Result<Workspace> {
        self.validate_shape()?;
        let Some(baseline) = &self.baseline else {
            return Err(Error("this startup entry has no confirmed visit".into()));
        };
        let receipt = self
            .read_baseline()?
            .ok_or_else(|| Error("confirmed visit unavailable".into()))?;
        let (map, unverified) = paths::checked_roots(&self.mapping, &self.roots);
        let mut workspace = Workspace::build(receipt, &map, Some(&baseline.path))?;
        for (repo, reason) in unverified {
            if let Some(message) = workspace.view.unavailable.get_mut(&repo) {
                *message = reason;
            }
        }
        Ok(workspace)
    }

    /// Compare a previously opened exact workspace without reading live sources.
    pub fn compare(&self, w: &Workspace) -> Result<Option<Changes>> {
        self.validate_shape()?;
        if !self.matches_workspace(w) {
            return Err(Error(
                "workspace belongs to different startup inputs".into(),
            ));
        }
        self.read_baseline()?
            .map(|prior| {
                w.changes(&prior)
                    .map(|changes| proved_paths(changes, &prior.versions, &w.receipt.versions))
            })
            .transpose()
    }

    fn matches_workspace(&self, w: &Workspace) -> bool {
        self.lab == w.manifest.lab_id
            && self.solution == w.manifest.solution_id
            && self.manifest_hash == w.receipt.manifest_hash
            && !w.receipt.retained
            && self.mapping.len() == w.mapping.len()
            && self.mapping.iter().all(|(id, local)| {
                w.mapping.get(id).is_some_and(|candidate| {
                    candidate.provider == local.provider
                        && (candidate.path == local.path
                            || self.roots.get(id) == Some(&candidate.path))
                })
            })
    }

    fn validate_shape(&self) -> Result<()> {
        if self.version != FORMAT
            || !self.locator.is_absolute()
            || !self.path.is_absolute()
            || !super::snapshot::lower_hex(&self.manifest_hash, 64)
            || self.baseline.as_ref().is_some_and(|baseline| {
                !baseline.path.is_absolute() || !super::snapshot::lower_hex(&baseline.hash, 64)
            })
            || self.mapping.len() != self.roots.len()
            || self.mapping.iter().any(|(id, local)| {
                !local.path.is_absolute()
                    || !self.roots.get(id).is_some_and(|path| path.is_absolute())
            })
        {
            return Err(Error("invalid startup registration".into()));
        }
        Ok(())
    }

    fn checked_manifest(&self) -> Result<String> {
        self.validate_shape()?;
        if self.locator.canonicalize()? != self.path {
            return Err(Error("approved manifest locator was redirected".into()));
        }
        let raw = String::from_utf8(read_exact_path(&self.path, MAX_MANIFEST)?)?;
        if digest(raw.as_bytes()) != self.manifest_hash {
            return Err(Error("startup manifest changed; review its mapping".into()));
        }
        let manifest = Manifest::parse(&raw)?;
        if manifest.lab_id != self.lab
            || manifest.solution_id != self.solution
            || self.mapping.len() != manifest.repositories.len()
            || !manifest
                .repositories
                .iter()
                .all(|repo| self.mapping.contains_key(&repo.id))
        {
            return Err(Error(
                "startup registration has a different manifest identity or mapping".into(),
            ));
        }
        Ok(raw)
    }

    fn require_mapping(&self) -> Result<Mapping> {
        let (map, unverified) = paths::checked_roots(&self.mapping, &self.roots);
        if let Some((repo, reason)) = unverified.into_iter().next() {
            return Err(Error(format!(
                "startup source {repo} unavailable: {reason}"
            )));
        }
        Ok(map)
    }

    fn read_baseline(&self) -> Result<Option<Receipt>> {
        self.baseline
            .as_ref()
            .map(|baseline| {
                let bytes = read_exact_path(&baseline.path, MAX_RECEIPT)
                    .map_err(|error| Error(format!("confirmed visit unavailable: {error}")))?;
                if digest(&bytes) != baseline.hash {
                    return Err(Error("confirmed visit receipt bytes changed".into()));
                }
                let receipt = parse_receipt(&bytes)?;
                if receipt.manifest_hash != self.manifest_hash || !receipt.missing.is_empty() {
                    return Err(Error(
                        "confirmed visit has a different manifest or incomplete sources".into(),
                    ));
                }
                Ok(receipt)
            })
            .transpose()
    }
}

impl Baseline {
    fn capture(path: &Path, workspace: &Workspace) -> Result<Self> {
        let path = path.canonicalize()?;
        let bytes = read_exact_path(&path, MAX_RECEIPT)?;
        let receipt = parse_receipt(&bytes)?;
        let current = &workspace.receipt;
        if receipt.session != current.session
            || receipt.manifest_hash != current.manifest_hash
            || receipt.versions != current.versions
            || !receipt.missing.is_empty()
        {
            return Err(Error(
                "confirmed visit must match the displayed live session".into(),
            ));
        }
        Ok(Self {
            path,
            hash: digest(&bytes),
        })
    }
}

fn complete(w: &Workspace) -> Result<()> {
    if w.receipt.retained
        || !w.receipt.missing.is_empty()
        || !w.view.unavailable.is_empty()
        || !w.view.problems.is_empty()
    {
        return Err(Error(
            "startup review approval requires complete live sources".into(),
        ));
    }
    Ok(())
}

fn read_exact_path(path: &Path, limit: u64) -> Result<Vec<u8>> {
    if path.canonicalize()? != path {
        return Err(Error("approved locator was redirected".into()));
    }
    let metadata = fs::metadata(path)?;
    if !metadata.is_file() || metadata.len() > limit {
        return Err(Error(
            "approved locator must be a regular file within the size limit".into(),
        ));
    }
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take(limit + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > limit {
        return Err(Error("approved file exceeds the size limit".into()));
    }
    Ok(bytes)
}

fn parse_receipt(bytes: &[u8]) -> Result<Receipt> {
    let receipt: Receipt = serde_json::from_slice(bytes)?;
    receipt.validate()?;
    Ok(receipt)
}

fn proved_paths<T>(
    mut changes: Changes,
    prior: &BTreeMap<String, T>,
    current: &BTreeMap<String, T>,
) -> Changes {
    let both = |repo: &str| prior.contains_key(repo) && current.contains_key(repo);
    for (repo, paths) in &mut changes.files {
        if !both(repo) {
            paths.clear();
        }
    }
    changes.reasons.retain(|_, reasons| {
        reasons.retain(|reason| !matches!(reason, Impact::Input { repo, .. } if !both(repo)));
        !reasons.is_empty()
    });
    changes
        .affected
        .retain(|study| changes.reasons.contains_key(study));
    changes
}
