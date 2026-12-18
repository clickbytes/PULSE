//! ResearchGraph records: one Markdown file per record with `---` front matter.
//! Unknown front-matter fields are kept (D15). A malformed record is reported, never skipped.
use crate::git::{Batch, Git, Result};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

/// Record directories of the research-boilerplate layout.
pub const KINDS: [&str; 6] = [
    "claims",
    "questions",
    "decisions",
    "tasks",
    "iterations",
    "sources",
];

#[derive(Clone, Debug)]
pub struct Record {
    pub id: String,
    pub dir: String,
    pub fields: BTreeMap<String, String>,
    pub body: String,
}

impl Record {
    pub fn status(&self) -> Option<&str> {
        self.fields.get("status").map(String::as_str)
    }

    /// Text under `## Statement` up to the next `## ` heading.
    pub fn statement(&self) -> Option<String> {
        statement_of(&self.body)
    }
}

#[derive(Clone, Debug)]
pub struct Problem {
    pub path: String,
    pub message: String,
}

#[derive(Debug, Default)]
pub struct Snapshot {
    pub commit: String,
    pub records: Vec<Record>,
    pub problems: Vec<Problem>,
    pub ids: BTreeSet<String>,
}

/// `X-0000`: one capital letter, a dash and four digits.
pub fn is_id(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 6
        && b[0].is_ascii_uppercase()
        && b[1] == b'-'
        && b[2..].iter().all(u8::is_ascii_digit)
}

pub fn statement_of(body: &str) -> Option<String> {
    let mut out: Option<Vec<&str>> = None;
    for line in body.lines() {
        let line = line.trim_end_matches('\r');
        match &mut out {
            None if line == "## Statement" => out = Some(vec![]),
            Some(_) if line.starts_with("## ") => break,
            Some(v) => v.push(line),
            None => {}
        }
    }
    out.map(|v| v.join("\n").trim().to_string())
}

/// Parses one record file. `dir` and `id` come from its path; the file must agree with them.
pub fn parse(dir: &str, id: &str, text: &str) -> std::result::Result<Record, String> {
    let mut lines = text
        .trim_start_matches('\u{feff}')
        .lines()
        .map(|l| l.trim_end_matches('\r'));
    if lines.next() != Some("---") {
        return Err("missing opening --- of front matter".into());
    }
    let mut fields: BTreeMap<String, String> = BTreeMap::new();
    let mut last: Option<String> = None;
    let mut closed = false;
    let mut body = Vec::new();
    for line in lines.by_ref() {
        if line == "---" {
            closed = true;
            break;
        }
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with(' ') || line.starts_with('\t') || line.starts_with("- ") {
            match &last {
                Some(k) => {
                    let v = fields.get_mut(k).unwrap();
                    v.push('\n');
                    v.push_str(line.trim());
                }
                None => return Err(format!("continuation line without a key: {line}")),
            }
            continue;
        }
        let (k, v) = line
            .split_once(':')
            .ok_or_else(|| format!("front matter line without a colon: {line}"))?;
        let k = k.trim().to_string();
        if k.is_empty() || fields.contains_key(&k) {
            return Err(format!("empty or duplicate front matter key: {k:?}"));
        }
        fields.insert(k.clone(), v.trim().to_string());
        last = Some(k);
    }
    if !closed {
        return Err("front matter is not closed by ---".into());
    }
    body.extend(lines);
    match fields.get("id") {
        Some(found) if found == id => {}
        Some(found) => {
            return Err(format!(
                "id field {found} does not match the file name {id}"
            ))
        }
        None => return Err("front matter has no id".into()),
    }
    Ok(Record {
        id: id.into(),
        dir: dir.into(),
        fields,
        body: body.join("\n"),
    })
}

/// Identifiers listed in `IDS.txt` text. Comments and blank lines are ignored.
pub fn parse_ids(text: &str) -> BTreeSet<String> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(str::to_string)
        .collect()
}

/// Loads every record and `IDS.txt` at a revision.
/// Reads a file as UTF-8 text. Anything else becomes a problem entry, so one bad file never hides the rest.
fn text_or_problem(
    batch: &mut Batch,
    commit: &str,
    path: &str,
    snap: &mut Snapshot,
) -> Result<Option<String>> {
    match batch.read(commit, path) {
        Ok(None) => Ok(None),
        Ok(Some(bytes)) => match String::from_utf8(bytes) {
            Ok(t) => Ok(Some(t)),
            Err(_) => {
                snap.problems.push(Problem {
                    path: path.into(),
                    message: "not valid UTF-8".into(),
                });
                Ok(None)
            }
        },
        Err(e) => {
            snap.problems.push(Problem {
                path: path.into(),
                message: e.to_string(),
            });
            Ok(None)
        }
    }
}

pub fn load(git: &Git, rev: &str) -> Result<Snapshot> {
    let commit = git.commit(rev)?;
    let mut snap = Snapshot {
        commit: commit.clone(),
        ..Default::default()
    };
    let mut batch = git.batch()?;
    match text_or_problem(&mut batch, &commit, "IDS.txt", &mut snap)? {
        Some(t) => snap.ids = parse_ids(&t),
        None if snap.problems.iter().any(|p| p.path == "IDS.txt") => {}
        None => snap.problems.push(Problem {
            path: "IDS.txt".into(),
            message: "missing at this revision".into(),
        }),
    }
    for dir in KINDS {
        for (name, kind, sha) in git.tree_entries(&commit, dir)? {
            let path = format!("{dir}/{name}");
            let Some(id) = name.strip_suffix(".md").filter(|s| is_id(s)) else {
                // A name that is a record identifier in any other spelling is reported, not dropped.
                if name.contains('\u{FFFD}') {
                    snap.problems.push(Problem {
                        path,
                        message: "file name is not valid UTF-8".into(),
                    });
                    continue;
                }
                let upper = name.to_ascii_uppercase();
                // Also a name with non-ASCII letters in it, such as `C-0004é.md` (REVIEW-IT5 R1):
                // an identifier is ASCII, so such a file can only be a misspelt record.
                if upper
                    .strip_suffix(".MD")
                    .is_some_and(|s| is_id(s.trim()) || !s.is_ascii())
                {
                    snap.problems.push(Problem {
                        path,
                        message: "file name is not exactly <ID>.md".into(),
                    });
                }
                continue;
            };
            if kind != "blob" {
                snap.problems.push(Problem {
                    path,
                    message: format!("is a {kind}, not a file"),
                });
                continue;
            }
            let text = match batch.read_blob(&sha) {
                Ok(bytes) => String::from_utf8(bytes).map_err(|_| "not valid UTF-8".to_string()),
                Err(e) => Err(e.to_string()),
            };
            match text {
                Err(message) => snap.problems.push(Problem { path, message }),
                Ok(text) => match parse(dir, id, &text) {
                    Ok(r) => snap.records.push(r),
                    Err(message) => snap.problems.push(Problem { path, message }),
                },
            }
        }
    }
    Ok(snap)
}

impl Snapshot {
    /// Counts and identity checks, shaped like the oracle's RA01/RA02 answers.
    pub fn summary(&self) -> Value {
        let mut counts = BTreeMap::new();
        for k in KINDS {
            counts.insert(k, self.records.iter().filter(|r| r.dir == k).count());
        }
        let have: BTreeSet<&String> = self.records.iter().map(|r| &r.id).collect();
        let ids_without_record: Vec<&String> =
            self.ids.iter().filter(|i| !have.contains(i)).collect();
        let records_without_id: Vec<&String> = have
            .iter()
            .copied()
            .filter(|i| !self.ids.contains(*i))
            .collect();
        json!({
            "commit": self.commit,
            "counts": counts,
            "ids_without_record": ids_without_record,
            "records_without_id": records_without_id,
            "problems": self.problems.iter().map(|p| json!({"path": p.path, "message": p.message})).collect::<Vec<_>>(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = "---\nid: C-0001\nkind: claim\nstatus: assumed\ncarbon: dead\nevidence: [a.py, b.csv]\n---\n\n## Statement\n\nLine one.\nLine two.\n\n## Evidence\n\nNone.\n";

    #[test]
    fn parses_fields_and_keeps_unknown_ones() {
        let r = parse("claims", "C-0001", GOOD).unwrap();
        assert_eq!(r.status(), Some("assumed"));
        assert_eq!(r.fields["carbon"], "dead");
        assert_eq!(r.fields["evidence"], "[a.py, b.csv]");
        assert_eq!(r.statement().unwrap(), "Line one.\nLine two.");
    }

    #[test]
    fn crlf_gives_the_same_record() {
        let r = parse("claims", "C-0001", &GOOD.replace('\n', "\r\n")).unwrap();
        assert_eq!(r.statement().unwrap(), "Line one.\nLine two.");
    }

    #[test]
    fn malformed_records_are_errors() {
        assert!(parse("claims", "C-0001", "no front matter").is_err());
        assert!(parse("claims", "C-0001", "---\nid: C-0001\n").is_err());
        assert!(parse("claims", "C-0002", GOOD)
            .unwrap_err()
            .contains("does not match"));
        assert!(parse("claims", "C-0001", "---\nkind: claim\n---\n")
            .unwrap_err()
            .contains("no id"));
        assert!(parse("claims", "C-0001", "---\nid: C-0001\nid: C-0001\n---\n").is_err());
    }

    #[test]
    fn identifiers_and_ids_file() {
        assert!(is_id("C-0001") && !is_id("c-0001") && !is_id("C-001") && !is_id("README"));
        let ids = parse_ids("# comment\nC-0001\n\n  Q-0002 \n");
        assert_eq!(ids.len(), 2);
        assert!(ids.contains("Q-0002"));
    }

    #[test]
    fn statement_is_absent_without_the_heading() {
        assert_eq!(statement_of("## Evidence\nx"), None);
    }
}
