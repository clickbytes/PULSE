//! Read-only context for exact active editorial links in one mounted Inbox.
use super::*;
use crate::{solution::experiment::Experiment, verification::FrozenInput};

#[derive(Clone, Copy, Debug)]
pub enum EditorialSelection<'a> {
    Document(&'a str),
    Experiment(&'a str),
    Sample(&'a FrozenSample),
}

#[derive(Debug)]
pub(super) struct Context {
    session: String,
    manifest_hash: String,
    unavailable: Vec<String>,
    cut: Option<(u64, u64, usize)>,
}

impl Context {
    pub(super) fn capture(workspace: &Workspace, snapshot: &InboxSnapshot) -> Self {
        Self {
            session: workspace.receipt.session.clone(),
            manifest_hash: workspace.receipt.manifest_hash.clone(),
            unavailable: workspace.view.unavailable.keys().cloned().collect(),
            cut: cut(snapshot),
        }
    }

    fn matches(&self, workspace: &Workspace, snapshot: &InboxSnapshot) -> bool {
        self.session == workspace.receipt.session
            && self.manifest_hash == workspace.receipt.manifest_hash
            && self
                .unavailable
                .iter()
                .eq(workspace.view.unavailable.keys())
            && self.cut == cut(snapshot)
    }
}

fn cut(snapshot: &InboxSnapshot) -> Option<(u64, u64, usize)> {
    let editorial = snapshot.editorial.as_ref()?;
    Some((
        editorial.through,
        editorial.recorded_through,
        editorial.active.len(),
    ))
}

impl Inbox {
    /// Return the exact active row keys in editorial recording order.
    /// The caller supplies the same validated snapshot and workspace used to project the Inbox.
    pub fn editorial_for(
        &self,
        snapshot: &InboxSnapshot,
        workspace: &Workspace,
        selector: EditorialSelection<'_>,
    ) -> Result<Vec<InboxKey>> {
        let stale =
            || Error("editorial context requires the mounted Inbox snapshot and workspace".into());
        if self.store_id != snapshot.store_id
            || self.scope != snapshot.scope
            || self.scope != EditorialScope::from_workspace(workspace)
            || !self.editorial_context.matches(workspace, snapshot)
        {
            return Err(stale());
        }
        let editorial = snapshot
            .editorial
            .as_ref()
            .ok_or_else(|| Error("editorial context unavailable in this Inbox snapshot".into()))?;
        if editorial.store_id != snapshot.store_id || editorial.scope != snapshot.scope {
            return Err(stale());
        }
        let selection = Selection::resolve(workspace, selector)?;
        let mut keys = Vec::new();
        for link in &editorial.active {
            if !selection.matches(link) {
                continue;
            }
            let key = InboxKey::Editorial(link.link.clone());
            let row = self.row(&key).ok_or_else(stale)?;
            if row.source != SourceAvailability::Exact {
                continue;
            }
            if let Selection::Sample(sample) = selection {
                let task_key = InboxKey::Check(link.finding.task.clone());
                let Some(&(_, _, RecordIndex::Check(index))) = self.index.get(&task_key) else {
                    return Err(stale());
                };
                let task = snapshot
                    .tasks
                    .get(index)
                    .filter(|task| {
                        task.id == link.finding.task
                            && task.target.hash() == link.finding.input_hash
                    })
                    .ok_or_else(stale)?;
                if task.target != *sample {
                    continue;
                }
            }
            if !matches!(self.record(snapshot, &key), Some(InboxRecord::Editorial(current)) if std::ptr::eq(current, link))
            {
                return Err(stale());
            }
            keys.push(key);
        }
        Ok(keys)
    }
}

enum Selection<'a> {
    Document {
        key: &'a str,
        source: FrozenInput,
    },
    Experiment {
        experiment: &'a Experiment,
        source: FrozenInput,
    },
    Sample(&'a FrozenSample),
}

impl<'a> Selection<'a> {
    fn resolve(workspace: &'a Workspace, selector: EditorialSelection<'a>) -> Result<Self> {
        match selector {
            EditorialSelection::Document(key) => {
                let doc = workspace
                    .view
                    .documents
                    .get(key)
                    .filter(|doc| doc.kind == "claims")
                    .ok_or_else(|| Error("unknown or unavailable exact claim document".into()))?;
                Ok(Self::Document {
                    key,
                    source: source(workspace, &doc.repo, &doc.path)?,
                })
            }
            EditorialSelection::Experiment(id) => {
                let experiment = workspace
                    .view
                    .experiments
                    .get(id)
                    .ok_or_else(|| Error("unknown or unavailable exact experiment".into()))?;
                let source = source(workspace, &experiment.repo, &experiment.manifest.path)?;
                Ok(Self::Experiment { experiment, source })
            }
            EditorialSelection::Sample(sample) => {
                if !sample.matches_workspace(workspace) {
                    return Err(Error("sample does not match the mounted inputs".into()));
                }
                Ok(Self::Sample(sample))
            }
        }
    }

    fn matches(&self, link: &EditorialLink) -> bool {
        match (self, &link.claim) {
            (
                Self::Document { key, source },
                EditorialClaim::Document {
                    key: linked,
                    source: pin,
                    ..
                },
            ) => key == linked && source == pin,
            (
                Self::Experiment {
                    experiment: current,
                    source,
                },
                EditorialClaim::Experiment {
                    experiment,
                    node,
                    bundle_lab,
                    bundle_project,
                    claim,
                    source: pin,
                    ..
                },
            ) => {
                current.id == *experiment
                    && current.node == *node
                    && current.evaluation.scope.lab == *bundle_lab
                    && current.evaluation.scope.project == *bundle_project
                    && current.evaluation.claim.alias == claim.alias
                    && current.evaluation.claim.revision == claim.revision
                    && source == pin
            }
            (Self::Sample(sample), _) => sample.hash() == link.finding.input_hash,
            _ => false,
        }
    }
}

fn source(workspace: &Workspace, repo: &str, path: &str) -> Result<FrozenInput> {
    let unavailable = || Error("exact claim source unavailable".into());
    if workspace.view.unavailable.contains_key(repo) {
        return Err(unavailable());
    }
    let version = workspace
        .receipt
        .versions
        .get(repo)
        .ok_or_else(unavailable)?;
    let stamp = version.files.get(path).ok_or_else(unavailable)?;
    Ok(FrozenInput {
        repository: repo.into(),
        path: path.into(),
        revision: version.revision.clone(),
        hash: stamp.hash.clone(),
        bytes: stamp.bytes,
    })
}
