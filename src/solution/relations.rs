use super::{BTreeMap, Error, Result, Workspace};
use serde::{Deserialize, Serialize};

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
    pub rows: Vec<&'a Relationship>,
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
    adjacency: BTreeMap<Endpoint, BTreeMap<Category, Vec<usize>>>,
}

impl RelationshipIndex {
    pub const MAX_ROWS_PER_CATEGORY: usize = 100;

    pub fn new(
        nodes: impl IntoIterator<Item = Endpoint>,
        edges: impl IntoIterator<Item = Relationship>,
    ) -> Result<Self> {
        let mut adjacency: BTreeMap<_, BTreeMap<_, Vec<_>>> = nodes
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
                adjacency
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
                    .or_default()
                    .push(index);
            }
        }
        Ok(Self { edges, adjacency })
    }

    pub fn from_workspace(
        workspace: &Workspace,
        assessed: impl IntoIterator<Item = AssessedLink>,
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
            for (alias, targets) in &document.links {
                for target in targets.iter().filter_map(|key| documents.get(key.as_str())) {
                    edges.push(Relationship {
                        source: endpoint.clone(),
                        target: target.clone(),
                        origin: Origin::Mention {
                            alias: alias.clone(),
                            ambiguous: targets.len() > 1,
                        },
                    });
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
        edges.extend(assessed.into_iter().map(Relationship::from));
        Self::new(nodes, edges)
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
        for (&category, edges) in self.adjacency.get(endpoint)? {
            let total = edges.len();
            let offset = offset.min(total);
            let included = filter.is_none_or(|filter| filter == category);
            let rows: Vec<_> = if included {
                page.matching += total;
                edges
                    .iter()
                    .skip(offset)
                    .take(limit)
                    .map(|&i| &self.edges[i])
                    .collect()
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
}
