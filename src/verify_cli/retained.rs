//! Inspect a recorded finding using an explicitly chosen retained snapshot.
use super::{json, paths, BTreeMap, Error, Mapping, Path, Result, Value, VerificationStore};
use pulse::verification::retained;

pub(super) fn run(database: &Path, mut args: BTreeMap<&str, &str>) -> Result<Value> {
    let task_id = required(&mut args, "--task")?;
    let attempt_id = required(&mut args, "--attempt")?;
    let receipt = Path::new(required(&mut args, "--receipt")?);
    let expected_store = args.remove("--store");
    if let Some(key) = args.keys().next() {
        return Err(Error(format!("unexpected evidence argument {key}")));
    }
    let database = paths::database_path(
        database,
        &Mapping::new(),
        &paths::protected_snapshot(receipt),
    )?;
    if !database.is_file() {
        return Err(Error("verification database not found".into()));
    }
    if !receipt.is_file() {
        return Err(Error("retained receipt not found".into()));
    }
    let store = VerificationStore::open_read_only(&database)?;
    let store_id = store.editorial_store_id()?;
    if expected_store.is_some_and(|expected| store_id.as_deref() != Some(expected)) {
        return Err(Error(
            "verification store identity does not match --store".into(),
        ));
    }
    let task = store
        .task(task_id)?
        .ok_or_else(|| Error("unknown verification task".into()))?;
    let attempt = task
        .attempts
        .iter()
        .find(|attempt| attempt.id == attempt_id)
        .ok_or_else(|| Error("unknown attempt for the selected verification task".into()))?;
    let finding = attempt
        .finding
        .as_ref()
        .ok_or_else(|| Error("the selected attempt has no recorded finding".into()))?;
    let recorded = attempt
        .observation
        .as_ref()
        .ok_or_else(|| Error("the selected finding has no recorded observation".into()))?;
    let report = retained::inspect(&task.target, receipt)?;
    Ok(json!({
        "store_id": store_id,
        "lab": task.target.lab(),
        "solution": task.target.solution(),
        "task": task.id,
        "attempt": attempt.id,
        "finding": finding.id,
        "assessment": attempt.assessment.as_ref().map(|assessment| {
            json!({"id": assessment.id, "decision": assessment.decision})
        }),
        "recorded": recorded,
        "retained": report
    }))
}

fn required<'a>(args: &mut BTreeMap<&str, &'a str>, key: &str) -> Result<&'a str> {
    args.remove(key)
        .ok_or_else(|| Error(format!("{key} required")))
}
