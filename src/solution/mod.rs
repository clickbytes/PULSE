//! Portable solution contract. Local paths belong exclusively to the user's mapping.
mod archive;
mod manifest;
mod projection;
pub mod relations;
mod snapshot;
mod source;
use crate::git::{Error, Result};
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
    let mut map = Mapping::default();
    let mut state = None;
    let mut key = None;
    let mut sample = None;
    let mut keep = false;
    let mut it = opts.iter();
    while let Some(k) = it.next() {
        if k == "--keep" {
            keep = true;
            continue;
        }
        let v = it
            .next()
            .ok_or_else(|| Error(format!("missing value for {k}")))?;
        match k.as_str() {
            "--map" => map = serde_json::from_slice(&fs::read(v)?)?,
            "--state" => state = Some(Path::new(v)),
            "--select" => key = Some(v.clone()),
            "--sample" => sample = Some(v.clone()),
            _ => return Err(Error(format!("unknown option {k}"))),
        }
    }
    let state = || state.ok_or_else(|| Error("--state FILE required".into()));
    if action == "reopen" {
        return Ok(json!(Workspace::reopen(Path::new(file), &map)?));
    }
    let raw = fs::read_to_string(file)?;
    let m = Manifest::parse(&raw)?;
    if action == "check" {
        return Ok(json!({"valid":true,"solution":m.solution_id,"nodes":m.nodes.len()}));
    }
    let mut w = Workspace::load(raw, &map)?;
    match action.as_str() {
        "inspect" => Ok(json!(w)),
        "capture" => {
            w.select(key)?;
            w.receipt.sample = sample;
            w.save(state()?, keep)?;
            Ok(json!(Receipt::read(state()?)?))
        }
        "compare" => Ok(json!(w.changes(&Receipt::read(state()?)?)?)),
        _ => Err(Error(format!("unknown solution command {action}"))),
    }
}
