//! The view layer (D21): typed, serialisable answers the window draws. Every function here is
//! deterministic for a given commit and does no drawing. The window (`pulse-ui`) never reads git
//! itself; a terminal client could render the same structs.
//!
//! Absent things are explicit (`Presence::Absent`), never filled from another revision.
use crate::git::{Error, Git, Result};
use crate::retro::{edges_of, Edge};
pub use crate::solution::Workspace as SolutionView;
use crate::{evidence, inbox, record, registry, relations, retro, timeline};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

/// One opened repository. The head is resolved once, when the session opens, so every answer in a
/// session refers to the same commit until `refresh` is called.
#[derive(Debug, Clone)]
pub struct Session {
    git: Git,
    path: PathBuf,
    head: String,
    /// Per commit: the loaded records, their declared edges and prose citations. A commit never
    /// changes, so an entry never goes stale; the window asks about many records of one commit.
    /// At most `ANALYSIS_CACHE_MAX` commits are kept, the least recently used leaving first.
    analyses: Arc<Mutex<AnalysisCache>>,
    /// How many times the registry was read from git (a diagnostic; see `registry_reads`).
    registry_reads: Arc<AtomicUsize>,
}

/// How many commits `Session` keeps analysed at once.
pub const ANALYSIS_CACHE_MAX: usize = 8;

/// The analyses of the last commits asked about, least recently used first in `recent`.
#[derive(Debug, Default)]
struct AnalysisCache {
    map: HashMap<String, Arc<Analysis>>,
    recent: VecDeque<String>,
}

impl AnalysisCache {
    fn get(&mut self, commit: &str) -> Option<Arc<Analysis>> {
        let a = self.map.get(commit)?.clone();
        self.touch(commit);
        Some(a)
    }

    fn touch(&mut self, commit: &str) {
        if let Some(i) = self.recent.iter().position(|c| c == commit) {
            if let Some(c) = self.recent.remove(i) {
                self.recent.push_back(c);
            }
        }
    }

    fn insert(&mut self, commit: &str, a: Arc<Analysis>) -> Arc<Analysis> {
        // Another thread may have stored this commit meanwhile; keep the first, so every holder
        // shares the same lazily filled parts.
        if let Some(have) = self.get(commit) {
            return have;
        }
        self.map.insert(commit.to_string(), a.clone());
        self.recent.push_back(commit.to_string());
        while self.recent.len() > ANALYSIS_CACHE_MAX {
            if let Some(old) = self.recent.pop_front() {
                self.map.remove(&old);
            }
        }
        a
    }
}

/// The registry claims of one commit, with the first claim of each id (as `inspect` takes it).
#[derive(Debug)]
struct RegistryClaims {
    claims: Vec<registry::Claim>,
    first: HashMap<String, usize>,
}

impl RegistryClaims {
    fn get(&self, id: &str) -> Option<&registry::Claim> {
        self.first.get(id).map(|&i| &self.claims[i])
    }
}

/// What `Session::graph` needs of a commit, built once: the first record of each id (an index into
/// `Analysis::snap.records`) and the declared neighbours of each id, in either direction.
#[derive(Debug)]
struct GraphIndex {
    records: HashMap<String, usize>,
    near: HashMap<String, Vec<String>>,
    /// Declared edges only: a Markdown link is a mention, not a relation (as `retro::dependants`).
    declared: Vec<usize>,
}

#[derive(Debug)]
struct Analysis {
    snap: record::Snapshot,
    edges: Vec<Edge>,
    cites: Value,
    /// The inbox answer of this commit, computed on first use (it also reads the TOML registry).
    inbox: std::sync::OnceLock<std::result::Result<Value, String>>,
    /// Every registry claim of this commit, read on first use (an error is not kept).
    claims: Mutex<Option<Arc<RegistryClaims>>>,
    graph: std::sync::OnceLock<GraphIndex>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RevKind {
    Head,
    Tag,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Revision {
    pub label: String,
    /// Full commit id.
    pub commit: String,
    pub kind: RevKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum RevSpec {
    #[default]
    Head,
    Commit(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct QueueFilter {
    pub only_author: bool,
    pub only_ready: bool,
    /// Kinds to show (`questions`, `tasks`, `registry claim`, ...); empty shows all.
    pub kinds: Vec<String>,
    /// Case-insensitive substring of the id or the title.
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueueRow {
    pub id: String,
    pub kind: String,
    pub status: String,
    pub title: String,
    pub needs: Vec<String>,
    pub waiting_on: Vec<String>,
    pub ready: bool,
    /// `records` (ResearchGraph files) or `registry` (TOML claims).
    pub source: String,
}

impl QueueRow {
    /// The row waits for the author: `needs` names `author`, in any letter case. The one rule the
    /// queue order, the queue filter and the window share.
    pub fn needs_author(&self) -> bool {
        self.needs.iter().any(|n| inbox::names_author(n))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueueView {
    pub commit: String,
    pub rows: Vec<QueueRow>,
    pub total: usize,
    pub hidden_by_filter: usize,
    pub unreadable_registry_files: Vec<String>,
    /// Files that look like records but could not be read: (path, reason). They are not in `rows`.
    pub problems: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SupportRow {
    pub id: String,
    pub kind: Option<String>,
    pub status: Option<String>,
    pub title: Option<String>,
    pub also_supports: Vec<String>,
    /// The support is named but no record with that id exists at this revision.
    pub missing: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Presence {
    Present,
    /// Not present at this revision; `at` is the short commit that was asked about.
    Absent {
        at: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Inspector {
    pub id: String,
    pub commit: String,
    pub presence: Presence,
    pub kind: Option<String>,
    pub status: Option<String>,
    pub title: Option<String>,
    pub statement: Option<String>,
    /// The text after the front matter, for records without a `## Statement` section.
    #[serde(default)]
    pub body: Option<String>,
    pub fields: Vec<(String, String)>,
    pub support: Vec<SupportRow>,
    pub rests_on_it: Vec<String>,
    pub cited_in_prose_by: Vec<String>,
    /// Status changes up to this revision, oldest first: (short commit, status).
    pub history: Vec<(String, String)>,
    /// Things the reader must know about this answer, such as a duplicated identifier.
    #[serde(default)]
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RetroView {
    pub then: Inspector,
    pub now: Inspector,
    pub status_changed: bool,
    pub statement_changed: bool,
    pub withdrawn: bool,
    pub absent_at_now: bool,
    pub support_added: Option<Vec<String>>,
    pub support_removed: Option<Vec<String>>,
    /// Records that rest on this one as of `now`: (record, field, distance).
    pub affected: Vec<(String, String, usize)>,
}

/// What the window saves under the state file's `ui` key.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiState {
    pub version: u32,
    pub repo: Option<PathBuf>,
    pub revision: RevSpec,
    pub selected: Option<String>,
    pub filter: QueueFilter,
    /// Opaque to the core; owned by `pulse-ui` (the dock arrangement).
    pub layout: Option<Value>,
    /// What the reader typed or picked for `revision` (a tag, `9444f6d^`); `revision` holds the
    /// commit it named then, so a reopened window shows the same commit.
    pub revision_label: Option<String>,
}

impl Default for UiState {
    fn default() -> Self {
        UiState {
            version: UI_STATE_VERSION,
            repo: None,
            revision: RevSpec::Head,
            selected: None,
            filter: QueueFilter::default(),
            layout: None,
            revision_label: None,
        }
    }
}

pub const UI_STATE_VERSION: u32 = 1;

impl UiState {
    /// Reads a saved state. A missing value gives the default; a value of another version or shape
    /// is an error, so the caller can say so instead of silently starting over.
    pub fn from_value(v: Option<&Value>) -> Result<UiState> {
        let Some(v) = v else {
            return Ok(UiState::default());
        };
        if v.is_object() && v.get("version").is_none() {
            return Err(Error(
                "saved window state has no version, this build reads version 1".into(),
            ));
        }
        let s: UiState = serde_json::from_value(v.clone())
            .map_err(|e| Error(format!("saved window state is not readable: {e}")))?;
        if s.version != UI_STATE_VERSION {
            return Err(Error(format!(
                "saved window state has version {}, this build reads {UI_STATE_VERSION}",
                s.version
            )));
        }
        Ok(s)
    }

    pub fn to_value(&self) -> Value {
        serde_json::to_value(self).unwrap_or(Value::Null)
    }
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

fn opt_str(v: &Value) -> Option<String> {
    v.as_str().map(str::to_string)
}

/// Position of a kind in the queue order rule.
fn kind_rank(kind: &str) -> usize {
    [
        "questions",
        "decisions",
        "tasks",
        "claims",
        "registry claim",
    ]
    .iter()
    .position(|k| *k == kind)
    .unwrap_or(5)
}

/// The queue order rule of `docs/PLAN-IT2.md` (P0): `needs` contains `author` first; then kind in
/// the order questions, decisions, tasks, claims, registry claim; then `open` before `proposed`;
/// then id ascending.
pub fn queue_order(a: &QueueRow, b: &QueueRow) -> std::cmp::Ordering {
    let key = |r: &QueueRow| {
        (
            !r.needs_author(),
            kind_rank(&r.kind),
            r.status != "open",
            r.id.clone(),
        )
    };
    key(a).cmp(&key(b))
}

impl Session {
    pub fn open(path: &Path) -> Result<Session> {
        let git = Git::open(path)?;
        // A repository with no commit says so, as `state.rs` does (REVIEW-UI1 U9), instead of
        // git's "unknown revision HEAD".
        let head = git.commit("HEAD").map_err(|e| {
            let empty = git
                .lines_pub(&["rev-list", "-1", "--all"])
                .is_ok_and(|l| l.is_empty());
            if empty {
                Error("repository has no commits".into())
            } else {
                e
            }
        })?;
        Ok(Session {
            git,
            path: path.to_path_buf(),
            head,
            analyses: Arc::default(),
            registry_reads: Arc::default(),
        })
    }

    /// Resolves HEAD again (after the repository moved on). A refresh starts a new reader and drops
    /// the analyses read so far, so objects changed by `git replace` or pruning are seen
    /// (REVIEW-IT3 S9); the old reader stops when its last clone is dropped.
    pub fn refresh(&mut self) -> Result<()> {
        let git = Git::open(&self.path)?;
        self.head = git.commit("HEAD")?;
        self.git = git;
        self.analyses = Arc::default();
        Ok(())
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn head(&self) -> &str {
        &self.head
    }

    pub fn git(&self) -> &Git {
        &self.git
    }

    /// How many commits are analysed and kept (never more than `ANALYSIS_CACHE_MAX`).
    pub fn cached_commits(&self) -> usize {
        self.analyses.lock().expect("analysis cache").map.len()
    }

    /// How many times this session (and its clones) read the registry from git. A repeated request
    /// at one commit does not raise it; a diagnostic for tests and the timing example.
    pub fn registry_reads(&self) -> usize {
        self.registry_reads.load(Ordering::Relaxed)
    }

    fn analysis(&self, commit: &str) -> Result<Arc<Analysis>> {
        // The lock is held for the lookup only, never while git is read.
        if let Some(a) = self.analyses.lock().expect("analysis cache").get(commit) {
            return Ok(a);
        }
        let snap = record::load(&self.git, commit)?;
        let a = Arc::new(Analysis {
            edges: edges_of(&snap),
            cites: relations::cites(&snap),
            inbox: std::sync::OnceLock::new(),
            claims: Mutex::new(None),
            graph: std::sync::OnceLock::new(),
            snap,
        });
        Ok(self
            .analyses
            .lock()
            .expect("analysis cache")
            .insert(commit, a))
    }

    /// Every registry claim of `commit`, read once per cached analysis.
    fn registry_claims(&self, an: &Analysis, commit: &str) -> Result<Arc<RegistryClaims>> {
        if let Some(c) = an.claims.lock().expect("claims cache").clone() {
            return Ok(c);
        }
        let reg = registry::load(&self.git, &mut self.git.batch()?, commit)?;
        self.registry_reads.fetch_add(1, Ordering::Relaxed);
        let mut first = HashMap::new();
        for (i, c) in reg.claims.iter().enumerate() {
            first.entry(c.id.clone()).or_insert(i);
        }
        let c = Arc::new(RegistryClaims {
            claims: reg.claims,
            first,
        });
        // Two threads may both have read it; they hold equal values, the later store wins.
        *an.claims.lock().expect("claims cache") = Some(c.clone());
        Ok(c)
    }

    /// The commit a revision names. A commit that does not exist is an error, never HEAD.
    pub fn resolve(&self, rev: &RevSpec) -> Result<String> {
        match rev {
            RevSpec::Head => Ok(self.head.clone()),
            RevSpec::Commit(c) => self.git.commit(c),
        }
    }

    /// HEAD first, then tags, newest tagged commit first (ties by name).
    pub fn revisions(&self) -> Result<Vec<Revision>> {
        let mut tags = self.git.tags()?;
        tags.sort_by(|a, b| b.time.cmp(&a.time).then(a.name.cmp(&b.name)));
        let mut out = vec![Revision {
            label: "HEAD".into(),
            commit: self.head.clone(),
            kind: RevKind::Head,
        }];
        out.extend(tags.into_iter().map(|t| Revision {
            label: t.name,
            commit: t.commit,
            kind: RevKind::Tag,
        }));
        Ok(out)
    }

    pub fn queue(&self, rev: &RevSpec, f: &QueueFilter) -> Result<QueueView> {
        let commit = self.resolve(rev)?;
        let an = self.analysis(&commit)?;
        let v = an
            .inbox
            .get_or_init(|| inbox::inbox_in(&self.git, &an.snap).map_err(|e| e.to_string()))
            .clone()
            .map_err(Error)?;
        let mut rows: Vec<QueueRow> = v["items"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|i| QueueRow {
                id: i["id"].as_str().unwrap_or("").to_string(),
                kind: i["kind"].as_str().unwrap_or("").to_string(),
                status: i["status"].as_str().unwrap_or("").to_string(),
                title: i["title"].as_str().unwrap_or("").to_string(),
                needs: strings(&i["needs"]),
                waiting_on: strings(&i["waiting_on"]),
                ready: i["ready"].as_bool().unwrap_or(false),
                source: if i["kind"] == "registry claim" {
                    "registry"
                } else {
                    "records"
                }
                .into(),
            })
            .collect();
        rows.sort_by(queue_order);
        let total = rows.len();
        let text = f.text.trim().to_lowercase();
        let kinds: Vec<String> = f.kinds.iter().map(|k| k.trim().to_lowercase()).collect();
        rows.retain(|r| {
            (!f.only_author || r.needs_author())
                && (!f.only_ready || r.ready)
                && (kinds.is_empty() || kinds.contains(&r.kind.to_lowercase()))
                && (text.is_empty()
                    || r.id.to_lowercase().contains(&text)
                    || r.title.to_lowercase().contains(&text))
        });
        Ok(QueueView {
            commit: Git::short(&commit),
            hidden_by_filter: total - rows.len(),
            total,
            rows,
            unreadable_registry_files: strings(&v["unreadable_registry_files"]),
            problems: an
                .snap
                .problems
                .iter()
                .map(|p| (p.path.clone(), p.message.clone()))
                .collect(),
        })
    }

    pub fn inspect(&self, rev: &RevSpec, id: &str) -> Result<Inspector> {
        let commit = self.resolve(rev)?;
        let short = Git::short(&commit);
        let an = self.analysis(&commit)?;
        let snap = &an.snap;
        let Some(rec) = snap.records.iter().find(|r| r.id == id) else {
            // A claim of a TOML registry is a record too, without declared edges.
            let reg = self.registry_claims(&an, &commit)?;
            if let Some(c) = reg.get(id) {
                return Ok(Inspector {
                    id: id.into(),
                    commit: short,
                    presence: Presence::Present,
                    kind: Some("registry claim".into()),
                    status: Some(c.status.to_ascii_lowercase()),
                    title: Some(inbox::first_line(&c.statement)).filter(|t| !t.is_empty()),
                    statement: Some(c.statement.clone()),
                    body: None,
                    fields: vec![
                        ("file".into(), c.file.clone()),
                        ("kind".into(), c.kind.clone()),
                    ],
                    support: vec![],
                    rests_on_it: vec![],
                    cited_in_prose_by: vec![],
                    history: vec![],
                    warnings: vec![],
                });
            }
            return Ok(Inspector {
                id: id.into(),
                commit: short.clone(),
                presence: Presence::Absent { at: short },
                kind: None,
                status: None,
                title: None,
                statement: None,
                body: None,
                fields: vec![],
                support: vec![],
                rests_on_it: vec![],
                cited_in_prose_by: vec![],
                history: vec![],
                warnings: vec![],
            });
        };
        let ev = evidence::evidence_in(snap, &an.edges, &an.cites, id);
        let support = ev["support"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|s| SupportRow {
                id: s["id"].as_str().unwrap_or("").to_string(),
                kind: opt_str(&s["kind"]),
                status: opt_str(&s["status"]),
                title: opt_str(&s["title"]),
                also_supports: strings(&s["also_supports"]),
                missing: s["missing"] == true,
            })
            .collect();
        let path = format!("{}/{id}.md", rec.dir);
        let history = timeline::status_history(&self.git, &commit, &path)?
            .iter()
            .map(|h| {
                (
                    h["commit"].as_str().unwrap_or("").to_string(),
                    h["status"].as_str().unwrap_or("").to_string(),
                )
            })
            .collect();
        Ok(Inspector {
            id: id.into(),
            commit: short,
            presence: Presence::Present,
            kind: Some(rec.dir.clone()),
            status: rec.status().map(str::to_ascii_lowercase),
            title: rec
                .fields
                .get("title")
                .map(|t| t.trim().trim_matches('"').to_string()),
            statement: rec.statement(),
            body: Some(rec.body.trim().to_string()).filter(|b| !b.is_empty()),
            fields: rec
                .fields
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect(),
            support,
            rests_on_it: strings(&ev["rests_on_it"]),
            cited_in_prose_by: strings(&ev["cited_in_prose_by"]),
            history,
            warnings: snap
                .records
                .iter()
                .filter(|r| r.id == id && r.dir != rec.dir)
                .map(|r| format!("{id} also exists in {}/; this shows {}/", r.dir, rec.dir))
                .collect(),
        })
    }

    /// The record at `at` and at `now`, with what later commits corrected. `at` must be an
    /// ancestor of `now`.
    pub fn retro(&self, id: &str, at: &RevSpec, now: &RevSpec) -> Result<RetroView> {
        let (a, n) = (self.resolve(at)?, self.resolve(now)?);
        let r = retro::retrospect(&self.git, id, &a, &n)?;
        let c = &r["corrections"];
        let opt_list = |v: &Value| v.as_array().map(|_| strings(v));
        Ok(RetroView {
            then: self.inspect(&RevSpec::Commit(a.clone()), id)?,
            now: self.inspect(&RevSpec::Commit(n.clone()), id)?,
            status_changed: c["status_changed"] == true,
            statement_changed: c["statement_changed"] == true,
            withdrawn: c["withdrawn"] == true,
            absent_at_now: c["absent_at_now"] == true,
            support_added: opt_list(&c["support_added"]),
            support_removed: opt_list(&c["support_removed"]),
            affected: r["affected"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|x| {
                    (
                        x["record"].as_str().unwrap_or("").to_string(),
                        x["via"].as_str().unwrap_or("").to_string(),
                        x["depth"].as_u64().unwrap_or(0) as usize,
                    )
                })
                .collect(),
        })
    }
}

/// The row after the selected one; the first row when nothing (or an unknown id) is selected; the
/// last row stays selected at the end.
/// Rows with the same id (a duplicated identifier) are passed over together, so J never sticks.
pub fn next_row(rows: &[QueueRow], selected: Option<&str>) -> Option<String> {
    let i = selected.and_then(|s| rows.iter().rposition(|r| r.id == s));
    match i {
        None => rows.first(),
        Some(i) => rows.get(i + 1).or(rows.get(i)),
    }
    .map(|r| r.id.clone())
}

/// The row before the selected one; the first row stays selected at the start; the last row when
/// nothing (or an unknown id) is selected.
pub fn prev_row(rows: &[QueueRow], selected: Option<&str>) -> Option<String> {
    let i = selected.and_then(|s| rows.iter().position(|r| r.id == s));
    // the row before the first copy of the selected id; it has another id unless at the start
    match i {
        None => rows.last(),
        Some(i) => rows.get(i.saturating_sub(1)),
    }
    .map(|r| r.id.clone())
}

/// The kinds of the Explorer tree, in the order it shows them. A kind not listed here comes after
/// them, in name order.
const OUTLINE_ORDER: [&str; 7] = [
    "questions",
    "tasks",
    "decisions",
    "claims",
    "registry claim",
    "sources",
    "iterations",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutlineItem {
    pub id: String,
    pub title: String,
    /// Lower-case, as the Inspector shows it (U13); `None` when the record has no status field.
    pub status: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutlineGroup {
    pub kind: String,
    /// Sorted by id.
    pub items: Vec<OutlineItem>,
}

/// Every record of one commit and every registry claim, grouped by kind (`docs/SHELL.md` S3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outline {
    /// Short commit, as `QueueView.commit`.
    pub commit: String,
    /// Only the kinds that have items, in `OUTLINE_ORDER`.
    pub groups: Vec<OutlineGroup>,
    pub total: usize,
}

/// Position of a kind in the Explorer order, and the name that orders the kinds not listed there.
fn outline_rank(kind: &str) -> (usize, &str) {
    match OUTLINE_ORDER.iter().position(|k| *k == kind) {
        Some(i) => (i, ""),
        None => (OUTLINE_ORDER.len(), kind),
    }
}

impl Session {
    /// The Explorer tree of one revision. Nothing is filtered. A revision that does not exist is an
    /// error, never an empty outline.
    pub fn outline(&self, rev: &RevSpec) -> Result<Outline> {
        let commit = self.resolve(rev)?;
        let an = self.analysis(&commit)?;
        let mut rows: Vec<(String, OutlineItem)> = an
            .snap
            .records
            .iter()
            .map(|r| {
                // The Inspector's title, or else the queue's: the first line of the statement.
                let title = r
                    .fields
                    .get("title")
                    .map(|t| t.trim().trim_matches('"').to_string())
                    .filter(|t| !t.is_empty())
                    .unwrap_or_else(|| inbox::first_line(&r.statement().unwrap_or_default()));
                (
                    r.dir.clone(),
                    OutlineItem {
                        id: r.id.clone(),
                        title,
                        status: r.status().map(str::to_ascii_lowercase),
                    },
                )
            })
            .collect();
        // The cached analysis holds only the registry claims the inbox lists (`open`), so every claim
        // is read here as `inspect` reads one.
        let reg = self.registry_claims(&an, &commit)?;
        rows.extend(reg.claims.iter().map(|c| {
            (
                "registry claim".to_string(),
                OutlineItem {
                    id: c.id.clone(),
                    title: inbox::first_line(&c.statement),
                    status: Some(c.status.to_ascii_lowercase()),
                },
            )
        }));
        rows.sort_by(|a, b| {
            (outline_rank(&a.0), a.1.id.as_str()).cmp(&(outline_rank(&b.0), b.1.id.as_str()))
        });
        let mut groups: Vec<OutlineGroup> = Vec::new();
        for (kind, item) in rows {
            match groups.last_mut() {
                Some(g) if g.kind == kind => g.items.push(item),
                _ => groups.push(OutlineGroup {
                    kind,
                    items: vec![item],
                }),
            }
        }
        let total: usize = groups.iter().map(|g| g.items.len()).sum();
        Ok(Outline {
            commit: Git::short(&commit),
            groups,
            total,
        })
    }
}

/// Most nodes a relation graph holds; the nearest are kept (`GraphView::truncated`).
const GRAPH_MAX_NODES: usize = 60;
/// Largest radius of a relation graph; a larger request is clamped to it.
const GRAPH_MAX_HOPS: usize = 3;

/// One record, or one id that a declared edge names, in the relation graph of a centre record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphNode {
    pub id: String,
    /// The record's kind directory (`claims`, `sources`, ...), `registry claim`, or `absent` for an
    /// id that no record has at this revision.
    pub kind: String,
    /// The title the Inspector shows (U16 for a registry claim); empty when there is none.
    pub title: String,
    /// Lower-case, as the Inspector shows it (U13); `None` when the record has no status field.
    pub status: Option<String>,
    /// False for an `absent` node.
    pub present: bool,
    /// Distance from the centre along declared edges, in either direction.
    pub depth: usize,
}

/// One declared edge (`from` names `to` in the front-matter field `field`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphEdge {
    pub from: String,
    pub field: String,
    pub to: String,
}

/// The declared neighbourhood of one record at one revision (the "Relation graph" document).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphView {
    /// Short commit, as `QueueView.commit`.
    pub commit: String,
    pub center: String,
    /// The radius used, after clamping to 1..=3.
    pub hops: usize,
    /// The centre first, then by depth, then by id.
    pub nodes: Vec<GraphNode>,
    /// Declared edges (never `mentions`) whose both ends are nodes; sorted by (from, field, to).
    pub edges: Vec<GraphEdge>,
    /// Nodes within `hops` were left out to keep at most `limit`.
    pub truncated: bool,
    /// The most nodes a graph holds (what `truncated` is measured against).
    #[serde(default)]
    pub limit: usize,
    /// How many of `nodes` are records at this revision (registry claims included); an `absent`
    /// id is a node but not a record.
    #[serde(default)]
    pub records: usize,
}

impl Session {
    /// The declared neighbourhood of `center`: breadth first in both directions up to `hops`
    /// (clamped to 1..=3). Prose citations are not relations and are left out. An unknown centre,
    /// or a revision that does not exist, is an error.
    pub fn graph(&self, rev: &RevSpec, center: &str, hops: usize) -> Result<GraphView> {
        let commit = self.resolve(rev)?;
        let short = Git::short(&commit);
        let an = self.analysis(&commit)?;
        let hops = hops.clamp(1, GRAPH_MAX_HOPS);
        let ix = an.graph.get_or_init(|| {
            let mut records: HashMap<String, usize> = HashMap::new();
            // The first record of a duplicated id, as `inspect` takes it.
            for (i, r) in an.snap.records.iter().enumerate() {
                records.entry(r.id.clone()).or_insert(i);
            }
            let declared: Vec<usize> = (0..an.edges.len())
                .filter(|&i| an.edges[i].1 != "mentions")
                .collect();
            let mut near: HashMap<String, Vec<String>> = HashMap::new();
            for &i in &declared {
                let (from, _, to) = &an.edges[i];
                near.entry(from.clone()).or_default().push(to.clone());
                near.entry(to.clone()).or_default().push(from.clone());
            }
            GraphIndex {
                records,
                near,
                declared,
            }
        });
        let record_of = |id: &str| ix.records.get(id).map(|&i| &an.snap.records[i]);
        let mut depth: HashMap<&str, usize> = HashMap::from([(center, 0)]);
        let mut queue = VecDeque::from([center]);
        while let Some(cur) = queue.pop_front() {
            let d = depth[cur];
            if d == hops {
                continue;
            }
            for n in ix.near.get(cur).into_iter().flatten().map(String::as_str) {
                if !depth.contains_key(n) {
                    depth.insert(n, d + 1);
                    queue.push_back(n);
                }
            }
        }
        let mut listed: Vec<(&str, usize)> = depth.into_iter().collect();
        listed.sort_by(|a, b| (a.1, a.0).cmp(&(b.1, b.0)));
        let truncated = listed.len() > GRAPH_MAX_NODES;
        listed.truncate(GRAPH_MAX_NODES);
        // Registry claims are records too (`inspect`), read only when a node is not a record.
        let claims = if listed.iter().any(|(id, _)| !ix.records.contains_key(*id)) {
            Some(self.registry_claims(&an, &commit)?)
        } else {
            None
        };
        let claim_of = |id: &str| claims.as_ref().and_then(|c| c.get(id));
        if record_of(center).is_none() && claim_of(center).is_none() {
            return Err(Error(format!("{center} is not a record at {short}")));
        }
        let nodes: Vec<GraphNode> = listed
            .iter()
            .map(|&(id, depth)| match (record_of(id), claim_of(id)) {
                (Some(r), _) => GraphNode {
                    id: id.into(),
                    kind: r.dir.clone(),
                    title: r
                        .fields
                        .get("title")
                        .map(|t| t.trim().trim_matches('"').to_string())
                        .unwrap_or_default(),
                    status: r.status().map(str::to_ascii_lowercase),
                    present: true,
                    depth,
                },
                (None, Some(c)) => GraphNode {
                    id: id.into(),
                    kind: "registry claim".into(),
                    title: inbox::first_line(&c.statement),
                    status: Some(c.status.to_ascii_lowercase()),
                    present: true,
                    depth,
                },
                (None, None) => GraphNode {
                    id: id.into(),
                    kind: "absent".into(),
                    title: String::new(),
                    status: None,
                    present: false,
                    depth,
                },
            })
            .collect();
        let kept: HashSet<&str> = listed.iter().map(|(id, _)| *id).collect();
        let mut edges: Vec<GraphEdge> = ix
            .declared
            .iter()
            .map(|&i| &an.edges[i])
            .filter(|(f, _, t)| kept.contains(f.as_str()) && kept.contains(t.as_str()))
            .map(|(f, k, t)| GraphEdge {
                from: f.clone(),
                field: k.clone(),
                to: t.clone(),
            })
            .collect();
        edges.sort_by(|a, b| (&a.from, &a.field, &a.to).cmp(&(&b.from, &b.field, &b.to)));
        edges.dedup();
        let records = nodes.iter().filter(|n| n.present).count();
        Ok(GraphView {
            commit: short,
            center: center.into(),
            hops,
            nodes,
            edges,
            truncated,
            limit: GRAPH_MAX_NODES,
            records,
        })
    }
}
