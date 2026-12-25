use super::*;
use source::{digest, Version};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const IMPORTER: &str = "research-boilerplate/1+pulse/1";
pub(super) const CAPTURE_UNAVAILABLE: &str = "unavailable at capture";
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Receipt {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub experiment_selection: Option<ExperimentSelection>,
    #[serde(default)]
    pub sample: Option<String>,
    pub session: String,
    pub importer: String,
    pub manifest: String,
    pub manifest_hash: String,
    pub versions: BTreeMap<String, Version>,
    pub missing: BTreeMap<String, String>,
    pub selected: Option<String>,
    pub retained: bool,
}
pub(super) fn archive(path: &Path) -> PathBuf {
    let mut p = path.as_os_str().to_owned();
    p.push(".files");
    p.into()
}
impl Receipt {
    pub fn read(path: &Path) -> Result<Self> {
        let r: Self = serde_json::from_slice(&fs::read(path)?)?;
        r.validate()?;
        Ok(r)
    }

    pub(super) fn validate(&self) -> Result<()> {
        if self.importer != IMPORTER || digest(self.manifest.as_bytes()) != self.manifest_hash {
            return Err(Error("unsupported importer or changed manifest".into()));
        }
        let m = Manifest::parse(&self.manifest)?;
        if m.repositories.len() != self.versions.len() + self.missing.len()
            || m.repositories.iter().any(|repo| {
                self.versions.contains_key(&repo.id) == self.missing.contains_key(&repo.id)
            })
        {
            return Err(Error("incomplete receipt".into()));
        }
        for (repo, version) in &self.versions {
            let git_algorithm = match version.provider {
                Provider::Folder => {
                    if format!("sha256:{}", digest(&serde_json::to_vec(&version.files)?))
                        != version.revision
                    {
                        return Err(Error("folder inventory digest mismatch".into()));
                    }
                    None
                }
                Provider::Git => Some(
                    git_digest(&version.revision)
                        .ok_or_else(|| Error(format!("invalid pinned Git revision for {repo}")))?,
                ),
            };
            for (path, stamp) in &version.files {
                let hash_valid = match git_algorithm {
                    Some(algorithm) => git_digest(&stamp.hash) == Some(algorithm),
                    None => lower_hex(&stamp.hash, 64),
                };
                if !safe(path)
                    || !hash_valid
                    || !m
                        .uses(repo)
                        .any(|(_, binding)| binding.relative(path).is_some())
                {
                    return Err(Error(format!("invalid inventory entry {repo}/{path}")));
                }
            }
        }
        if let Some(pin) = &self.experiment_selection {
            if self.selected.is_some() || self.sample.is_some() {
                return Err(Error(
                    "experiment and document receipt selections are mutually exclusive".into(),
                ));
            }
            pin.validate(&m, self)?;
        }
        if self.sample.is_some() && self.selected.is_none() {
            return Err(Error("receipt sample requires a document".into()));
        }
        if let Some(key) = &self.selected {
            let valid = document_key(key).is_some_and(|(lab, node, repo, path)| {
                lab == m.lab_id
                    && path.ends_with(".md")
                    && self
                        .versions
                        .get(repo)
                        .is_some_and(|v| v.files.contains_key(path))
                    && m.uses(repo).any(|(study, binding)| {
                        study.id == node
                            && binding.role.records()
                            && binding.relative(path).is_some()
                    })
            });
            if !valid {
                return Err(Error(format!("invalid receipt document key: {key}")));
            }
        }
        Ok(())
    }
}

pub(super) fn lower_hex(value: &str, len: usize) -> bool {
    value.len() == len
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
}

fn git_digest(value: &str) -> Option<&str> {
    let (algorithm, hash) = value.split_once(':')?;
    let len = match algorithm {
        "sha1" => 40,
        "sha256" => 64,
        _ => return None,
    };
    lower_hex(hash, len).then_some(algorithm)
}

pub(super) fn document_key(key: &str) -> Option<(&str, &str, &str, &str)> {
    let (lab, key) = key.split_once('/')?;
    let (node, key) = key.split_once('/')?;
    let (repo, path) = key.split_once('/')?;
    Some((lab, node, repo, path))
}

pub(super) fn check_selection(
    r: &Receipt,
    manifest: &Manifest,
    view: &mut Projection,
) -> Result<()> {
    let Some(key) = &r.selected else {
        return Ok(());
    };
    let Some(document) = view.documents.get(key) else {
        if document_key(key).is_some_and(|(_, _, repo, _)| view.unavailable.contains_key(repo)) {
            view.problems.push(format!("selection unavailable: {key}"));
            return Ok(());
        }
        return Err(Error(format!(
            "receipt document not found in captured inputs: {key}"
        )));
    };
    let Some(sample) = &r.sample else {
        return Ok(());
    };
    if let Some(series) = document
        .measurement
        .as_ref()
        .and_then(|m| view.series.get(m))
    {
        return if series.samples.contains_key(sample) {
            Ok(())
        } else {
            Err(Error(format!(
                "receipt sample not found in captured series: {sample}"
            )))
        };
    }
    let measurement_missing = document
        .fields
        .get("measurement")
        .and_then(|key| key.split_once('/'))
        .is_some_and(|(repo, path)| {
            view.unavailable.contains_key(repo)
                && r.versions
                    .get(repo)
                    .is_some_and(|v| v.files.contains_key(path))
                && manifest.uses(repo).any(|(study, binding)| {
                    study.id == document.node
                        && binding.role == Role::Data
                        && binding.relative(path).is_some()
                })
        });
    if measurement_missing {
        view.problems
            .push(format!("sample unavailable: {sample} ({key})"));
        return Ok(());
    }
    Err(Error(format!(
        "receipt sample has no captured measurement: {sample}"
    )))
}
#[derive(Debug, Serialize)]
pub struct Workspace {
    #[serde(skip)]
    pub relationships: relations::RelationshipIndex,
    pub manifest: Manifest,
    pub receipt: Receipt,
    pub view: Projection,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub experiment_selection: Option<ExperimentReplay>,
    #[serde(skip)]
    pub mapping: Mapping,
}
#[derive(Debug, Default, Serialize)]
pub struct Changes {
    pub reasons: BTreeMap<String, Vec<Impact>>,
    pub repositories: Vec<String>,
    #[serde(skip)]
    pub added_sources: BTreeSet<String>,
    #[serde(skip)]
    pub removed_sources: BTreeSet<String>,
    pub files: BTreeMap<String, Vec<String>>,
    pub affected: Vec<String>,
    pub manifest_changed: bool,
}
/// Reasons to inspect a study, never an automatic reassessment of its claims.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Impact {
    BindingsChanged,
    Availability { repo: String, available: bool },
    Input { repo: String, path: String },
}

fn bindings(m: &Manifest) -> BTreeMap<&str, BTreeSet<(&str, Role, &str)>> {
    m.nodes
        .iter()
        .filter(|n| !n.bindings.is_empty())
        .map(|n| {
            (
                n.id.as_str(),
                n.bindings
                    .iter()
                    .map(|b| (b.repo.as_str(), b.role, b.root.as_str()))
                    .collect(),
            )
        })
        .collect()
}
fn changed_files(before: Option<&Version>, after: Option<&Version>) -> Vec<String> {
    let (before, after) = match (before, after) {
        (Some(before), Some(after)) => (before, after),
        (Some(version), None) | (None, Some(version)) => {
            return version.files.keys().cloned().collect()
        }
        (None, None) => return Vec::new(),
    };
    let mut previous = before.files.iter().peekable();
    let mut current = after.files.iter().peekable();
    let mut changed = Vec::new();
    while let (Some((old_path, old_stamp)), Some((new_path, new_stamp))) =
        (previous.peek(), current.peek())
    {
        match old_path.cmp(new_path) {
            std::cmp::Ordering::Less => {
                changed.push((*old_path).clone());
                previous.next();
            }
            std::cmp::Ordering::Equal => {
                if old_stamp != new_stamp {
                    changed.push((*old_path).clone());
                }
                previous.next();
                current.next();
            }
            std::cmp::Ordering::Greater => {
                changed.push((*new_path).clone());
                current.next();
            }
        }
    }
    changed.extend(previous.chain(current).map(|(path, _)| path.clone()));
    changed
}

fn files_under<'a>(paths: &'a [String], root: &str) -> &'a [String] {
    if root == "." {
        return paths;
    }
    let prefix = format!("{root}/");
    let start = paths.partition_point(|path| path.as_str() < prefix.as_str());
    let end = start + paths[start..].partition_point(|path| path.starts_with(&prefix));
    &paths[start..end]
}

impl Workspace {
    pub fn load(raw: String, map: &Mapping) -> Result<Self> {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let receipt = Receipt {
            experiment_selection: None,
            sample: None,
            session: format!(
                "{nanos}-{}-{}",
                std::process::id(),
                SEQ.fetch_add(1, Ordering::Relaxed)
            ),
            importer: IMPORTER.into(),
            manifest_hash: digest(raw.as_bytes()),
            manifest: raw,
            versions: BTreeMap::new(),
            missing: BTreeMap::new(),
            selected: None,
            retained: false,
        };
        Self::build(receipt, map, None)
    }
    pub fn reopen(path: &Path, map: &Mapping) -> Result<Self> {
        Self::reopen_with(path, |_| Ok(map))
    }
    /// Choose mappings from the same validated receipt that will supply the view.
    /// The caller can reject an unexpected replacement before consulting any source.
    pub fn reopen_with<'a>(
        path: &Path,
        choose: impl FnOnce(&Receipt) -> Result<&'a Mapping>,
    ) -> Result<Self> {
        let receipt = Receipt::read(path)?;
        let map = choose(&receipt)?;
        Self::build(receipt, map, Some(path))
    }
    pub(super) fn build(mut r: Receipt, map: &Mapping, replay: Option<&Path>) -> Result<Self> {
        let m = Manifest::parse(&r.manifest)?;
        let mut map = map.clone();
        map.retain(|id, _| m.repositories.iter().any(|r| r.id == *id));
        for local in map.values_mut() {
            if !local.path.as_os_str().is_empty() {
                if let Ok(absolute) = std::path::absolute(&local.path) {
                    local.path = absolute;
                }
            }
        }
        let mut view = Projection::default();
        for repo in &m.repositories {
            let id = &repo.id;
            if let Some(reason) = r.missing.get(id) {
                view.unavailable.insert(id.clone(), reason.clone());
                continue;
            }
            let pin = r.versions.get(id);
            let archived = replay
                .filter(|_| r.retained)
                .zip(pin)
                .filter(|(_, version)| version.provider == Provider::Folder);
            let result = if let Some((path, version)) = archived {
                source::archived(&archive(path), version, &m, id)
                    .map(|view| (version.clone(), view))
            } else {
                map.get(id)
                    .filter(|l| !l.path.as_os_str().is_empty())
                    .ok_or_else(|| Error("unmapped".into()))
                    .and_then(|l| source::read(&m, id, l, pin))
                    .and_then(|(v, out)| {
                        if pin.is_some_and(|p| p != &v) {
                            Err(Error("version mismatch".into()))
                        } else {
                            Ok((v, out))
                        }
                    })
            };
            match result {
                Ok((v, out)) => {
                    view.index(&m, id, out);
                    r.versions.insert(id.clone(), v);
                }
                Err(e) => {
                    if replay.is_none() {
                        r.missing.insert(id.clone(), CAPTURE_UNAVAILABLE.into());
                    }
                    view.unavailable.insert(id.clone(), e.0);
                }
            }
        }
        view.resolve(&m);
        check_selection(&r, &m, &mut view)?;
        let experiment_selection = r
            .experiment_selection
            .as_ref()
            .map(|pin| pin.replay(&view, &r))
            .transpose()?;
        let mut workspace = Self {
            relationships: Default::default(),
            manifest: m,
            receipt: r,
            view,
            experiment_selection,
            mapping: map,
        };
        workspace.relationships = relations::RelationshipIndex::from_workspace(&workspace, [])?;
        Ok(workspace)
    }
    pub fn select(&mut self, key: Option<String>) -> Result<()> {
        if key
            .as_ref()
            .is_some_and(|k| !self.view.documents.contains_key(k))
        {
            return Err(Error("unknown document key".into()));
        }
        if self.receipt.selected != key {
            self.receipt.selected = key;
            self.receipt.sample = None;
        }
        self.receipt.experiment_selection = None;
        self.experiment_selection = None;
        Ok(())
    }
    pub fn changes(&self, old: &Receipt) -> Result<Changes> {
        compare_inventories(
            &self.manifest,
            &self.receipt.manifest_hash,
            &self.receipt.versions,
            &self.receipt.missing,
            old,
        )
    }
}

pub(super) fn compare_inventories(
    m: &Manifest,
    manifest_hash: &str,
    versions: &BTreeMap<String, Version>,
    missing: &BTreeMap<String, String>,
    old: &Receipt,
) -> Result<Changes> {
    let prior = Manifest::parse(&old.manifest)?;
    if prior.lab_id != m.lab_id || prior.solution_id != m.solution_id {
        return Err(Error("different solution identity".into()));
    }
    let repositories: Vec<_> = prior
        .repositories
        .iter()
        .chain(&m.repositories)
        .map(|r| r.id.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .filter(|id| {
            old.versions.get(id) != versions.get(id) || old.missing.get(id) != missing.get(id)
        })
        .collect();
    let mut files: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for id in &repositories {
        let before = old.versions.get(id);
        let after = versions.get(id);
        files.insert(id.clone(), changed_files(before, after));
    }
    let before = bindings(&prior);
    let after = bindings(m);
    let studies: BTreeSet<_> = before.keys().chain(after.keys()).copied().collect();
    let mut evidence: BTreeMap<String, Vec<Impact>> = BTreeMap::new();
    for id in studies {
        let previous = before.get(id);
        let current = after.get(id);
        let mut reasons = BTreeSet::new();
        if previous != current {
            reasons.insert(Impact::BindingsChanged);
        }
        let scopes: BTreeSet<_> = previous
            .into_iter()
            .chain(current)
            .flatten()
            .filter(|(repo, _, _)| files.contains_key(*repo))
            .map(|&(repo, _, root)| (repo, root))
            .collect();
        for (repo, root) in scopes {
            let available = versions.contains_key(repo);
            if old.versions.contains_key(repo) != available {
                reasons.insert(Impact::Availability {
                    repo: repo.into(),
                    available,
                });
                continue;
            }
            for path in files_under(&files[repo], root) {
                reasons.insert(Impact::Input {
                    repo: repo.into(),
                    path: path.clone(),
                });
            }
        }
        if !reasons.is_empty() {
            evidence.insert(id.into(), reasons.into_iter().collect());
        }
    }
    let affected = evidence.keys().cloned().collect();
    let before_sources: BTreeSet<_> = prior.repositories.iter().map(|repo| &repo.id).collect();
    let after_sources: BTreeSet<_> = m.repositories.iter().map(|repo| &repo.id).collect();
    Ok(Changes {
        reasons: evidence,
        files,
        repositories,
        added_sources: after_sources
            .difference(&before_sources)
            .map(|id| (*id).clone())
            .collect(),
        removed_sources: before_sources
            .difference(&after_sources)
            .map(|id| (*id).clone())
            .collect(),
        affected,
        manifest_changed: old.manifest_hash != manifest_hash,
    })
}
