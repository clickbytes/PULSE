//! Files is a projection of captured source inventories, scoped by manifest bindings.
use super::{actions::declared_keys, Node, SolutionView, TreeTarget};
use pulse::solution::{Kind, Node as ManifestNode, Provider, Role};
use std::{
    collections::{BTreeMap, BTreeSet},
    ops::Bound::{Included, Unbounded},
    sync::Arc,
};

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum SourceStatus<'a> {
    Available,
    Unmapped,
    Unavailable(Option<&'a str>),
    UnknownSubroot,
}

pub(super) struct BindingInfo<'a> {
    pub roles: BTreeSet<Role>,
    pub same_root_projects: BTreeSet<&'a str>,
    pub other_root_projects: BTreeSet<&'a str>,
    pub status: SourceStatus<'a>,
}

pub(super) struct FileInfo<'a> {
    pub provider: Provider,
    pub revision: &'a str,
    pub hash: &'a str,
    pub bytes: u64,
    pub status: SourceStatus<'a>,
    pub uses: Vec<FileUse<'a>>,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum FileUse<'a> {
    Document(&'a str),
    ExperimentManifest(&'a str),
    ExperimentDataset(&'a str),
    ExperimentHistory(&'a str),
    DocumentData(&'a str),
}

pub(super) fn build(w: &SolutionView) -> Vec<Node> {
    let nodes: BTreeMap<_, _> = w
        .manifest
        .nodes
        .iter()
        .map(|node| (node.id.as_str(), node))
        .collect();
    let Some(entry) = nodes.get(w.manifest.entry.as_str()) else {
        return Vec::new();
    };
    // The outer group is shown by the lab header. User groups beneath it remain rows.
    let roots: &[String] = if entry.kind == Kind::Group {
        &entry.children
    } else {
        std::slice::from_ref(&entry.id)
    };
    let mut built = BTreeMap::<&str, Arc<Node>>::new();
    let mut pending = roots
        .iter()
        .rev()
        .map(|root| (root.as_str(), false))
        .collect::<Vec<_>>();

    while let Some((id, children_ready)) = pending.pop() {
        if built.contains_key(id) {
            continue;
        }
        let Some(node) = nodes.get(id) else { continue };
        if !children_ready && !node.children.is_empty() {
            pending.push((id, true));
            pending.extend(
                node.children
                    .iter()
                    .rev()
                    .map(|child| (child.as_str(), false)),
            );
            continue;
        }

        let mut row = Node::new(TreeTarget::Study(node.id.clone()), &node.name);
        row.children.extend(
            node.children
                .iter()
                .filter_map(|child| built.get(child.as_str()).cloned()),
        );
        if node.kind == Kind::Research {
            let mut files = BTreeMap::new();
            for (repo, root, mut binding) in project_bindings(w, node) {
                let mut directory = Directory::default();
                let mut listed: Vec<_> = paths_in(w, repo, root).collect();
                listed.sort_by_cached_key(|(path, _)| rank(w, &node.id, repo, path));
                for (path, relative) in listed {
                    let mut children = &mut directory;
                    let name = if let Some((ancestors, name)) = relative.rsplit_once('/') {
                        for component in ancestors.split('/') {
                            children = children.directories.entry(component).or_default();
                        }
                        name
                    } else {
                        relative
                    };
                    let file = files.entry((repo, path)).or_insert_with(|| {
                        Arc::new(Node::new(
                            TreeTarget::File(node.id.clone(), repo.into(), path.into()),
                            name,
                        ))
                    });
                    children.files.push(Arc::clone(file));
                }

                binding.children = directory.into_nodes(id, repo, root);
                row.children.push(Arc::new(binding));
            }
        }
        built.insert(id, Arc::new(row));
    }

    roots
        .iter()
        .filter_map(|root| built.remove(root.as_str()))
        .map(Arc::unwrap_or_clone)
        .collect()
}

#[derive(Default)]
struct Directory<'a> {
    directories: BTreeMap<&'a str, Directory<'a>>,
    files: Vec<Arc<Node>>,
}

impl Directory<'_> {
    fn into_nodes(self, project: &str, repo: &str, parent: &str) -> Vec<Arc<Node>> {
        self.directories
            .into_iter()
            .map(|(name, directory)| {
                let path = if parent == "." {
                    name.to_owned()
                } else {
                    format!("{parent}/{name}")
                };
                let children = directory.into_nodes(project, repo, &path);
                let mut row = Node::new(
                    TreeTarget::Directory(project.into(), repo.into(), path),
                    name,
                );
                row.children = children;
                Arc::new(row)
            })
            .chain(self.files)
            .collect()
    }
}

pub(super) fn bindings(w: &SolutionView, project: &str) -> Vec<Node> {
    study(w, project)
        .into_iter()
        .flat_map(|node| project_bindings(w, node))
        .map(|(_, _, row)| row)
        .collect()
}

fn project_bindings<'a>(
    w: &'a SolutionView,
    study: &'a ManifestNode,
) -> impl Iterator<Item = (&'a str, &'a str, Node)> + 'a {
    study
        .bindings
        .iter()
        .map(|b| (b.repo.as_str(), b.root.as_str()))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .map(move |(repo, root)| {
            let name = folder_name(w, repo);
            let title = if root == "." {
                name.to_owned()
            } else {
                format!("{name}/{root}")
            };
            let mut node = Node::new(
                TreeTarget::Binding(study.id.clone(), repo.into(), root.into()),
                title,
            );
            node.summary = Some(format!("{repo}/{root}"));
            (repo, root, node)
        })
}

/// The name the lab file gives a folder. Where it only repeats the name of a project that uses
/// the folder, its id tells the two apart.
pub(super) fn folder_name<'a>(w: &'a SolutionView, repo: &'a str) -> &'a str {
    let Some(found) = w.manifest.repositories.iter().find(|r| r.id == repo) else {
        return repo;
    };
    let name = found.name.to_lowercase();
    let repeats = w
        .manifest
        .uses(&found.id)
        .into_iter()
        .any(|(node, _)| node.name.to_lowercase() == name);
    if repeats {
        repo
    } else {
        &found.name
    }
}

pub(super) fn binding_info<'a>(
    w: &'a SolutionView,
    project: &str,
    repo: &str,
    root: &str,
) -> Option<BindingInfo<'a>> {
    let repo = w
        .manifest
        .repositories
        .iter()
        .find(|r| r.id == repo)?
        .id
        .as_str();
    let mut roles = BTreeSet::new();
    let mut same_root_projects = BTreeSet::new();
    let mut other_root_projects = BTreeSet::new();
    for (node, binding) in w.manifest.uses(repo) {
        match (node.id == project, binding.root == root) {
            (true, true) => {
                roles.insert(binding.role);
            }
            (false, true) => {
                same_root_projects.insert(node.id.as_str());
            }
            (false, false) => {
                other_root_projects.insert(node.id.as_str());
            }
            (true, false) => {}
        }
    }
    (!roles.is_empty()).then(|| BindingInfo {
        roles,
        same_root_projects,
        other_root_projects,
        status: scope_status(w, repo, root),
    })
}

pub(super) fn directory_status<'a>(
    w: &'a SolutionView,
    project: &str,
    repo: &str,
    path: &str,
) -> Option<SourceStatus<'a>> {
    is_bound(w, project, repo, path).then(|| scope_status(w, repo, path))
}

/// The order of files in a folder: what describes the data, the data, its history, the rest.
fn rank(w: &SolutionView, project: &str, repo: &str, path: &str) -> u8 {
    let of = |usage: &FileUse<'_>| match usage {
        FileUse::ExperimentManifest(_) => 0,
        FileUse::ExperimentDataset(_) => 1,
        FileUse::ExperimentHistory(_) => 2,
        FileUse::Document(_) | FileUse::DocumentData(_) => 3,
    };
    let first = file_uses(w, project, repo, path).iter().map(of).min();
    first.unwrap_or(if unused(w, project, repo, path) { 4 } else { 3 })
}

/// Nothing in the project reads this file.
pub(super) fn unused(w: &SolutionView, project: &str, repo: &str, path: &str) -> bool {
    file_uses(w, project, repo, path).is_empty() && declared_keys(w, project, repo, path).is_empty()
}

/// How many files a bound folder holds, and how many of them the project reads.
pub(super) fn file_counts(
    w: &SolutionView,
    project: &str,
    repo: &str,
    root: &str,
) -> Option<(usize, usize)> {
    w.receipt.versions.get(repo)?;
    let mut counts = (0, 0);
    for (path, _) in paths_in(w, repo, root) {
        counts.0 += 1;
        if !file_uses(w, project, repo, path).is_empty()
            || !declared_keys(w, project, repo, path).is_empty()
        {
            counts.1 += 1;
        }
    }
    Some(counts)
}

/// A disappeared source can still have inventory in the captured revision.
pub(super) fn file_info<'a>(
    w: &'a SolutionView,
    project: &str,
    repo: &str,
    path: &str,
) -> Option<FileInfo<'a>> {
    if !is_bound(w, project, repo, path) {
        return None;
    }
    let version = w.receipt.versions.get(repo)?;
    let stamp = version.files.get(path)?;
    Some(FileInfo {
        provider: version.provider,
        revision: &version.revision,
        hash: &stamp.hash,
        bytes: stamp.bytes,
        status: source_status(w, repo),
        uses: file_uses(w, project, repo, path),
    })
}

fn file_uses<'a>(w: &'a SolutionView, project: &str, repo: &str, path: &str) -> Vec<FileUse<'a>> {
    let mut uses = Vec::new();
    let key = format!("{}/{project}/{repo}/{path}", w.manifest.lab_id);
    if let Some((key, _)) = w.view.documents.get_key_value(&key) {
        uses.push(FileUse::Document(key));
    }
    for experiment in w
        .manifest
        .experiments
        .iter()
        .filter(|e| e.node == project && e.repo == repo)
    {
        if experiment.manifest == path {
            uses.push(FileUse::ExperimentManifest(&experiment.id));
        }
        if experiment.dataset == path {
            uses.push(FileUse::ExperimentDataset(&experiment.id));
        }
        if experiment
            .history
            .as_ref()
            .is_some_and(|history| history.path == path)
        {
            uses.push(FileUse::ExperimentHistory(&experiment.id));
        }
    }
    if let Some(consumers) = w.view.consumers.get(&format!("{repo}/{path}")) {
        uses.extend(consumers.iter().filter_map(|key| {
            w.view
                .documents
                .get(key)
                .filter(|document| document.node == project)
                .map(|_| FileUse::DocumentData(key))
        }));
    }
    uses.sort_unstable();
    uses.dedup();
    uses
}

fn paths_in<'a>(
    w: &'a SolutionView,
    repo: &str,
    root: &str,
) -> impl Iterator<Item = (&'a str, &'a str)> {
    let prefix = if root == "." {
        String::new()
    } else {
        format!("{root}/")
    };
    w.receipt
        .versions
        .get(repo)
        .map(|version| {
            version
                .files
                .range::<str, _>((Included(prefix.as_str()), Unbounded))
                .map_while(move |(path, _)| {
                    path.strip_prefix(&prefix)
                        .map(|relative| (path.as_str(), relative))
                })
        })
        .into_iter()
        .flatten()
}

fn study<'a>(w: &'a SolutionView, project: &str) -> Option<&'a ManifestNode> {
    w.manifest
        .nodes
        .iter()
        .find(|n| n.id == project && n.kind == Kind::Research)
}

fn is_bound(w: &SolutionView, project: &str, repo: &str, path: &str) -> bool {
    study(w, project).is_some_and(|node| {
        node.bindings
            .iter()
            .any(|b| b.repo == repo && b.relative(path).is_some())
    })
}

pub(super) fn scope_status<'a>(w: &'a SolutionView, repo: &str, root: &str) -> SourceStatus<'a> {
    match (source_status(w, repo), root) {
        (SourceStatus::Available, root)
            if root != "." && paths_in(w, repo, root).next().is_none() =>
        {
            SourceStatus::UnknownSubroot
        }
        (status, _) => status,
    }
}

fn source_status<'a>(w: &'a SolutionView, repo: &str) -> SourceStatus<'a> {
    let reason = w
        .view
        .unavailable
        .get(repo)
        .or_else(|| w.receipt.missing.get(repo));
    match reason.map(String::as_str) {
        Some("unmapped")
            if w.mapping
                .get(repo)
                .is_none_or(|m| m.path.as_os_str().is_empty()) =>
        {
            SourceStatus::Unmapped
        }
        Some(reason) => SourceStatus::Unavailable(Some(reason)),
        None if w.receipt.versions.contains_key(repo) => SourceStatus::Available,
        None => SourceStatus::Unavailable(None),
    }
}
