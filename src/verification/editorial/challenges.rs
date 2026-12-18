//! Read-only comparison of local editorial challenge chains at an explicit cut.
use super::{
    store, AcceptedFindingRef, EditorialChange, EditorialClaim, EditorialEvent,
    EditorialProjection, EditorialScope, Error, EvidenceRole, Result,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

const CUT_VERSION: u8 = 1;
const PREFIX_DOMAIN: &[u8] = b"pulse/editorial-cut";

/// A point in one validated local recording stream. The token carries no locator.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EditorialCut {
    version: u8,
    store_id: String,
    scope: EditorialScope,
    through: u64,
    prefix_digest: String,
}

impl EditorialCut {
    pub fn from_projection(projection: &EditorialProjection) -> Result<Self> {
        let store_id = validate_projection(projection)?;
        let through = projection.recorded_through;
        Ok(Self {
            version: CUT_VERSION,
            store_id: store_id.into(),
            scope: projection.scope.clone(),
            through,
            prefix_digest: prefix_digest(store_id, &projection.scope, &projection.events)?,
        })
    }

    pub fn store_id(&self) -> &str {
        &self.store_id
    }

    pub fn scope(&self) -> &EditorialScope {
        &self.scope
    }

    pub fn through(&self) -> u64 {
        self.through
    }

    pub fn prefix_digest(&self) -> &str {
        &self.prefix_digest
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ChallengeStatus {
    New,
    Updated,
    Unchanged,
    Removed,
    Transient,
}

#[derive(Debug, Serialize)]
pub struct ChallengeChange<'a> {
    pub status: ChallengeStatus,
    pub link: &'a str,
    pub previous_head: Option<&'a EditorialEvent>,
    pub current_head: &'a EditorialEvent,
    pub effective_role: Option<EvidenceRole>,
    /// The latest transition into Challenges, including on removed or transient chains.
    pub became_challenge: Option<&'a EditorialEvent>,
    pub finding: &'a AcceptedFindingRef,
    pub claim: &'a EditorialClaim,
}

#[derive(Debug, Serialize)]
pub struct ChallengeChanges<'a> {
    pub scope: &'a EditorialScope,
    pub store_id: &'a str,
    pub after: u64,
    pub through: u64,
    /// One row per relevant chain, ordered by the latest head's recording sequence.
    pub rows: Vec<ChallengeChange<'a>>,
}

impl EditorialProjection {
    /// Compare a previously acknowledged prefix to this same local recording stream.
    /// The projection comes from an already validated store read.
    pub fn challenge_changes(&self, cut: &EditorialCut) -> Result<ChallengeChanges<'_>> {
        let store_id = validate_projection(self)?;
        if cut.version != CUT_VERSION {
            return Err(Error("unsupported editorial comparison cut format".into()));
        }
        if cut.store_id != store_id || cut.scope != self.scope {
            return Err(Error(
                "editorial comparison cut belongs to another store or scope".into(),
            ));
        }
        let cut_index = usize::try_from(cut.through)
            .ok()
            .filter(|&count| count <= self.events.len())
            .ok_or_else(|| Error("editorial history is earlier than the comparison cut".into()))?;
        let (prefix, later) = self.events.split_at(cut_index);
        if prefix_digest(store_id, &self.scope, prefix)? != cut.prefix_digest {
            return Err(Error(
                "editorial history prefix differs from the comparison cut".into(),
            ));
        }

        let mut chains = BTreeMap::new();
        for event in prefix {
            apply(&mut chains, event)?;
        }
        let previous = chains.clone();
        for event in later {
            apply(&mut chains, event)?;
        }
        let mut rows: Vec<_> = chains
            .into_iter()
            .filter_map(|(link, chain)| chain.change(link, previous.get(link), cut.through))
            .collect();
        rows.sort_unstable_by_key(|row| row.current_head.sequence);
        Ok(ChallengeChanges {
            scope: &self.scope,
            store_id,
            after: cut.through,
            through: self.recorded_through,
            rows,
        })
    }
}

fn validate_projection(projection: &EditorialProjection) -> Result<&str> {
    if projection.store_id.is_none() {
        return Err(Error(
            "editorial comparison requires a persistent store identity".into(),
        ));
    }
    let store_id = store::require_identity(projection.store_id.as_deref())?;
    projection.scope.validate()?;
    if projection.recorded_through != projection.events.len() as u64
        || projection.through < projection.recorded_through
        || projection.events.iter().enumerate().any(|(index, event)| {
            event.sequence != index as u64 + 1
                || event.store_id != store_id
                || event.scope != projection.scope
        })
    {
        return Err(Error(
            "editorial projection has an inconsistent recording prefix".into(),
        ));
    }
    Ok(store_id)
}

fn hash_record(hasher: &mut Sha256, record: &impl Serialize) -> Result<()> {
    let bytes = serde_json::to_vec(record)?;
    hasher.update((bytes.len() as u64).to_be_bytes());
    hasher.update(bytes);
    Ok(())
}

fn prefix_digest(
    store_id: &str,
    scope: &EditorialScope,
    events: &[EditorialEvent],
) -> Result<String> {
    let mut hasher = Sha256::new();
    hasher.update(PREFIX_DOMAIN);
    hasher.update([CUT_VERSION]);
    hash_record(&mut hasher, &(store_id, scope, events.len() as u64))?;
    for event in events {
        hash_record(&mut hasher, event)?;
    }
    Ok(format!("{:x}", hasher.finalize()))
}

#[derive(Clone, Copy)]
struct Chain<'a> {
    head: &'a EditorialEvent,
    role: Option<EvidenceRole>,
    last_activation: Option<&'a EditorialEvent>,
    finding: &'a AcceptedFindingRef,
    claim: &'a EditorialClaim,
}

impl<'a> Chain<'a> {
    fn advance(&mut self, event: &'a EditorialEvent, role: Option<EvidenceRole>) {
        if self.role != Some(EvidenceRole::Challenges) && role == Some(EvidenceRole::Challenges) {
            self.last_activation = Some(event);
        }
        self.head = event;
        self.role = role;
    }

    fn change(
        self,
        link: &'a str,
        previous: Option<&Self>,
        cut: u64,
    ) -> Option<ChallengeChange<'a>> {
        let previous_head = previous.map(|chain| chain.head);
        let challenged_before =
            previous.is_some_and(|chain| chain.role == Some(EvidenceRole::Challenges));
        let challenged_now = self.role == Some(EvidenceRole::Challenges);
        let status = match (challenged_before, challenged_now) {
            (false, true) => ChallengeStatus::New,
            (true, false) => ChallengeStatus::Removed,
            (true, true) if previous_head.is_some_and(|head| head.id == self.head.id) => {
                ChallengeStatus::Unchanged
            }
            (true, true) => ChallengeStatus::Updated,
            (false, false)
                if self
                    .last_activation
                    .is_some_and(|event| event.sequence > cut) =>
            {
                ChallengeStatus::Transient
            }
            (false, false) => return None,
        };
        Some(ChallengeChange {
            status,
            link,
            previous_head,
            current_head: self.head,
            effective_role: self.role,
            became_challenge: self.last_activation,
            finding: self.finding,
            claim: self.claim,
        })
    }
}

fn apply<'a>(chains: &mut BTreeMap<&'a str, Chain<'a>>, event: &'a EditorialEvent) -> Result<()> {
    let invalid = || Error("editorial comparison chain has an inconsistent head".into());
    match &event.change {
        EditorialChange::Link {
            finding,
            claim,
            role,
        } => {
            if event.link != event.id
                || finding.store_id != event.store_id
                || chains.contains_key(event.link.as_str())
            {
                return Err(invalid());
            }
            chains.insert(
                &event.link,
                Chain {
                    head: event,
                    role: Some(*role),
                    last_activation: (*role == EvidenceRole::Challenges).then_some(event),
                    finding,
                    claim,
                },
            );
        }
        EditorialChange::Correct { supersedes, .. } | EditorialChange::Withdraw { supersedes } => {
            let chain = chains
                .get_mut(event.link.as_str())
                .filter(|chain| chain.head.id == *supersedes && chain.role.is_some())
                .ok_or_else(invalid)?;
            let role = match event.change {
                EditorialChange::Correct { role, .. } => Some(role),
                _ => None,
            };
            chain.advance(event, role);
        }
    }
    Ok(())
}
