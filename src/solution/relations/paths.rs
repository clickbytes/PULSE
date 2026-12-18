//! Bounded breadth-first traversal of revision-qualified relationship edges.
use super::{Direction, Endpoint, EvidenceRole, RelationKind, Relationship, RelationshipIndex};
use crate::git::{Error, Result};
use serde::Serialize;
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PathDirection {
    Outgoing,
    Incoming,
    Both,
}

impl PathDirection {
    fn allows(self, direction: Direction) -> bool {
        matches!(
            (self, direction),
            (Self::Both, _)
                | (Self::Outgoing, Direction::Outgoing)
                | (Self::Incoming, Direction::Incoming)
        )
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct PathOptions {
    pub direction: PathDirection,
    pub kinds: BTreeSet<RelationKind>,
    pub max_nodes: usize,
    pub max_edges: usize,
    pub max_depth: usize,
}

impl Default for PathOptions {
    fn default() -> Self {
        Self {
            direction: PathDirection::Outgoing,
            kinds: BTreeSet::from([
                RelationKind::Mention,
                RelationKind::MeasurementLineage,
                RelationKind::Evidence(EvidenceRole::Supports),
                RelationKind::Evidence(EvidenceRole::Challenges),
                RelationKind::Evidence(EvidenceRole::Inconclusive),
                RelationKind::Evidence(EvidenceRole::OutsideScope),
            ]),
            max_nodes: 512,
            max_edges: 4_096,
            max_depth: 12,
        }
    }
}

impl PathOptions {
    pub const MAX_NODES: usize = 10_000;
    pub const MAX_EDGES: usize = 50_000;
    pub const MAX_DEPTH: usize = 128;

    fn validate(&self) -> Result<()> {
        if !(1..=Self::MAX_NODES).contains(&self.max_nodes)
            || self.max_edges > Self::MAX_EDGES
            || self.max_depth > Self::MAX_DEPTH
        {
            return Err(Error(format!(
                "path budgets require 1–{} nodes, 0–{} edges and 0–{} depth",
                Self::MAX_NODES,
                Self::MAX_EDGES,
                Self::MAX_DEPTH
            )));
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PathOutcome {
    Found,
    NoPath,
    Limited,
    Cancelled,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PathLimit {
    Nodes,
    Edges,
    Depth,
}

#[derive(Debug, Default, Eq, PartialEq, Serialize)]
pub struct PathStats {
    pub discovered: usize,
    /// Neighborhoods whose category counts were read, including at a depth limit.
    pub expanded: usize,
    pub examined: usize,
    /// Rows hidden by direction or kind among the neighborhoods counted.
    pub known_filtered: usize,
    /// Eligible rows counted but not examined. This excludes unseen neighborhoods.
    pub known_unexamined: usize,
}

#[derive(Debug, Serialize)]
pub struct PathStep {
    /// Direction of travel relative to the relationship's stored source and target.
    pub direction: Direction,
    pub edge: Relationship,
}

#[derive(Debug, Serialize)]
pub struct PathReport {
    pub from: Endpoint,
    pub to: Endpoint,
    pub options: PathOptions,
    pub outcome: PathOutcome,
    pub steps: Vec<PathStep>,
    pub limits: BTreeSet<PathLimit>,
    pub stats: PathStats,
}

struct Visit<'a> {
    depth: usize,
    via: Option<(&'a Endpoint, Direction, Cow<'a, Relationship>)>,
}

impl RelationshipIndex {
    /// Finds a shortest permitted path. Equal-length alternatives follow the
    /// existing category order and, within a category, the neighborhood row order.
    pub fn find_path(
        &self,
        from: &Endpoint,
        to: &Endpoint,
        options: &PathOptions,
        mut cancelled: impl FnMut() -> bool,
    ) -> Result<PathReport> {
        options.validate()?;
        let endpoint = |requested: &Endpoint| {
            self.adjacency
                .get_key_value(requested)
                .map(|(key, _)| key)
                .ok_or_else(|| {
                    Error(format!(
                        "unknown relationship endpoint {} at {}",
                        requested.key, requested.revision
                    ))
                })
        };
        let from = endpoint(from)?;
        let to = endpoint(to)?;
        let mut stats = PathStats {
            discovered: 1,
            ..PathStats::default()
        };
        let mut limits = BTreeSet::new();
        let mut visited = BTreeMap::from([(
            from,
            Visit {
                depth: 0,
                via: None,
            },
        )]);
        let mut queue = VecDeque::from([from]);
        let outcome = 'search: loop {
            if cancelled() {
                break PathOutcome::Cancelled;
            }
            let Some(current) = queue.pop_front() else {
                break if limits.is_empty() {
                    PathOutcome::NoPath
                } else {
                    PathOutcome::Limited
                };
            };
            if current == to {
                break PathOutcome::Found;
            }

            let depth = visited[current].depth;
            let sets = &self.adjacency[current];
            let allows = |category: &super::Category| {
                options.direction.allows(category.direction)
                    && options.kinds.contains(&category.kind)
            };
            let mut matching = 0;
            for (category, rows) in sets {
                if allows(category) {
                    matching += rows.total;
                } else {
                    stats.known_filtered += rows.total;
                }
            }
            stats.expanded += 1;
            stats.known_unexamined += matching;
            if depth == options.max_depth {
                if matching > 0 {
                    limits.insert(PathLimit::Depth);
                }
                continue;
            }

            for (category, set) in sets.iter().filter(|(category, _)| allows(category)) {
                let mut offset = 0;
                while offset < set.total {
                    if cancelled() {
                        break 'search PathOutcome::Cancelled;
                    }
                    let remaining = options.max_edges - stats.examined;
                    if remaining == 0 {
                        limits.insert(PathLimit::Edges);
                        break 'search PathOutcome::Limited;
                    }
                    let page = self.rows(
                        current,
                        set,
                        category.direction,
                        offset,
                        remaining.min(Self::MAX_ROWS_PER_CATEGORY),
                    );
                    offset += page.len();
                    for row in page {
                        if cancelled() {
                            break 'search PathOutcome::Cancelled;
                        }
                        stats.examined += 1;
                        stats.known_unexamined -= 1;
                        let other = match category.direction {
                            Direction::Outgoing => &row.target,
                            Direction::Incoming => &row.source,
                        };
                        let other = endpoint(other)?;
                        if visited.contains_key(other) {
                            continue;
                        }
                        if stats.discovered == options.max_nodes {
                            limits.insert(PathLimit::Nodes);
                            break 'search PathOutcome::Limited;
                        }
                        visited.insert(
                            other,
                            Visit {
                                depth: depth + 1,
                                via: Some((current, category.direction, row)),
                            },
                        );
                        stats.discovered += 1;
                        if other == to {
                            break 'search PathOutcome::Found;
                        }
                        queue.push_back(other);
                    }
                }
            }
        };
        let mut steps = Vec::new();
        if outcome == PathOutcome::Found {
            let mut cursor = to;
            while let Some(Visit {
                via: Some((previous, direction, edge)),
                ..
            }) = visited.remove(cursor)
            {
                steps.push(PathStep {
                    direction,
                    edge: edge.into_owned(),
                });
                cursor = previous;
            }
            steps.reverse();
        }
        Ok(PathReport {
            from: from.clone(),
            to: to.clone(),
            options: options.clone(),
            outcome,
            steps,
            limits,
            stats,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solution::relations::{AmbiguousBucket, EntityKind};

    #[test]
    fn lazy_fifty_thousand_candidate_rows_respect_filters_budgets_and_cancellation() {
        let endpoint = |key| Endpoint {
            kind: EntityKind::Document,
            key,
            revision: "fixed".into(),
        };
        let from = endpoint("referrer".into());
        let targets: Vec<_> = (0..50_000)
            .map(|i| endpoint(format!("candidate-{i:05}")))
            .collect();
        let first = targets[0].clone();
        let last = targets[49_999].clone();
        let mut index = RelationshipIndex::new(
            std::iter::once(from.clone()).chain(targets.iter().cloned()),
            [],
        )
        .unwrap();
        index.add_ambiguous(AmbiguousBucket {
            alias: "C-0001".into(),
            sources: vec![from.clone()],
            targets,
        });

        let hidden = index
            .find_path(&from, &last, &PathOptions::default(), || false)
            .unwrap();
        assert_eq!(hidden.outcome, PathOutcome::NoPath);
        assert_eq!(hidden.stats.known_filtered, 50_000);
        assert_eq!(hidden.stats.examined, 0);
        let small = PathOptions {
            kinds: BTreeSet::from([RelationKind::AmbiguousMention]),
            max_edges: 2,
            ..PathOptions::default()
        };
        let report = index.find_path(&from, &last, &small, || false).unwrap();
        assert_eq!(report.outcome, PathOutcome::Limited);
        assert_eq!(report.limits, BTreeSet::from([PathLimit::Edges]));
        assert_eq!(report.stats.examined, 2);
        assert_eq!(report.stats.known_unexamined, 49_998);
        assert_eq!(report.stats.discovered, 3);
        let report = index.find_path(&from, &first, &small, || false).unwrap();
        assert_eq!(report.outcome, PathOutcome::Found);
        assert_eq!(report.steps[0].edge.target, first);
        assert_eq!(report.steps[0].edge.kind(), RelationKind::AmbiguousMention);
        let mut calls = 0;
        let report = index
            .find_path(&from, &last, &small, || {
                calls += 1;
                calls == 4
            })
            .unwrap();
        assert_eq!(report.outcome, PathOutcome::Cancelled);
        assert_eq!(report.stats.examined, 1);
        assert_eq!(report.stats.known_unexamined, 49_999);
        assert!(report.steps.is_empty());
        assert_eq!(index.stored_edges(), 0);
    }
}
