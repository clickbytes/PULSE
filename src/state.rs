//! PULSE's own state (D13): reading cursors and frozen selections. Research records stay in git.
//! A selection is immutable: it names a repository, a commit and the digest of the record bytes, so
//! reopening it can never silently show newer content. The state file is plain JSON, written atomically.
use crate::git::{Error, Git, Result};
use crate::pins::sha256_hex;
use crate::{record, since};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

pub struct State {
    path: PathBuf,
    doc: Value,
}

fn kind_dir(id: &str) -> Result<&'static str> {
    Ok(match id.chars().next() {
        Some('C') => "claims",
        Some('Q') => "questions",
        Some('D') => "decisions",
        Some('T') => "tasks",
        Some('I') => "iterations",
        Some('S') => "sources",
        _ => return Err(Error(format!("{id} is not a record identifier"))),
    })
}

/// Root commits of the history, sorted. A repository is known by any of them: merging an unrelated
/// history or deepening a shallow clone adds roots, and the earlier ones stay valid.
fn roots(git: &Git) -> Result<Vec<String>> {
    let mut roots = git.lines_pub(&["rev-list", "--max-parents=0", "HEAD"])?;
    roots.sort();
    if roots.is_empty() {
        return Err(Error("repository has no commits".into()));
    }
    Ok(roots)
}

/// Identity recorded when something is first saved: the first root commit. Renaming or moving the
/// folder does not change it.
pub fn repo_id(git: &Git) -> Result<String> {
    Ok(roots(git)?.remove(0))
}

impl State {
    pub fn open(path: impl AsRef<Path>) -> Result<State> {
        let path = path.as_ref().to_path_buf();
        let doc = match std::fs::read_to_string(&path) {
            Ok(t) => {
                let doc: Value = serde_json::from_str(&t)
                    .map_err(|e| Error(format!("{}: {e}", path.display())))?;
                let shaped = doc.get("version") == Some(&json!(1))
                    && doc.get("cursors").is_some_and(Value::is_object)
                    && doc.get("snapshots").is_some_and(Value::is_object);
                if !shaped {
                    return Err(Error(format!(
                        "{} is not a PULSE state file (version 1)",
                        path.display()
                    )));
                }
                doc
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                json!({"version": 1, "cursors": {}, "snapshots": {}})
            }
            Err(e) => return Err(e.into()),
        };
        Ok(State { path, doc })
    }

    fn save(&self) -> Result<()> {
        if let Some(dir) = self.path.parent().filter(|d| !d.as_os_str().is_empty()) {
            std::fs::create_dir_all(dir)?;
        }
        let mut tmp = self.path.clone().into_os_string();
        tmp.push(".pulse-tmp");
        let tmp = PathBuf::from(tmp);
        let mut file = std::fs::File::create(&tmp)?;
        std::io::Write::write_all(
            &mut file,
            (serde_json::to_string_pretty(&self.doc)? + "\n").as_bytes(),
        )?;
        file.sync_all()?;
        std::fs::rename(&tmp, &self.path)?;
        Ok(())
    }

    /// The window's saved state (key `ui`), if any. Owned by the view layer, opaque here.
    pub fn ui(&self) -> Option<&Value> {
        self.doc.get("ui")
    }

    /// Replaces the window's saved state and writes the file atomically.
    pub fn set_ui(&mut self, ui: Value) -> Result<()> {
        self.doc["ui"] = ui;
        self.save()
    }

    fn map(&mut self, key: &str) -> &mut Map<String, Value> {
        self.doc[key].as_object_mut().expect("state section")
    }

    /// Freezes one record at one commit. Repeating the same capture returns the same selection.
    pub fn capture(&mut self, git: &Git, id: &str, rev: &str) -> Result<Value> {
        self.capture_labeled(git, id, rev, None)
    }

    /// As `capture`; `label` is what the reader typed for the revision (a tag), kept next to the
    /// commit as `requested_label`. Selections saved before this field existed still read.
    pub fn capture_labeled(
        &mut self,
        git: &Git,
        id: &str,
        rev: &str,
        label: Option<&str>,
    ) -> Result<Value> {
        let commit = git.commit(rev)?;
        let path = format!("{}/{id}.md", kind_dir(id)?);
        let bytes = git
            .read(&commit, &path)?
            .ok_or_else(|| Error(format!("{path} is absent at {rev}")))?;
        let text =
            String::from_utf8(bytes.clone()).map_err(|_| Error(format!("{path} is not UTF-8")))?;
        let rec =
            record::parse(kind_dir(id)?, id, &text).map_err(|m| Error(format!("{path}: {m}")))?;
        let (repo, digest) = (repo_id(git)?, sha256_hex(&bytes));
        let key = sha256_hex(format!("{repo}\n{commit}\n{path}\n{digest}").as_bytes());
        let mut snap = json!({
            "id": &key[..12],
            "repo_id": repo,
            "commit": commit,
            "path": path,
            "record": id,
            "blob_sha256": digest,
            "status": rec.status(),
            "statement": rec.statement(),
            "requested_rev": rev,
        });
        if let Some(l) = label {
            snap["requested_label"] = json!(l);
        }
        self.map("snapshots")
            .insert(key[..12].to_string(), snap.clone());
        self.save()?;
        Ok(snap)
    }

    fn snapshot(&self, id: &str) -> Result<Value> {
        self.doc["snapshots"]
            .get(id)
            .cloned()
            .ok_or_else(|| Error(format!("no selection {id} in {}", self.path.display())))
    }

    /// Reopens a selection exactly. An unavailable source is reported, never replaced.
    pub fn reopen(&self, git: &Git, snap_id: &str) -> Result<Value> {
        let s = self.snapshot(snap_id)?;
        let saved = s["repo_id"].as_str().unwrap_or("");
        let frozen_here = s["commit"].as_str().is_some_and(|c| git.commit(c).is_ok());
        if !frozen_here && git.commit(saved).is_err() {
            return Err(Error(
                "this selection belongs to a different repository".into(),
            ));
        }
        let (commit, path) = (
            s["commit"].as_str().unwrap_or(""),
            s["path"].as_str().unwrap_or(""),
        );
        if git.commit(commit).is_err() {
            return Ok(
                json!({"selection": s, "state": "unavailable", "reason": "commit not found; history may have been rewritten"}),
            );
        }
        Ok(match git.read(commit, path)? {
            None => {
                json!({"selection": s, "state": "unavailable", "reason": "record absent at the frozen commit"})
            }
            Some(b) if sha256_hex(&b) != s["blob_sha256"].as_str().unwrap_or("") => {
                json!({"selection": s, "state": "mismatch", "reason": "bytes differ from the frozen digest"})
            }
            Some(_) => {
                json!({"selection": s, "state": "ok", "statement": s["statement"], "status": s["status"]})
            }
        })
    }

    /// Compares a frozen selection with the same record at another revision. This is an explicit action.
    pub fn compare(&self, git: &Git, snap_id: &str, rev: &str) -> Result<Value> {
        let s = self.snapshot(snap_id)?;
        let commit = git.commit(rev)?;
        let path = s["path"].as_str().unwrap_or("");
        if path.is_empty() {
            return Err(Error(
                "the saved selection has no path; the state file is damaged".into(),
            ));
        }
        let now = git.read(&commit, path)?;
        let current = match &now {
            None => json!("absent"),
            Some(b) => {
                let text = std::str::from_utf8(b).map_err(|_| {
                    Error(format!("{path} is not UTF-8 at {}", Git::short(&commit)))
                })?;
                let r = record::parse(
                    path.split('/').next().unwrap_or(""),
                    s["record"].as_str().unwrap_or(""),
                    text,
                )
                .map_err(|m| Error(format!("{path} at {}: {m}", Git::short(&commit))))?;
                json!({"commit": commit, "status": r.status().map(str::to_string), "statement": r.statement()})
            }
        };
        let same =
            now.as_ref().map(|b| sha256_hex(b)) == s["blob_sha256"].as_str().map(str::to_string);
        Ok(
            json!({"selection": s["id"], "frozen_commit": s["commit"], "compared_with": commit, "same_bytes": same, "frozen_status": s["status"], "current": current}),
        )
    }

    /// Changes since the last visit. The cursor moves only with `advance`.
    pub fn visit(&mut self, git: &Git, rev: &str, advance: bool) -> Result<Value> {
        let head = git.commit(rev)?;
        let first = roots(git)?.remove(0);
        // A saved key names this repository if that commit exists here. Deepening a shallow clone or
        // merging an unrelated history changes the roots but never removes a commit.
        let repo = self.doc["cursors"]
            .as_object()
            .and_then(|m| m.keys().find(|k| git.commit(k).is_ok()))
            .cloned()
            .unwrap_or(first);
        let last = self.doc["cursors"]
            .get(&repo)
            .and_then(|c| c["commit"].as_str())
            .map(str::to_string);
        let report = match &last {
            None => json!({"first_visit": true, "head": Git::short(&head)}),
            Some(c) if git.commit(c).is_err() || !git.is_ancestor(c, &head)? => {
                json!({"history_rewritten": true, "cursor": Git::short(c), "head": Git::short(&head), "note": "the last visited commit is not an ancestor of head; no comparison attempted"})
            }
            Some(c) => since::changes(git, c, &head)?,
        };
        if advance {
            self.map("cursors").insert(repo, json!({"commit": head}));
            self.save()?;
        }
        Ok(report)
    }
}
