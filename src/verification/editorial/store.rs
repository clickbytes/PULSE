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
    require_identity(Some(&id))?;
    Ok(id)
}

pub(super) fn require_identity(id: Option<&str>) -> Result<&str> {
    let id = id.ok_or_else(|| Error("editorial candidates require a migrated database; open it explicitly for writing first".into()))?;
    if id.len() != 32
        || !id
            .bytes()
            .all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f'))
    {
        return Err(Error("invalid editorial store identity".into()));
    }
    Ok(id)
}

fn available_store_id(connection: &Connection) -> Result<Option<String>> {
    let version: u32 = connection
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .map_err(storage)?;
    if version < 3 {
        Ok(None)
    } else {
        store_id(connection).map(Some)
    }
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

fn check_link<'a>(
    connection: &Connection,
    event: &EditorialEvent,
    identity: &str,
    validated_tasks: &'a [Task],
) -> Result<std::borrow::Cow<'a, Task>> {
    let EditorialChange::Link { finding, claim, .. } = &event.change else {
        return Err(Error("editorial chain root must link a finding".into()));
    };
    if event.link != event.id || occurrence(finding)? != identity {
        return Err(Error("editorial link identity mismatch".into()));
    }
    // The inbox passes its already validated tasks from this read transaction,
    // still ordered by the primary key. Use the original scoped loader on a miss.
    let task = match validated_tasks.binary_search_by(|task| task.id.cmp(&finding.task)) {
        Ok(index) => {
            let task = &validated_tasks[index];
            finding.in_store(&event.store_id)?;
            check_task_scope(task, &event.scope)?;
            finding.check_attempt(task, &event.store_id)?;
            std::borrow::Cow::Borrowed(task)
        }
        Err(_) => {
            std::borrow::Cow::Owned(finding.load(connection, &event.scope, &event.store_id)?)
        }
    };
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
            let task = finding.load(tx, scope, store_id)?;
            let claim = EditorialClaim::matching(&task, workspace)?;
            let occurrence = occurrence(finding)?;
            if let Some(prior) = latest(tx, scope, &occurrence)? {
                let prior = prior.event(scope, store_id)?;
                let root = by_id(tx, store_id, &prior.link)?.event(scope, store_id)?;
                check_link(tx, &root, &occurrence, &[])?;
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
    let task = check_link(tx, &root, &supplied.occurrence, &[])?;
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
    /// Reads the editorial identity from a consistent snapshot. Legacy stores have none.
    pub fn editorial_store_id(&self) -> Result<Option<String>> {
        let tx = self.connection.unchecked_transaction().map_err(storage)?;
        available_store_id(&tx)
    }

    /// Reads a candidate and its issuing identity in one transaction, without migration or writes.
    pub fn editorial_candidate(
        &self,
        scope: &EditorialScope,
        task: &str,
        attempt: &str,
    ) -> Result<AcceptedFindingRef> {
        scope.validate()?;
        let tx = self.connection.unchecked_transaction().map_err(storage)?;
        let identity = available_store_id(&tx)?;
        let store_id = require_identity(identity.as_deref())?;
        let task = scoped_task(&tx, scope, task)?;
        AcceptedFindingRef::from_task(store_id, &task, attempt)
    }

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
        if let EditorialAction::Link { finding, .. } = action {
            finding.in_store(&store_id)?;
        }
        if let Some(prior) = command(&tx, command_id)? {
            let event = prior.event(scope, &store_id)?;
            if prior.request != request {
                return Err(Error("conflicting editorial command ID".into()));
            }
            let root = by_id(&tx, &store_id, &event.link)?.event(scope, &store_id)?;
            check_link(&tx, &root, &prior.occurrence, &[])?;
            return Ok(event);
        }
        let history = walk_history(&tx, scope, &store_id, u64::MAX, &[], |_| {})?;
        let id = event_id(&store_id, command_id);
        let chain = parse_action(&tx, scope, &store_id, workspace, action, &id)?;
        let sequence = i64::try_from(history.recorded_through)
            .ok()
            .and_then(|previous| previous.checked_add(1))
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
        #[cfg(test)]
        recovery::abort_at("before commit", command_id);
        tx.commit().map_err(storage)?;
        #[cfg(test)]
        recovery::abort_at("after commit", command_id);
        Ok(event)
    }

    /// Reconstructs local editorial history and active links without opening research sources.
    pub fn editorial_at(
        &self,
        scope: &EditorialScope,
        through: u64,
    ) -> Result<EditorialProjection> {
        let tx = self.connection.unchecked_transaction().map_err(storage)?;
        Self::read_editorial(&tx, scope, through, &[])
    }

    pub(in crate::verification) fn read_editorial(
        connection: &Connection,
        scope: &EditorialScope,
        through: u64,
        validated_tasks: &[Task],
    ) -> Result<EditorialProjection> {
        scope.validate()?;
        let mut projection = EditorialProjection {
            store_id: None,
            scope: scope.clone(),
            through,
            recorded_through: 0,
            events: Vec::new(),
            active: Vec::new(),
        };
        let Some(identity) = available_store_id(connection)? else {
            return Ok(projection);
        };
        let state = walk_history(
            connection,
            scope,
            &identity,
            through,
            validated_tasks,
            |event| projection.events.push(event),
        )?;
        projection.store_id = Some(identity);
        projection.recorded_through = state.recorded_through;
        projection.active = state.active.into_values().collect();
        projection.active.sort_unstable_by_key(|link| link.sequence);
        Ok(projection)
    }
}

#[cfg(test)]
mod recovery;

#[derive(Default)]
struct LedgerState {
    recorded_through: u64,
    active: BTreeMap<String, EditorialLink>,
}

fn walk_history(
    connection: &Connection,
    scope: &EditorialScope,
    identity: &str,
    through: u64,
    validated_tasks: &[Task],
    mut completed: impl FnMut(EditorialEvent),
) -> Result<LedgerState> {
    let mut statement = connection
        .prepare_cached(
            "SELECT command_id, sequence, occurrence, request, body, checksum FROM editorial_events
             WHERE lab = ?1 AND solution = ?2 AND sequence <= ?3 ORDER BY sequence",
        )
        .map_err(storage)?;
    let mut state = LedgerState::default();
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
        let event = stored.event(scope, identity)?;
        if event.sequence != state.recorded_through + 1 {
            return Err(Error(
                "editorial history has a recording sequence gap".into(),
            ));
        }
        project(
            connection,
            &mut state.active,
            stored.occurrence,
            &event,
            validated_tasks,
        )?;
        state.recorded_through = event.sequence;
        completed(event);
    }
    Ok(state)
}

fn project(
    connection: &Connection,
    active: &mut BTreeMap<String, EditorialLink>,
    occurrence: String,
    event: &EditorialEvent,
    validated_tasks: &[Task],
) -> Result<()> {
    let stale =
        || Error("editorial history contains a stale or conflicting link transition".into());
    match &event.change {
        EditorialChange::Link {
            finding,
            claim,
            role,
        } => {
            check_link(connection, event, &occurrence, validated_tasks)?;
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
