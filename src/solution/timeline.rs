use super::{
    relations::{Endpoint, EntityKind, EvidenceRole},
    BTreeMap, BTreeSet, Error, Result,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewJournal {
    pub lab_id: String,
    pub solution_id: String,
    pub events: Vec<ReviewEvent>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewEvent {
    pub id: String,
    /// Ordered recording sequence within this journal. Sequence zero denotes an empty view.
    pub sequence: u64,
    /// UTC seconds since the Unix epoch when the observation or action occurred.
    pub occurred_at: i64,
    pub author: String,
    pub reviewer: String,
    pub claim: Endpoint,
    pub change: ReviewChange,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ReviewChange {
    Record {
        role: EvidenceRole,
        basis: Vec<Endpoint>,
        reason: String,
    },
    Correct {
        supersedes: String,
        role: EvidenceRole,
        basis: Vec<Endpoint>,
        reason: String,
    },
    Withdraw {
        supersedes: String,
        reason: String,
    },
}

/// Exact upstream endpoints mapped to the revisions that depend on them.
pub type ReviewDependents = BTreeMap<Endpoint, BTreeSet<Endpoint>>;

#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct ReviewOverlay<'a> {
    /// All reviews recorded through the historical sequence in recording order.
    pub historical: Vec<&'a ReviewEvent>,
    /// Assessments from the historical window that had not been corrected or withdrawn.
    pub historical_active: Vec<&'a ReviewEvent>,
    pub subsequent: Vec<ReviewImpact<'a>>,
    pub current_active: Vec<&'a ReviewEvent>,
}

#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct ReviewImpact<'a> {
    pub event: &'a ReviewEvent,
    /// Dependent revisions to review. This does not change any assessment.
    pub dependents: BTreeSet<Endpoint>,
}

#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct ChangeImpacts<'a> {
    pub historical_cut: u64,
    pub through: u64,
    /// Last sequence actually applied at the through cut, or zero for an empty journal.
    pub through_sequence: u64,
    pub changes: Vec<ChangeImpact<'a>>,
}

#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct ChangeImpact<'a> {
    pub event: &'a ReviewEvent,
    /// Last sequence actually applied before this event.
    pub before_sequence: u64,
    pub before: BTreeSet<Endpoint>,
    pub through: Arc<BTreeSet<Endpoint>>,
    pub added_by_through: BTreeSet<Endpoint>,
    pub removed_by_through: BTreeSet<Endpoint>,
}

fn text(value: &str) -> bool {
    !value.trim().is_empty()
}

fn endpoint(value: &Endpoint) -> bool {
    text(&value.key) && text(&value.revision)
}

impl ReviewChange {
    pub(super) fn assessment(&self) -> Option<(EvidenceRole, &[Endpoint], &str)> {
        match self {
            Self::Record {
                role,
                basis,
                reason,
            }
            | Self::Correct {
                role,
                basis,
                reason,
                ..
            } => Some((*role, basis, reason)),
            Self::Withdraw { .. } => None,
        }
    }

    fn supersedes(&self) -> Option<&str> {
        match self {
            Self::Record { .. } => None,
            Self::Correct { supersedes, .. } | Self::Withdraw { supersedes, .. } => {
                Some(supersedes)
            }
        }
    }

    fn valid(&self) -> bool {
        match self {
            Self::Record { basis, reason, .. } | Self::Correct { basis, reason, .. } => {
                text(reason) && !basis.is_empty() && basis.iter().all(endpoint)
            }
            Self::Withdraw { reason, .. } => text(reason),
        }
    }
}

fn apply<'a>(
    event: &'a ReviewEvent,
    active: &mut BTreeMap<&'a str, &'a ReviewEvent>,
) -> Result<Option<&'a ReviewEvent>> {
    let previous = if let Some(previous_id) = event.change.supersedes() {
        let previous = active.remove(previous_id).ok_or_else(|| {
            Error(format!(
                "{} supersedes an inactive review {previous_id}",
                event.id
            ))
        })?;
        if previous.claim != event.claim {
            return Err(Error(format!(
                "{} changes the superseded claim revision",
                event.id
            )));
        }
        Some(previous)
    } else {
        None
    };
    if !matches!(event.change, ReviewChange::Withdraw { .. }) {
        active.insert(&event.id, event);
    }
    Ok(previous)
}

fn ordered<'a>(active: &BTreeMap<&str, &'a ReviewEvent>) -> Vec<&'a ReviewEvent> {
    let mut reviews: Vec<_> = active.values().copied().collect();
    reviews.sort_unstable_by_key(|event| event.sequence);
    reviews
}

fn affected<'a, Next: Iterator<Item = &'a Endpoint>>(
    claim: &'a Endpoint,
    successors: impl Fn(&'a Endpoint) -> Next,
) -> BTreeSet<Endpoint> {
    let mut seen = BTreeSet::from([claim]);
    let mut queue = vec![claim];
    while let Some(endpoint) = queue.pop() {
        for dependent in successors(endpoint) {
            if seen.insert(dependent) {
                queue.push(dependent);
            }
        }
    }
    seen.remove(claim);
    seen.into_iter().cloned().collect()
}

/// Reference counts retain a dependency until the last active assessment using it closes.
#[derive(Default)]
struct ActiveDependencies<'a>(BTreeMap<&'a Endpoint, BTreeMap<&'a Endpoint, usize>>);

impl<'a> ActiveDependencies<'a> {
    fn add(&mut self, event: &'a ReviewEvent) {
        if let Some((_, basis, _)) = event.change.assessment() {
            for input in basis {
                *self
                    .0
                    .entry(input)
                    .or_default()
                    .entry(&event.claim)
                    .or_default() += 1;
            }
        }
    }

    fn remove(&mut self, event: &'a ReviewEvent) {
        if let Some((_, basis, _)) = event.change.assessment() {
            for input in basis {
                let successors = self.0.get_mut(input).expect("active assessment basis");
                let count = successors
                    .get_mut(&event.claim)
                    .expect("active assessment claim");
                *count -= 1;
                if *count == 0 {
                    successors.remove(&event.claim);
                }
                if successors.is_empty() {
                    self.0.remove(input);
                }
            }
        }
    }

    fn affected(&self, claim: &'a Endpoint) -> BTreeSet<Endpoint> {
        affected(claim, |endpoint| {
            self.0
                .get(endpoint)
                .into_iter()
                .flat_map(|next| next.keys().copied())
        })
    }
}

impl ReviewJournal {
    /// Derive dependencies only from explicit, active review bases at the chosen cut.
    /// Mentions and shared repository membership never imply evidentiary support.
    pub fn at(
        &self,
        lab: &str,
        solution: &str,
        cut: u64,
        through: u64,
    ) -> Result<ReviewOverlay<'_>> {
        let historical = self.overlay(lab, solution, cut, cut, &ReviewDependents::new())?;
        let mut deps = ReviewDependents::new();
        for event in historical.historical_active {
            match &event.change {
                ReviewChange::Record { basis, .. } | ReviewChange::Correct { basis, .. } => {
                    for endpoint in basis {
                        deps.entry(endpoint.clone())
                            .or_default()
                            .insert(event.claim.clone());
                    }
                }
                ReviewChange::Withdraw { .. } => {}
            }
        }
        self.overlay(lab, solution, cut, through, &deps)
    }

    /// Compare active dependencies immediately before each later event with those
    /// at the requested through cut. Reachability uses exact endpoint revisions.
    pub fn impact_at_changes(
        &self,
        lab: &str,
        solution: &str,
        cut: u64,
        through: u64,
    ) -> Result<ChangeImpacts<'_>> {
        self.validate(lab, solution)?;
        if through < cut {
            return Err(Error(
                "retrospective sequence precedes historical sequence".into(),
            ));
        }
        let mut active = BTreeMap::new();
        let mut dependencies = ActiveDependencies::default();
        let mut before_changes = Vec::new();
        let mut sequence = 0;
        for event in self
            .events
            .iter()
            .take_while(|event| event.sequence <= through)
        {
            if event.sequence > cut {
                before_changes.push((event, sequence, dependencies.affected(&event.claim)));
            }
            if let Some(previous) = apply(event, &mut active)? {
                dependencies.remove(previous);
            }
            dependencies.add(event);
            sequence = event.sequence;
        }
        let mut final_sets = BTreeMap::new();
        let changes = before_changes
            .into_iter()
            .map(|(event, before_sequence, before)| {
                let current = final_sets
                    .entry(&event.claim)
                    .or_insert_with(|| Arc::new(dependencies.affected(&event.claim)));
                ChangeImpact {
                    event,
                    before_sequence,
                    added_by_through: current.difference(&before).cloned().collect(),
                    removed_by_through: before.difference(current).cloned().collect(),
                    before,
                    through: Arc::clone(current),
                }
            })
            .collect();
        Ok(ChangeImpacts {
            historical_cut: cut,
            through,
            through_sequence: sequence,
            changes,
        })
    }

    pub fn validate(&self, lab_id: &str, solution_id: &str) -> Result<()> {
        if self.lab_id != lab_id
            || self.solution_id != solution_id
            || !text(lab_id)
            || !text(solution_id)
        {
            return Err(Error(
                "review journal belongs to a different solution".into(),
            ));
        }
        let prefix = format!("{lab_id}/");
        let mut sequence = 0;
        let mut ids = BTreeSet::new();
        let mut active = BTreeMap::new();
        for event in &self.events {
            if event.sequence <= sequence {
                return Err(Error(format!("{} is out of recording order", event.id)));
            }
            sequence = event.sequence;
            if !text(&event.id)
                || !ids.insert(&event.id)
                || !text(&event.author)
                || !text(&event.reviewer)
                || event.claim.kind != EntityKind::Document
                || !event.claim.key.strip_prefix(&prefix).is_some_and(text)
                || !endpoint(&event.claim)
                || !event.change.valid()
            {
                return Err(Error(format!("invalid review event {}", event.id)));
            }
            apply(event, &mut active)?;
        }
        Ok(())
    }

    pub fn overlay(
        &self,
        lab_id: &str,
        solution_id: &str,
        historical_sequence: u64,
        through_sequence: u64,
        dependents: &ReviewDependents,
    ) -> Result<ReviewOverlay<'_>> {
        self.validate(lab_id, solution_id)?;
        if through_sequence < historical_sequence {
            return Err(Error(
                "retrospective sequence precedes historical sequence".into(),
            ));
        }
        let (history, later) = self.events.split_at(
            self.events
                .partition_point(|event| event.sequence <= historical_sequence),
        );
        let mut active = BTreeMap::new();
        for event in history {
            apply(event, &mut active)?;
        }
        let historical_active = ordered(&active);
        let mut subsequent = Vec::new();
        let mut impacts = BTreeMap::new();
        for event in later
            .iter()
            .take_while(|event| event.sequence <= through_sequence)
        {
            apply(event, &mut active)?;
            let dependents = impacts.entry(&event.claim).or_insert_with(|| {
                affected(&event.claim, |endpoint| {
                    dependents.get(endpoint).into_iter().flatten()
                })
            });
            subsequent.push(ReviewImpact {
                event,
                dependents: dependents.clone(),
            });
        }
        Ok(ReviewOverlay {
            historical: history.iter().collect(),
            historical_active,
            subsequent,
            current_active: ordered(&active),
        })
    }
}
