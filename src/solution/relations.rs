use super::{BTreeMap, Error, Mention, Result, Workspace};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

mod paths;
pub use paths::*;

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EntityKind {
    Study,
    Document,
    Measurement,
}

#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct Endpoint {
    pub kind: EntityKind,
    pub key: String,
    pub revision: String,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceRole {
    Supports,
    Challenges,
    Inconclusive,
    OutsideScope,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewState {
    Proposed,
    Accepted,
    Dismissed,
    Withdrawn,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct AssessedLink {
    pub id: String,
    pub source: Endpoint,
    pub target: Endpoint,
    pub role: EvidenceRole,
    pub author: String,
    pub reason: String,
    pub basis: Vec<Endpoint>,
    pub reviewer: Option<String>,
    pub review: ReviewState,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Origin {
    Contains,
    Mention {
        alias: String,
        ambiguous: bool,
    },
    MeasurementLineage,
    Journal {
        entry: std::sync::Arc<super::evidence::RecordedAssessment>,
    },
    Assessed {
        id: String,
        role: EvidenceRole,
        author: String,
        reason: String,
        basis: Vec<Endpoint>,
        reviewer: Option<String>,
        review: ReviewState,
    },
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct Relationship {
    pub source: Endpoint,
    pub target: Endpoint,
    pub origin: Origin,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RelationKind {
    Contains,
    Mention,
    AmbiguousMention,
    MeasurementLineage,
    Evidence(EvidenceRole),
    CircularEvidence(EvidenceRole),
}

impl Relationship {
    pub fn kind(&self) -> RelationKind {
        match self.origin {
            Origin::Contains => RelationKind::Contains,
            Origin::Mention {
                ambiguous: false, ..
            } => RelationKind::Mention,
            Origin::Mention {
                ambiguous: true, ..
            } => RelationKind::AmbiguousMention,
            Origin::MeasurementLineage => RelationKind::MeasurementLineage,
            Origin::Journal { ref entry } if !entry.circular_basis.is_empty() => {
                RelationKind::CircularEvidence(entry.role)
            }
            Origin::Journal { ref entry } => RelationKind::Evidence(entry.role),
            Origin::Assessed { role, .. } => RelationKind::Evidence(role),
        }
    }
}

impl From<AssessedLink> for Relationship {
    fn from(link: AssessedLink) -> Self {
        Self {
            source: link.source,
            target: link.target,
            origin: Origin::Assessed {
                id: link.id,
                role: link.role,
                author: link.author,
                reason: link.reason,
                basis: link.basis,
                reviewer: link.reviewer,
                review: link.review,
            },
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Outgoing,
    Incoming,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct Category {
    pub direction: Direction,
    pub kind: RelationKind,
}

#[derive(Debug, Serialize)]
pub struct CategoryPage<'a> {
    pub category: Category,
    pub total: usize,
    pub included: bool,
    pub offset: usize,
    pub rows: Vec<Cow<'a, Relationship>>,
}

#[derive(Debug, Serialize)]
pub struct RelationshipPage<'a> {
    pub total: usize,
    pub matching: usize,
    pub visible: usize,
    pub categories: Vec<CategoryPage<'a>>,
}

/// One graph supplies the node list and all document inspections. Counts count edges.
#[derive(Debug, Default)]
pub struct RelationshipIndex {
    edges: Vec<Relationship>,
    ambiguous: Vec<AmbiguousBucket>,
    adjacency: BTreeMap<Endpoint, BTreeMap<Category, NeighborSet>>,
}

#[derive(Debug, Default)]
struct NeighborSet {
    explicit: Vec<usize>,
    buckets: Vec<usize>,
    total: usize,
}

#[derive(Debug)]
struct AmbiguousBucket {
    alias: String,
    sources: Vec<Endpoint>,
    targets: Vec<Endpoint>,
}

impl AmbiguousBucket {
    fn neighbors(&self, direction: Direction) -> &[Endpoint] {
        match direction {
            Direction::Outgoing => &self.targets,
            Direction::Incoming => &self.sources,
        }
    }

    fn edge(&self, endpoint: &Endpoint, other: &Endpoint, direction: Direction) -> Relationship {
        let (source, target) = match direction {
            Direction::Outgoing => (endpoint, other),
            Direction::Incoming => (other, endpoint),
        };
        Relationship {
            source: source.clone(),
            target: target.clone(),
            origin: Origin::Mention {
                alias: self.alias.clone(),
                ambiguous: true,
            },
        }
    }
}

impl RelationshipIndex {
    pub const MAX_ROWS_PER_CATEGORY: usize = 100;

    pub fn new(
        nodes: impl IntoIterator<Item = Endpoint>,
        edges: impl IntoIterator<Item = Relationship>,
    ) -> Result<Self> {
        let mut adjacency: BTreeMap<_, BTreeMap<_, NeighborSet>> = nodes
            .into_iter()
            .map(|node| (node, BTreeMap::new()))
            .collect();
        let mut edges: Vec<_> = edges.into_iter().collect();
        edges.sort_unstable();
        edges.dedup();
        let mut assessed = std::collections::BTreeSet::new();
        for (index, edge) in edges.iter().enumerate() {
            if let Origin::Assessed {
                id,
                author,
                reason,
                reviewer,
                review,
                basis,
                ..
            } = &edge.origin
            {
                if id.is_empty() || !assessed.insert(id) {
                    return Err(Error(format!(
                        "invalid or conflicting assessed link ID {id}"
                    )));
                }
                if author.trim().is_empty()
                    || reason.trim().is_empty()
                    || reviewer.as_ref().is_some_and(|name| name.trim().is_empty())
                    || (*review != ReviewState::Proposed && reviewer.is_none())
                {
                    return Err(Error(format!("incomplete assessment provenance for {id}")));
                }
                for input in basis {
                    if !adjacency.contains_key(input) {
                        return Err(Error(format!(
                            "unknown assessment basis {} at {}",
                            input.key, input.revision
                        )));
                    }
                }
            }
            for (endpoint, direction) in [
                (&edge.source, Direction::Outgoing),
                (&edge.target, Direction::Incoming),
            ] {
                let set = adjacency
                    .get_mut(endpoint)
                    .ok_or_else(|| {
                        Error(format!(
                            "unknown relationship endpoint {} at {}",
                            endpoint.key, endpoint.revision
                        ))
                    })?
                    .entry(Category {
                        direction,
                        kind: edge.kind(),
                    })
                    .or_default();
                set.explicit.push(index);
                set.total += 1;
            }
        }
        Ok(Self {
            edges,
            adjacency,
            ambiguous: Vec::new(),
        })
    }

    pub fn from_workspace(
        workspace: &Workspace,
        assessed: impl IntoIterator<Item = AssessedLink>,
    ) -> Result<Self> {
        Self::project(workspace, assessed.into_iter().map(Relationship::from))
    }

    pub(super) fn project(
        workspace: &Workspace,
        assessed: impl IntoIterator<Item = Relationship>,
    ) -> Result<Self> {
        let studies: BTreeMap<_, _> = workspace
            .manifest
            .nodes
            .iter()
            .map(|node| {
                (
                    node.id.as_str(),
                    Endpoint {
                        kind: EntityKind::Study,
                        key: format!(
                            "{}/{}/{}",
                            workspace.manifest.lab_id, workspace.manifest.solution_id, node.id
                        ),
                        revision: workspace.receipt.manifest_hash.clone(),
                    },
                )
            })
            .collect();
        let source_endpoint = |kind, key: &str, repo| {
            workspace
                .receipt
                .versions
                .get(repo)
                .map(|version| Endpoint {
                    kind,
                    key: key.to_owned(),
                    revision: version.revision.clone(),
                })
        };
        let documents: BTreeMap<_, _> = workspace
            .view
            .documents
            .iter()
            .filter_map(|(key, doc)| {
                source_endpoint(EntityKind::Document, key, doc.repo.as_str())
                    .map(|endpoint| (key.as_str(), endpoint))
            })
            .collect();
        let measurements: BTreeMap<_, _> = workspace
            .view
            .series
            .keys()
            .filter_map(|key| {
                let (repo, _) = key.split_once('/')?;
                source_endpoint(EntityKind::Measurement, key, repo)
                    .map(|endpoint| (key.as_str(), endpoint))
            })
            .collect();
        let nodes = studies
            .values()
            .chain(documents.values())
            .chain(measurements.values())
            .cloned();
        let mut edges = Vec::new();
        let mut ambiguous_sources: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for (key, document) in &workspace.view.documents {
            let Some(endpoint) = documents.get(key.as_str()) else {
                continue;
            };
            if let Some(study) = studies.get(document.node.as_str()) {
                edges.push(Relationship {
                    source: study.clone(),
                    target: endpoint.clone(),
                    origin: Origin::Contains,
                });
            }
            for (alias, mention) in &document.links {
                match mention {
                    Mention::Resolved { key } => {
                        if let Some(target) = documents.get(key.as_str()) {
                            edges.push(Relationship {
                                source: endpoint.clone(),
                                target: target.clone(),
                                origin: Origin::Mention {
                                    alias: alias.clone(),
                                    ambiguous: false,
                                },
                            });
                        }
                    }
                    Mention::Ambiguous { .. } => ambiguous_sources
                        .entry((document.node.as_str(), alias.as_str()))
                        .or_default()
                        .push(endpoint.clone()),
                    Mention::Missing => {}
                }
            }
            if let Some(measurement) = document
                .measurement
                .as_deref()
                .and_then(|key| measurements.get(key))
            {
                edges.push(Relationship {
                    source: endpoint.clone(),
                    target: measurement.clone(),
                    origin: Origin::MeasurementLineage,
                });
            }
        }
        edges.extend(assessed);
        let mut index = Self::new(nodes, edges)?;
        for ((study, alias), sources) in ambiguous_sources {
            let targets: Vec<_> = workspace
                .view
                .mention_candidates(study, alias)
                .iter()
                .filter_map(|key| documents.get(key.as_str()).cloned())
                .collect();
            if !targets.is_empty() {
                index.add_ambiguous(AmbiguousBucket {
                    alias: alias.into(),
                    sources,
                    targets,
                });
            }
        }
        Ok(index)
    }

    fn add_ambiguous(&mut self, bucket: AmbiguousBucket) {
        let index = self.ambiguous.len();
        for (endpoints, direction) in [
            (&bucket.sources, Direction::Outgoing),
            (&bucket.targets, Direction::Incoming),
        ] {
            let count = bucket.neighbors(direction).len();
            for endpoint in endpoints {
                let set = self
                    .adjacency
                    .get_mut(endpoint)
                    .expect("known bucket endpoint")
                    .entry(Category {
                        direction,
                        kind: RelationKind::AmbiguousMention,
                    })
                    .or_default();
                set.buckets.push(index);
                set.total += count;
            }
        }
        self.ambiguous.push(bucket);
    }

    /// Number of materialized edges, excluding lazy ambiguous pairs.
    pub fn stored_edges(&self) -> usize {
        self.edges.len()
    }

    /// Number of source and candidate endpoint entries shared by ambiguous mentions.
    pub fn ambiguous_entries(&self) -> usize {
        self.ambiguous
            .iter()
            .map(|bucket| bucket.sources.len() + bucket.targets.len())
            .sum()
    }

    pub fn nodes(&self) -> impl Iterator<Item = &Endpoint> {
        self.adjacency.keys()
    }

    /// Find all indexed revisions of a stable scoped key, in revision order.
    pub fn endpoints<'a>(
        &'a self,
        kind: EntityKind,
        key: &'a str,
    ) -> impl Iterator<Item = &'a Endpoint> {
        let start = Endpoint {
            kind,
            key: key.to_owned(),
            revision: String::new(),
        };
        self.adjacency
            .range(start..)
            .map(|(endpoint, _)| endpoint)
            .take_while(move |endpoint| endpoint.kind == kind && endpoint.key == key)
    }

    /// The offset applies to each displayed category. Filtered categories retain their counts.
    /// Ambiguous workspace rows are ordered by scoped alias, then by the other endpoint key.
    pub fn neighbors(
        &self,
        endpoint: &Endpoint,
        filter: Option<Category>,
        offset: usize,
        limit_per_category: usize,
    ) -> Option<RelationshipPage<'_>> {
        let limit = limit_per_category.min(Self::MAX_ROWS_PER_CATEGORY);
        let mut page = RelationshipPage {
            total: 0,
            matching: 0,
            visible: 0,
            categories: Vec::new(),
        };
        for (&category, set) in self.adjacency.get(endpoint)? {
            let total = set.total;
            let offset = offset.min(total);
            let included = filter.is_none_or(|filter| filter == category);
            let rows = if included {
                page.matching += total;
                self.rows(endpoint, set, category.direction, offset, limit)
            } else {
                Vec::new()
            };
            page.total += total;
            page.visible += rows.len();
            page.categories.push(CategoryPage {
                category,
                total,
                included,
                offset,
                rows,
            });
        }
        Some(page)
    }

    fn rows(
        &self,
        endpoint: &Endpoint,
        set: &NeighborSet,
        direction: Direction,
        offset: usize,
        limit: usize,
    ) -> Vec<Cow<'_, Relationship>> {
        let mut rows: Vec<_> = set
            .explicit
            .iter()
            .skip(offset)
            .take(limit)
            .map(|&i| Cow::Borrowed(&self.edges[i]))
            .collect();
        let mut skip = offset.saturating_sub(set.explicit.len());
        for &bucket in &set.buckets {
            if rows.len() == limit {
                break;
            }
            let bucket = &self.ambiguous[bucket];
            let neighbors = bucket.neighbors(direction);
            if skip >= neighbors.len() {
                skip -= neighbors.len();
                continue;
            }
            rows.extend(
                neighbors
                    .iter()
                    .skip(skip)
                    .take(limit - rows.len())
                    .map(|other| Cow::Owned(bucket.edge(endpoint, other, direction))),
            );
            skip = 0;
        }
        rows
    }
}
