//! Exact source inventories without Markdown, series, experiment, or graph projection.
use super::{
    digest,
    snapshot::{compare_inventories, CAPTURE_UNAVAILABLE},
    source, Changes, Error, Manifest, Mapping, Receipt, Result, Workspace,
};
use std::collections::BTreeMap;

pub use source::{Stamp, Version};

/// A point-in-time comparison input. Source content previews remain unchecked.
#[derive(Debug)]
pub struct Inventory {
    pub manifest: Manifest,
    pub versions: BTreeMap<String, Version>,
    pub missing: BTreeMap<String, String>,
    pub problems: Vec<String>,
    manifest_hash: String,
}

impl Inventory {
    pub fn load(raw: String, map: &Mapping) -> Result<Self> {
        let manifest = Manifest::parse(&raw)?;
        let manifest_hash = digest(raw.as_bytes());
        let mut current = Self {
            manifest,
            manifest_hash,
            versions: BTreeMap::new(),
            missing: BTreeMap::new(),
            problems: Vec::new(),
        };
        for repository in &current.manifest.repositories {
            let id = &repository.id;
            let result = map
                .get(id)
                .filter(|local| !local.path.as_os_str().is_empty())
                .ok_or_else(|| Error("unmapped".into()))
                .and_then(|local| source::inventory(&current.manifest, id, local));
            match result {
                Ok((version, problems)) => {
                    current.versions.insert(id.clone(), version);
                    current.problems.extend(
                        problems
                            .into_iter()
                            .map(|problem| format!("{id}: {problem}")),
                    );
                }
                Err(error) => {
                    current
                        .missing
                        .insert(id.clone(), CAPTURE_UNAVAILABLE.into());
                    current.problems.push(format!("{id}: {error}"));
                }
            }
        }
        Ok(current)
    }

    pub fn manifest_hash(&self) -> &str {
        &self.manifest_hash
    }

    pub fn changes(&self, old: &Receipt) -> Result<Changes> {
        old.validate()?;
        compare_inventories(
            &self.manifest,
            &self.manifest_hash,
            &self.versions,
            &self.missing,
            old,
        )
    }

    /// Compare a later fully loaded workspace to this result. A receipt session
    /// identifier is independent of its captured inputs.
    pub fn matches(&self, live: &Workspace) -> bool {
        self.manifest_hash == live.receipt.manifest_hash
            && self.versions == live.receipt.versions
            && self.missing == live.receipt.missing
            && self.missing.keys().eq(live.view.unavailable.keys())
    }
}
