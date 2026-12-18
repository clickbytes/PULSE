//! How records changed over history. A commit is not automatically a revision (D14): an edit made
//! before a claim's first release tag is draft history, an edit after it is a post-release change.
use crate::git::{Git, Result, Tag};
use crate::record::{self, is_id};
use serde_json::{json, Value};

fn claim_paths(git: &Git, rev: &str) -> Result<Vec<String>> {
    Ok(git
        .added_paths(rev, "claims")?
        .into_iter()
        .filter(|p| {
            p.strip_prefix("claims/")
                .and_then(|n| n.strip_suffix(".md"))
                .is_some_and(is_id)
        })
        .collect())
}

/// The record id of `<kind>/<ID>.md`, for every kind (iteration 1 only stripped `claims/`, so the
/// history of questions, tasks and decisions was always empty: found in iteration 2).
fn id_of(path: &str) -> &str {
    path.rsplit('/')
        .next()
        .unwrap_or(path)
        .trim_end_matches(".md")
}

/// The first tag, ordered by the commit date of the tagged commit, whose tree contains `path`.
pub fn first_tag<'a>(git: &Git, tags: &'a [Tag], path: &str) -> Result<Option<&'a Tag>> {
    for t in tags {
        if git.read(&t.commit, path)?.is_some() {
            return Ok(Some(t));
        }
    }
    Ok(None)
}

fn record_at(git: &Git, commit: &str, path: &str) -> Result<Option<record::Record>> {
    let dir = path.split('/').next().unwrap_or_default();
    Ok(git
        .read_text(commit, path)?
        .and_then(|t| record::parse(dir, id_of(path), &t).ok()))
}

fn parents_of(git: &Git, parents: &[String], path: &str) -> Result<Vec<record::Record>> {
    let mut v = Vec::new();
    for p in parents {
        if let Some(r) = record_at(git, p, path)? {
            v.push(r);
        }
    }
    Ok(v)
}

/// Status changes of one record, oldest first. An entry is made when a record appears (or is added
/// again after a deletion) and whenever a commit gives it a status that no parent had.
pub fn status_history(git: &Git, rev: &str, path: &str) -> Result<Vec<Value>> {
    let mut out = Vec::new();
    for (c, parents) in git.changes_of(rev, path)? {
        let Some(now) = record_at(git, &c, path)? else {
            continue;
        };
        let before = parents_of(git, &parents, path)?;
        let status = now.status().unwrap_or("").to_string();
        if before.iter().all(|r| r.status().unwrap_or("") != status) {
            out.push(json!({"commit": Git::short(&c), "status": status}));
        }
    }
    Ok(out)
}

/// Statement edits of one claim: a commit whose statement equals no parent's. A claim that is added,
/// deleted and added again is a new lineage, not an edit.
pub fn statement_edits(git: &Git, rev: &str, tags: &[Tag], path: &str) -> Result<Vec<Value>> {
    let first = first_tag(git, tags, path)?;
    let mut out = Vec::new();
    for (c, parents) in git.changes_of(rev, path)? {
        let Some(now) = record_at(git, &c, path)? else {
            continue;
        };
        let before = parents_of(git, &parents, path)?;
        let text = now.statement().unwrap_or_default();
        if !before.is_empty()
            && before
                .iter()
                .all(|r| r.statement().unwrap_or_default() != text)
        {
            let class = match first {
                None => "unreleased",
                Some(t) if git.is_ancestor(&c, &t.commit)? => "draft",
                Some(_) => "post-release",
            };
            out.push(json!({
                "claim": id_of(path),
                "commit": Git::short(&c),
                "first_tag": first.map(|t| t.name.clone()),
                "class": class,
            }));
        }
    }
    Ok(out)
}

/// Statement edits for every claim ever present, ordered by history and then claim.
pub fn all_statement_edits(git: &Git, rev: &str) -> Result<Value> {
    // Resolve once, so every per-claim query hits the same cache key.
    let rev = &git.commit(rev)?;
    let tags = git.tags()?;
    let mut edits = Vec::new();
    for p in claim_paths(git, rev)? {
        edits.extend(statement_edits(git, rev, &tags, &p)?);
    }
    let order: std::collections::HashMap<String, usize> = git
        .lines_pub(&["log", "--reverse", "--format=%H", rev])?
        .iter()
        .enumerate()
        .map(|(i, h)| (Git::short(h), i))
        .collect();
    edits.sort_by_key(|e| {
        (
            order
                .get(e["commit"].as_str().unwrap_or(""))
                .copied()
                .unwrap_or(usize::MAX),
            e["claim"].as_str().unwrap_or("").to_string(),
        )
    });
    let count = |class: &str| edits.iter().filter(|e| e["class"] == class).count();
    Ok(json!({
        "draft": count("draft"),
        "post_release": count("post-release"),
        "unreleased": count("unreleased"),
        "edits": edits,
        "reintroduced_after_deletion": reintroduced(git, rev)?,
    }))
}

/// Everything known about one claim: status history, first tag and statement edits.
pub fn claim_report(git: &Git, rev: &str, id: &str) -> Result<Value> {
    let path = format!("claims/{id}.md");
    let tags = git.tags()?;
    let deleted = git.deleted_in(rev, &path)?.map(|c| Git::short(&c));
    Ok(json!({
        "claim": id,
        "present_at_revision": git.read(rev, &path)?.is_some(),
        "deleted_in": deleted,
        "first_tag": first_tag(git, &tags, &path)?.map(|t| t.name.clone()),
        "status_history": status_history(git, rev, &path)?,
        "statement_edits": statement_edits(git, rev, &tags, &path)?,
    }))
}

/// Claims whose file was deleted and later added again under the same identifier (ID reuse).
pub fn reintroduced(git: &Git, rev: &str) -> Result<Vec<Value>> {
    let mut out = Vec::new();
    for p in claim_paths(git, rev)? {
        let mut deleted: Option<String> = None;
        for (c, parents) in git.changes_of(rev, &p)? {
            let here = git.read(&c, &p)?.is_some();
            // `had_any`: some parent had the file; `had_all`: every parent had it. A merge that
            // brings the file back into a line that had deleted it has a parent without the file.
            let (mut had_any, mut had_all) = (false, !parents.is_empty());
            for q in &parents {
                let has = git.read(q, &p)?.is_some();
                had_any |= has;
                had_all &= has;
            }
            if !here && had_any {
                deleted = Some(c);
            } else if here && !had_all {
                if let Some(d) = deleted.take() {
                    out.push(json!({"claim": id_of(&p), "deleted_in": Git::short(&d), "re_added_in": Git::short(&c)}));
                }
            }
        }
    }
    Ok(out)
}
