use super::{draft::ClaimDraft, Error, Mapping, Result, Workspace};
use crate::verification::{paths, FrozenSample};
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs, path::Path};

pub(super) fn run(file: &Path, opts: &[String]) -> Result<Value> {
    let mut args = BTreeMap::new();
    for pair in opts.chunks(2) {
        let [key, value] = pair else {
            return Err(Error("draft options require values".into()));
        };
        if !key.starts_with("--")
            || value.starts_with("--")
            || value.is_empty()
            || args.insert(key.as_str(), value.as_str()).is_some()
        {
            return Err(Error(format!("invalid or repeated draft option {key}")));
        }
    }
    let input = args
        .remove("--input")
        .ok_or_else(|| Error("--input JSON required".into()))?;
    let mapping = args.remove("--map");
    let selection = (
        args.remove("--select"),
        args.remove("--experiment"),
        args.remove("--view"),
        args.remove("--sample"),
    );
    let export = match (args.remove("--out"), args.remove("--confirm")) {
        (None, None) => None,
        (Some(path), Some(hash)) => Some((Path::new(path), hash)),
        _ => return Err(Error("--out and --confirm required together".into())),
    };
    if let Some(key) = args.keys().next() {
        return Err(Error(format!("unknown draft option {key}")));
    }
    let draft: ClaimDraft = serde_json::from_slice(&fs::read(input)?)?;
    let mut protected = vec![file.to_owned(), input.into()];
    let map = if let Some(path) = mapping {
        protected.push(path.into());
        serde_json::from_slice(&fs::read(path)?)?
    } else {
        Mapping::new()
    };
    let w = Workspace::load(fs::read_to_string(file)?, &map)?;
    let frozen = match selection {
        (None, None, None, None) => None,
        (Some(key), None, None, Some(sample)) => {
            Some(FrozenSample::from_workspace(&w, key, sample)?)
        }
        (None, Some(id), Some(view), Some(sample)) => {
            Some(FrozenSample::from_experiment(&w, id, view, sample)?)
        }
        _ => {
            return Err(Error(
                "choose one document or experiment view and one sample".into(),
            ))
        }
    };
    let preview = draft.preview(&w, frozen.as_ref())?;
    if let Some((path, hash)) = export {
        if preview.confirmation() != hash {
            return Err(Error(
                "draft confirmation changed; review the new preview".into(),
            ));
        }
        paths::current_manifest(Some(file), &w.receipt.manifest_hash, &w.receipt.manifest)?;
        preview.export(&w, path, &protected)?;
    }
    Ok(json!({"preview":preview, "exported":export.is_some()}))
}
