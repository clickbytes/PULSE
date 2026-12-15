//! A workspace is a repository whose submodules are research projects. This reports, for each one,
//! where it stands against the commit the workspace pins: same, ahead, behind, diverged or
//! missing. It reads local state only and never fetches.
use crate::formats;
use crate::git::{Git, Result};
use serde_json::{json, Value};

fn submodule_paths(root: &Git) -> Result<Vec<String>> {
    let mut v: Vec<String> = root
        .lines_pub(&[
            "config",
            "--blob",
            "HEAD:.gitmodules",
            "--get-regexp",
            r"^submodule\..*\.path$",
        ])
        .unwrap_or_default()
        .iter()
        .filter_map(|l| l.split_once(' ').map(|(_, p)| p.to_string()))
        .collect();
    v.sort();
    Ok(v)
}

/// The commit the workspace records for a submodule path.
fn pinned(root: &Git, path: &str) -> Option<String> {
    let line = root
        .lines_pub(&["ls-tree", "HEAD", "--", path])
        .ok()?
        .into_iter()
        .next()?;
    let (meta, _) = line.split_once('\t')?;
    meta.split_whitespace().nth(2).map(str::to_string)
}

fn relation(sub: &Git, pin: &str, head: &str) -> (String, usize) {
    if pin == head {
        return ("pinned".into(), 0);
    }
    if sub.commit(pin).is_err() {
        return ("pin not available locally".into(), 0);
    }
    if sub.is_ancestor(pin, head).unwrap_or(false) {
        (
            "ahead of pin".into(),
            sub.count(&format!("{pin}..{head}")).unwrap_or(0),
        )
    } else if sub.is_ancestor(head, pin).unwrap_or(false) {
        (
            "behind pin".into(),
            sub.count(&format!("{head}..{pin}")).unwrap_or(0),
        )
    } else {
        ("diverged from pin".into(), 0)
    }
}

pub fn report(root_dir: &std::path::Path, with_status: bool) -> Result<Value> {
    let root = Git::open(root_dir)?;
    let mut rows = Vec::new();
    for path in submodule_paths(&root)? {
        let started = std::time::Instant::now();
        let pin = pinned(&root, &path);
        let dir = root_dir.join(&path);
        let own_repository = dir.join(".git").exists();
        let sub = if own_repository {
            Git::open(&dir).ok()
        } else {
            None
        };
        let Some(sub) = sub else {
            rows.push(json!({"path": path, "state": "not checked out", "pinned": pin.as_deref().map(Git::short)}));
            continue;
        };
        let Ok(head) = sub.commit("HEAD") else {
            rows.push(json!({"path": path, "state": "no commits"}));
            continue;
        };
        let (rel, n) = pin
            .as_deref()
            .map_or(("no pin recorded".into(), 0), |p| relation(&sub, p, &head));
        let dirty = if with_status {
            sub.lines_pub(&["status", "--porcelain", "--untracked-files=no"])
                .map(|l| l.len())
                .ok()
        } else {
            None
        };
        let tags = sub.tags().unwrap_or_default();
        let fmt: Vec<String> = formats::detect(&sub, "HEAD")
            .ok()
            .and_then(|f| {
                f["formats"].as_array().map(|a| {
                    a.iter()
                        .filter_map(|x| x["format"].as_str().map(str::to_string))
                        .collect()
                })
            })
            .unwrap_or_default();
        if std::env::var("PULSE_TRACE").is_ok() {
            eprintln!("{path}: {:?}", started.elapsed());
        }
        rows.push(json!({
            "path": path,
            "state": rel,
            "commits_between": n,
            "pinned": pin.as_deref().map(Git::short),
            "head": Git::short(&head),
            "uncommitted_tracked_changes": dirty,
            "latest_tag": tags.last().map(|t| t.name.clone()),
            "formats": fmt,
        }));
    }
    let count = |s: &str| rows.iter().filter(|r| r["state"] == s).count();
    Ok(json!({
        "submodules": rows.len(),
        "pinned": count("pinned"),
        "ahead_of_pin": count("ahead of pin"),
        "behind_pin": count("behind pin"),
        "diverged": count("diverged from pin"),
        "not_checked_out": count("not checked out"),
        "rows": rows,
    }))
}
