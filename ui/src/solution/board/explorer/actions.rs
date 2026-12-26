use super::*;
use pulse::command::{ExperimentFocus, Location};

#[allow(clippy::large_enum_variant)] // one value per frame; boxing buys nothing
pub(in crate::solution::board) enum Dispatch {
    Navigate(Navigate),
    Page(Page),
    Peek(Page),
    Source(TreeTarget, Page),
    Setup(String),
}

pub(in crate::solution::board) fn dispatch(
    w: &SolutionView,
    target: &TreeTarget,
    action: Action,
) -> Option<Dispatch> {
    match (action, target) {
        (Action::Open, TreeTarget::Study(node)) if study(w, node).is_some() => {
            Some(Dispatch::Navigate(Navigate::Node(node.clone())))
        }
        (Action::Open, TreeTarget::Document(key)) if w.view.documents.contains_key(key) => {
            Some(Dispatch::Navigate(Navigate::Document(key.clone())))
        }
        (Action::Open, _) => open_page(w, target).map(Dispatch::Page),
        (Action::OpenRelated(PageKind::History), TreeTarget::Experiment(id)) => {
            let exp = w.view.experiments.get(id)?;
            exp.history.as_ref()?;
            Some(Dispatch::Page(Page::Workspace(
                PageKind::History,
                Location {
                    node: exp.node.clone(),
                    experiment: Some(ExperimentFocus {
                        id: id.clone(),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
            )))
        }
        (Action::OpenRelated(PageKind::Data), TreeTarget::Experiment(id)) => {
            let exp = w.view.experiments.get(id)?;
            let view = exp
                .evaluation
                .views
                .iter()
                .max_by_key(|(_, v)| v.ids.len())?
                .0;
            Some(Dispatch::Page(Page::Workspace(
                PageKind::Data,
                Location {
                    node: exp.node.clone(),
                    experiment: Some(ExperimentFocus {
                        id: id.clone(),
                        view: view.clone(),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
            )))
        }
        (Action::OpenRelated(PageKind::Data), TreeTarget::Document(key)) => {
            let doc = w.view.documents.get(key)?;
            w.view.series.get(doc.measurement.as_ref()?)?;
            Some(Dispatch::Page(Page::Workspace(
                PageKind::Data,
                Location {
                    node: doc.node.clone(),
                    document: Some(key.clone()),
                    ..Default::default()
                },
            )))
        }
        (Action::Peek, _) => open_page(w, target).map(Dispatch::Peek),
        (Action::Source, _) => {
            let (node, repo, path) = source(w, target)?;
            let file = TreeTarget::File(node.to_owned(), repo.to_owned(), path.to_owned());
            files::file_info(w, node, repo, path)?;
            let location = Location {
                node: node.to_owned(),
                ..Default::default()
            };
            Some(Dispatch::Source(
                file.clone(),
                Page::Explorer(file, location),
            ))
        }
        (Action::Setup, _) => {
            let repo = match target {
                TreeTarget::Binding(_, repo, _)
                | TreeTarget::Directory(_, repo, _)
                | TreeTarget::File(_, repo, _) => repo.as_str(),
                _ => source(w, target)?.1,
            };
            w.manifest
                .repositories
                .iter()
                .any(|entry| entry.id == repo)
                .then(|| Dispatch::Setup(repo.to_owned()))
        }
        (Action::Uses, TreeTarget::File(project, repo, path)) => {
            let file = files::file_info(w, project, repo, path)?;
            (!file.uses.is_empty() || !declared_keys(w, project, repo, path).is_empty()).then(
                || {
                    Dispatch::Page(Page::Explorer(
                        target.clone(),
                        Location {
                            node: project.clone(),
                            ..Default::default()
                        },
                    ))
                },
            )
        }
        (Action::Uses, TreeTarget::Binding(project, repo, root)) => {
            let info = files::binding_info(w, project, repo, root)?;
            if info.same_root_projects.is_empty() && info.other_root_projects.is_empty() {
                return None;
            }
            open_page(w, target).map(Dispatch::Page)
        }
        (Action::Uses, TreeTarget::Study(_) | TreeTarget::Document(_) | TreeTarget::Claim(_)) => {
            let location = super::pages::context(w, &open_page(w, target)?, &Location::default());
            Some(Dispatch::Page(Page::Workspace(PageKind::Graph, location)))
        }
        _ => None,
    }
}

pub(in crate::solution::board) fn open_page(w: &SolutionView, target: &TreeTarget) -> Option<Page> {
    let node: &str = match target {
        TreeTarget::Lab => {
            return Some(Page::Workspace(
                PageKind::Lab,
                Location {
                    node: w.manifest.entry.clone(),
                    ..Default::default()
                },
            ))
        }
        TreeTarget::Study(node) => {
            study(w, node)?;
            return Some(Page::Workspace(
                PageKind::Project,
                Location {
                    node: node.clone(),
                    ..Default::default()
                },
            ));
        }
        TreeTarget::Claim(key) => {
            key.resolve(w)?;
            return Some(Page::Claim(key.clone()));
        }
        TreeTarget::Run(key, run) => {
            run.declared_run(key.resolve(w)?)?;
            return Some(Page::Run(key.clone(), run.clone()));
        }
        TreeTarget::Finding(key, id) => {
            lineage::experiment_runs(key.resolve(w)?).find(|(run, _)| &run.finding == id)?;
            return Some(Page::Finding(key.clone(), id.clone()));
        }
        TreeTarget::Document(key) => return record_page(w, key),
        TreeTarget::View(id, view) => {
            let exp = w.view.experiments.get(id)?;
            exp.evaluation.views.get(view)?;
            return Some(Page::Workspace(
                PageKind::Data,
                Location {
                    node: exp.node.clone(),
                    experiment: Some(ExperimentFocus {
                        id: id.clone(),
                        view: view.clone(),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
            ));
        }
        TreeTarget::Dataset(id) => {
            if let Some(exp) = w.view.experiments.get(id) {
                return Some(Page::Workspace(
                    PageKind::Data,
                    Location {
                        node: exp.node.clone(),
                        experiment: Some(ExperimentFocus {
                            id: id.clone(),
                            ..Default::default()
                        }),
                        ..Default::default()
                    },
                ));
            }
            w.view.series.get(id)?;
            imported_source(w, id).map_or(w.manifest.entry.as_str(), |(node, _, _)| node)
        }
        TreeTarget::DeclaredData(node, key) => {
            declared_location(w, node, key)?;
            node
        }
        TreeTarget::Group(node, _) => {
            study(w, node)?;
            node
        }
        TreeTarget::Question(id) => &question(w, id)?.0.node,
        TreeTarget::Experiment(id) => &experiment_ref(w, id)?.node,
        TreeTarget::Binding(node, repo, root) => {
            files::binding_info(w, node, repo, root)?;
            node
        }
        TreeTarget::Directory(node, repo, path) => {
            files::directory_status(w, node, repo, path)?;
            node
        }
        TreeTarget::File(node, repo, path) => {
            if let Some(key) = document_for_file(w, node, repo, path) {
                return record_page(w, key);
            }
            files::file_info(w, node, repo, path)?;
            node
        }
    };
    Some(Page::Explorer(
        target.clone(),
        Location {
            node: node.to_owned(),
            ..Default::default()
        },
    ))
}

fn record_page(w: &SolutionView, key: &str) -> Option<Page> {
    Some(Page::Workspace(
        PageKind::Record,
        Location {
            node: w.view.documents.get(key)?.node.clone(),
            document: Some(key.to_owned()),
            ..Default::default()
        },
    ))
}

fn document_for_file<'a>(
    w: &'a SolutionView,
    project: &str,
    repo: &str,
    path: &str,
) -> Option<&'a str> {
    let file = files::file_info(w, project, repo, path)?;
    only(file.uses.into_iter().filter_map(|usage| match usage {
        files::FileUse::Document(key) => Some(key),
        _ => None,
    }))
}

pub(super) fn counterpart(w: &SolutionView, target: &TreeTarget) -> Option<TreeTarget> {
    match target {
        TreeTarget::File(project, repo, path) => topic_for_file(w, project, repo, path),
        TreeTarget::Document(_)
        | TreeTarget::Dataset(_)
        | TreeTarget::DeclaredData(..)
        | TreeTarget::Experiment(_) => {
            let (project, repo, path) = source(w, target)?;
            (topic_for_file(w, project, repo, path).as_ref() == Some(target))
                .then(|| TreeTarget::File(project.into(), repo.into(), path.into()))
        }
        _ => None,
    }
}

fn topic_for_file(w: &SolutionView, project: &str, repo: &str, path: &str) -> Option<TreeTarget> {
    let file = files::file_info(w, project, repo, path)?;
    let series = format!("{repo}/{path}");
    let declarations = declared_keys(w, project, repo, path);
    let mut matched = (imported_source(w, &series).map(|(node, _, _)| node) == Some(project))
        .then_some(TreeTarget::Dataset(series));
    for key in declarations {
        if matched.is_some() {
            return None;
        }
        matched = Some(TreeTarget::DeclaredData(project.into(), key.into()));
    }
    for usage in file.uses {
        let candidate = match usage {
            files::FileUse::Document(key) => TreeTarget::Document(key.into()),
            files::FileUse::ExperimentManifest(id) => TreeTarget::Experiment(id.into()),
            files::FileUse::ExperimentDataset(id) if w.view.experiments.contains_key(id) => {
                TreeTarget::Dataset(id.into())
            }
            _ => continue,
        };
        if matched
            .as_ref()
            .is_some_and(|previous| previous != &candidate)
        {
            return None;
        }
        matched = Some(candidate);
    }
    matched
}

fn imported_source<'a>(w: &'a SolutionView, id: &'a str) -> Option<(&'a str, &'a str, &'a str)> {
    w.view.series.get(id)?;
    let (repo, path) = id.split_once('/')?;
    let project = only(w.manifest.nodes.iter().filter(|node| {
        node.kind == Kind::Research
            && node.bindings.iter().any(|binding| {
                binding.role == pulse::solution::Role::Data
                    && binding.repo == repo
                    && binding.relative(path).is_some()
            })
    }))?;
    Some((&project.id, repo, path))
}

pub(super) fn declared_location<'a>(
    w: &SolutionView,
    project: &'a str,
    key: &'a str,
) -> Option<(&'a str, &'a str, &'a str)> {
    let (repo, path) = key.split_once('/')?;
    let node = study(w, project)?;
    w.view.declared_data.get(key)?;
    node.bindings
        .iter()
        .any(|binding| {
            binding.role == pulse::solution::Role::Data
                && binding.repo == repo
                && binding.relative(path).is_some()
        })
        .then_some((project, repo, path))
}

pub(super) fn declared_keys<'a>(
    w: &'a SolutionView,
    project: &str,
    repo: &str,
    path: &str,
) -> Vec<&'a str> {
    let Some(node) = study(w, project) else {
        return Vec::new();
    };
    if !node.bindings.iter().any(|binding| {
        binding.role == pulse::solution::Role::Data
            && binding.repo == repo
            && binding.relative(path).is_some()
    }) {
        return Vec::new();
    }
    let prefix = format!("{repo}/");
    w.view
        .declared_data
        .range(prefix.clone()..)
        .map_while(|(key, data)| {
            key.strip_prefix(&prefix)
                .map(|name| (key.as_str(), name, data))
        })
        .filter_map(|(key, name, data)| {
            (name == path || data.descriptor_path == path).then_some(key)
        })
        .collect()
}

fn only<T>(mut values: impl Iterator<Item = T>) -> Option<T> {
    let head = values.next()?;
    values.next().is_none().then_some(head)
}

pub(super) fn study<'a>(w: &'a SolutionView, id: &str) -> Option<&'a pulse::solution::Node> {
    w.manifest.nodes.iter().find(|node| node.id == id)
}

pub(super) fn experiment_ref<'a>(
    w: &'a SolutionView,
    id: &str,
) -> Option<&'a experiment::ExperimentRef> {
    w.manifest.experiments.iter().find(|exp| exp.id == id)
}

pub(super) fn question<'a>(
    w: &'a SolutionView,
    id: &str,
) -> Option<(
    &'a experiment::ExperimentRef,
    &'a experiment::lineage::AuthoredQuestion,
)> {
    let exp = experiment_ref(w, id)?;
    Some((exp, exp.lineage.as_ref()?.question.as_ref()?))
}

pub(in crate::solution::board) fn source<'a>(
    w: &'a SolutionView,
    target: &'a TreeTarget,
) -> Option<(&'a str, &'a str, &'a str)> {
    match target {
        TreeTarget::Document(key) => {
            let doc = w.view.documents.get(key)?;
            Some((&doc.node, &doc.repo, &doc.path))
        }
        TreeTarget::Claim(key) => {
            let exp = key.resolve(w)?;
            Some((&exp.node, &exp.repo, &exp.manifest.path))
        }
        TreeTarget::Question(id) | TreeTarget::Experiment(id) => {
            let exp = experiment_ref(w, id)?;
            Some((&exp.node, &exp.repo, &exp.manifest))
        }
        TreeTarget::Run(key, run) => {
            let exp = key.resolve(w)?;
            let (record, _) = run.declared_run(exp)?;
            Some((&exp.node, &exp.repo, &record.provenance.history.path))
        }
        TreeTarget::Finding(key, id) => {
            let exp = key.resolve(w)?;
            let (_, run) = lineage::experiment_runs(exp).find(|(run, _)| &run.finding == id)?;
            let (record, _) = run.declared_run(exp)?;
            Some((&exp.node, &exp.repo, &record.provenance.history.path))
        }
        TreeTarget::View(id, _) | TreeTarget::Dataset(id) => {
            if let Some(exp) = w.view.experiments.get(id) {
                return Some((&exp.node, &exp.repo, &exp.dataset.path));
            }
            imported_source(w, id)
        }
        TreeTarget::DeclaredData(node, key) => declared_location(w, node, key),
        TreeTarget::File(node, repo, path) => Some((node, repo, path)),
        _ => None,
    }
}

pub(in crate::solution::board) fn active_target(
    w: &SolutionView,
    page: Option<&Page>,
    current: &Location,
) -> TreeTarget {
    let location = match page {
        Some(Page::Explorer(target, _)) => return target.clone(),
        Some(Page::Claim(key) | Page::ClaimCompare(key) | Page::ClaimImpact(key)) => {
            return TreeTarget::Claim(key.clone())
        }
        Some(Page::Review(key)) => return TreeTarget::Study(key.node.clone()),
        Some(Page::Run(key, run)) => return TreeTarget::Run(key.clone(), run.clone()),
        Some(Page::Finding(key, id)) => return TreeTarget::Finding(key.clone(), id.clone()),
        Some(Page::Workspace(PageKind::Lab, _)) => return TreeTarget::Lab,
        Some(Page::Workspace(PageKind::History, loc)) if loc.experiment.is_some() => {
            let focus = loc.experiment.as_ref().expect("experiment cursor");
            // The page is the history of the experiment's claim, so the claim's row is chosen.
            return w.view.experiments.get(&focus.id).map_or_else(
                || TreeTarget::Experiment(focus.id.clone()),
                |exp| TreeTarget::Claim(ClaimKey::new(exp)),
            );
        }
        Some(Page::Workspace(PageKind::Graph, loc)) if loc.experiment.is_some() => {
            let focus = loc.experiment.as_ref().expect("experiment cursor");
            if let Some(exp) = w.view.experiments.get(&focus.id) {
                return TreeTarget::Claim(ClaimKey::new(exp));
            }
            loc
        }
        Some(Page::Workspace(PageKind::Data, loc)) if loc.document.is_some() => {
            if let Some(series) = loc
                .document
                .as_ref()
                .and_then(|key| w.view.documents.get(key))
                .and_then(|doc| doc.measurement.as_ref())
            {
                return TreeTarget::Dataset(series.clone());
            }
            loc
        }
        Some(Page::Workspace(_, loc) | Page::Sample(loc, _)) => loc,
        None => current,
    };
    if let Some(focus) = &location.experiment {
        if focus.view.is_empty() {
            return TreeTarget::Dataset(focus.id.clone());
        }
        return TreeTarget::View(focus.id.clone(), focus.view.clone());
    }
    if let Some(doc) = &location.document {
        return TreeTarget::Document(doc.clone());
    }
    if location.node == w.manifest.entry
        && study(w, &location.node).is_some_and(|node| node.kind == Kind::Group)
    {
        return TreeTarget::Lab;
    }
    TreeTarget::Study(location.node.clone())
}

pub(in crate::solution::board) fn lost_pin(
    old: &SolutionView,
    new: &SolutionView,
    target: &TreeTarget,
) -> bool {
    match target {
        TreeTarget::Claim(key) => key.resolve(old).is_some() && key.resolve(new).is_none(),
        TreeTarget::Run(key, run) => {
            key.resolve(old)
                .and_then(|exp| run.declared_run(exp))
                .is_some()
                && key
                    .resolve(new)
                    .and_then(|exp| run.declared_run(exp))
                    .is_none()
        }
        TreeTarget::Finding(key, id) => {
            let history_pin = |w: &SolutionView| {
                lineage::experiment_runs(key.resolve(w)?)
                    .find(|(run, _)| &run.finding == id)
                    .map(|(_, pin)| pin)
            };
            history_pin(old).is_some_and(|pin| Some(pin) != history_pin(new))
        }
        TreeTarget::Document(_)
        | TreeTarget::Dataset(_)
        | TreeTarget::DeclaredData(..)
        | TreeTarget::View(..)
        | TreeTarget::File(..) => {
            let Some((_, repo, path)) = source(old, target) else {
                return false;
            };
            let Some(old_version) = old.receipt.versions.get(repo) else {
                return false;
            };
            let Some(stamp) = old_version.files.get(path) else {
                return false;
            };
            source(new, target) != source(old, target)
                || !new.receipt.versions.get(repo).is_some_and(|version| {
                    version.provider == old_version.provider
                        && version.revision == old_version.revision
                        && version.files.get(path) == Some(stamp)
                })
        }
        _ => false,
    }
}
