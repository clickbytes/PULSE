//! Validated edits to the portable solution draft. Local mappings are separate.
use pulse::{
    git::{Error, Result},
    solution::{
        experiment::{lineage::LineageNote, ExperimentRef},
        Binding, Kind, Manifest, Node, Repository, Role,
    },
};
use std::collections::{BTreeMap, BTreeSet};

mod dashboard;
pub(in crate::solution::authoring) use dashboard::Dashboard;

#[cfg(test)]
mod tests;

pub(super) struct Model {
    manifest: Manifest,
}

impl Model {
    pub(super) fn new(manifest: Manifest) -> Self {
        Self { manifest }
    }

    pub(super) fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    pub(super) fn validate(&self) -> Result<()> {
        self.manifest.validate()
    }

    fn edit(&mut self, apply: impl FnOnce(&mut Manifest) -> Result<()>) -> Result<()> {
        let mut candidate = self.manifest.clone();
        apply(&mut candidate)?;
        candidate.validate()?;
        self.manifest = candidate;
        Ok(())
    }

    pub(super) fn add_repository(&mut self, repository: Repository) -> Result<()> {
        self.edit(|manifest| {
            manifest.repositories.push(repository);
            Ok(())
        })
    }

    pub(super) fn rename_repository(&mut self, id: &str, name: String) -> Result<()> {
        self.edit(|manifest| {
            let repository = manifest
                .repositories
                .iter_mut()
                .find(|repo| repo.id == id)
                .ok_or_else(|| Error(format!("unknown repository {id}")))?;
            repository.name = name;
            Ok(())
        })
    }

    pub(super) fn remove_repository(&mut self, id: &str) -> Result<()> {
        self.edit(|manifest| {
            if manifest.uses(id).next().is_some() {
                return Err(Error(format!("repository {id} still has a study binding")));
            }
            let index = manifest
                .repositories
                .iter()
                .position(|repo| repo.id == id)
                .ok_or_else(|| Error(format!("unknown repository {id}")))?;
            manifest.repositories.remove(index);
            Ok(())
        })
    }

    /// Add to a chosen group, or to the entry group. A single research entry
    /// is wrapped with its existing ID and descendants preserved.
    pub(super) fn add_study(
        &mut self,
        parent: Option<&str>,
        id: String,
        name: String,
        main: Binding,
    ) -> Result<()> {
        self.edit(|manifest| {
            let entry = manifest.entry.clone();
            let parent = match parent {
                Some(parent) => parent.to_owned(),
                None if node_mut(manifest, &entry)?.kind == Kind::Group => entry,
                None => {
                    let group = available_group_id(manifest);
                    group_child(manifest, None, &entry, group.clone(), "Program".into())?;
                    group
                }
            };
            let group = node_mut(manifest, &parent)?;
            if group.kind != Kind::Group {
                return Err(Error("choose a group for the new study".into()));
            }
            group.children.push(id.clone());
            manifest.nodes.push(Node {
                id,
                name,
                kind: Kind::Research,
                children: Vec::new(),
                bindings: vec![main],
            });
            Ok(())
        })
    }

    /// Insert a group on one chosen edge, or wrap the entry. Other edges
    /// referencing the same child keep their original destinations.
    pub(super) fn group_child(
        &mut self,
        parent: Option<&str>,
        child: &str,
        id: String,
        name: String,
    ) -> Result<()> {
        self.edit(|manifest| group_child(manifest, parent, child, id, name))
    }

    pub(super) fn rename_node(&mut self, id: &str, name: String) -> Result<()> {
        self.edit(|manifest| {
            node_mut(manifest, id)?.name = name;
            Ok(())
        })
    }

    pub(super) fn add_binding(&mut self, study: &str, binding: Binding) -> Result<()> {
        self.edit(|manifest| {
            node_mut(manifest, study)?.bindings.push(binding);
            Ok(())
        })
    }

    pub(super) fn replace_binding(
        &mut self,
        study: &str,
        index: usize,
        binding: Binding,
    ) -> Result<()> {
        self.edit(|manifest| {
            let current = node_mut(manifest, study)?
                .bindings
                .get_mut(index)
                .ok_or_else(|| Error("binding row is no longer available".into()))?;
            *current = binding;
            Ok(())
        })
    }

    pub(super) fn remove_binding(&mut self, study: &str, index: usize) -> Result<()> {
        self.edit(|manifest| {
            let bindings = &mut node_mut(manifest, study)?.bindings;
            if index >= bindings.len() {
                return Err(Error("binding row is no longer available".into()));
            }
            bindings.remove(index);
            Ok(())
        })
    }

    pub(super) fn add_experiment(&mut self, mut reference: ExperimentRef) -> Result<()> {
        if reference.history.is_some() {
            return Err(Error(
                "experiment history requires the advanced JSON editor".into(),
            ));
        }
        reference.lineage = authored_notes(reference.lineage);
        self.edit(|manifest| {
            manifest.experiments.push(reference);
            Ok(())
        })
    }

    pub(super) fn edit_experiment_notes(
        &mut self,
        id: &str,
        note: Option<LineageNote>,
    ) -> Result<()> {
        self.edit(|manifest| {
            let experiment = manifest
                .experiments
                .iter_mut()
                .find(|reference| reference.id == id)
                .ok_or_else(|| Error(format!("unknown experiment {id}")))?;
            experiment.lineage = authored_notes(note);
            Ok(())
        })
    }
}

fn authored_notes(note: Option<LineageNote>) -> Option<LineageNote> {
    note.filter(|note| note.question.is_some() || note.protocol.is_some())
}

fn data_bindings<'a>(manifest: &'a Manifest, study: &str) -> impl Iterator<Item = &'a Binding> {
    manifest
        .nodes
        .iter()
        .find(|node| node.id == study && node.kind == Kind::Research)
        .into_iter()
        .flat_map(|node| &node.bindings)
        .filter(|binding| binding.role == Role::Data)
}

pub(super) fn data_repositories<'a>(
    manifest: &'a Manifest,
    study: &str,
) -> BTreeMap<&'a str, Vec<&'a str>> {
    let mut repositories: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for binding in data_bindings(manifest, study) {
        repositories
            .entry(binding.repo.as_str())
            .or_default()
            .push(binding.root.as_str());
    }
    repositories
}

/// Data roots that cover every supplied artifact in one binding.
pub(crate) fn experiment_roots<'a>(
    manifest: &'a Manifest,
    study: &str,
    repo: &str,
    contract: &str,
    dataset: &str,
    history: Option<&str>,
) -> Vec<&'a str> {
    data_bindings(manifest, study)
        .filter(|binding| {
            binding.repo == repo
                && binding.relative(contract).is_some()
                && binding.relative(dataset).is_some()
                && history.is_none_or(|path| binding.relative(path).is_some())
        })
        .map(|binding| binding.root.as_str())
        .collect()
}

fn node_mut<'a>(manifest: &'a mut Manifest, id: &str) -> Result<&'a mut Node> {
    manifest
        .nodes
        .iter_mut()
        .find(|node| node.id == id)
        .ok_or_else(|| Error(format!("unknown node {id}")))
}

fn available_group_id(manifest: &Manifest) -> String {
    let existing: BTreeSet<_> = manifest.nodes.iter().map(|node| node.id.as_str()).collect();
    std::iter::once("program".to_owned())
        .chain((2..).map(|suffix| format!("program-{suffix}")))
        .find(|id| !existing.contains(id.as_str()))
        .expect("finite node list")
}

fn group_child(
    manifest: &mut Manifest,
    parent: Option<&str>,
    child: &str,
    id: String,
    name: String,
) -> Result<()> {
    if let Some(parent) = parent {
        let edge = node_mut(manifest, parent)?
            .children
            .iter_mut()
            .find(|node| node.as_str() == child)
            .ok_or_else(|| Error(format!("{child} is not a child of {parent}")))?;
        edge.clone_from(&id);
    } else {
        if manifest.entry != child {
            return Err(Error(
                "only the current entry can be wrapped without a parent".into(),
            ));
        }
        manifest.entry.clone_from(&id);
    }
    manifest.nodes.push(Node {
        id,
        name,
        kind: Kind::Group,
        children: vec![child.into()],
        bindings: Vec::new(),
    });
    Ok(())
}
