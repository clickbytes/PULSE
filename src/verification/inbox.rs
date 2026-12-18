//! One consistent, read-only view of the local verification sources.

use super::{
    editorial::{EditorialProjection, EditorialScope},
    handoff::{self, Exchange},
    read_tasks, storage, Task, VerificationStore,
};
use crate::{git::Error, solution::Workspace};
use serde::Serialize;
use std::{collections::BTreeMap, fmt};

pub mod project;
pub use project::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HandoffPhase {
    Approve,
    Deliver,
    Respond,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(tag = "status", content = "detail", rename_all = "snake_case")]
pub enum HandoffEligibility {
    Available(HandoffPhase),
    Blocked { phase: HandoffPhase, reason: String },
    Recorded,
}

#[derive(Debug, Serialize)]
pub struct InboxSnapshot {
    pub scope: EditorialScope,
    pub store_id: Option<String>,
    pub tasks: Vec<Task>,
    pub exchange_available: bool,
    pub exchange: Exchange,
    pub handoff_actions: BTreeMap<String, HandoffEligibility>,
    pub editorial: Option<EditorialProjection>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InboxSource {
    Store,
    Tasks,
    Exchange,
    Editorial,
}

#[derive(Debug)]
pub struct InboxError {
    pub source: InboxSource,
    pub error: Error,
}

impl fmt::Display for InboxError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "inbox {:?}: {}", self.source, self.error)
    }
}

impl std::error::Error for InboxError {}

fn source(source: InboxSource) -> impl FnOnce(Error) -> InboxError {
    move |error| InboxError { source, error }
}

impl VerificationStore {
    pub fn inbox_snapshot(&self, workspace: &Workspace) -> Result<InboxSnapshot, InboxError> {
        self.read_inbox(workspace, || {})
    }

    fn read_inbox(
        &self,
        workspace: &Workspace,
        after_tasks: impl FnOnce(),
    ) -> Result<InboxSnapshot, InboxError> {
        let scope = EditorialScope::from_workspace(workspace);
        let tx = self
            .connection
            .unchecked_transaction()
            .map_err(storage)
            .map_err(source(InboxSource::Store))?;
        let version: u32 = tx
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .map_err(storage)
            .map_err(source(InboxSource::Store))?;
        let tasks: Vec<Task> = read_tasks(&tx)
            .map_err(source(InboxSource::Tasks))?
            .into_iter()
            .filter(|task| {
                task.target.lab() == scope.lab && task.target.solution() == scope.solution
            })
            .collect();
        after_tasks();
        let exchange_available = version >= 2;
        let (exchange, handoff_actions) = if exchange_available {
            handoff::read_inbox_exchange(&tx, workspace).map_err(source(InboxSource::Exchange))?
        } else {
            (
                Exchange {
                    enabled: false,
                    generation: 0,
                    records: Vec::new(),
                },
                BTreeMap::new(),
            )
        };
        let projection = Self::read_editorial(&tx, &scope, u64::MAX, &tasks)
            .map_err(source(InboxSource::Editorial))?;
        let store_id = projection.store_id.clone();
        tx.commit()
            .map_err(storage)
            .map_err(source(InboxSource::Store))?;
        Ok(InboxSnapshot {
            scope,
            tasks,
            store_id,
            exchange_available,
            exchange,
            handoff_actions,
            editorial: projection.store_id.is_some().then_some(projection),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{solution::Mapping, verification::handoff::HandoffAction};

    #[test]
    fn inbox_snapshot_keeps_same_sqlite_read_view_after_writer_commits() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("store.sqlite");
        let workspace = Workspace::load(
            include_str!("../../docs/examples/solution/research.solution.json").into(),
            &Mapping::new(),
        )
        .unwrap();
        let mut writer = VerificationStore::open(&path).unwrap();
        writer
            .connection
            .pragma_update(None, "journal_mode", "WAL")
            .unwrap();
        let reader = VerificationStore::open_read_only(&path).unwrap();
        let prior = reader
            .read_inbox(&workspace, || {
                writer
                    .execute_handoff(
                        "enable",
                        &workspace,
                        &HandoffAction::SetEnabled {
                            enabled: true,
                            actor: "owner".into(),
                        },
                    )
                    .unwrap();
            })
            .unwrap();
        assert_eq!(prior.exchange.generation, 0);
        assert!(!prior.exchange.enabled);
        let latest = reader.inbox_snapshot(&workspace).unwrap();
        assert_eq!(latest.exchange.generation, 1);
        assert!(latest.exchange.enabled);
        assert_eq!(latest.store_id, prior.store_id);
    }
}
