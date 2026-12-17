use super::*;
use source::{digest, Version};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const IMPORTER: &str = "research-boilerplate/1+pulse/1";
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Receipt {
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
fn archive(path: &Path) -> PathBuf {
    let mut p = path.as_os_str().to_owned();
    p.push(".files");
    p.into()
}
impl Receipt {
    pub fn read(path: &Path) -> Result<Self> {
        let r: Self = serde_json::from_slice(&fs::read(path)?)?;
        if r.importer != IMPORTER || digest(r.manifest.as_bytes()) != r.manifest_hash {
            return Err(Error("unsupported importer or changed manifest".into()));
        }
        let m = Manifest::parse(&r.manifest)?;
        if m.repositories.len() != r.versions.len() + r.missing.len()
            || m.repositories
                .iter()
                .any(|repo| r.versions.contains_key(&repo.id) == r.missing.contains_key(&repo.id))
        {
            return Err(Error("incomplete receipt".into()));
        }
        for v in r.versions.values() {
            if v.provider == Provider::Folder
                && format!("sha256:{}", digest(&serde_json::to_vec(&v.files)?)) != v.revision
            {
                return Err(Error("folder inventory digest mismatch".into()));
            }
        }
        Ok(r)
    }
}
#[derive(Debug, Serialize)]
pub struct Workspace {
    pub manifest: Manifest,
    pub receipt: Receipt,
    pub view: Projection,
    #[serde(skip)]
    pub mapping: Mapping,
}
#[derive(Debug, Serialize)]
pub struct Changes {
    pub reasons: BTreeMap<String, Vec<Impact>>,
    pub repositories: Vec<String>,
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
impl Workspace {
    pub fn load(raw: String, map: &Mapping) -> Result<Self> {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let receipt = Receipt {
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
        Self::build(Receipt::read(path)?, map, Some(path))
    }
    fn build(mut r: Receipt, map: &Mapping, replay: Option<&Path>) -> Result<Self> {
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
            let result = map
                .get(id)
                .filter(|l| !l.path.as_os_str().is_empty())
                .ok_or_else(|| Error("unmapped".into()))
                .and_then(|l| source::read(&m, id, l, pin, None))
                .and_then(|(v, out)| {
                    if pin.is_some_and(|p| p != &v) {
                        Err(Error("version mismatch".into()))
                    } else {
                        Ok((v, out))
                    }
                })
                .or_else(|e| {
                    if let (Some(path), Some(v)) = (replay, pin) {
                        if r.retained && v.provider == Provider::Folder {
                            return source::archived(&archive(path), v).map(|o| (v.clone(), o));
                        }
                    }
                    Err(e)
                });
            match result {
                Ok((v, out)) => {
                    view.index(&m, id, out);
                    r.versions.insert(id.clone(), v);
                }
                Err(e) => {
                    if replay.is_none() {
                        r.missing
                            .insert(id.clone(), "unavailable at capture".into());
                    }
                    view.unavailable.insert(id.clone(), e.0);
                }
            }
        }
        view.resolve(&m);
        if let Some(k) = &r.selected {
            if !view.documents.contains_key(k) {
                view.problems.push(format!("selection unavailable: {k}"))
            }
        }
        Ok(Self {
            manifest: m,
            receipt: r,
            view,
            mapping: map,
        })
    }
    pub fn select(&mut self, key: Option<String>) -> Result<()> {
        if key
            .as_ref()
            .is_some_and(|k| !self.view.documents.contains_key(k))
        {
            return Err(Error("unknown document key".into()));
        }
        self.receipt.selected = key;
        Ok(())
    }
    pub fn save(&self, path: &Path, keep: bool) -> Result<()> {
        self.save_selection(
            path,
            keep,
            self.receipt.selected.clone(),
            self.receipt.sample.clone(),
        )
    }
    pub fn save_selection(
        &self,
        path: &Path,
        keep: bool,
        key: Option<String>,
        sample: Option<String>,
    ) -> Result<()> {
        let mut r = self.receipt.clone();
        if let Some(k) = &key {
            let doc = self
                .view
                .documents
                .get(k)
                .ok_or_else(|| Error("document unavailable".into()))?;
            if let Some(id) = &sample {
                if !doc
                    .measurement
                    .as_ref()
                    .and_then(|m| self.view.series.get(m))
                    .is_some_and(|s| s.samples.contains_key(id))
                {
                    return Err(Error("sample unavailable".into()));
                }
            }
        } else if sample.is_some() {
            return Err(Error("sample requires document".into()));
        }
        r.selected = key;
        r.sample = sample;
        r.retained = keep;
        if path.try_exists()? {
            return Err(Error("choose a new snapshot file".into()));
        }
        let parent = std::path::absolute(path)?
            .parent()
            .ok_or_else(|| Error("snapshot needs a file name".into()))?
            .canonicalize()?;
        for (id, local) in &self.mapping {
            if r.versions.contains_key(id)
                && local
                    .path
                    .canonicalize()
                    .is_ok_and(|base| parent.starts_with(base))
            {
                return Err(Error("save outside source folders".into()));
            }
        }
        if keep {
            let dir = archive(path);
            for (id, v) in &r.versions {
                if v.provider == Provider::Folder {
                    let local = self
                        .mapping
                        .get(id)
                        .ok_or_else(|| Error(format!("map {id} before copying")))?;
                    if source::read(&self.manifest, id, local, Some(v), None)?.0 != *v {
                        return Err(Error(format!("{id} changed before copy")));
                    }
                }
            }
            fs::create_dir(&dir)?;
            for (id, v) in &r.versions {
                if v.provider == Provider::Folder
                    && source::read(&self.manifest, id, &self.mapping[id], Some(v), Some(&dir))?.0
                        != *v
                {
                    return Err(Error(format!("{id} changed before copy")));
                }
            }
        }
        create(path, &serde_json::to_vec_pretty(&r)?)
    }
    pub fn changes(&self, old: &Receipt) -> Result<Changes> {
        let prior = Manifest::parse(&old.manifest)?;
        let m = &self.manifest;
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
                old.versions.get(id) != self.receipt.versions.get(id)
                    || old.missing.get(id) != self.receipt.missing.get(id)
            })
            .collect();
        let mut files: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for id in &repositories {
            let before = old.versions.get(id);
            let after = self.receipt.versions.get(id);
            let paths: BTreeSet<_> = before
                .into_iter()
                .chain(after)
                .flat_map(|v| v.files.keys())
                .collect();
            let changed = paths
                .into_iter()
                .filter(|p| {
                    before.and_then(|v| v.files.get(*p)) != after.and_then(|v| v.files.get(*p))
                })
                .cloned()
                .collect();
            files.insert(id.clone(), changed);
        }
        let before = bindings(&prior);
        let after = bindings(m);
        let mut evidence: BTreeMap<String, BTreeSet<Impact>> = BTreeMap::new();
        for node in prior.nodes.iter().chain(&m.nodes) {
            let id = node.id.as_str();
            let reasons = evidence.entry(node.id.clone()).or_default();
            if before.get(id) != after.get(id) {
                reasons.insert(Impact::BindingsChanged);
            }
            for binding in &node.bindings {
                let repo = &binding.repo;
                let Some(paths) = files.get(repo) else {
                    continue;
                };
                let available = self.receipt.versions.contains_key(repo);
                if old.versions.contains_key(repo) != available {
                    reasons.insert(Impact::Availability {
                        repo: repo.clone(),
                        available,
                    });
                    continue;
                }
                for path in paths.iter().filter(|p| binding.relative(p).is_some()) {
                    reasons.insert(Impact::Input {
                        repo: repo.clone(),
                        path: path.clone(),
                    });
                }
            }
        }
        let reasons: BTreeMap<_, _> = evidence
            .into_iter()
            .filter(|(_, r)| !r.is_empty())
            .map(|(id, r)| (id, r.into_iter().collect()))
            .collect();
        let affected = reasons.keys().cloned().collect();
        Ok(Changes {
            reasons,
            files,
            repositories,
            affected,
            manifest_changed: old.manifest_hash != self.receipt.manifest_hash,
        })
    }
}
