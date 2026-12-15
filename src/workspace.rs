//! A workspace is a repository whose submodules are research projects. This reports, for each one,
//! where it stands against the commit the workspace pins: same, ahead, behind, diverged or
//! missing. It reads local state only and never fetches. Projects are independent, so they are
//! examined in parallel.
use crate::formats;
use crate::git::{Git, Result};
use serde_json::{json, Value};
use std::path::Path;
use std::sync::Mutex;

const THREADS: usize = 8;

fn submodule_paths(root: &Git) -> Vec<String> {
    root.submodule_paths()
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

/// State of the submodule against its pin, with commit counts. For `ahead` and `behind` the count is
/// the distance; for `diverged` both sides are counted, because "0 commits between" would mislead.
fn relation(sub: &Git, pin: &str, head: &str) -> (String, usize, Option<(usize, usize)>) {
    if pin == head {
        return ("pinned".into(), 0, None);
    }
    if sub.commit(pin).is_err() {
        return ("pin not available locally".into(), 0, None);
    }
    if sub.is_ancestor(pin, head).unwrap_or(false) {
        (
            "ahead of pin".into(),
            sub.count(&format!("{pin}..{head}")).unwrap_or(0),
            None,
        )
    } else if sub.is_ancestor(head, pin).unwrap_or(false) {
        (
            "behind pin".into(),
            sub.count(&format!("{head}..{pin}")).unwrap_or(0),
            None,
        )
    } else {
        let only_head = sub.count(&format!("{pin}..{head}")).unwrap_or(0);
        let only_pin = sub.count(&format!("{head}..{pin}")).unwrap_or(0);
        ("diverged from pin".into(), 0, Some((only_head, only_pin)))
    }
}

fn row(root: &Git, root_dir: &Path, path: &str, with_status: bool, with_inbox: bool) -> Value {
    let pin = pinned(root, path);
    let dir = root_dir.join(path);
    // A folder that is not itself a repository (an uninitialised submodule) must not be read as the
    // enclosing workspace.
    let sub = if dir.join(".git").exists() {
        Git::open(&dir).ok().filter(Git::is_toplevel)
    } else {
        None
    };
    let Some(sub) = sub else {
        return json!({"path": path, "state": "not checked out", "pinned": pin.as_deref().map(Git::short)});
    };
    let Ok(head) = sub.commit("HEAD") else {
        return json!({"path": path, "state": "no commits"});
    };
    let (rel, n, split) = pin
        .as_deref()
        .map_or(("no pin recorded".into(), 0, None), |p| {
            relation(&sub, p, &head)
        });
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
    json!({
        "path": path,
        "state": rel,
        "commits_between": if split.is_some() { Value::Null } else { json!(n) },
        "commits_only_in_head": split.map(|x| x.0),
        "commits_only_in_pin": split.map(|x| x.1),
        "pinned": pin.as_deref().map(Git::short),
        "head": Git::short(&head),
        "uncommitted_tracked_changes": dirty,
        "latest_tag": tags.last().map(|t| t.name.clone()),
        "formats": fmt,
        // What waits for a decision at HEAD (opt-in: it reads every record of every project).
        "inbox": if with_inbox { inbox_summary(&sub) } else { Value::Null },
    })
}

fn inbox_summary(sub: &Git) -> Value {
    match crate::inbox::inbox(sub, "HEAD") {
        Ok(v) => {
            json!({"waiting": v["count"], "needs_author": v["needs_author"], "ready": v["ready"]})
        }
        Err(e) => json!({"error": e.to_string()}),
    }
}

pub fn report(root_dir: &Path, with_status: bool) -> Result<Value> {
    report_with(root_dir, with_status, false)
}

/// The report, optionally with each project's inbox at HEAD: the workspace-wide answer to "what
/// needs my decision".
pub fn report_with(root_dir: &Path, with_status: bool, with_inbox: bool) -> Result<Value> {
    let root = Git::open(root_dir)?;
    let paths = submodule_paths(&root);
    let next = Mutex::new(0usize);
    let rows: Mutex<Vec<(usize, Value)>> = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..THREADS.min(paths.len().max(1)) {
            scope.spawn(|| loop {
                let i = {
                    let mut n = next.lock().unwrap();
                    let i = *n;
                    *n += 1;
                    i
                };
                let Some(path) = paths.get(i) else { break };
                let r = row(&root, root_dir, path, with_status, with_inbox);
                rows.lock().unwrap().push((i, r));
            });
        }
    });
    let mut rows = rows.into_inner().unwrap();
    rows.sort_by_key(|(i, _)| *i);
    let rows: Vec<Value> = rows.into_iter().map(|(_, r)| r).collect();
    let count = |s: &str| rows.iter().filter(|r| r["state"] == s).count();
    let total = |k: &str| -> Option<u64> {
        with_inbox.then(|| rows.iter().filter_map(|r| r["inbox"][k].as_u64()).sum())
    };
    Ok(json!({
        "submodules": rows.len(),
        "pinned": count("pinned"),
        "ahead_of_pin": count("ahead of pin"),
        "behind_pin": count("behind pin"),
        "diverged": count("diverged from pin"),
        "not_checked_out": count("not checked out"),
        "waiting": total("waiting"),
        "needs_author": total("needs_author"),
        "rows": rows,
    }))
}
