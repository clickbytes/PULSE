//! An editorial cut constrains recorded assessments. It never advances a repository.
use super::relations::{Endpoint, EvidenceRole, Origin, Relationship, RelationshipIndex};
use super::timeline::{ReviewChange, ReviewEvent, ReviewJournal};
use super::{BTreeSet, Result, Workspace};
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
}

#[derive(Debug, Serialize)]
pub struct ReviewGraph {
    #[serde(skip)]
    pub index: RelationshipIndex,
    pub recorded_through: u64,
    pub active: usize,
    pub unavailable: Vec<UnavailableReview>,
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
        let exact = |e: &Endpoint| {
            workspace
                .relationships
                .endpoints(e.kind, &e.key)
                .any(|p| p == e)
        };
        for event in &view.current_active {
            let (role, basis, reason) = match &event.change {
                ReviewChange::Record {
                    role,
                    basis,
                    reason,
                }
                | ReviewChange::Correct {
                    role,
                    basis,
                    reason,
                    ..
                } => (*role, basis, reason),
                ReviewChange::Withdraw { .. } => continue,
            };
            let sources: BTreeSet<_> = basis.iter().collect();
            let missing: Vec<_> = std::iter::once(&event.claim)
                .chain(sources.iter().copied())
                .filter(|e| !exact(e))
                .cloned()
                .collect();
            if !missing.is_empty() {
                unavailable.push(UnavailableReview {
                    event: event.id.clone(),
                    missing,
                });
                continue;
            }
            let entry = Arc::new(RecordedAssessment::new(event, role, basis, reason));
            edges.extend(sources.into_iter().map(|source| Relationship {
                source: source.clone(),
                target: event.claim.clone(),
                origin: Origin::Journal {
                    entry: entry.clone(),
                },
            }));
        }
        Ok(ReviewGraph {
            index: RelationshipIndex::project(workspace, edges)?,
            recorded_through: view.historical.last().map_or(0, |e| e.sequence),
            active: view.current_active.len(),
            unavailable,
        })
    }
}
impl RecordedAssessment {
    fn new(e: &ReviewEvent, role: EvidenceRole, basis: &[Endpoint], reason: &str) -> Self {
        Self {
            id: e.id.clone(),
            sequence: e.sequence,
            occurred_at: e.occurred_at,
            author: e.author.clone(),
            reviewer: e.reviewer.clone(),
            role,
            reason: reason.into(),
            basis: basis.to_owned(),
        }
    }
}
