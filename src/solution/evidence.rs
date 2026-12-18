//! An editorial cut constrains recorded assessments. It never advances a repository.
use super::relations::{Endpoint, EvidenceRole, Origin, Relationship, RelationshipIndex};
use super::timeline::{ReviewEvent, ReviewJournal};
use super::{BTreeMap, BTreeSet, Error, Result, Workspace};
use serde::Serialize;
use std::sync::Arc;

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct RecordedAssessment {
    pub id: String,
    pub sequence: u64,
    pub occurred_at: i64,
    pub author: String,
    pub reviewer: String,
    pub role: EvidenceRole,
    pub reason: String,
    pub basis: Vec<Endpoint>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub circular_basis: Vec<Endpoint>,
}

#[derive(Debug, Serialize)]
pub struct ReviewGraph {
    #[serde(skip)]
    pub index: RelationshipIndex,
    pub recorded_through: u64,
    pub active: usize,
    pub unavailable: Vec<UnavailableReview>,
    pub cycles: Vec<EvidenceCycle>,
    #[serde(skip)]
    lab: String,
    #[serde(skip)]
    solution: String,
    #[serde(skip)]
    by_basis: BTreeMap<Endpoint, Vec<DirectDependent>>,
}

#[derive(Debug)]
pub struct DirectDependent {
    pub claim: Arc<Endpoint>,
    pub entry: Arc<RecordedAssessment>,
    pub missing: Arc<[Endpoint]>,
    /// True when the queried basis and the assessed claim share a cycle.
    pub circular: bool,
}

#[derive(Debug)]
pub struct DirectDependentPage<'a> {
    pub recorded_through: u64,
    pub total: usize,
    pub offset: usize,
    pub limit: usize,
    pub rows: &'a [DirectDependent],
}

impl ReviewGraph {
    /// List active recorded assessments citing this exact basis at this graph's cut.
    /// Rows are ordered by recording sequence and counted per assessment.
    /// Unavailable inputs and circular citations remain inspectable.
    pub fn direct_dependents(
        &self,
        lab: &str,
        solution: &str,
        basis: &Endpoint,
        offset: usize,
        limit: usize,
    ) -> Result<DirectDependentPage<'_>> {
        if self.lab != lab || self.solution != solution {
            return Err(Error("review graph scope does not match".into()));
        }
        if basis.key.trim().is_empty() || basis.revision.trim().is_empty() {
            return Err(Error(
                "review basis requires an exact key and revision".into(),
            ));
        }
        if !(1..=100).contains(&limit) {
            return Err(Error(
                "direct dependent limit must be between 1 and 100".into(),
            ));
        }
        let rows = self.by_basis.get(basis).map_or(&[][..], Vec::as_slice);
        let start = offset.min(rows.len());
        let end = start + limit.min(rows.len() - start);
        Ok(DirectDependentPage {
            recorded_through: self.recorded_through,
            total: rows.len(),
            offset,
            limit,
            rows: &rows[start..end],
        })
    }
}

#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct EvidenceCycle {
    pub endpoints: Vec<Endpoint>,
    pub reviews: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct UnavailableReview {
    pub event: String,
    pub missing: Vec<Endpoint>,
}

impl ReviewJournal {
    /// Index a joint assessment only if the claim and *every* input match.
    /// Each distinct input leads to the claim. All its edges share provenance.
    pub fn graph(&self, workspace: &Workspace, through: u64) -> Result<ReviewGraph> {
        let m = &workspace.manifest;
        let view = self.overlay(
            &m.lab_id,
            &m.solution_id,
            through,
            through,
            &Default::default(),
        )?;
        let mut edges = Vec::new();
        let mut unavailable = Vec::new();
        let mut by_basis: BTreeMap<_, Vec<_>> = BTreeMap::new();
        let available: Arc<[Endpoint]> = Arc::from([]);
        let cycles = cycle_components(&view.current_active);
        let mut cycle_reviews: BTreeMap<usize, Vec<String>> = BTreeMap::new();
        let exact = |e: &Endpoint| {
            workspace
                .relationships
                .endpoints(e.kind, &e.key)
                .any(|p| p == e)
        };
        for event in &view.current_active {
            let Some((role, basis, reason)) = event.change.assessment() else {
                continue;
            };
            let sources: BTreeSet<_> = basis.iter().collect();
            let component = cycles[&event.claim];
            let circular_basis: Vec<_> = sources
                .iter()
                .copied()
                .filter(|input| cycles[input] == component)
                .cloned()
                .collect();
            if !circular_basis.is_empty() {
                cycle_reviews
                    .entry(component)
                    .or_default()
                    .push(event.id.clone());
            }
            let missing: Vec<_> = std::iter::once(&event.claim)
                .chain(
                    sources
                        .iter()
                        .copied()
                        .filter(|input| *input != &event.claim),
                )
                .filter(|e| !exact(e))
                .cloned()
                .collect();
            let entry = Arc::new(RecordedAssessment::new(
                event,
                role,
                basis,
                reason,
                circular_basis,
            ));
            let missing = if missing.is_empty() {
                available.clone()
            } else {
                let shared = Arc::from(missing.as_slice());
                unavailable.push(UnavailableReview {
                    event: event.id.clone(),
                    missing,
                });
                shared
            };
            let claim = Arc::new(event.claim.clone());
            for source in sources {
                if missing.is_empty() {
                    edges.push(Relationship {
                        source: source.clone(),
                        target: event.claim.clone(),
                        origin: Origin::Journal {
                            entry: entry.clone(),
                        },
                    });
                }
                by_basis
                    .entry(source.clone())
                    .or_default()
                    .push(DirectDependent {
                        claim: claim.clone(),
                        entry: entry.clone(),
                        missing: missing.clone(),
                        circular: cycles[source] == component,
                    });
            }
        }
        let mut cycles_by_component: BTreeMap<_, _> = cycle_reviews
            .into_iter()
            .map(|(component, reviews)| {
                (
                    component,
                    EvidenceCycle {
                        endpoints: Vec::new(),
                        reviews,
                    },
                )
            })
            .collect();
        for (endpoint, component) in cycles {
            if let Some(cycle) = cycles_by_component.get_mut(&component) {
                cycle.endpoints.push(endpoint.clone());
            }
        }
        let mut cycles: Vec<_> = cycles_by_component.into_values().collect();
        cycles.sort_unstable_by(|a, b| a.endpoints.cmp(&b.endpoints));
        Ok(ReviewGraph {
            index: RelationshipIndex::project(workspace, edges)?,
            recorded_through: view.historical.last().map_or(0, |e| e.sequence),
            active: view.current_active.len(),
            unavailable,
            cycles,
            lab: m.lab_id.clone(),
            solution: m.solution_id.clone(),
            by_basis,
        })
    }
}
impl RecordedAssessment {
    fn new(
        e: &ReviewEvent,
        role: EvidenceRole,
        basis: &[Endpoint],
        reason: &str,
        circular_basis: Vec<Endpoint>,
    ) -> Self {
        Self {
            id: e.id.clone(),
            sequence: e.sequence,
            occurred_at: e.occurred_at,
            author: e.author.clone(),
            reviewer: e.reviewer.clone(),
            role,
            reason: reason.into(),
            basis: basis.to_owned(),
            circular_basis,
        }
    }
}

/// Iterative Kosaraju passes over exact, active basis → claim dependencies.
fn cycle_components<'a>(active: &[&'a ReviewEvent]) -> BTreeMap<&'a Endpoint, usize> {
    let mut ids = BTreeMap::new();
    let mut outward: Vec<Vec<usize>> = Vec::new();
    let mut inward: Vec<Vec<usize>> = Vec::new();
    for event in active {
        let Some((_, basis, _)) = event.change.assessment() else {
            continue;
        };
        let mut intern = |endpoint: &'a Endpoint| {
            *ids.entry(endpoint).or_insert_with(|| {
                let id = outward.len();
                outward.push(Vec::new());
                inward.push(Vec::new());
                id
            })
        };
        let claim = intern(&event.claim);
        let sources: BTreeSet<_> = basis.iter().map(&mut intern).collect();
        for source in sources {
            outward[source].push(claim);
            inward[claim].push(source);
        }
    }

    let mut visited = vec![false; ids.len()];
    let mut finished = Vec::with_capacity(ids.len());
    let mut stack = Vec::new();
    for start in 0..ids.len() {
        if std::mem::replace(&mut visited[start], true) {
            continue;
        }
        stack.push((start, 0));
        while let Some((vertex, next)) = stack.last_mut() {
            if let Some(&neighbor) = outward[*vertex].get(*next) {
                *next += 1;
                if !std::mem::replace(&mut visited[neighbor], true) {
                    stack.push((neighbor, 0));
                }
            } else {
                finished.push(*vertex);
                stack.pop();
            }
        }
    }
    let mut components = vec![usize::MAX; ids.len()];
    let mut search = Vec::new();
    for start in finished.into_iter().rev() {
        if components[start] != usize::MAX {
            continue;
        }
        components[start] = start;
        search.push(start);
        while let Some(vertex) = search.pop() {
            for &neighbor in &inward[vertex] {
                if components[neighbor] == usize::MAX {
                    components[neighbor] = start;
                    search.push(neighbor);
                }
            }
        }
    }
    ids.into_iter()
        .map(|(endpoint, index)| (endpoint, components[index]))
        .collect()
}
