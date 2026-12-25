//! Signals are derived once from the same immutable readout as the rows.
use super::*;
use crate::solution::look::{sign::Sign, Ink};
use files::SourceStatus;
use pulse::solution::experiment::history::HistoryProjection;
use std::collections::{BTreeSet, HashMap};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum Signal {
    Changed,
    Exceedance,
    Unavailable,
}

impl Signal {
    pub fn mark(self) -> (Sign, Ink) {
        match self {
            Self::Changed => (Sign::Changed, Ink::Blue),
            Self::Exceedance => (Sign::Above, Ink::Rose),
            Self::Unavailable => (Sign::Missing, Ink::Amber),
        }
    }

    pub fn label(self, l: Lang) -> &'static str {
        match self {
            Self::Changed => l.t(
                "Changes affect this project",
                "Zmiany dotyczą tego projektu",
            ),
            Self::Exceedance => l.t(
                "Recomputed threshold exceedance",
                "Przeliczone przekroczenie progu",
            ),
            Self::Unavailable => l.t("Source unavailable", "Źródło niedostępne"),
        }
    }
}

#[derive(Clone, Copy)]
struct NodeSignals {
    own: Option<Signal>,
    collapsed: Option<Signal>,
}

// Node addresses belong to this projection only. TreeProjection retains its
// roots, and paginated rows borrow those same shared nodes, including DAG joins.
pub(super) struct Signals(HashMap<usize, NodeSignals>);

impl Signals {
    pub fn new(w: &SolutionView, roots: &[Arc<Node>]) -> Self {
        let unavailable_repositories: BTreeSet<_> = w
            .manifest
            .repositories
            .iter()
            .filter_map(|repo| {
                matches!(
                    files::scope_status(w, &repo.id, "."),
                    SourceStatus::Unavailable(_) | SourceStatus::Unmapped
                )
                .then_some(repo.id.as_str())
            })
            .collect();
        let unavailable_projects: BTreeSet<_> = w
            .manifest
            .nodes
            .iter()
            .filter_map(|node| {
                node.bindings
                    .iter()
                    .any(|binding| unavailable_repositories.contains(binding.repo.as_str()))
                    .then_some(node.id.as_str())
            })
            .collect();
        let mut indexed: HashMap<_, NodeSignals> = HashMap::new();
        let mut stack: Vec<_> = roots.iter().map(|node| (node, false)).collect();
        while let Some((node, ready)) = stack.pop() {
            let key = address(node);
            if indexed.contains_key(&key) {
                continue;
            }
            if !ready && !node.children.is_empty() {
                stack.push((node, true));
                stack.extend(node.children.iter().map(|child| (child, false)));
                continue;
            }
            let own = match &node.target {
                TreeTarget::Study(project) if unavailable_projects.contains(project.as_str()) => {
                    Some(Signal::Unavailable)
                }
                TreeTarget::Binding(_, repo, _)
                | TreeTarget::Directory(_, repo, _)
                | TreeTarget::File(_, repo, _)
                    if unavailable_repositories.contains(repo.as_str()) =>
                {
                    Some(Signal::Unavailable)
                }
                TreeTarget::Experiment(id)
                    if w.view.experiment_problems.contains_key(id)
                        || w.view.experiments.get(id).is_some_and(|experiment| {
                            matches!(
                                experiment.history,
                                Some(HistoryProjection::Unavailable { .. })
                            )
                        }) =>
                {
                    Some(Signal::Unavailable)
                }
                TreeTarget::View(id, name)
                    if w.view
                        .experiments
                        .get(id)
                        .and_then(|experiment| experiment.evaluation.views.get(name))
                        .is_some_and(|view| !view.exceedances.is_empty()) =>
                {
                    Some(Signal::Exceedance)
                }
                _ => None,
            };
            let descendants = node
                .children
                .iter()
                .filter_map(|child| indexed[&address(child)].collapsed)
                .max();
            indexed.insert(
                key,
                NodeSignals {
                    own,
                    collapsed: own.max(descendants),
                },
            );
        }
        Self(indexed)
    }

    pub fn get(&self, node: &Node, open: bool) -> Option<Signal> {
        self.0
            .get(&address(node))
            .and_then(|signals| if open { signals.own } else { signals.collapsed })
    }
}

fn address(node: &Node) -> usize {
    std::ptr::from_ref(node) as usize
}
