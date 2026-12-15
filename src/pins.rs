//! Pinned inputs. A consumer lists where each table came from (repo, commit, path, sha256).
//! This verifies each pin, compares it with the source's current head and lists what the source
//! added since the pin.
use crate::git::{Error, Git, Result};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The `provenance` array of a generated data file such as `window.HL3_DATA = {...};`.
pub fn parse_provenance(text: &str) -> Result<Vec<Value>> {
    let (a, b) = (text.find('{'), text.rfind('}'));
    let (Some(a), Some(b)) = (a, b) else {
        return Err(Error("no JSON object in the provenance file".into()));
    };
    if a >= b {
        return Err(Error("no JSON object in the provenance file".into()));
    }
    let v: Value = serde_json::from_str(&text[a..=b])?;
    v.get("provenance")
        .and_then(Value::as_array)
        .cloned()
        .ok_or_else(|| Error("no provenance array".into()))
}

fn field<'a>(e: &'a Value, k: &str) -> &'a str {
    e.get(k).and_then(Value::as_str).unwrap_or("")
}

/// `consumer_file` is the path of the provenance file in the consumer repository.
pub fn check(
    consumer: &Git,
    consumer_rev: &str,
    consumer_file: &str,
    source: &Git,
    source_name: &str,
    source_rev: &str,
) -> Result<Value> {
    let text = consumer
        .read_text(consumer_rev, consumer_file)?
        .ok_or_else(|| Error(format!("{consumer_file} is missing at {consumer_rev}")))?;
    let entries = parse_provenance(&text)?;
    let source_head = source.commit(source_rev)?;
    let tags = source.tags()?;

    let mut rows = Vec::new();
    let (mut ok, mut unchanged) = (0, 0);
    let (mut pinned_tags, mut pinned_commits, mut local) =
        (BTreeSet::new(), BTreeSet::new(), Vec::new());
    for e in &entries {
        if field(e, "repo") != source_name {
            if field(e, "tag") == "local" {
                local.push(field(e, "table").to_string());
            }
            continue;
        }
        let (commit, path, want) = (field(e, "commit"), field(e, "path"), field(e, "sha256"));
        pinned_tags.insert(field(e, "tag").to_string());
        pinned_commits.insert(commit.to_string());
        let at_pin = source.read(commit, path)?.map(|b| sha256_hex(&b));
        let at_head = source.read(&source_head, path)?.map(|b| sha256_hex(&b));
        let pin_ok = at_pin.as_deref() == Some(want);
        let same = at_head.as_deref() == Some(want);
        ok += pin_ok as usize;
        unchanged += same as usize;
        rows.push(json!({"table": field(e, "table"), "path": path, "pin_ok": pin_ok, "unchanged_at_head": same}));
    }
    local.sort();
    let (Some(tag), 1, 1) = (
        pinned_tags.iter().next(),
        pinned_tags.len(),
        pinned_commits.len(),
    ) else {
        return Err(Error("pins must share one tag and one commit".into()));
    };
    let pinned_commit = pinned_commits.iter().next().unwrap().clone();
    let at = tags.iter().position(|t| &t.name == tag);
    let after: Vec<String> = match at {
        Some(i) => tags[i + 1..].iter().map(|t| t.name.clone()).collect(),
        None => {
            return Err(Error(format!(
                "pinned tag {tag} is not a tag of the source"
            )))
        }
    };
    Ok(json!({
        "pinned_tag": tag,
        "pinned_commit": Git::short(&pinned_commit),
        "source_head": Git::short(&source_head),
        "tags_after_pin": after,
        "provenance_entries": entries.len(),
        "pins_from_source": rows.len(),
        "pins_ok_count": ok,
        "unchanged_count": unchanged,
        "local_tables": local,
        "upstream_added_files": source.added_between(&pinned_commit, &source_head, &["claims", "data"])?,
        "inputs": rows,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_of_empty_input() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn provenance_is_read_from_a_script() {
        let js =
            "/* generated */\nwindow.D = {\"provenance\":[{\"table\":\"a\"}],\"tables\":{}};\n";
        assert_eq!(parse_provenance(js).unwrap().len(), 1);
        assert!(parse_provenance("nothing").is_err());
    }
}
