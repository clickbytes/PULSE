use super::*;
use crate::solution::digest;
use rusqlite::{params, OptionalExtension, Row, Transaction, TransactionBehavior};
use std::{
    collections::BTreeMap,
    time::{SystemTime, UNIX_EPOCH},
};

pub(in crate::verification) fn initialize(tx: &Transaction<'_>) -> Result<()> {
    tx.execute_batch(
        "CREATE TABLE editorial_store (singleton INTEGER PRIMARY KEY CHECK(singleton = 1), id TEXT NOT NULL);
         INSERT INTO editorial_store (singleton, id) VALUES (1, lower(hex(randomblob(16))));
         CREATE TABLE editorial_events (
             command_id TEXT PRIMARY KEY NOT NULL,
             lab TEXT NOT NULL,
             solution TEXT NOT NULL,
             sequence INTEGER NOT NULL CHECK(sequence > 0),
             occurrence TEXT NOT NULL,
             request TEXT NOT NULL,
             body TEXT NOT NULL,
             checksum TEXT NOT NULL,
             UNIQUE(lab, solution, sequence)
         );
         CREATE INDEX editorial_head ON editorial_events(lab, solution, occurrence, sequence);
         PRAGMA user_version = 3;",
    ).map_err(super::super::storage)?;
    Ok(())
}

use super::super::storage;

struct Stored {
    command: String,
    sequence: i64,
    occurrence: String,
    request: String,
    body: String,
    checksum: String,
}

fn row(row: &Row<'_>) -> rusqlite::Result<Stored> {
    Ok(Stored {
        command: row.get(0)?,
        sequence: row.get(1)?,
        occurrence: row.get(2)?,
        request: row.get(3)?,
        body: row.get(4)?,
        checksum: row.get(5)?,
    })
}

fn checksum(request: &str, body: &str) -> Result<String> {
    Ok(digest(&serde_json::to_vec(&(request, body))?))
}

fn occurrence(finding: &AcceptedFindingRef) -> Result<String> {
    Ok(digest(&serde_json::to_vec(&(
        &finding.task,
        &finding.attempt,
        &finding.finding,
        &finding.assessment,
    ))?))
}

fn event_id(store_id: &str, command: &str) -> String {
    format!("editorial:{store_id}:{command}")
}

impl Stored {
    fn event(&self, scope: &EditorialScope, store_id: &str) -> Result<EditorialEvent> {
        if self.checksum != checksum(&self.request, &self.body)? {
            return Err(Error("editorial event checksum mismatch".into()));
        }
        let event: EditorialEvent = serde_json::from_str(&self.body)?;
        if event.scope != *scope
            || event.store_id != store_id
            || event.id != event_id(store_id, &self.command)
            || i64::try_from(event.sequence).ok() != Some(self.sequence)
        {
            return Err(Error("editorial event identity mismatch".into()));
        }
        Ok(event)
    }
}

fn store_id(connection: &Connection) -> Result<String> {
    let id: String = connection
        .query_row(
            "SELECT id FROM editorial_store WHERE singleton = 1",
            [],
            |row| row.get(0),
        )
        .map_err(storage)?;
    if id.len() != 32
        || !id
            .bytes()
            .all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f'))
    {
        return Err(Error("invalid editorial store identity".into()));
    }
    Ok(id)
}

fn command(connection: &Connection, command: &str) -> Result<Option<Stored>> {
    connection
        .query_row(
            "SELECT command_id, sequence, occurrence, request, body, checksum FROM editorial_events
         WHERE command_id = ?1",
            [command],
            row,
        )
        .optional()
        .map_err(storage)
}

fn latest(
    connection: &Connection,
    scope: &EditorialScope,
    occurrence: &str,
) -> Result<Option<Stored>> {
    connection
        .query_row(
            "SELECT command_id, sequence, occurrence, request, body, checksum FROM editorial_events
         WHERE lab = ?1 AND solution = ?2 AND occurrence = ?3 ORDER BY sequence DESC LIMIT 1",
            params![scope.lab, scope.solution, occurrence],
            row,
        )
        .optional()
        .map_err(storage)
}

fn by_id(connection: &Connection, store_id: &str, id: &str) -> Result<Stored> {
    let (scope, command_id) = id
        .strip_prefix("editorial:")
        .and_then(|id| id.split_once(':'))
        .ok_or_else(|| Error("invalid editorial event ID".into()))?;
    if scope != store_id {
        return Err(Error("editorial event belongs to a different store".into()));
    }
    command(connection, command_id)?.ok_or_else(|| Error("editorial event unavailable".into()))
}

fn check_link(connection: &Connection, event: &EditorialEvent, identity: &str) -> Result<Task> {
    let EditorialChange::Link { finding, claim, .. } = &event.change else {
        return Err(Error("editorial chain root must link a finding".into()));
    };
    if event.link != event.id || occurrence(finding)? != identity {
        return Err(Error("editorial link identity mismatch".into()));
    }
    let task = finding.load(connection, &event.scope)?;
    if !claim.matches_target(&task.target) {
        return Err(Error(
            "editorial claim pin differs from the accepted finding's frozen target".into(),
        ));
    }
    Ok(task)
}

struct Chain {
    link: String,
    occurrence: String,
    change: EditorialChange,
}

fn parse_action(
    tx: &Transaction<'_>,
    scope: &EditorialScope,
    store_id: &str,
    workspace: Option<&Workspace>,
    action: &EditorialAction,
    id: &str,
) -> Result<Chain> {
    let head = match action {
        EditorialAction::Link { finding, role, .. } => {
            let task = finding.load(tx, scope)?;
            let claim = EditorialClaim::matching(&task, workspace)?;
            let occurrence = occurrence(finding)?;
            if let Some(prior) = latest(tx, scope, &occurrence)? {
                let prior = prior.event(scope, store_id)?;
                let root = by_id(tx, store_id, &prior.link)?.event(scope, store_id)?;
                check_link(tx, &root, &occurrence)?;
                if !matches!(prior.change, EditorialChange::Withdraw { .. }) {
                    return Err(Error("finding already has an active editorial link".into()));
                }
            }
            return Ok(Chain {
                link: id.into(),
                occurrence,
                change: EditorialChange::Link {
                    finding: Box::new(finding.clone()),
                    claim: Box::new(claim),
                    role: *role,
                },
            });
        }
        EditorialAction::Correct { head, .. } | EditorialAction::Withdraw { head, .. } => head,
    };
    let supplied = by_id(tx, store_id, head)?;
    let event = supplied.event(scope, store_id)?;
    let current = latest(tx, scope, &supplied.occurrence)?
        .ok_or_else(|| Error("editorial chain unavailable".into()))?
        .event(scope, store_id)?;
    if current.id != *head || matches!(current.change, EditorialChange::Withdraw { .. }) {
        return Err(Error("stale or closed editorial head".into()));
    }
    let root = by_id(tx, store_id, &event.link)?.event(scope, store_id)?;
    let task = check_link(tx, &root, &supplied.occurrence)?;
    let change = match action {
        EditorialAction::Correct { role, .. } => {
            let claim = EditorialClaim::matching(&task, workspace)?;
            if !matches!(&root.change, EditorialChange::Link { claim: pinned, .. } if **pinned == claim)
            {
                return Err(Error(
                    "editorial claim differs from the original link".into(),
                ));
            }
            EditorialChange::Correct {
                supersedes: head.clone(),
                role: *role,
            }
        }
        EditorialAction::Withdraw { .. } => EditorialChange::Withdraw {
            supersedes: head.clone(),
        },
        EditorialAction::Link { .. } => unreachable!("link returned its own chain"),
    };
    Ok(Chain {
        link: event.link,
        occurrence: supplied.occurrence,
        change,
    })
}

impl super::super::VerificationStore {
    /// Commits an explicit role, correction or withdrawal. Exact command replay
    /// returns an existing event even if the original workspace is no longer mounted.
    pub fn execute_editorial(
        &mut self,
        command_id: &str,
        scope: &EditorialScope,
        workspace: Option<&Workspace>,
        action: &EditorialAction,
    ) -> Result<EditorialEvent> {
        required(command_id, "editorial command ID")?;
        scope.validate()?;
        let (editor, reason, occurred_at) = action.annotation();
        required(editor, "editorial actor")?;
        required(reason, "editorial reason")?;
        let request = serde_json::to_string(&(scope, action))?;
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(storage)?;
        let store_id = store_id(&tx)?;
        if let Some(prior) = command(&tx, command_id)? {
            let event = prior.event(scope, &store_id)?;
            if prior.request != request {
                return Err(Error("conflicting editorial command ID".into()));
            }
            let root = by_id(&tx, &store_id, &event.link)?.event(scope, &store_id)?;
            check_link(&tx, &root, &prior.occurrence)?;
            return Ok(event);
        }
        let id = event_id(&store_id, command_id);
        let chain = parse_action(&tx, scope, &store_id, workspace, action, &id)?;
        let previous: i64 = tx.query_row(
            "SELECT COALESCE(MAX(sequence), 0) FROM editorial_events WHERE lab = ?1 AND solution = ?2",
            params![scope.lab, scope.solution],
            |row| row.get(0),
        ).map_err(storage)?;
        let sequence = previous
            .checked_add(1)
            .ok_or_else(|| Error("editorial sequence exhausted".into()))?;
        let recorded_at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| Error("editorial recording time is before the Unix epoch".into()))?
            .as_secs();
        let recorded_at = i64::try_from(recorded_at)
            .map_err(|_| Error("editorial recording time is out of range".into()))?;
        let event = EditorialEvent {
            id,
            scope: scope.clone(),
            link: chain.link,
            store_id,
            sequence: sequence as u64,
            recorded_at,
            occurred_at,
            editor: editor.into(),
            reason: reason.into(),
            change: chain.change,
        };
        let body = serde_json::to_string(&event)?;
        tx.execute(
            "INSERT INTO editorial_events(command_id, lab, solution, sequence, occurrence, request, body, checksum)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![command_id, scope.lab, scope.solution, sequence, chain.occurrence, request, body, checksum(&request, &body)?],
        ).map_err(storage)?;
        tx.commit().map_err(storage)?;
        Ok(event)
    }

    /// Reconstructs local editorial history and active links without opening research sources.
    pub fn editorial_at(
        &self,
        scope: &EditorialScope,
        through: u64,
    ) -> Result<EditorialProjection> {
        scope.validate()?;
        let tx = self.connection.unchecked_transaction().map_err(storage)?;
        let version: u32 = tx
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .map_err(storage)?;
        let mut projection = EditorialProjection {
            store_id: None,
            scope: scope.clone(),
            through,
            recorded_through: 0,
            events: Vec::new(),
            active: Vec::new(),
        };
        if version < 3 {
            return Ok(projection);
        }
        let identity = store_id(&tx)?;
        let mut statement = tx.prepare(
            "SELECT command_id, sequence, occurrence, request, body, checksum FROM editorial_events
             WHERE lab = ?1 AND solution = ?2 AND sequence <= ?3 ORDER BY sequence",
        ).map_err(storage)?;
        let mut active = BTreeMap::new();
        for stored in statement
            .query_map(
                params![
                    scope.lab,
                    scope.solution,
                    i64::try_from(through).unwrap_or(i64::MAX)
                ],
                row,
            )
            .map_err(storage)?
        {
            let stored = stored.map_err(storage)?;
            let event = stored.event(scope, &identity)?;
            if event.sequence != projection.recorded_through + 1 {
                return Err(Error(
                    "editorial history has a recording sequence gap".into(),
                ));
            }
            project(&tx, &mut active, stored.occurrence, &event)?;
            projection.recorded_through = event.sequence;
            projection.events.push(event);
        }
        projection.store_id = Some(identity);
        projection.active = active.into_values().collect();
        projection.active.sort_unstable_by_key(|link| link.sequence);
        Ok(projection)
    }
}

fn project(
    connection: &Connection,
    active: &mut BTreeMap<String, EditorialLink>,
    occurrence: String,
    event: &EditorialEvent,
) -> Result<()> {
    let stale =
        || Error("editorial history contains a stale or conflicting link transition".into());
    match &event.change {
        EditorialChange::Link {
            finding,
            claim,
            role,
        } => {
            check_link(connection, event, &occurrence)?;
            if active.contains_key(&occurrence) {
                return Err(stale());
            }
            active.insert(
                occurrence,
                EditorialLink {
                    link: event.link.clone(),
                    head: event.id.clone(),
                    sequence: event.sequence,
                    finding: finding.as_ref().clone(),
                    claim: claim.as_ref().clone(),
                    role: *role,
                    editor: event.editor.clone(),
                    reason: event.reason.clone(),
                },
            );
        }
        EditorialChange::Correct { supersedes, role } => {
            let active = active
                .get_mut(&occurrence)
                .filter(|link| link.link == event.link && link.head == *supersedes)
                .ok_or_else(stale)?;
            active.head = event.id.clone();
            active.sequence = event.sequence;
            active.editor.clone_from(&event.editor);
            active.reason.clone_from(&event.reason);
            active.role = *role;
        }
        EditorialChange::Withdraw { supersedes } => {
            active
                .remove(&occurrence)
                .filter(|link| link.link == event.link && link.head == *supersedes)
                .ok_or_else(stale)?;
        }
    }
    Ok(())
}
