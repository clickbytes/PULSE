//! Solution shell. Views emit navigation commands and never perform source I/O.
mod appearance;
mod attention;
mod authoring;
mod board;
mod bookmarks;
mod checks;
mod comparison;
mod controls;
mod drafts;
mod editorial;
mod exchange;
mod inbox;
mod layout;
mod lineage;
mod lists;
mod look;
mod navigation;
mod pins;
mod records;
pub(crate) mod repo;
mod reviews;
mod routes;
mod startup;
#[cfg(test)]
mod testkit;
mod visits;
mod widgets;
mod wizard;
mod workbench_layout;
mod workbench_palette;
use crate::theme;
use eframe::egui::{self, Ui};
use pulse::git::{Error, Result};
use pulse::{
    command::{Navigate, Navigation},
    solution::*,
    view::SolutionView,
};
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    sync::{mpsc, Arc},
};
use visits::{identity, Basis, Visit};

pub fn is_manifest(p: &Path) -> bool {
    p.extension()
        .is_some_and(|x| x.eq_ignore_ascii_case("json"))
}

/// Decode independently so a future setting cannot erase unrelated preferences.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
enum SavedEntry<T> {
    Known(T),
    Unsupported(serde_json::Value),
}

impl<T> SavedEntry<T> {
    fn known(&self) -> Option<&T> {
        match self {
            Self::Known(value) => Some(value),
            Self::Unsupported(_) => None,
        }
    }
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Preferences {
    pl: bool,
    /// The id of a built-in theme; an unknown or empty one means the first (`themes::find`).
    theme: String,
    maps: std::collections::BTreeMap<String, Mapping>,
    recent: Vec<String>,
    snapshots: Vec<String>,
    bookmarks: Vec<bookmarks::Slot>,
    startup: Vec<startup::Entry>,
    editorial_points: Vec<SavedEntry<pulse::verification::editorial::challenges::EditorialCut>>,
    hidden: Vec<Widget>,
    /// Claim drafts that survive a restart; an entry this build cannot read is kept as it is.
    drafts: Vec<SavedEntry<pulse::solution::draft::saved::SavedDraft>>,
    visits: std::collections::BTreeMap<String, Visit>,
    layouts: std::collections::BTreeMap<String, SavedEntry<workbench_layout::Layout>>,
    resume: std::collections::BTreeMap<String, SavedEntry<board::SavedResume>>,
    /// The pages last opened in each lab, the newest first, under the same key as `resume`.
    recent_pages: std::collections::BTreeMap<String, Vec<SavedEntry<board::SavedResume>>>,
    last_live: Option<LiveLaunch>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LiveLaunch {
    manifest: PathBuf,
    mapping: Option<PathBuf>,
}
#[derive(Default)]
pub(crate) struct Studio {
    comparison: Option<Box<comparison::ComparisonPanel>>,
    comparison_actions: board::ComparisonActions,
    inbox: inbox::Panel,
    lineage: lineage::Panel,
    lists: lists::Lists,
    desk: exchange::Desk,
    drafts: drafts::Desk,
    bookmarks: bookmarks::Panel,
    startup: startup::Panel,
    editorial: editorial::Editor,
    checks: checks::Checks,
    attention: attention::Attention,
    reviews: reviews::Reviews,
    routes: routes::Routes,
    pub inspect: Option<records::Target>,
    records_return: Option<records::Return>,
    workbench: board::Workbench,
    resume_requested: bool,
    resume_pending: bool,
    resume_fallback: Option<pulse::command::Location>,
    pub active: bool,
    pub prefs: Preferences,
    /// Saved preference fields this build could not read or does not know (see `restore`).
    kept: serde_json::Map<String, serde_json::Value>,
    /// The whole saved value, when it was not an object.
    kept_all: Option<serde_json::Value>,
    file: String,
    save_path: String,
    folder: String,
    editor: String,
    wizard: Option<wizard::Wizard>,
    settings: bool,
    theme_from_file: bool,
    setup_source: Option<String>,
    workbench_visit_dir: Option<PathBuf>,
    keep: bool,
    confirm: bool,
    basis: Basis,
    mapping: Mapping,
    workspace: Option<Arc<SolutionView>>,
    nav: Navigation,
    query: String,
    global: bool,
    changes: Option<Changes>,
    message: String,
    /// The tabs the last re-read closed; its own line, so `message` stays as it was.
    closed_tabs: String,
    failed: bool,
    drawer: bool,
    /// What the top bar asked of the research window, in this frame.
    top_request: Option<controls::TopRequest>,
    /// The button that opens the browser of a narrow window.
    browse_id: Option<egui::Id>,
    title_rect: Option<egui::Rect>,
    replay: Option<String>,
    opened_from: OpenedFrom,
    pending: Option<mpsc::Receiver<Result<Outcome>>>,
}
#[derive(Clone, Default)]
enum OpenedFrom {
    #[default]
    Memory,
    Manifest {
        path: PathBuf,
        mapping: Option<PathBuf>,
    },
    Receipt(PathBuf),
}

fn at_path(key: String, path: &Path) -> String {
    format!("{key}/file/{}", digest(path.as_os_str().as_encoded_bytes()))
}

impl OpenedFrom {
    fn visit_key(&self, m: &Manifest) -> String {
        let key = identity(m);
        if let Some(path) = self.manifest_path() {
            at_path(key, path)
        } else {
            key
        }
    }

    fn manifest_path(&self) -> Option<&Path> {
        match self {
            Self::Manifest { path, .. } => Some(path),
            Self::Memory | Self::Receipt(_) => None,
        }
    }

    fn protected(&self) -> Vec<PathBuf> {
        match self {
            Self::Memory => Vec::new(),
            Self::Manifest { path, mapping } => {
                std::iter::once(path).chain(mapping).cloned().collect()
            }
            Self::Receipt(path) => pulse::verification::paths::protected_snapshot(path).to_vec(),
        }
    }

    fn replay(&self) -> bool {
        matches!(self, Self::Receipt(_))
    }
}

enum Read {
    Loaded(Box<SolutionView>, OpenedFrom),
    Invalid(String, String),
}
enum Comparison {
    Registered(
        Box<pulse::solution::startup::Registration>,
        Result<Option<Changes>>,
    ),
    Previous(Option<Changes>),
    Confirmed(Result<Changes>),
}
enum Outcome {
    ReviewPoint(Box<inbox::ReviewPoint>),
    ClaimCompared(Box<inbox::ComparedClaim>),
    EvidenceInspected(Box<inbox::Inspected>),
    Registered(Box<pulse::solution::startup::Registration>),
    Bookmark(Box<bookmarks::Response>),
    Inbox(Box<inbox::Response>),
    Lineage(Box<lineage::Report>),
    Editorial(editorial::Response),
    Exchange(String, pulse::verification::handoff::Exchange),
    Checks(String, Vec<pulse::verification::Task>, Option<String>),
    Reviews(Box<reviews::ReviewPage>),
    Prepared(Box<SolutionView>, OpenedFrom, Comparison),
    Invalid(String, String),
    Saved(String),
    /// A claim draft was exported: the draft buffer key and the message.
    DraftExported(String, String),
    CreatedManifest(wizard::Created),
    DocumentDiff(Box<comparison::ComparisonPanel>),
    ArchiveComparisonFailed(Box<comparison::ArchiveFailure>),
    Compared(Changes),
    WorkbenchVisit(Box<visits::WorkbenchVisit>),
    Captured(
        String,
        Option<Visit>,
        Option<Box<pulse::solution::startup::Registration>>,
    ),
}
impl Studio {
    pub fn open_mapped(&mut self, p: &Path, map: &Path) {
        self.active = true;
        self.resume_requested = true;
        self.file = p.display().to_string();
        let p = p.to_owned();
        let map = map.to_owned();
        self.read_workspace(move || {
            let path = std::path::absolute(p)?;
            let map = std::path::absolute(map)?;
            let raw = std::fs::read_to_string(&path)?;
            let local = serde_json::from_slice(&std::fs::read(&map)?)?;
            Ok(Read::Loaded(
                Box::new(Workspace::load(raw, &local)?),
                OpenedFrom::Manifest {
                    path,
                    mapping: Some(map),
                },
            ))
        });
    }
    /// Reads the saved solution preferences field by field. A field this build cannot read (an
    /// unknown `hidden` widget, say), and a field it does not know at all, is kept as raw JSON and
    /// written back by `saved_value`; the other fields still load. A value that is not an object
    /// is kept whole. Nothing saved is erased because one part of it cannot be read.
    pub fn restore(&mut self, v: &serde_json::Value) {
        use serde_json::{json, Map, Value};
        self.kept = Map::new();
        self.kept_all = None;
        let Some(saved) = v.as_object() else {
            self.kept_all = Some(v.clone());
            self.prefs = Preferences::default();
            self.error("saved solution settings are not readable and are kept unchanged");
            return;
        };
        let known: Vec<String> = match serde_json::to_value(Preferences::default()) {
            Ok(Value::Object(o)) => o.keys().cloned().collect(),
            _ => Vec::new(),
        };
        let (mut readable, mut unreadable) = (Map::new(), Vec::new());
        for (name, value) in saved {
            if !known.contains(name) {
                self.kept.insert(name.clone(), value.clone());
            } else if serde_json::from_value::<Preferences>(json!({ name.as_str(): value })).is_ok()
            {
                readable.insert(name.clone(), value.clone());
            } else {
                self.kept.insert(name.clone(), value.clone());
                unreadable.push(name.as_str());
            }
        }
        self.prefs = serde_json::from_value(Value::Object(readable)).unwrap_or_default();
        if !unreadable.is_empty() {
            self.error(format!(
                "saved solution settings kept unchanged because they cannot be read: {}",
                unreadable.join(", ")
            ));
        }
    }
    /// The preferences as the window state file holds them: what this build writes, plus every
    /// saved part it could not read or does not know, exactly as it was read.
    pub fn saved_value(&self) -> serde_json::Value {
        if let Some(all) = &self.kept_all {
            return all.clone();
        }
        let mut value = serde_json::json!(self.prefs);
        if let Some(object) = value.as_object_mut() {
            if !self.active
                || self.workspace.is_none()
                || self.settings
                || self.startup.shown
                || self.wizard.is_some()
                || self.drafts.shown
                || self.inbox.shown
                || self.checks.shown
                || self.inspect.is_some()
            {
                object.insert("last_live".into(), serde_json::Value::Null);
            }
            for (name, kept) in &self.kept {
                object.insert(name.clone(), kept.clone());
            }
        }
        value
    }

    pub(crate) fn has_last_live(&self) -> bool {
        self.prefs
            .last_live
            .as_ref()
            .is_some_and(|last| last.manifest.is_absolute() && is_manifest(&last.manifest))
    }

    pub(crate) fn reopen_last_live(&mut self) {
        // The embedding caller can choose a workspace before the first window frame.
        // Keep that choice and any preference-read diagnostic intact.
        if self.active || self.workspace.is_some() || self.pending.is_some() || self.failed {
            return;
        }
        let Some(last) = self
            .prefs
            .last_live
            .clone()
            .filter(|_| self.has_last_live())
        else {
            return;
        };
        if let Some(mapping) = &last.mapping {
            self.open_mapped(&last.manifest, mapping);
        } else {
            self.open(&last.manifest);
        }
    }

    pub fn open(&mut self, p: &Path) {
        self.active = true;
        self.file = p.display().to_string();
        self.load(false)
    }
    pub fn error(&mut self, e: impl ToString) {
        self.failed = true;
        self.message = e.to_string()
    }
    fn run(&mut self, f: impl FnOnce() -> Result<Outcome> + Send + 'static) {
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(f());
        });
        self.message.clear();
        self.closed_tabs.clear();
        self.failed = false;
    }
    fn read_workspace(&mut self, read: impl FnOnce() -> Result<Read> + Send + 'static) {
        let visits = self.prefs.visits.clone();
        let registrations = self.prefs.startup.clone();
        let previous_origin = self.opened_from.clone();
        let previous = self.workspace.clone();
        self.run(move || match read()? {
            Read::Invalid(raw, error) => Ok(Outcome::Invalid(raw, error)),
            Read::Loaded(w, origin) => {
                if let Some(comparison) = startup::comparison(&registrations, &origin, &w) {
                    return Ok(Outcome::Prepared(w, origin, comparison));
                }
                let visit = visits
                    .get(&origin.visit_key(&w.manifest))
                    .filter(|_| !origin.replay());
                let comparison = match visit {
                    Some(v) => Comparison::Confirmed(v.compare(&w)),
                    None => Comparison::Previous(
                        previous
                            .as_ref()
                            .filter(|_| previous_origin.manifest_path() == origin.manifest_path())
                            .and_then(|old| w.changes(&old.receipt).ok()),
                    ),
                };
                Ok(Outcome::Prepared(w, origin, comparison))
            }
        });
    }
    fn load(&mut self, replay: bool) {
        self.resume_requested = !replay;
        let file = if replay {
            self.save_path.clone()
        } else {
            self.file.clone()
        };
        let maps = self.prefs.maps.clone();
        let registered = self.prefs.startup.clone();
        self.read_workspace(move || {
            let path = std::path::absolute(file.trim())?;
            if !replay {
                if let Some(w) = startup::open_known(&registered, &path) {
                    return Ok(Read::Loaded(
                        Box::new(w?),
                        OpenedFrom::Manifest {
                            path,
                            mapping: None,
                        },
                    ));
                }
            }
            let empty = Mapping::default();
            let w = if replay {
                Workspace::reopen_with(&path, |receipt| {
                    let manifest = Manifest::parse(&receipt.manifest)?;
                    Ok(maps
                        .get(&scope_key(&manifest, &receipt.manifest))
                        .unwrap_or(&empty))
                })?
            } else {
                let raw = std::fs::read_to_string(&path)?;
                let manifest = match Manifest::parse(&raw) {
                    Ok(m) => m,
                    Err(e) => return Ok(Read::Invalid(raw, e.0)),
                };
                let key = at_path(scope_key(&manifest, &raw), &path);
                Workspace::load(raw, maps.get(&key).unwrap_or(&empty))?
            };
            let origin = if replay {
                OpenedFrom::Receipt(path)
            } else {
                OpenedFrom::Manifest {
                    path,
                    mapping: None,
                }
            };
            Ok(Read::Loaded(Box::new(w), origin))
        });
    }
    fn refresh(&mut self, raw: String) {
        let map = self.mapping.clone();
        self.read_workspace(move || {
            Ok(Read::Loaded(
                Box::new(Workspace::load(raw, &map)?),
                OpenedFrom::Memory,
            ))
        })
    }
    fn reload(&mut self) {
        self.reload_sources(false)
    }

    fn reload_sources(&mut self, apply: bool) {
        if let Some(pin) = self.bookmarks.active.clone() {
            self.open_bookmark(pin, bookmarks::Mode::Refresh);
            return;
        }
        let Some(current) = self.workspace.clone() else {
            return;
        };
        let origin = self.opened_from.clone();
        if !apply {
            if let Some(reg) = self.startup.active.clone() {
                self.open_registered(*reg, false);
                return;
            }
        }
        let map = if apply {
            self.mapping.clone()
        } else {
            current.mapping.clone()
        };
        let confirmed = self.prefs.maps.clone();
        self.read_workspace(move || {
            let workspace = match &origin {
                OpenedFrom::Receipt(path) => Workspace::reopen_with(path, |receipt| {
                    if receipt != &current.receipt {
                        return Err(Error("Snapshot replaced. Reopen it explicitly.".into()));
                    }
                    Ok(&map)
                })?,
                OpenedFrom::Manifest { path, .. } => {
                    let raw = std::fs::read_to_string(path)?;
                    let authorized = if raw == current.receipt.manifest {
                        map
                    } else {
                        let manifest = Manifest::parse(&raw)?;
                        confirmed
                            .get(&at_path(scope_key(&manifest, &raw), path))
                            .cloned()
                            .unwrap_or_default()
                    };
                    Workspace::load(raw, &authorized)?
                }
                OpenedFrom::Memory => Workspace::load(current.receipt.manifest.clone(), &map)?,
            };
            Ok(Read::Loaded(Box::new(workspace), origin))
        });
    }
    fn poll(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.pending else { return };
        let result = match rx.try_recv() {
            Ok(r) => r,
            Err(mpsc::TryRecvError::Empty) => {
                ctx.request_repaint_after(std::time::Duration::from_millis(25));
                return;
            }
            Err(_) => Err(Error("worker stopped".into())),
        };
        self.pending = None;
        match result {
            Ok(Outcome::Bookmark(response)) => self.bookmarked(*response),
            Ok(Outcome::EvidenceInspected(response)) => self.evidence_inspected(response),
            Ok(Outcome::ClaimCompared(response)) => self.claim_compared(response),
            Ok(Outcome::ReviewPoint(point)) => self.review_point_ready(*point),
            Ok(Outcome::Inbox(response)) => self.inbox_loaded(*response),
            Ok(Outcome::Lineage(report)) => self.lineaged(report),
            Ok(Outcome::Editorial(response)) => self.editorial_loaded(response),
            Ok(Outcome::Exchange(path, history)) => self.exchanged(path, history),
            Ok(Outcome::Checks(path, tasks, id)) => self.loaded_store(path, tasks, id),
            Ok(Outcome::Reviews(page)) => self.reviewed(page),
            Ok(Outcome::CreatedManifest(path)) => self.manifest_created(path),
            Err(e) => {
                self.resume_requested = false;
                self.error(e);
            }
            Ok(Outcome::Invalid(raw, e)) => {
                self.resume_requested = false;
                self.error(e);
                self.editor = raw;
                self.settings = true;
            }
            Ok(Outcome::Saved(s)) => {
                self.message = s;
                self.failed = false;
            }
            Ok(Outcome::DraftExported(key, s)) => {
                self.draft_exported(&key);
                self.message = s;
                self.failed = false;
            }
            Ok(Outcome::Registered(reg)) => {
                self.registered(reg);
                self.basis = Basis::Previous;
                self.changes = None;
                self.message = widgets::Lang(self.prefs.pl)
                    .t("Included in startup review", "Dodano do przeglądu")
                    .into();
            }
            Ok(Outcome::WorkbenchVisit(visit)) => self.install_workbench_visit(*visit),
            Ok(Outcome::Captured(s, visit, registration)) => {
                if let Some(reg) = registration {
                    self.registered(reg);
                    self.basis = Basis::Confirmed;
                    self.changes = Some(Changes::default());
                } else if let (Some(v), Some(w)) = (visit, self.workspace.as_ref()) {
                    self.prefs
                        .visits
                        .insert(self.opened_from.visit_key(&w.manifest), v);
                    self.basis = Basis::Confirmed;
                    self.changes = Some(Changes::default());
                }
                self.prefs.snapshots.retain(|p| p != &s);
                self.prefs.snapshots.insert(0, s.clone());
                self.prefs.snapshots.truncate(12);
                self.message = s;
            }
            Ok(Outcome::DocumentDiff(d)) => self.compared_document(d, ctx),
            Ok(Outcome::ArchiveComparisonFailed(failure)) => {
                self.archive_comparison_failed(*failure, ctx)
            }
            Ok(Outcome::Compared(c)) => {
                self.basis = Basis::Manual;
                self.changes = Some(c);
                if let Some(w) = &self.workspace {
                    let _ = self.nav.apply(w, Navigate::Node(w.manifest.entry.clone()));
                }
                self.settings = false;
            }
            Ok(Outcome::Prepared(w, origin, comparison)) => {
                self.install_prepared(w, origin, comparison)
            }
        }
    }
    #[cfg(test)]
    fn install(&mut self, w: Box<SolutionView>, replay: bool) {
        let previous = self
            .workspace
            .as_ref()
            .and_then(|old| w.changes(&old.receipt).ok());
        let origin = if replay {
            OpenedFrom::Receipt(self.save_path.clone().into())
        } else {
            OpenedFrom::Memory
        };
        self.install_prepared(w, origin, Comparison::Previous(previous));
    }
    fn install_prepared(
        &mut self,
        w: Box<SolutionView>,
        origin: OpenedFrom,
        comparison: Comparison,
    ) {
        self.install_focus(w, origin, comparison, None)
    }

    fn install_focus(
        &mut self,
        w: Box<SolutionView>,
        origin: OpenedFrom,
        comparison: Comparison,
        focus: Option<Navigation>,
    ) {
        self.bookmarks.active = None;
        let replay = origin.replay();
        self.wizard = None;
        let was_live = self.replay.is_none();
        let same_origin = self.opened_from.manifest_path() == origin.manifest_path();
        let resume_requested = std::mem::take(&mut self.resume_requested);
        self.resume_pending = !replay
            && origin.manifest_path().is_some()
            && (resume_requested || self.resume_pending || self.resume_fallback.is_some())
            && focus.is_none();
        self.resume_fallback = None;
        self.startup.installed();
        if let Some(path) = origin.manifest_path() {
            self.file = path.display().to_string();
        }
        self.replay = match &origin {
            OpenedFrom::Receipt(path) => Some(path.display().to_string()),
            _ => None,
        };
        self.opened_from = origin;
        self.drafts.reload();
        self.comparison = None;
        self.comparison_actions = Default::default();
        self.editorial = Default::default();
        self.lists = Default::default();
        self.lineage = Default::default();
        self.inbox = Default::default();
        self.reviews.invalidate();
        self.routes = Default::default();
        self.confirm = false;
        (self.basis, self.changes) = match comparison {
            Comparison::Registered(reg, result) => {
                self.startup.active = Some(reg);
                match result {
                    Ok(Some(changes)) => (Basis::Confirmed, Some(changes)),
                    Ok(None) => (Basis::Previous, None),
                    Err(e) => {
                        self.error(e);
                        (Basis::Unavailable, None)
                    }
                }
            }
            Comparison::Previous(c) => (Basis::Previous, c),
            Comparison::Confirmed(Ok(c)) => (Basis::Confirmed, Some(c)),
            Comparison::Confirmed(Err(e)) => {
                self.error(e);
                (Basis::Unavailable, None)
            }
        };
        // Only the lab that was open, read again from its file, keeps its tabs.
        let again = was_live
            && same_origin
            && !replay
            && !resume_requested
            && focus.is_none()
            && self.opened_from.manifest_path().is_some();
        let before = self
            .workspace
            .clone()
            .filter(|old| {
                again
                    && old.manifest.solution_id == w.manifest.solution_id
                    && old.manifest.lab_id == w.manifest.lab_id
            })
            .map(|old| (old, self.nav.tabs.clone()));
        if let Some(old) = self.workspace.as_ref().filter(|old| {
            was_live
                && same_origin
                && !replay
                && old.manifest.solution_id == w.manifest.solution_id
                && old.manifest.lab_id == w.manifest.lab_id
        }) {
            let mut missing = self.nav.reconcile(old, &w);
            if let Some(reason) =
                self.workbench
                    .unavailable_pin(old, &w, widgets::Lang(self.prefs.pl))
            {
                missing.push(reason);
            }
            if !missing.is_empty() {
                self.error(missing.join("\n"));
            }
        } else {
            self.reviews = Default::default();
            self.checks = Default::default();
            self.desk = Default::default();
            self.query.clear();
            self.global = false;
            self.nav = Navigation::default();
            self.nav.current.node = w.manifest.entry.clone();
            if let Some(focus) = focus {
                self.nav = focus;
            } else if let Some(pin) = &w.receipt.experiment_selection {
                self.nav.current.node = pin.node.clone();
                if let Err(e) = self.nav.apply(&w, pins::navigate(pin)) {
                    let reason = match &w.experiment_selection {
                        Some(ExperimentReplay::Unavailable { reason }) => reason.as_str(),
                        _ => &e.0,
                    };
                    self.nav.current.experiment = Some(pulse::command::ExperimentFocus {
                        id: pin.experiment.clone(),
                        view: pin.view.clone(),
                        sample: Some(pin.sample.clone()),
                        rank: None,
                    });
                    self.error(format!("{} · {}", pin.identity, reason));
                }
                self.nav.history.clear();
            } else if let Some(key) = w.receipt.selected.clone() {
                if let Err(e) = self.nav.apply(&w, Navigate::Document(key)) {
                    self.error(e)
                } else if let Some(id) = w.receipt.sample.clone() {
                    if let Err(e) = self.nav.apply(&w, Navigate::Sample(id)) {
                        self.error(e)
                    }
                }
                self.nav.history.clear();
            }
        }
        self.mapping = w.mapping.clone();
        if let Some(path) = self.opened_from.manifest_path() {
            let key = at_path(scope_key(&w.manifest, &w.receipt.manifest), path);
            self.prefs.maps.insert(key, self.mapping.clone());
        }
        self.prefs.maps.insert(
            scope_key(&w.manifest, &w.receipt.manifest),
            self.mapping.clone(),
        );
        if !replay && !self.file.is_empty() {
            self.prefs.recent.retain(|p| p != &self.file);
            self.prefs.recent.insert(0, self.file.clone());
            self.prefs.recent.truncate(10);
        }
        if let OpenedFrom::Manifest { path, mapping } = &self.opened_from {
            self.prefs.last_live = std::path::absolute(path).ok().map(|manifest| LiveLaunch {
                manifest,
                mapping: mapping
                    .as_ref()
                    .and_then(|path| std::path::absolute(path).ok()),
            });
        }
        self.editor = w.receipt.manifest.clone();
        self.settings = !w.view.unavailable.is_empty();
        self.records_return = None;
        let new: Arc<SolutionView> = Arc::from(w);
        self.workspace = Some(new.clone());
        // After the last change of `nav`: `Workbench::reconcile` compares it with the place kept.
        if let Some((old, records)) = before {
            let l = widgets::Lang(self.prefs.pl);
            let closed = self.workbench.reread(&old, &new, &self.nav, &records, l);
            if !closed.is_empty() {
                self.closed_tabs = format!(
                    "{}: {}",
                    l.t(
                        "Closed tabs that no longer match the files",
                        "Zamknięte karty, które nie pasują już do plików",
                    ),
                    closed.join("; ")
                );
            }
        }
    }
    pub fn draw(&mut self, ui: &mut Ui) {
        self.poll(ui.ctx());
        let lang = widgets::Lang(self.prefs.pl);
        let w = self.workspace.clone();
        if self.wizard.is_none()
            && !self.startup.shown
            && ui.input(|i| i.key_pressed(egui::Key::F5))
            && self.pending.is_none()
        {
            self.reload()
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(theme::CHROME()))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = egui::vec2(8., 7.);
                ui.spacing_mut().item_spacing.y = 0.;
                if self.wizard.is_some() {
                    egui::Frame::new()
                        .inner_margin(14)
                        .show(ui, |ui| self.wizard_toolbar(ui, lang));
                } else {
                    self.toolbar(ui, lang, w.as_deref());
                }
                if !self.active
                    || self.inspect.is_some()
                    || self.startup.shown
                    || self.settings
                    || self.wizard.is_some()
                {
                    self.inbox.cancel_attachment();
                }
                if self.pending.is_some()
                    || !self.message.is_empty()
                    || !self.closed_tabs.is_empty()
                {
                    egui::Frame::new()
                        .inner_margin(egui::Margin::symmetric(14, 4))
                        .show(ui, |ui| {
                            if self.pending.is_some() {
                                ui.horizontal(|ui| {
                                    ui.spinner();
                                    ui.label(lang.t("Reading…", "Odczyt…"));
                                });
                            }
                            if !self.message.is_empty() {
                                ui.colored_label(
                                    if self.failed {
                                        theme::ROSE()
                                    } else {
                                        theme::GREEN()
                                    },
                                    &self.message,
                                );
                            }
                            if !self.closed_tabs.is_empty() {
                                ui.colored_label(theme::ROSE(), &self.closed_tabs);
                            }
                        });
                }
                // The research window draws to the edges; every other view keeps a margin.
                let margin: i8 = if self.board_shown() { 0 } else { 14 };
                egui::Frame::new().inner_margin(margin).show(ui, |ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(8., 7.);
                    if self.wizard.is_some() {
                        self.draw_wizard(ui, lang);
                    } else if self.startup.shown {
                        egui::ScrollArea::vertical()
                            .id_salt("startup-review")
                            .show(ui, |ui| {
                                ui.add_enabled_ui(self.pending.is_none(), |ui| {
                                    self.review_list(ui, lang)
                                });
                            });
                    } else if self.settings || w.is_none() {
                        egui::ScrollArea::vertical()
                            .id_salt("setup")
                            .show(ui, |ui| self.setup(ui, lang, w.as_deref()));
                    } else if let Some(w) = w {
                        if self.drafts.shown {
                            self.draft_view(ui, lang, &w);
                        } else if self.inbox.shown {
                            egui::ScrollArea::vertical()
                                .id_salt(("inbox", self.inbox.detail_open()))
                                .show(ui, |ui| self.inbox_view(ui, lang, &w));
                        } else if self.checks.shown {
                            egui::ScrollArea::vertical()
                                .id_salt(("local-checks", self.inbox.focus.is_some()))
                                .show(ui, |ui| {
                                    self.checks_panel(ui, lang, &w);
                                    if self.inbox.focus.is_none() || self.inbox.handoff().is_some()
                                    {
                                        self.exchange_panel(ui, lang, &w);
                                    }
                                    if self.inbox.focus.is_none()
                                        || self.inbox.editorial().is_some()
                                    {
                                        self.editorial_panel(ui, lang, &w);
                                    }
                                    if self.inbox.requested {
                                        self.load_inbox(&w, None);
                                    }
                                });
                        } else {
                            self.board(ui, lang, &w);
                        }
                    }
                });
            });
    }
}
fn scope_key(m: &Manifest, raw: &str) -> String {
    format!("{}/{}/{}", m.lab_id, m.solution_id, digest(raw.as_bytes()))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn superseded_reader_cannot_publish_its_result() {
        let mut studio = Studio::default();
        let (old_tx, old_rx) = mpsc::channel();
        studio.pending = Some(old_rx);
        studio.run(|| Ok(Outcome::Saved("latest".into())));
        assert!(old_tx.send(Ok(Outcome::Saved("stale".into()))).is_err());
        let ctx = egui::Context::default();
        for _ in 0..200 {
            studio.poll(&ctx);
            if studio.pending.is_none() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(studio.message, "latest");
    }
}

#[cfg(test)]
mod reload_tests;
