use pulse::{
    git::{Error, Result},
    solution::Workspace,
    verification::{
        handoff::study as resolve_study,
        inbox::{
            CheckPhase, Inbox, InboxCounts, InboxHandoffPhase, InboxItem, InboxReason, InboxRecord,
            InboxRow, InboxSnapshot, InboxStatus, SourceAvailability,
        },
        paths, VerificationStore,
    },
};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

const MAX_LIMIT: usize = 100;

pub(super) fn run(path: &Path, mut args: BTreeMap<&str, &str>) -> Result<Value> {
    let manifest = required_path(&mut args, "--manifest")?;
    let mapping = required_path(&mut args, "--map")?;
    let study = args.remove("--study");
    let status = args.remove("--status").map(parse_status).transpose()?;
    let offset = number(args.remove("--offset"), "--offset", 0)?;
    let limit = number(args.remove("--limit"), "--limit", 25)?;
    if !(1..=MAX_LIMIT).contains(&limit) {
        return Err(Error(format!("--limit must be between 1 and {MAX_LIMIT}")));
    }
    if let Some(key) = args.keys().next() {
        return Err(Error(format!("unexpected argument {key}")));
    }
    if !path.is_file() {
        return Err(Error("verification database not found".into()));
    }
    let raw = std::fs::read_to_string(&manifest)?;
    let map = serde_json::from_slice(&std::fs::read(&mapping)?)?;
    let database = paths::database_path(path, &map, &[manifest, mapping])?;
    let workspace = Workspace::load(raw, &map)?;
    if let Some(id) = study {
        resolve_study(&workspace, id)
            .map_err(|_| Error("unknown research study in this solution".into()))?;
    }
    let snapshot = VerificationStore::open_read_only(&database)?
        .inbox_snapshot(&workspace)
        .map_err(|error| Error(error.to_string()))?;
    let inbox = Inbox::project(&workspace, &snapshot)?;
    let groups = || {
        inbox
            .groups
            .iter()
            .filter(|group| study.is_none_or(|id| group.study.as_deref() == Some(id)))
    };
    let mut counts = InboxCounts::default();
    for group in groups() {
        counts.work += group.counts.work;
        counts.decisions += group.counts.decisions;
        counts.blocked += group.counts.blocked;
        counts.recorded += group.counts.recorded;
    }
    let matching = || {
        groups().flat_map(|group| {
            group
                .rows
                .iter()
                .filter(move |row| status.is_none_or(|status| row.status == status))
                .map(|row| (group.study.as_deref(), row))
        })
    };
    let total = matching().count();
    let rows = matching()
        .skip(offset)
        .take(limit)
        .map(|(study, row)| render_row(&inbox, &snapshot, study, row))
        .collect::<Result<Vec<_>>>()?;
    let next_offset = offset.checked_add(rows.len()).filter(|next| *next < total);
    Ok(json!({
        "scope": inbox.scope,
        "store_id": inbox.store_id,
        "manifest_hash": workspace.receipt.manifest_hash,
        "study": study,
        "status": status.map(status_name),
        "sources": {
            "verification": true,
            "handoffs": inbox.exchange_available,
            "editorial": inbox.editorial_available,
            "editorial_through": snapshot.editorial.as_ref().map(|view| view.recorded_through),
        },
        "counts": {
            "work": counts.work, "decisions": counts.decisions, "blocked": counts.blocked,
            "recorded": counts.recorded,
        },
        "page": { "offset": offset, "limit": limit, "total": total, "next_offset": next_offset },
        "rows": rows,
    }))
}

fn required_path(args: &mut BTreeMap<&str, &str>, key: &str) -> Result<PathBuf> {
    args.remove(key)
        .map(PathBuf::from)
        .ok_or_else(|| Error(format!("{key} required")))
}

fn number(value: Option<&str>, key: &str, default: usize) -> Result<usize> {
    let Some(value) = value else {
        return Ok(default);
    };
    if value.bytes().all(|byte| byte.is_ascii_digit()) {
        if let Ok(value) = value.parse() {
            return Ok(value);
        }
    }
    Err(Error(format!("{key} requires a nonnegative integer")))
}

fn parse_status(status: &str) -> Result<InboxStatus> {
    match status {
        "work" => Ok(InboxStatus::Work),
        "decision" => Ok(InboxStatus::Decision),
        "blocked" => Ok(InboxStatus::Blocked),
        "recorded" => Ok(InboxStatus::Recorded),
        _ => Err(Error(
            "--status requires work, decision, blocked or recorded".into(),
        )),
    }
}

fn status_name(status: InboxStatus) -> &'static str {
    match status {
        InboxStatus::Work => "work",
        InboxStatus::Decision => "decision",
        InboxStatus::Blocked => "blocked",
        InboxStatus::Recorded => "recorded",
    }
}

fn render_row(
    inbox: &Inbox,
    snapshot: &InboxSnapshot,
    study: Option<&str>,
    row: &InboxRow,
) -> Result<Value> {
    let source = match row.source {
        SourceAvailability::Exact => "exact",
        SourceAvailability::Missing => "missing",
        SourceAvailability::Changed => "changed",
    };
    let reason = match &row.reason {
        Some(InboxReason::ObservationUnavailable) => Some("observation_unavailable"),
        Some(InboxReason::HandoffBlocked(_)) => Some("handoff_prerequisite_failed"),
        None => None,
    };
    let (kind, id, record) = match &row.item {
        InboxItem::Check { reference, phase } => {
            let (phase, decision) = match phase {
                CheckPhase::Run => ("run", None),
                CheckPhase::Propose => ("propose", None),
                CheckPhase::Review => ("review", None),
                CheckPhase::Assessed(decision) => ("assessed", Some(*decision)),
                CheckPhase::Unavailable => ("unavailable", None),
            };
            (
                "check",
                &reference.task,
                json!({
                    "task": reference.task, "attempt": reference.attempt,
                    "finding": reference.finding, "assessment": reference.assessment,
                    "input_hash": reference.input_hash, "record_hash": reference.record_hash,
                    "phase": phase, "assessment_decision": decision,
                }),
            )
        }
        InboxItem::Handoff { reference, phase } => {
            let Some(InboxRecord::Handoff(record)) = inbox.record(snapshot, &row.key) else {
                return Err(Error("inbox handoff identity changed".into()));
            };
            let phase = match phase {
                InboxHandoffPhase::Pending(phase) => json!(phase),
                InboxHandoffPhase::Responded => json!("responded"),
                InboxHandoffPhase::Withdrawn => json!("withdrawn"),
            };
            (
                "handoff",
                &reference.handoff,
                json!({
                    "handoff": reference.handoff, "task": reference.task, "attempt": reference.attempt,
                    "finding": record.payload.finding, "assessment": record.payload.assessment,
                    "approval": record.approval.as_ref().map(|item| &item.id),
                    "delivery": record.delivery.as_ref().map(|item| &item.id),
                    "response": record.response.as_ref().map(|item| &item.id),
                    "withdrawal": record.withdrawal.as_ref().map(|item| &item.id),
                    "input_hash": reference.input_hash, "record_hash": reference.record_hash, "phase": phase,
                }),
            )
        }
        InboxItem::Editorial { reference, role } => (
            "editorial",
            &reference.link,
            json!({
                "link": reference.link, "head": reference.head, "sequence": reference.sequence,
                "finding": {
                    "task": reference.finding.task, "attempt": reference.finding.attempt,
                    "finding": reference.finding.finding, "assessment": reference.finding.assessment,
                    "input_hash": reference.finding.input_hash, "record_hash": reference.finding.record_hash,
                },
                "record_hash": reference.record_hash, "role": role,
            }),
        ),
    };
    Ok(json!({
        "key": { "kind": kind, "id": id }, "study": study,
        "status": status_name(row.status), "source": source, "reason": reason, "record": record,
    }))
}
