//! Trusted creation of a frozen check from a captured solution selection.
//! No caller-supplied target is deserialized from the command line.
mod editorial;
mod inbox;
mod retained;
mod review_args;
use pulse::git::{Error, Result};
use pulse::solution::{Mapping, Workspace};
use pulse::verification::{paths, Action, Decision, FrozenSample, VerificationStore};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub fn run(args: &[String]) -> Result<Value> {
    let [action, db, rest @ ..] = args else {
        return Err(Error("verify <operation> <database> [options]".into()));
    };
    let mut args = BTreeMap::new();
    for pair in rest.chunks(2) {
        let [k, v] = pair else {
            return Err(Error("expected --option value".into()));
        };
        if !k.starts_with("--")
            || v.trim().is_empty()
            || args.insert(k.as_str(), v.as_str()).is_some()
        {
            return Err(Error(format!("invalid or repeated argument {k}")));
        }
    }
    let take = |map: &mut BTreeMap<&str, &str>, key: &str| {
        map.remove(key)
            .map(str::to_owned)
            .ok_or_else(|| Error(format!("{key} required")))
    };
    let path = Path::new(db);
    if action == "inbox" {
        return inbox::run(path, args);
    }
    if action == "evidence" {
        return retained::run(path, args);
    }
    if action == "migrate" {
        if !args.is_empty() || !path.is_file() {
            return Err(Error(
                "verify migrate requires an existing verification database only".into(),
            ));
        }
        let current = VerificationStore::open_read_only(path)?.editorial_store_id()?;
        let store_id = if current.is_none() {
            VerificationStore::open(path)?.editorial_store_id()?
        } else {
            current
        };
        return Ok(json!({"store_id":store_id}));
    }
    if matches!(
        action.as_str(),
        "candidate" | "history" | "editorial" | "challenges"
    ) {
        return editorial::run(action, path, args);
    }
    if matches!(action.as_str(), "handoff" | "receive" | "audit") {
        if !path.is_file() {
            return Err(Error("verification database not found".into()));
        }
        let id = take(&mut args, "--id")?;
        if action == "audit" {
            if !args.is_empty() {
                return Err(Error("audit needs only --id".into()));
            }
            return Ok(json!(VerificationStore::open_read_only(path)?.handoff(&id)?));
        }
        let manifest = PathBuf::from(take(&mut args, "--manifest")?);
        let mapping = PathBuf::from(take(&mut args, "--map")?);
        let raw = std::fs::read_to_string(&manifest)?;
        let map = serde_json::from_slice(&std::fs::read(&mapping)?)?;
        let workspace = Workspace::load(raw, &map)?;
        let database = paths::database_path(path, &map, &[manifest, mapping])?;
        if action == "receive" {
            let recipient = take(&mut args, "--recipient")?;
            if !args.is_empty() {
                return Err(Error("unexpected receive option".into()));
            }
            let m = &workspace.manifest;
            let key = format!("{}/{}/{recipient}", m.lab_id, m.solution_id);
            let endpoint = workspace
                .relationships
                .endpoints(pulse::solution::relations::EntityKind::Study, &key)
                .next()
                .ok_or_else(|| Error("unknown recipient".into()))?;
            return Ok(json!(VerificationStore::open_read_only(&database)?
                .handoff_for(&workspace, endpoint, &id)?));
        }
        let command = serde_json::from_str(&take(&mut args, "--action")?)?;
        if !args.is_empty() {
            return Err(Error("unexpected handoff option".into()));
        }
        return Ok(json!(
            VerificationStore::open(&database)?.execute_handoff(&id, &workspace, &command)?
        ));
    }
    if action == "list" && args.is_empty() {
        if !path.is_file() {
            return Err(Error("verification database not found".into()));
        }
        return Ok(json!(VerificationStore::open_read_only(path)?.tasks()?));
    }
    let command = take(&mut args, "--id")?;
    let (request, database) = if action == "queue" {
        let receipt = PathBuf::from(take(&mut args, "--receipt")?);
        let mut protected = paths::protected_snapshot(&receipt).to_vec();
        let map: Mapping = match args.remove("--map") {
            Some(p) => {
                protected.push(PathBuf::from(p));
                serde_json::from_slice(&std::fs::read(p)?)?
            }
            None => Mapping::new(),
        };
        let w = Workspace::reopen(&receipt, &map)?;
        let target = FrozenSample::from_receipt(&w)?;
        let request = Action::Queue {
            target: Box::new(target),
            requested_by: take(&mut args, "--actor")?,
        };
        (request, paths::database_path(path, &map, &protected)?)
    } else {
        if !path.is_file() {
            return Err(Error("verification database not found".into()));
        }
        let task = take(&mut args, "--task")?;
        let attempt = take(&mut args, "--attempt")?;
        let request = match action.as_str() {
            "run" => Action::Run { task, attempt },
            "propose" => Action::Propose {
                task,
                attempt,
                author: take(&mut args, "--actor")?,
            },
            "retry" => Action::Retry {
                task,
                attempt,
                requested_by: take(&mut args, "--actor")?,
            },
            "accept" | "dismiss" => Action::Assess {
                task,
                attempt,
                finding: take(&mut args, "--finding")?,
                decision: if action == "accept" {
                    Decision::Accept
                } else {
                    Decision::Dismiss
                },
                reviewer: take(&mut args, "--actor")?,
                reason: take(&mut args, "--reason")?,
                record: review_args::take(&mut args)?,
            },
            _ => return Err(Error(format!("unknown verification operation {action}"))),
        };
        (request, path.to_owned())
    };
    if let Some(key) = args.keys().next() {
        return Err(Error(format!("unexpected argument {key}")));
    }
    Ok(json!(
        VerificationStore::open(&database)?.execute(&command, &request)?
    ))
}
