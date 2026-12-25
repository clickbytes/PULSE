//! Portable solution contract. Local paths belong exclusively to the user's mapping.
mod archive;
pub mod compare;
pub mod data_schema;
pub mod draft;
mod draft_cli;
pub mod evidence;
pub mod experiment;
mod experiment_pin;
mod history_cli;
pub mod inventory;
mod manifest;
mod path_cli;
pub mod pins;
mod projection;
pub mod relations;
mod snapshot;
mod source;
pub mod staleness;
pub mod startup;
pub mod timeline;
use crate::git::{Error, Result};
pub use experiment_pin::*;
pub use manifest::*;
pub use projection::*;
use serde::{Deserialize, Serialize};
pub use snapshot::*;
pub use source::{digest, Local, Mapping, Provider};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

pub fn create(path: &Path, bytes: &[u8]) -> Result<()> {
    use std::io::Write;
    let mut f = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)?;
    f.write_all(bytes)?;
    f.sync_all()?;
    Ok(())
}

pub fn cli(args: &[String]) -> Result<serde_json::Value> {
    use serde_json::json;
    let [action, file, opts @ ..] = args else {
        return Err(Error("solution <command> <file>".into()));
    };
    if action == "draft" {
        return draft_cli::run(Path::new(file), opts);
    }
    let mut prior_map: Option<Mapping> = None;
    let mut map = Mapping::default();
    let mut state = None;
    let mut key = None;
    let mut sample = None;
    let mut experiment = None;
    let mut run = None;
    let mut view = None;
    let mut against = None;
    let mut replay = false;
    let mut offset = 0;
    let mut limit = 10;
    let mut path_query = path_cli::Query::default();
    let mut keep = false;
    let mut journal = None;
    let mut at = None;
    let mut through = u64::MAX;
    let mut seen = BTreeSet::new();
    let mut it = opts.iter();
    while let Some(k) = it.next() {
        if !seen.insert(k.as_str()) {
            return Err(Error(format!("repeated {k}")));
        }
        if k == "--replay" {
            replay = true;
            continue;
        }
        if k == "--keep" {
            keep = true;
            continue;
        }
        let v = it
            .next()
            .ok_or_else(|| Error(format!("missing value for {k}")))?;
        match k.as_str() {
            "--journal" => journal = Some(v),
            "--at" => {
                at = Some(
                    v.parse::<u64>()
                        .map_err(|_| Error("invalid --at sequence".into()))?,
                )
            }
            "--through" => {
                through = v
                    .parse()
                    .map_err(|_| Error("invalid --through sequence".into()))?
            }
            "--prior-map" => prior_map = Some(serde_json::from_slice(&fs::read(v)?)?),
            "--map" => map = serde_json::from_slice(&fs::read(v)?)?,
            "--state" => state = Some(Path::new(v)),
            "--select" => key = Some(v.clone()),
            "--sample" => sample = Some(v.clone()),
            "--experiment" => experiment = Some(v.as_str()),
            "--run" => run = Some(v.as_str()),
            "--view" => view = Some(v.as_str()),
            "--against" => against = Some(v.as_str()),
            "--offset" => offset = v.parse().map_err(|_| Error("invalid offset".into()))?,
            "--limit" => limit = v.parse().map_err(|_| Error("invalid limit".into()))?,
            _ if action == "path" => path_query.parse(k, v)?,
            _ => return Err(Error(format!("unknown option {k}"))),
        }
    }
    if !matches!(action.as_str(), "capture" | "lineage" | "history")
        && (experiment.is_some() || view.is_some() || (action != "diff" && sample.is_some()))
    {
        return Err(Error(
            "unexpected capture options (use solution lineage for experiment views or solution diff for document samples)".into(),
        ));
    }
    let allowed: &[&str] = match action.as_str() {
        "check" => &[],
        "inspect" | "reopen" => &["--map"],
        "lineage" => &["--map", "--replay", "--experiment", "--view", "--against"],
        "history" => &["--map", "--replay", "--experiment", "--run"],
        "capture" => &[
            "--map",
            "--state",
            "--keep",
            "--select",
            "--sample",
            "--view",
            "--experiment",
        ],
        "path" => &[
            "--map",
            "--journal",
            "--at",
            "--select",
            "--to",
            "--direction",
            "--kind",
            "--max-depth",
            "--max-edges",
            "--max-nodes",
        ],
        "neighbors" => &[
            "--map",
            "--journal",
            "--at",
            "--select",
            "--offset",
            "--limit",
        ],
        "reviews" => &["--journal", "--at", "--through"],
        "compare" => &["--map", "--state"],
        "diff" => &["--map", "--prior-map", "--state", "--select", "--sample"],
        _ => return Err(Error(format!("unknown solution command {action}"))),
    };
    if let Some(k) = seen.into_iter().find(|k| !allowed.contains(k)) {
        return Err(Error(format!("unexpected {k} for solution {action}")));
    }
    if action == "capture"
        && (experiment.is_some() || view.is_some())
        && (experiment.is_none() || view.is_none() || sample.is_none() || key.is_some())
    {
        return Err(Error(
            "experiment capture requires --experiment, --view and --sample without --select".into(),
        ));
    }
    if matches!(action.as_str(), "neighbors" | "path")
        && (journal.is_some() != at.is_some() || through != u64::MAX)
    {
        return Err(Error(format!(
            "{action} expects --journal FILE and --at SEQUENCE together, without --through"
        )));
    }
    let state = || state.ok_or_else(|| Error("--state FILE required".into()));
    if action == "reopen" {
        return Ok(json!(Workspace::reopen(Path::new(file), &map)?));
    }
    if matches!(action.as_str(), "lineage" | "history") {
        let id = experiment.ok_or_else(|| Error("--experiment ID required".into()))?;
        if against.is_some() && view.is_none() {
            return Err(Error("--against requires --view".into()));
        }
        let workspace = if replay {
            Workspace::reopen(Path::new(file), &map)?
        } else {
            Workspace::load(fs::read_to_string(file)?, &map)?
        };
        if action == "history" {
            return history_cli::project(&workspace, id, run);
        }
        return match (view, against) {
            (Some(left), Some(right)) => Ok(json!(workspace.experiment_overlap(id, left, right)?)),
            (Some(name), None) => Ok(json!(workspace.experiment_view(id, name)?)),
            _ => Ok(json!(workspace.experiment_lineage(id)?)),
        };
    }
    let raw = fs::read_to_string(file)?;
    let m = Manifest::parse(&raw)?;
    if action == "reviews" {
        let path = journal.ok_or_else(|| Error("--journal FILE required".into()))?;
        let cut = at.ok_or_else(|| Error("--at SEQUENCE required".into()))?;
        let bytes = fs::read(path)?;
        let reviews: timeline::ReviewJournal = serde_json::from_slice(&bytes)?;
        let overlay = reviews.at(&m.lab_id, &m.solution_id, cut, through)?;
        let impact = reviews.impact_at_changes(&m.lab_id, &m.solution_id, cut, through)?;
        return Ok(
            json!({"journal_sha256":digest(&bytes),"at":cut,"overlay":overlay,"impact":impact}),
        );
    }
    if action == "check" {
        return Ok(json!({"valid":true,"solution":m.solution_id,"nodes":m.nodes.len()}));
    }
    let mut w = Workspace::load(raw, &map)?;
    match action.as_str() {
        "neighbors" | "path" => {
            let key = key.ok_or_else(|| Error("--select document key required".into()))?;
            let mut review = None;
            if let (Some(path), Some(cut)) = (journal, at) {
                let bytes = fs::read(path)?;
                let journal: timeline::ReviewJournal = serde_json::from_slice(&bytes)?;
                let graph = journal.graph(&w, cut)?;
                review = Some(json!({"journal_sha256":digest(&bytes),"at":cut,"graph":graph}));
                w.relationships = graph.index;
            }
            if action == "path" {
                let report = path_query.run(&w.relationships, &key)?;
                return Ok(
                    json!({"review":review,"path":report,"unavailable":w.view.unavailable,"problems":w.view.problems}),
                );
            }
            let endpoint = w
                .relationships
                .endpoints(relations::EntityKind::Document, &key)
                .next()
                .ok_or_else(|| Error("document unavailable".into()))?;
            Ok(
                json!({"review":review,"endpoint":endpoint,"neighbors":w.relationships.neighbors(endpoint,None,offset,limit),"unavailable":w.view.unavailable,"problems":w.view.problems}),
            )
        }
        "inspect" => Ok(json!(w)),
        "capture" => {
            let output = state()?;
            if let (Some(experiment), Some(view), Some(sample)) =
                (experiment, view, sample.as_deref())
            {
                w.save_experiment_selection(output, keep, experiment, view, sample)?;
            } else {
                w.save_selection(output, keep, key, sample)?;
            }
            Ok(json!(Receipt::read(output)?))
        }
        "diff" => {
            let key = key.ok_or_else(|| Error("--select document key required".into()))?;
            let empty = Mapping::default();
            let comparison =
                w.compare_document_receipt_with(state()?, &key, sample.as_deref(), |r| {
                    let m = Manifest::parse(&r.manifest)?;
                    if m.lab_id != w.manifest.lab_id || m.solution_id != w.manifest.solution_id {
                        return Err(Error("different solution identity".into()));
                    }
                    Ok(prior_map.as_ref().unwrap_or(
                        if r.manifest_hash == w.receipt.manifest_hash {
                            &map
                        } else {
                            &empty
                        },
                    ))
                })?;
            Ok(json!(comparison.diff))
        }
        "compare" => Ok(json!(w.changes(&Receipt::read(state()?)?)?)),
        _ => Err(Error(format!("unknown solution command {action}"))),
    }
}
