use pulse::{
    git::{Error, Result},
    verification::{
        editorial::{
            challenges::{ChallengeChange, ChallengeChanges, ChallengeStatus, EditorialCut},
            EditorialChange, EditorialEvent, EditorialScope,
        },
        VerificationStore,
    },
};
use serde::{de::IgnoredAny, Deserialize, Serialize};
use serde_json::{json, Value};
use std::{fs::File, io::Read, path::Path};

const MAX_CUT_BYTES: u64 = 4 * 1024 * 1024;
const MAX_LIMIT: usize = 100;
const DEFAULT_LIMIT: usize = 25;

pub(super) fn run(
    path: &Path,
    scope: &EditorialScope,
    since: Option<&Path>,
    offset: Option<&str>,
    limit: Option<&str>,
) -> Result<Value> {
    if since.is_none() && (offset.is_some() || limit.is_some()) {
        return Err(Error("--offset and --limit require --since".into()));
    }
    let offset = number(offset, "--offset", 0)?;
    let limit = number(limit, "--limit", DEFAULT_LIMIT)?;
    if !(1..=MAX_LIMIT).contains(&limit) {
        return Err(Error(format!("--limit must be between 1 and {MAX_LIMIT}")));
    }
    let previous = since.map(read_cut).transpose()?;
    let history = VerificationStore::open_read_only(path)?.editorial_at(scope, u64::MAX)?;
    let cut = EditorialCut::from_projection(&history)?;
    let comparison = previous
        .as_ref()
        .map(|previous| history.challenge_changes(previous))
        .transpose()?
        .map(|changes| summarize(changes, offset, limit));
    Ok(json!({"cut": cut, "comparison": comparison}))
}

fn number(raw: Option<&str>, flag: &str, default: usize) -> Result<usize> {
    let Some(raw) = raw else { return Ok(default) };
    if !raw.is_empty() && raw.bytes().all(|byte| byte.is_ascii_digit()) {
        if let Ok(number) = raw.parse() {
            return Ok(number);
        }
    }
    Err(Error(format!("{flag} requires a nonnegative integer")))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CutResponse {
    cut: EditorialCut,
    // The earlier response can contain paged comparison rows. Skip them.
    #[serde(rename = "comparison", default)]
    _comparison: Option<IgnoredAny>,
}

fn read_cut(locator: &Path) -> Result<EditorialCut> {
    let path = locator.canonicalize()?;
    let check = |metadata: std::fs::Metadata| {
        if !metadata.is_file() || metadata.len() > MAX_CUT_BYTES {
            return Err(Error(
                "review point must be a regular file no larger than 4 MiB".into(),
            ));
        }
        Ok(())
    };
    check(path.metadata()?)?;
    let file = File::open(path)?;
    check(file.metadata()?)?;
    let mut bytes = Vec::new();
    file.take(MAX_CUT_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_CUT_BYTES {
        return Err(Error("review point file exceeds 4 MiB".into()));
    }
    serde_json::from_slice::<EditorialCut>(&bytes)
        .or_else(|_| serde_json::from_slice::<CutResponse>(&bytes).map(|response| response.cut))
        .map_err(|error| Error(format!("invalid editorial review point: {error}")))
}

#[derive(Default, Serialize)]
struct Counts {
    new: usize,
    updated: usize,
    unchanged: usize,
    removed: usize,
    transient: usize,
}

fn summarize(changes: ChallengeChanges<'_>, offset: usize, limit: usize) -> Value {
    let total = changes.rows.len();
    let mut counts = Counts::default();
    for row in &changes.rows {
        match row.status {
            ChallengeStatus::New => counts.new += 1,
            ChallengeStatus::Updated => counts.updated += 1,
            ChallengeStatus::Unchanged => counts.unchanged += 1,
            ChallengeStatus::Removed => counts.removed += 1,
            ChallengeStatus::Transient => counts.transient += 1,
        }
    }
    let rows: Vec<_> = changes
        .rows
        .iter()
        .skip(offset)
        .take(limit)
        .map(row)
        .collect();
    let next_offset = offset.checked_add(rows.len()).filter(|next| *next < total);
    json!({
        "scope": changes.scope, "store_id": changes.store_id,
        "after": changes.after, "through": changes.through,
        "counts": counts, "page": {"offset": offset, "limit": limit, "total": total, "next_offset": next_offset},
        "rows": rows,
    })
}

fn row(row: &ChallengeChange<'_>) -> Value {
    json!({
        "status": row.status,
        "link": row.link,
        "previous_head": row.previous_head.map(head),
        "current_head": head(row.current_head),
        "became_challenge": row.became_challenge.map(head),
        "effective_role": row.effective_role,
        "finding": {
            "task": row.finding.task, "attempt": row.finding.attempt,
            "finding": row.finding.finding, "assessment": row.finding.assessment,
            "input_hash": row.finding.input_hash, "record_hash": row.finding.record_hash,
        },
    })
}

fn head(event: &EditorialEvent) -> Value {
    let role = match &event.change {
        EditorialChange::Link { role, .. } | EditorialChange::Correct { role, .. } => Some(*role),
        EditorialChange::Withdraw { .. } => None,
    };
    json!({"id": event.id, "sequence": event.sequence, "role": role})
}
