//! Declared external inputs (`data/inputs.tsv`): path, source, version, bytes, sha256. An input absent from
//! the repository is reported as unavailable. It is never reported as verified.
use crate::git::{Error, Git, Result};
use crate::pins::sha256_hex;
use serde_json::{json, Value};

pub fn check(git: &Git, rev: &str, file: &str) -> Result<Value> {
    let text = git
        .read_text(rev, file)?
        .ok_or_else(|| Error(format!("{file} is missing at {rev}")))?;
    let mut rows = Vec::new();
    let mut verified = 0;
    for line in text
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
    {
        let c: Vec<&str> = line.split('\t').collect();
        if c.len() < 5 {
            return Err(Error(format!("{file}: expected 5 tab-separated columns (path, source, version, bytes, sha256): {line}")));
        }
        let bytes = git.read(rev, c[0])?;
        let want = Some(c[4].trim().to_ascii_lowercase()).filter(|s| !s.is_empty());
        let verified_here = matches!((&bytes, &want), (Some(b), Some(w)) if sha256_hex(b) == *w);
        verified += verified_here as usize;
        rows.push(json!({
            "path": c[0],
            "source": c[1],
            "version_or_access_date": c[2],
            "bytes": c[3].parse::<u64>().ok(),
            "sha256": want,
            "available_in_repo": bytes.is_some(),
            "verified": verified_here,
        }));
    }
    rows.sort_by(|a, b| a["path"].as_str().cmp(&b["path"].as_str()));
    Ok(json!({"inputs": rows, "verified_count": verified}))
}
