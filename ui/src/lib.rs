//! PULSE window: app state and drawing. Draws `pulse::view`; never reads git itself and changes
//! its state only through `pulse::command::apply`. The binary (`main.rs`) is thin so tests can
//! drive the app without a window.
pub mod control;
mod explorer;
mod fonts;
mod graph;
mod inspector;
mod panels;
mod suggest;
pub mod theme;
mod widgets;
mod worker;

use eframe::egui::{self, Key, Modifiers, RichText};
use egui_dock::{DockArea, DockState, NodeIndex, TabViewer};
use pulse::command::{apply, Command};
use pulse::state::State;
use pulse::view::{
    Inspector, Presence, QueueFilter, QueueView, RetroView, RevSpec, Revision, Session, UiState,
};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use theme::{AMBER, MUTED, ROSE};
use worker::{Done, Job, Kind, Poll, Worker};

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Tab {
    /// The left region (docs/SHELL.md S2): the user's projects; later the claims tree (S3).
    Explorer,
    Queue,
    Inspector,
    Evidence,
    History,
    /// The declared links around the selected record, drawn as a graph (ui/src/graph.rs).
    Relations,
}

impl Tab {
    pub fn title(self) -> &'static str {
        match self {
            Tab::Explorer => "Explorer",
            Tab::Queue => "Queue",
            Tab::Inspector => "Inspector",
            Tab::Evidence => "Evidence",
            Tab::History => "History",
            Tab::Relations => "Relations",
        }
    }

    /// The tab's icon (a `widgets::icon_path` name).
    fn icon(self) -> &'static str {
        match self {
            Tab::Explorer => "grid",
            Tab::Queue | Tab::History => "clock",
            Tab::Relations => "branch",
            Tab::Inspector => "panel",
            Tab::Evidence => "file",
        }
    }
}

type Answer<T> = Result<T, String>;

#[derive(Clone, Copy)]
enum EvStep {
    Home,
    End,
    Next,
    Prev,
}

/// The two regions that hide and come back (docs/SHELL.md S2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Region {
    Left,
    Bottom,
}

const PANEL_ORDER: [Tab; 4] = [Tab::Queue, Tab::Inspector, Tab::Evidence, Tab::History];

/// Everything the panels read. View answers are cached by their inputs and recomputed only when a
/// command changed those inputs (never git in an unchanged frame).
pub struct Model {
    pub session: Option<Session>,
    /// Why the last attempt to open a repository failed; repeated when a command needs one, so a
    /// later command does not hide the reason behind "no repository is open". F5 retries the open
    /// while it is set. It is read only when there is no session; a failed open while a
    /// repository is open leaves the old session in place and the value unused (CL1-8).
    pub open_error: Option<String>,
    pub repo: Option<PathBuf>,
    pub ui: UiState,
    pub revisions: Vec<Revision>,
    /// Why the revision list is empty, if listing failed.
    pub revisions_error: Option<String>,
    pub queue: Option<((RevSpec, QueueFilter), Answer<QueueView>)>,
    /// The queue without filters, for the chip counts.
    pub base: Option<(RevSpec, Answer<QueueView>)>,
    pub inspector: Option<((RevSpec, String), Answer<Inspector>)>,
    pub retro: Option<((RevSpec, String), Answer<RetroView>)>,
    pub status: String,
    pub status_is_error: bool,
    pub filter_text: String,
    pub rev_text: String,
    pub picker_open: bool,
    pub focus_filter: bool,
    /// The dropdown under the filter field (ui/src/suggest.rs).
    suggest: suggest::Suggest,
    pub focus_rev: bool,
    /// Set when the selection changed; the Queue clears it once its table has scrolled.
    pub scroll_to_selected: std::cell::Cell<bool>,
    pub reset_layout: bool,
    /// The start card: its path field and whether it is shown over an open repository.
    pub open_text: String,
    pub open_dialog: bool,
    pub focus_open: bool,
    pub help_open: bool,
    /// The last repositories opened, newest first (at most 5), kept in the state file.
    pub recent: Vec<PathBuf>,
    /// The user's projects: pinned folders and projects folders (docs/SHELL.md), kept in the
    /// state file under `layout.projects`.
    pub projects: pulse::projects::ProjectList,
    /// The last scan of `projects`; redone when the dialog opens and after each change. The scan
    /// runs on its own thread (`pending_scan`); the dialog shows this list until the next lands.
    pub project_scan: pulse::projects::Scan,
    /// The scan on its way, if any: its answer carries the number of the scan it answers.
    pending_scan: Option<std::sync::mpsc::Receiver<(u64, pulse::projects::Scan)>>,
    /// Numbers the scans; an answer for an older number is dropped.
    scan_gen: u64,
    /// For each entry of `project_scan`, whether it is the open repository; worked out when the
    /// scan or the repository changes, never per frame (the Explorer marks it).
    pub project_is_open: Vec<bool>,
    /// Selected row among the entries the filter shows.
    pub project_sel: usize,
    pub project_filter: String,
    /// The answer to the last add or remove: (text, is an error).
    pub project_note: Option<(String, bool)>,
    /// Whether the path field had focus in the last frame: Enter there opens the typed path (as
    /// the old Open card did); elsewhere Enter opens the selected entry.
    pub path_field_focused: bool,
    /// A region toggle asked for this frame (Ctrl+B, Ctrl+J); the shell applies it.
    pub toggle_region: Option<Region>,
    /// Whether the dialog's filter field had focus in the last frame.
    pub filter_field_focused: bool,
    /// Scroll the selected project row into view once (after an arrow key).
    pub project_scroll: bool,
    pub close_focused: bool,
    pub refresh_requested: bool,
    /// The panel that has keyboard focus (Tab / Shift+Tab); J/K/Home/End/Enter act on it.
    pub focus: Tab,
    /// Highlighted support card in the Evidence panel (moved with J/K, opened with Enter).
    pub ev_cursor: Option<usize>,
    /// Scroll the highlighted card into view once.
    pub ev_scroll: std::cell::Cell<bool>,
    /// Counts git-backed recomputations; tests use it to prove idle frames do no work.
    pub recomputations: usize,
    /// View calls run here, never on the UI thread.
    worker: Option<Worker>,
    /// What has been asked of the worker and not answered yet.
    pub pending_queue: Option<(RevSpec, QueueFilter)>,
    pub pending_base: Option<RevSpec>,
    /// The Explorer's tree of the open project, asked only while an Explorer tab is in the dock.
    pub outline: Option<(RevSpec, Answer<pulse::view::Outline>)>,
    pub pending_outline: Option<RevSpec>,
    /// Set by the shell each frame: whether an Explorer tab is in the dock.
    pub want_outline: bool,
    /// The Relations tab's graph, keyed by (revision, record).
    pub graph: Option<((RevSpec, String), Answer<pulse::view::GraphView>)>,
    pub pending_graph: Option<(RevSpec, String)>,
    /// Whether a Relations tab is in the dock (the graph is asked only then).
    pub want_graph: bool,
    /// How many hops the Relations tab shows (1 or 2); a Cell, since the tab draws from `&Model`.
    pub graph_hops: std::cell::Cell<usize>,
    /// The Relations tab's zoom; `None` fits the graph to the canvas.
    pub graph_zoom: std::cell::Cell<Option<f32>>,
    /// A tab a panel asks to bring forward (the Inspector's Relations button); a Cell, since
    /// panels draw from `&Model`. Taken after the dock is drawn.
    pub focus_request: std::cell::Cell<Option<Tab>>,
    pub pending_inspector: Option<(RevSpec, String)>,
    pub pending_retro: Option<(RevSpec, String)>,
    pub pending_revisions: bool,
    /// The commit HEAD named at the last check, when it differs from the session's.
    pub head_moved: Option<String>,
    pub pending_head: bool,
    last_head_check: Option<Instant>,
    /// The state file; `None` when no file is used or the saved one could not be read.
    pub store: Option<State>,
    /// The selection the last `Capture` froze.
    pub last_captured: Option<Value>,
}

impl Model {
    fn new(repo: Option<&Path>) -> Model {
        let mut m = Model {
            session: None,
            open_error: None,
            repo: repo.map(Path::to_path_buf),
            ui: UiState::default(),
            revisions: vec![],
            revisions_error: None,
            queue: None,
            base: None,
            inspector: None,
            retro: None,
            status: String::new(),
            status_is_error: false,
            filter_text: String::new(),
            rev_text: String::new(),
            picker_open: false,
            focus_filter: false,
            suggest: Default::default(),
            focus_rev: false,
            scroll_to_selected: std::cell::Cell::new(false),
            reset_layout: false,
            open_text: String::new(),
            open_dialog: false,
            focus_open: false,
            help_open: false,
            recent: vec![],
            projects: Default::default(),
            project_scan: Default::default(),
            pending_scan: None,
            scan_gen: 0,
            project_is_open: vec![],
            project_sel: 0,
            project_filter: String::new(),
            project_note: None,
            path_field_focused: false,
            project_scroll: false,
            filter_field_focused: false,
            toggle_region: None,
            close_focused: false,
            refresh_requested: false,
            focus: Tab::Queue,
            ev_cursor: None,
            ev_scroll: std::cell::Cell::new(false),
            recomputations: 0,
            worker: None,
            pending_queue: None,
            outline: None,
            pending_outline: None,
            want_outline: false,
            graph: None,
            pending_graph: None,
            want_graph: false,
            graph_hops: std::cell::Cell::new(2),
            graph_zoom: std::cell::Cell::new(None),
            focus_request: std::cell::Cell::new(None),
            pending_base: None,
            pending_inspector: None,
            pending_retro: None,
            pending_revisions: false,
            head_moved: None,
            pending_head: false,
            last_head_check: None,
            store: None,
            last_captured: None,
        };
        if let Some(p) = repo {
            m.open_text = p.display().to_string();
            if let Err(e) = m.install(&p.display().to_string()) {
                m.open_error = Some(e.clone());
                m.set_error(e);
            }
        }
        m.focus_open = m.session.is_none();
        m
    }

    /// Opens the repository at `typed` and makes it the window's one repository (D23): the caches,
    /// selection and filter of the previous one are dropped once the new one has opened.
    /// An invalid path changes nothing but the status line.
    pub fn open_repo(&mut self, typed: &str) {
        let typed = typed.trim();
        match self.install(typed) {
            Ok(()) => {
                self.open_dialog = false;
                self.status = format!("opened {typed}");
                self.status_is_error = false;
            }
            Err(e) => {
                self.open_error = Some(e.clone());
                self.set_error(e);
            }
        }
    }

    /// Starts a scan of the project list on a short-lived thread (filesystem only, no git). The
    /// answer is taken by `poll_scan`; a newer scan supersedes an older one.
    pub fn rescan_projects(&mut self) {
        self.scan_gen += 1;
        let gen = self.scan_gen;
        let list = self.projects.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            // A newer scan has dropped the receiver: the send fails and nothing is owed.
            let _ = tx.send((gen, list.scan()));
        });
        self.pending_scan = Some(rx);
    }

    /// Takes the scan that arrived, if it is the newest one asked for, and keeps the open mark and
    /// the selection in range. Never waits.
    fn poll_scan(&mut self) {
        let Some(rx) = &self.pending_scan else {
            return;
        };
        let answer = match rx.try_recv() {
            Ok(answer) => answer,
            Err(std::sync::mpsc::TryRecvError::Empty) => return,
            // The scan thread ended without an answer: the last list stays.
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.pending_scan = None;
                return;
            }
        };
        self.pending_scan = None;
        let (gen, scan) = answer;
        if gen != self.scan_gen {
            return;
        }
        self.project_scan = scan;
        self.mark_open_project();
        let n = self.visible_projects().len();
        self.project_sel = self.project_sel.min(n.saturating_sub(1));
    }

    /// Whether the view worker is running (the Relations tab says so when it is not).
    pub fn worker_running(&self) -> bool {
        self.worker.is_some()
    }

    /// Works out which entry is the open repository (one canonicalize per entry, per change).
    pub fn mark_open_project(&mut self) {
        let open = self
            .repo
            .as_ref()
            .and_then(|p| std::fs::canonicalize(p).ok());
        self.project_is_open = self
            .project_scan
            .entries
            .iter()
            .map(|e| open.is_some() && std::fs::canonicalize(&e.path).ok() == open)
            .collect();
    }

    /// The entries the filter shows: name or path contains the filter text, case ignored.
    pub fn visible_projects(&self) -> Vec<&pulse::projects::Entry> {
        let f = self.project_filter.trim().to_lowercase();
        self.project_scan
            .entries
            .iter()
            .filter(|e| {
                f.is_empty()
                    || e.name.to_lowercase().contains(&f)
                    || e.path.display().to_string().to_lowercase().contains(&f)
            })
            .collect()
    }

    /// Adds the typed path (`open_text`) as a pinned project (`as_root` false) or a projects folder.
    pub fn add_project(&mut self, as_root: bool) {
        let typed = self.open_text.trim().to_string();
        if typed.is_empty() {
            self.project_note = Some(("type a folder path first".into(), true));
            return;
        }
        let path = PathBuf::from(&typed);
        let r = if as_root {
            self.projects.add_root(&path)
        } else {
            self.projects.add_pinned(&path)
        };
        self.project_note = Some(match r {
            Ok(()) => {
                self.open_text.clear();
                let what = if as_root {
                    "projects folder"
                } else {
                    "project"
                };
                (format!("added {what} {typed}"), false)
            }
            Err(e) => (format!("{typed}: {e}"), true),
        });
        self.rescan_projects();
    }

    /// Removes a pinned project or a projects folder from the list (never from the disk).
    pub fn remove_project(&mut self, path: &Path) {
        if self.projects.remove(path) {
            self.project_note = Some((format!("removed {} from the list", path.display()), false));
        }
        self.rescan_projects();
    }

    /// Opens the selected entry. A missing or non-repository entry is refused with its reason.
    pub fn open_selected_project(&mut self) {
        use pulse::projects::Health;
        let Some(e) = self
            .visible_projects()
            .get(self.project_sel)
            .map(|e| (*e).clone())
        else {
            return;
        };
        match e.health {
            Health::Repository => {
                let text = e.path.display().to_string();
                self.open_text = text.clone();
                self.open_repo(&text);
            }
            Health::Missing => {
                self.project_note = Some((format!("{} is missing", e.path.display()), true))
            }
            Health::NotARepository => {
                self.project_note = Some((
                    format!("{} is not a git repository", e.path.display()),
                    true,
                ))
            }
        }
    }

    /// The message for a command that needs an open repository.
    fn no_repository(&self) -> String {
        match &self.open_error {
            Some(e) => format!("no repository is open ({e})"),
            None => "no repository is open".into(),
        }
    }

    fn install(&mut self, typed: &str) -> Result<(), String> {
        let path = PathBuf::from(typed);
        let session = match Session::open(&path) {
            Ok(s) => s,
            Err(e) => {
                // A repository without a commit opens as a repository, then has no HEAD. Any
                // other failure keeps git's own reason.
                return Err(match pulse::git::Git::open(&path) {
                    Ok(g) if g.commit("HEAD").is_err() => {
                        "This repository has no commits yet".to_string()
                    }
                    Ok(_) => format!("cannot open {typed}: {e}"),
                    Err(_) => format!("not a git repository: {typed}"),
                });
            }
        };
        self.open_error = None;
        if let Some(w) = self.worker.take() {
            w.quit();
        }
        let layout = self.ui.layout.take();
        self.ui = UiState {
            repo: Some(path.clone()),
            layout,
            ..UiState::default()
        };
        self.queue = None;
        self.outline = None;
        self.pending_outline = None;
        self.graph = None;
        self.pending_graph = None;
        self.base = None;
        self.inspector = None;
        self.retro = None;
        self.revisions = vec![];
        self.revisions_error = None;
        self.head_moved = None;
        self.pending_head = false;
        self.last_head_check = None;
        self.pending_queue = None;
        self.pending_base = None;
        self.pending_inspector = None;
        self.pending_retro = None;
        self.filter_text.clear();
        self.ev_cursor = None;
        self.last_captured = None;
        let w = Worker::spawn(session.clone());
        w.submit(Kind::Revisions, Job::Revisions);
        self.pending_revisions = true;
        self.worker = Some(w);
        self.session = Some(session);
        self.repo = Some(path.clone());
        self.mark_open_project();
        self.recent.retain(|p| *p != path);
        self.recent.insert(0, path);
        self.recent.truncate(5);
        Ok(())
    }

    pub fn set_error(&mut self, msg: String) {
        self.status = msg;
        self.status_is_error = true;
    }

    /// Runs one command through the registry. A refused command leaves the state unchanged and
    /// puts its error on the status bar until the next command.
    pub fn run(&mut self, cmd: Command) {
        let _ = self.try_run(cmd);
    }

    /// Like `run`, and says whether the command was applied (the control channel needs that).
    pub fn try_run(&mut self, cmd: Command) -> Result<(), String> {
        let Some(session) = self.session.clone() else {
            let e = self.no_repository();
            self.set_error(e.clone());
            return Err(e);
        };
        // The row commands read the queue; ignore them until the queue they would walk is loaded,
        // so a press never makes the UI thread load a commit.
        if matches!(cmd, Command::SelectNext | Command::SelectPrev)
            && (self.pending_queue.is_some() || self.queue.is_none())
        {
            return Ok(());
        }
        let before = self.ui.selected.clone();
        let is_reset = cmd == Command::ResetLayout;
        let result = match apply(&mut self.ui, &session, self.store.as_mut(), cmd) {
            Ok(effect) => {
                if effect.captured.is_some() {
                    self.last_captured = effect.captured;
                }
                self.status = effect.message.unwrap_or_default();
                self.status_is_error = false;
                if is_reset {
                    self.reset_layout = true;
                }
                Ok(())
            }
            Err(e) => {
                self.set_error(e.to_string());
                Err(e.to_string())
            }
        };
        if self.ui.selected != before {
            self.scroll_to_selected.set(true);
            self.ev_cursor = None;
        }
        if self.ui.filter.text != self.filter_text {
            self.filter_text = self.ui.filter.text.clone();
        }
        result
    }

    fn revisions_arrived(&mut self, a: Result<Vec<Revision>, String>) {
        match a {
            Ok(r) => {
                self.revisions = r;
                self.revisions_error = None;
            }
            Err(e) => {
                self.revisions.clear();
                self.set_error(format!("cannot list revisions: {e}"));
                self.revisions_error = Some(e);
            }
        }
    }

    /// F5: resolve HEAD again, drop every cached answer.
    pub fn refresh_head(&mut self) {
        if self.session.is_none() {
            // CL1-9: F5 tries the last typed or launched path again, so a folder that was fixed
            // since the failed open can be read without retyping it.
            let typed = self.open_text.trim().to_string();
            if self.open_error.is_some() && !typed.is_empty() {
                self.open_repo(&typed);
            } else {
                let e = self.no_repository();
                self.set_error(e);
            }
            return;
        }
        let Some(s) = self.session.as_mut() else {
            return;
        };
        match s.refresh() {
            Ok(()) => {
                // D21 covers the panels, not the app shell: the shell may use
                // `pulse::git::Git::short` and `pulse::state` (it owns the state file).
                let short = pulse::git::Git::short(s.head());
                let s = s.clone();
                self.queue = None;
                self.outline = None;
                self.pending_outline = None;
                self.graph = None;
                self.pending_graph = None;
                self.base = None;
                self.inspector = None;
                self.retro = None;
                self.pending_queue = None;
                self.pending_base = None;
                self.pending_inspector = None;
                self.pending_retro = None;
                self.head_moved = None;
                self.pending_head = false;
                if let Some(w) = &self.worker {
                    for k in worker::KINDS {
                        w.cancel(k);
                    }
                    w.set_session(s);
                    w.submit(Kind::Revisions, Job::Revisions);
                    self.pending_revisions = true;
                }
                self.status = format!("HEAD is now {short}");
                self.status_is_error = false;
            }
            Err(e) => self.set_error(e.to_string()),
        }
    }

    /// Makes the worker panic inside a view call for the Inspector (a test of the panic guard).
    #[doc(hidden)]
    pub fn inject_worker_panic(&mut self) {
        if let Some(w) = &self.worker {
            w.submit(Kind::Inspect, Job::TestPanic);
            let id = self.ui.selected.clone().unwrap_or_else(|| "T-PANIC".into());
            self.pending_inspector = Some((self.ui.revision.clone(), id));
        }
    }

    /// Stops the worker thread for good (a test of the disconnect path).
    #[doc(hidden)]
    pub fn kill_worker(&mut self) {
        if let Some(w) = &self.worker {
            w.quit();
        }
    }

    /// True when every cached answer belongs to the current state and none is on its way.
    pub fn is_settled(&self) -> bool {
        if self.worker.is_none() {
            return true; // nothing can ever answer; do not make a client wait for it
        }
        if self.is_pending() {
            return false;
        }
        let rev = &self.ui.revision;
        let queue_ok =
            self.queue.as_ref().map(|(k, _)| k) == Some(&(rev.clone(), self.ui.filter.clone()));
        let base_ok = self.base.as_ref().map(|(k, _)| k) == Some(rev);
        let Some(id) = &self.ui.selected else {
            return queue_ok && base_ok;
        };
        let key = (rev.clone(), id.clone());
        let insp_ok = self.inspector.as_ref().map(|(k, _)| k) == Some(&key);
        let present = matches!(&self.inspector, Some((k, Ok(i))) if *k == key && i.presence == Presence::Present);
        let retro_ok =
            *rev == RevSpec::Head || !present || self.retro.as_ref().map(|(k, _)| k) == Some(&key);
        queue_ok && base_ok && insp_ok && retro_ok
    }

    /// True while the worker still owes an answer.
    pub fn is_pending(&self) -> bool {
        self.pending_queue.is_some()
            || self.pending_base.is_some()
            || self.pending_outline.is_some()
            || self.pending_graph.is_some()
            || self.pending_inspector.is_some()
            || self.pending_retro.is_some()
            || self.pending_revisions
            || self.pending_head
            || self.pending_scan.is_some()
    }

    /// Asks the worker to resolve HEAD; the answer says whether it moved (never calls git here).
    pub fn check_head(&mut self) {
        self.last_head_check = Some(Instant::now());
        if self.pending_head {
            return;
        }
        if let Some(w) = &self.worker {
            w.submit(Kind::Head, Job::Head);
            self.pending_head = true;
        }
    }

    /// The quiet note for a view that follows HEAD while HEAD has moved on.
    pub fn head_note(&self) -> Option<String> {
        let c = self.head_moved.as_ref()?;
        (self.ui.revision == RevSpec::Head)
            .then(|| format!("HEAD moved to {}; F5 reads it", pulse::git::Git::short(c)))
    }

    fn bind_ctx(&self, ctx: &egui::Context) {
        if let Some(w) = &self.worker {
            w.set_ctx(ctx);
        }
    }

    /// The short name of a revision for "loading ... at <rev>" lines.
    pub fn rev_short(&self, rev: &RevSpec) -> String {
        match rev {
            RevSpec::Head => self
                .session
                .as_ref()
                .map(|s| pulse::git::Git::short(s.head()))
                .unwrap_or_default(),
            RevSpec::Commit(c) => c.chars().take(7).collect(),
        }
    }

    pub fn loading_queue(&self) -> Option<String> {
        let (rev, _) = self.pending_queue.as_ref()?;
        Some(format!("loading queue at {}\u{2026}", self.rev_short(rev)))
    }

    pub fn loading_inspector(&self) -> Option<String> {
        let (rev, id) = self.pending_inspector.as_ref()?;
        Some(format!("loading {id} at {}\u{2026}", self.rev_short(rev)))
    }

    /// Takes the answers that arrived, then asks the worker for what the state now needs. Never
    /// waits: the old answers stay until a newer one replaces them.
    fn refresh(&mut self) {
        self.poll_scan();
        while let Some(polled) = self.worker.as_ref().map(Worker::poll) {
            let r = match polled {
                Poll::Answer(r) => r,
                Poll::Empty => break,
                Poll::Stopped => {
                    // Nothing will answer any more: stop showing "loading" and say so.
                    self.worker = None;
                    self.pending_queue = None;
                    self.pending_base = None;
                    self.pending_outline = None;
                    self.pending_graph = None;
                    self.pending_inspector = None;
                    self.pending_retro = None;
                    self.pending_revisions = false;
                    self.pending_head = false;
                    self.set_error("the view worker stopped; restart the window".into());
                    break;
                }
            };
            match (r.kind, r.done) {
                (Kind::Queue, Done::Queue(a)) => {
                    if let Some(k) = self.pending_queue.take() {
                        self.queue = Some((k, a));
                    }
                }
                (Kind::Base, Done::Queue(a)) => {
                    if let Some(k) = self.pending_base.take() {
                        self.base = Some((k, a));
                    }
                }
                (Kind::Inspect, Done::Inspect(a)) => {
                    if let Some(k) = self.pending_inspector.take() {
                        self.inspector = Some((k, a));
                    }
                }
                (Kind::Retro, Done::Retro(a)) => {
                    if let Some(k) = self.pending_retro.take() {
                        self.retro = Some((k, a));
                    }
                }
                (Kind::Graph, Done::Graph(a)) => {
                    if let Some(k) = self.pending_graph.take() {
                        self.graph = Some((k, a));
                    }
                }
                (Kind::Outline, Done::Outline(a)) => {
                    if let Some(k) = self.pending_outline.take() {
                        self.outline = Some((k, a));
                    }
                }
                (Kind::Head, Done::Head(a)) => {
                    self.pending_head = false;
                    // A failed check says nothing; the next one tries again.
                    if let (Ok(c), Some(s)) = (a, &self.session) {
                        self.head_moved = (c != s.head()).then_some(c);
                    }
                }
                (Kind::Revisions, Done::Revisions(a)) => {
                    self.pending_revisions = false;
                    self.revisions_arrived(a);
                }
                _ => {}
            }
        }
        let Some(w) = self.worker.as_ref() else {
            return;
        };
        let rev = self.ui.revision.clone();
        let qk = (rev.clone(), self.ui.filter.clone());
        if self.queue.as_ref().map(|(k, _)| k) != Some(&qk)
            && self.pending_queue.as_ref() != Some(&qk)
        {
            w.submit(Kind::Queue, Job::Queue(qk.0.clone(), qk.1.clone()));
            self.pending_queue = Some(qk);
            self.recomputations += 1;
        }
        if self.base.as_ref().map(|(k, _)| k) != Some(&rev)
            && self.pending_base.as_ref() != Some(&rev)
        {
            w.submit(Kind::Base, Job::Base(rev.clone()));
            self.pending_base = Some(rev.clone());
            self.recomputations += 1;
        }
        // The Explorer's tree waits until the Queue and its base have answered, so it never
        // delays the window's first answer.
        if self.want_outline
            && self.pending_queue.is_none()
            && self.pending_base.is_none()
            && self.outline.as_ref().map(|(k, _)| k) != Some(&rev)
            && self.pending_outline.as_ref() != Some(&rev)
        {
            w.submit(Kind::Outline, Job::Outline(rev.clone()));
            self.pending_outline = Some(rev.clone());
            self.recomputations += 1;
        }
        let Some(id) = self.ui.selected.clone() else {
            self.inspector = None;
            self.retro = None;
            if self.pending_inspector.take().is_some() {
                w.cancel(Kind::Inspect);
            }
            if self.pending_retro.take().is_some() {
                w.cancel(Kind::Retro);
            }
            return;
        };
        let ik = (rev.clone(), id.clone());
        if self.inspector.as_ref().map(|(k, _)| k) != Some(&ik)
            && self.pending_inspector.as_ref() != Some(&ik)
        {
            w.submit(Kind::Inspect, Job::Inspect(rev.clone(), id.clone()));
            self.pending_inspector = Some(ik.clone());
            self.recomputations += 1;
        }
        let present = matches!(&self.inspector, Some((k, Ok(i))) if *k == ik && i.presence == Presence::Present);
        // The graph waits for the Inspector's answer, and is asked only for a record that is there.
        let hops = self.graph_hops.get();
        let graph_fits = matches!(&self.graph, Some((k, a)) if *k == ik
            && a.as_ref().map_or(true, |g| g.hops == hops));
        if self.want_graph && present && !graph_fits && self.pending_graph.as_ref() != Some(&ik) {
            w.submit(Kind::Graph, Job::Graph(rev.clone(), id.clone(), hops));
            self.pending_graph = Some(ik.clone());
            self.recomputations += 1;
        }
        if rev == RevSpec::Head {
            self.retro = None;
        } else if present
            && self.retro.as_ref().map(|(k, _)| k) != Some(&ik)
            && self.pending_retro.as_ref() != Some(&ik)
        {
            w.submit(Kind::Retro, Job::Retro(rev.clone(), id.clone()));
            self.pending_retro = Some(ik);
            self.recomputations += 1;
        }
    }

    pub fn support_ids(&self) -> Vec<String> {
        match &self.inspector {
            Some((_, Ok(i))) => i.support.iter().map(|s| s.id.clone()).collect(),
            _ => vec![],
        }
    }

    /// Moves the Evidence highlight: `Some(delta)` relative, `None` for Home (`to_end` false) / End.
    fn move_ev_cursor(&mut self, step: EvStep) {
        let n = self.support_ids().len();
        if n == 0 {
            self.ev_cursor = None;
            return;
        }
        self.ev_cursor = Some(match (step, self.ev_cursor) {
            (EvStep::Home, _) | (EvStep::Next, None) => 0,
            (EvStep::End, _) | (EvStep::Prev, None) => n - 1,
            (EvStep::Next, Some(i)) => (i + 1).min(n - 1),
            (EvStep::Prev, Some(i)) => i.saturating_sub(1),
        });
        self.ev_scroll.set(true);
    }

    pub fn queue_view(&self) -> Option<&Answer<QueueView>> {
        self.queue.as_ref().map(|(_, v)| v)
    }

    /// The text the user typed or picked for the revision, for banners.
    pub fn revision_label(&self) -> String {
        // The core pins a typed revision to its commit and keeps the typed name as the label.
        match (&self.ui.revision, &self.ui.revision_label) {
            (RevSpec::Head, _) => "HEAD".into(),
            (RevSpec::Commit(_), Some(label)) => label.clone(),
            (RevSpec::Commit(c), None) => c.chars().take(7).collect(),
        }
    }

    pub fn short_commit(&self) -> String {
        match self.queue_view() {
            Some(Ok(q)) => q.commit.clone(),
            _ => String::new(),
        }
    }
}

/// The layout value in the state file: the dock plus the recent repositories.
pub fn encode_layout<T: serde::Serialize>(dock: &T, recent: &[PathBuf]) -> Result<Value, String> {
    let mut d = serde_json::to_value(dock).map_err(|e| e.to_string())?;
    finite_rects(&mut d);
    let recent: Vec<String> = recent.iter().map(|p| p.display().to_string()).collect();
    Ok(serde_json::json!({"dock": d, "recent": recent}))
}

fn split_layout(layout: &Value) -> (Value, Vec<PathBuf>) {
    match layout.get("dock") {
        Some(d) => {
            let recent = layout
                .get("recent")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(Value::as_str)
                        .map(PathBuf::from)
                        .take(5)
                        .collect()
                })
                .unwrap_or_default();
            (d.clone(), recent)
        }
        None => (layout.clone(), vec![]),
    }
}

/// Rectangles that were never laid out are infinite, which JSON writes as null and cannot read
/// back. They are recomputed on the first frame, so any finite value will do.
fn finite_rects(v: &mut Value) {
    match v {
        Value::Object(o) => {
            if o.contains_key("min") && o.contains_key("max") {
                for corner in ["min", "max"] {
                    if let Some(Value::Object(c)) = o.get_mut(corner) {
                        for axis in ["x", "y"] {
                            if c.get(axis) == Some(&Value::Null) {
                                c.insert(axis.into(), Value::from(0.0));
                            }
                        }
                    }
                }
            }
            o.values_mut().for_each(finite_rects);
        }
        Value::Array(a) => a.iter_mut().for_each(finite_rects),
        _ => {}
    }
}

/// The window: dock layout plus the model.
pub struct PulseApp {
    pub dock: DockState<Tab>,
    /// Used instead of `dock` below `NARROW_WIDTH`; never saved.
    pub dock_narrow: DockState<Tab>,
    /// Tabs of a region hidden with Ctrl+B (left) or Ctrl+J (bottom), to put back on the next press
    /// (docs/SHELL.md S2). The saved layout has them in place, so a restart shows every region.
    pub hidden_left: Option<Vec<Tab>>,
    pub hidden_bottom: Option<Vec<Tab>>,
    /// Whether the last frame drew the narrow dock.
    narrow_last: bool,
    pub model: Model,
    /// Last value written to the state file, to save only on change.
    last_saved: Option<Value>,
    last_check: Instant,
    /// Save at most once per second while running; tests turn this off and call `save_now`.
    pub autosave: bool,
    /// The longest `draw` so far (the frame never waits for git).
    pub max_frame: Duration,
    /// The control channel, when started with `--control`.
    pub control: Option<control::Control>,
    /// `state` requests waiting for the cached answers to catch up with the state.
    deferred: Vec<control::UiRequest>,
    /// The tab the dock last reported as focused, to notice clicks on tabs.
    last_dock_focus: Tab,
}

/// How often an idle window asks whether HEAD moved.
const HEAD_CHECK: Duration = Duration::from_secs(10);

/// Below this window width the right-hand tabs collapse into one leaf under the Queue.
pub const NARROW_WIDTH: f32 = 900.0;

fn narrow_dock() -> DockState<Tab> {
    let mut dock = DockState::new(vec![Tab::Queue, Tab::Relations]);
    dock.main_surface_mut().split_below(
        NodeIndex::root(),
        0.45,
        vec![Tab::Inspector, Tab::Evidence, Tab::History],
    );
    dock
}

/// Puts hidden tabs back as the left split of the upper part (or of everything) or the bottom split.
fn put_back(dock: &mut DockState<Tab>, region: Region, tabs: Vec<Tab>) {
    // The bottom region sits under the Queue's leaf, as in the default layout.
    let centre = dock.find_tab(&Tab::Queue).map(|p| p.node);
    let s = dock.main_surface_mut();
    let root = NodeIndex::root();
    match region {
        Region::Bottom => {
            s.split_below(centre.unwrap_or(root), 0.8, tabs);
        }
        Region::Left => {
            let target = if s[root].is_vertical() {
                root.left()
            } else {
                root
            };
            s.split_left(target, 0.17, tabs);
        }
    }
}

/// Keeps the side tree between 200 and 320 px wide (docs/THEME-COMPARE.md row 4): a saved layout
/// or a drag can leave it at a third of the window. Read from the split's last drawn rectangle.
fn clamp_sidebar(dock: &mut DockState<Tab>) {
    let Some(path) = dock.find_tab(&Tab::Explorer) else {
        return;
    };
    let node = path.node;
    let Some(parent) = node.parent() else {
        return;
    };
    let s = dock.main_surface_mut();
    if parent.left() != node {
        return;
    }
    if let egui_dock::Node::Horizontal(split) = &mut s[parent] {
        let w = split.rect.width();
        if w > 0.0 && w.is_finite() {
            let lo = (200.0 / w).min(0.5);
            let hi = (320.0 / w).clamp(lo, 0.5);
            split.fraction = split.fraction.clamp(lo, hi);
        }
    }
}

/// Keeps the Inspector/Evidence column between 270 and 380 px wide. Does nothing when the column
/// is not the right side of a horizontal split (a rearranged layout).
fn clamp_inspector(dock: &mut DockState<Tab>) {
    let Some(path) = dock.find_tab(&Tab::Inspector) else {
        return;
    };
    let evidence = dock.find_tab(&Tab::Evidence).map(|p| p.node);
    let mut node = path.node;
    let s = dock.main_surface_mut();
    // Evidence under the Inspector: the column is the pair.
    if let Some(p) = node.parent() {
        let other = if p.left() == node {
            p.right()
        } else {
            p.left()
        };
        if s[p].is_vertical() && evidence == Some(other) {
            node = p;
        }
    }
    let Some(parent) = node.parent() else {
        return;
    };
    if parent.right() != node {
        return;
    }
    if let egui_dock::Node::Horizontal(split) = &mut s[parent] {
        let w = split.rect.width();
        if w > 0.0 && w.is_finite() {
            let lo = (270.0 / w).min(0.5);
            let hi = (380.0 / w).clamp(lo, 0.5);
            // `fraction` is the left child's share.
            split.fraction = split.fraction.clamp(1.0 - hi, 1.0 - lo);
        }
    }
}

/// The four regions of docs/SHELL.md S2: Explorer on the left, the Queue in the centre, Inspector
/// and Evidence on the right, History at the bottom. Every tab can be dragged elsewhere.
fn default_dock() -> DockState<Tab> {
    let mut dock = DockState::new(vec![Tab::Queue, Tab::Relations]);
    let s = dock.main_surface_mut();
    // egui_dock returns [old, new]; `fraction` is the share of the left (or top) child, which for
    // split_left is the new node (checked on the snapshot, whatever the doc comment says).
    // The side columns take the full height and the timeline sits under the centre only, as in
    // the prototype.
    let [rest, _left] = s.split_left(NodeIndex::root(), 0.17, vec![Tab::Explorer]);
    let [centre, right] = s.split_right(rest, 0.6, vec![Tab::Inspector]);
    s.split_below(centre, 0.8, vec![Tab::History]);
    s.split_below(right, 0.70, vec![Tab::Evidence]);
    dock
}

struct Viewer<'a> {
    model: &'a Model,
    out: &'a mut Vec<Command>,
    /// A project the Explorer asked to open; opened after the dock is drawn.
    explorer: &'a mut explorer::ExplorerOut,
    /// The tab buttons drawn this frame, for `widgets::paint_tab` after the dock.
    tabs: std::cell::RefCell<Vec<(Tab, egui::Response)>>,
}

impl Viewer<'_> {
    /// The Queue's badge: the rows of the unfiltered queue, once known.
    fn badge(&self, tab: Tab) -> Option<usize> {
        match &self.model.base {
            Some((_, Ok(q))) if tab == Tab::Queue => Some(q.rows.len()),
            _ => None,
        }
    }
}

impl TabViewer for Viewer<'_> {
    type Tab = Tab;

    fn title(&mut self, tab: &mut Tab) -> egui::WidgetText {
        widgets::tab_title(tab.title(), self.badge(*tab))
    }

    fn on_tab_button(&mut self, tab: &mut Tab, response: &egui::Response) {
        self.tabs.borrow_mut().push((*tab, response.clone()));
    }

    fn id(&mut self, tab: &mut Tab) -> egui::Id {
        egui::Id::unique(("pulse-tab", tab.title()))
    }

    /// The Queue is the only route to pending questions; it has no close button at all (X7).
    fn is_closeable(&self, tab: &Tab) -> bool {
        *tab != Tab::Queue
    }

    fn ui(&mut self, ui: &mut egui::Ui, tab: &mut Tab) {
        // Keyboard focus shows on the tab (the accent title, theme::dock_style), not as an
        // outline round the panel.
        // Each region on its own surface (docs/THEME-COMPARE.md D1): the side tree lighter, the
        // documents on the dark canvas, the Inspector column on its own tone.
        let fill = match tab {
            Tab::Explorer => theme::TREE,
            Tab::Queue | Tab::Relations => theme::CANVAS,
            Tab::Inspector | Tab::Evidence => theme::INSPECTOR,
            Tab::History => theme::PANEL,
        };
        ui.painter()
            .rect_filled(ui.max_rect(), egui::CornerRadius::ZERO, fill);
        let frame = egui::Frame::new()
            .fill(fill)
            .inner_margin(egui::Margin::symmetric(12, 10));
        frame.show(ui, |ui| match tab {
            Tab::Explorer => panels::explorer(ui, self.model, self.explorer, self.out),
            Tab::Queue => panels::queue(ui, self.model, self.out),
            Tab::Inspector => panels::inspector(ui, self.model, self.out),
            Tab::Evidence => panels::evidence(ui, self.model, self.out),
            Tab::History => panels::history(ui, self.model),
            Tab::Relations => graph::relations(ui, self.model, self.out),
        });
    }
}

impl PulseApp {
    pub fn new(repo: Option<&Path>) -> PulseApp {
        PulseApp {
            dock: default_dock(),
            dock_narrow: narrow_dock(),
            hidden_left: None,
            hidden_bottom: None,
            narrow_last: false,
            model: Model::new(repo),
            last_saved: None,
            last_check: Instant::now(),
            autosave: false,
            max_frame: Duration::ZERO,
            control: None,
            deferred: Vec::new(),
            last_dock_focus: Tab::Queue,
        }
    }

    /// Opens the window state from `state_path` (if any): repository, revision, selection,
    /// filter and layout come back. An unreadable state is not used and says so; the file is then
    /// left alone, never overwritten.
    pub fn with_state(repo: Option<&Path>, state_path: Option<PathBuf>) -> PulseApp {
        let mut note: Option<(String, bool)> = None;
        let mut store = None;
        let mut saved = UiState::default();
        let mut had_saved = false;
        if let Some(p) = &state_path {
            match State::open(p) {
                Ok(st) => {
                    match UiState::from_value(st.ui()) {
                        Ok(u) => {
                            had_saved = st.ui().is_some();
                            saved = u;
                        }
                        Err(e) => note = Some((format!("saved window state not used: {e}"), true)),
                    }
                    store = Some(st);
                }
                Err(e) => {
                    note = Some((format!("saved window state not used: {e}"), true));
                }
            }
        }
        let same_repo = repo.is_none() || saved.repo.as_deref() == repo;
        let repo_path = repo.map(Path::to_path_buf).or_else(|| saved.repo.clone());
        let mut app = PulseApp::new(repo_path.as_deref());
        app.autosave = state_path.is_some();
        app.model.store = store;
        if had_saved && same_repo {
            app.model.ui = UiState {
                repo: app.model.ui.repo.clone(),
                ..saved.clone()
            };
            app.model.filter_text = saved.filter.text.clone();
        }
        if had_saved {
            if let Some(layout) = &saved.layout {
                // The layout value is {"dock": .., "recent": [..]}; an older file holds the dock alone.
                let (dock_value, recent) = split_layout(layout);
                app.model.recent = recent;
                if let Some(p) = layout.get("projects") {
                    app.model.projects = pulse::projects::ProjectList::from_value(p);
                }
                match serde_json::from_value::<DockState<Tab>>(dock_value) {
                    Ok(d) if d.find_tab(&Tab::Queue).is_some() => {
                        app.dock = d;
                        note = Some(("Layout restored".into(), false));
                    }
                    Ok(_) => {
                        note = Some((
                            "saved window state not used: layout has no Queue tab".into(),
                            true,
                        ))
                    }
                    Err(e) => {
                        note = Some((format!("saved window state not used: layout: {e}"), true))
                    }
                }
            }
        }
        app.model.rescan_projects();
        if let Some((msg, err)) = note {
            if err || app.model.status.is_empty() {
                app.model.status = msg;
                app.model.status_is_error = err;
            }
        }
        app.last_saved = app.model.store.as_ref().and_then(|s| s.ui().cloned());
        app
    }

    /// Starts the control channel. A refusal to start is an error for the caller (exit code 2);
    /// a busy port or another live window leaves this window running without a channel, and says so.
    pub fn start_control(
        &mut self,
        mut cfg: control::ControlConfig,
    ) -> Result<(), control::StartError> {
        cfg.read_root = self.model.repo.clone();
        match control::Control::start(cfg) {
            Ok(c) => {
                self.control = Some(c);
                Ok(())
            }
            Err(e @ (control::StartError::PortInUse(_) | control::StartError::OtherWindowLive)) => {
                self.model.set_error(e.to_string());
                Ok(())
            }
            Err(e) => Err(e),
        }
    }

    fn flush_deferred(&mut self) {
        if self.deferred.is_empty() || !self.model.is_settled() {
            return;
        }
        let state = self.control_state();
        for req in self.deferred.drain(..) {
            let _ = req.reply.send(control::Reply::Done(Ok(state.clone())));
        }
    }

    fn control_state(&self) -> Value {
        let m = &self.model;
        fn val<T: serde::Serialize>(a: Option<&Result<T, String>>) -> Value {
            match a {
                Some(Ok(x)) => serde_json::to_value(x).unwrap_or(Value::Null),
                _ => Value::Null,
            }
        }
        let mut ui = m.ui.clone();
        ui.layout = None;
        serde_json::json!({
            "ui": ui.to_value(),
            "queue": val(m.queue.as_ref().map(|(_, a)| a)),
            "inspector": val(m.inspector.as_ref().map(|(_, a)| a)),
            "retro": val(m.retro.as_ref().map(|(_, a)| a)),
            "revisions": serde_json::to_value(&m.revisions).unwrap_or(Value::Null),
        })
    }

    fn control_command(&mut self, cmd: Command) -> control::Outcome {
        use control::Kind;
        // No option can reach `git rev-parse`.
        if let Command::SetRevision(RevSpec::Commit(c)) = &cmd {
            if control::revision_is_option(c) {
                return Err((Kind::Refused, "unknown revision".into()));
            }
        }
        match self.model.try_run(cmd) {
            Ok(()) => Ok(serde_json::json!({"applied": true})),
            Err(e) => Err((Kind::Refused, e)),
        }
    }

    /// Answers the requests the control channel has queued. Runs on the UI thread, once a frame.
    fn service_control(&mut self, ctx: &egui::Context) {
        use control::{Reply, UiOp};
        let Some(c) = &self.control else {
            return;
        };
        c.bind_ctx(ctx);
        let mut any = false;
        while let Some(req) = self.control.as_ref().and_then(|c| c.try_next()) {
            any = true;
            match req.op {
                // Answered once the views match the state, so a `state` after a `command` shows
                // what that command caused (see `flush_deferred`).
                UiOp::State => self.deferred.push(req),
                UiOp::Command(cmd) => {
                    let r = self.control_command(cmd);
                    let _ = req.reply.send(Reply::Done(r));
                }
                UiOp::Screenshot => {
                    let tx = req.reply;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(
                        egui::ScreenshotCallback::new(move |img| {
                            let _ = tx.send(Reply::Shot(img));
                        }),
                    ));
                }
            }
        }
        if any {
            ctx.request_repaint();
        }
    }

    /// The window state to save. A layout that cannot be serialised is reported (W10), and the
    /// rest of the state is still saved.
    fn ui_value(&self) -> (Value, Option<String>) {
        let mut ui = self.model.ui.clone();
        // Hidden regions are saved as shown, so a restart never loses them (REVIEW-SHELL2 SH2-1).
        let mut dock = self.dock.clone();
        for (region, tabs) in [
            (Region::Left, &self.hidden_left),
            (Region::Bottom, &self.hidden_bottom),
        ] {
            if let Some(t) = tabs {
                let t: Vec<Tab> = t
                    .iter()
                    .filter(|x| dock.find_tab(x).is_none())
                    .copied()
                    .collect();
                if !t.is_empty() {
                    put_back(&mut dock, region, t);
                }
            }
        }
        let (layout, err) = match encode_layout(&dock, &self.model.recent) {
            Ok(v) => (Some(v), None),
            Err(e) => (None, Some(format!("layout not saved: {e}"))),
        };
        ui.layout = layout.map(|mut l| {
            // Paths as text, lossily: a path that is not UTF-8 must not wipe the list
            // (REVIEW-SHELL1 SH1-4).
            let text = |v: &[PathBuf]| -> Vec<String> {
                v.iter().map(|p| p.to_string_lossy().into_owned()).collect()
            };
            l["projects"] = serde_json::json!({
                "roots": text(&self.model.projects.roots),
                "pinned": text(&self.model.projects.pinned),
            });
            l
        });
        (ui.to_value(), err)
    }

    /// Writes the window state if it changed since the last write.
    pub fn save_now(&mut self) {
        let (value, layout_error) = self.ui_value();
        if let Some(e) = layout_error {
            self.model.set_error(e);
        }
        if self.last_saved.as_ref() == Some(&value) {
            return;
        }
        if let Some(store) = self.model.store.as_mut() {
            match store.set_ui(value.clone()) {
                Ok(()) => self.last_saved = Some(value),
                Err(e) => self
                    .model
                    .set_error(format!("cannot save window state: {e}")),
            }
        }
    }

    /// On gaining focus, and otherwise every `HEAD_CHECK` while the window is open.
    fn check_head_when_due(&mut self, ctx: &egui::Context) {
        if self.model.session.is_none() {
            return;
        }
        let focused = ctx.input(|i| {
            i.events
                .iter()
                .any(|e| matches!(e, egui::Event::WindowFocused(true)))
        });
        let last = *self.model.last_head_check.get_or_insert_with(Instant::now);
        if focused || last.elapsed() >= HEAD_CHECK {
            self.model.check_head();
        }
        ctx.request_repaint_after(HEAD_CHECK);
    }

    /// Draws one frame into `ui`. Used by the window and by headless tests.
    pub fn draw(&mut self, ui: &mut egui::Ui) {
        let t0 = Instant::now();
        let ctx = ui.ctx().clone();
        self.model.bind_ctx(&ctx);
        self.service_control(&ctx);
        theme::apply(&ctx);
        let mut out: Vec<Command> = Vec::new();
        self.handle_keys(&ctx, &mut out);
        if std::mem::take(&mut self.model.refresh_requested) {
            self.model.refresh_head();
        }
        self.model.want_outline = self.dock.find_tab(&Tab::Explorer).is_some();
        // Either dock: the narrow one is drawn below NARROW_WIDTH.
        self.model.want_graph = self.dock.find_tab(&Tab::Relations).is_some()
            || self.dock_narrow.find_tab(&Tab::Relations).is_some();
        self.model.refresh();
        self.check_head_when_due(&ctx);
        let narrow = ctx.content_rect().width() < NARROW_WIDTH;
        self.narrow_last = narrow;

        if self.model.session.is_none() {
            // No repository: the start card is the whole window.
            panels::status_bar(ui, &self.model);
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(theme::BG))
                .show(ui, |ui| panels::start_screen(ui, &mut self.model));
            panels::help_overlay(&ctx, &mut self.model);
            self.finish_frame(&ctx, t0, Vec::new());
            return;
        }
        panels::top_bar(ui, &mut self.model, &mut out);
        panels::status_bar(ui, &self.model);
        panels::rail(ui, &mut self.model);
        panels::breadcrumbs(ui, &mut self.model);
        let mut ex = explorer::ExplorerOut::default();
        {
            let mut viewer = Viewer {
                model: &self.model,
                out: &mut out,
                explorer: &mut ex,
                tabs: Default::default(),
            };
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(theme::BG))
                .show(ui, |ui| {
                    let dock = if narrow {
                        &mut self.dock_narrow
                    } else {
                        clamp_sidebar(&mut self.dock);
                        clamp_inspector(&mut self.dock);
                        &mut self.dock
                    };
                    DockArea::new(dock)
                        .style(theme::dock_style(ui.style()))
                        .show_close_buttons(true)
                        .show_leaf_close_all_buttons(false)
                        .show_leaf_collapse_buttons(false)
                        .show_inside(ui, &mut viewer);
                    for (tab, response) in viewer.tabs.take() {
                        let Some(path) = dock.find_tab(&tab) else {
                            continue;
                        };
                        let active = matches!(&dock[path.surface][path.node],
                            egui_dock::Node::Leaf(leaf) if leaf.active == path.tab);
                        widgets::paint_tab(
                            ui,
                            &response,
                            widgets::TabMark {
                                title: tab.title(),
                                icon: tab.icon(),
                                badge: viewer.badge(tab),
                                closeable: viewer.is_closeable(&tab),
                                active,
                                // The keyboard focus (Model::focus), not the active tab of a region.
                                focused: viewer.model.focus == tab,
                            },
                        );
                    }
                });
        }
        self.sync_focus_from_dock(narrow);
        if let Some(t) = self.model.focus_request.take() {
            self.reveal_tab(t, narrow);
            self.focus_tab(t);
        }
        if let Some(r) = self.model.toggle_region.take() {
            self.toggle(r);
        }
        if ex.add_project {
            self.model.open_dialog = true;
            self.model.focus_open = true;
            self.model.rescan_projects();
        }
        if let Some(p) = ex.open {
            let text = p.display().to_string();
            self.model.open_text = text.clone();
            self.model.open_repo(&text);
        }
        panels::revision_picker(&ctx, &mut self.model, &mut out);
        if self.model.open_dialog {
            egui::Window::new("Open")
                .collapsible(false)
                .resizable(false)
                .title_bar(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .show(&ctx, |ui| panels::open_card(ui, &mut self.model));
        }
        panels::help_overlay(&ctx, &mut self.model);
        self.close_focused_tab(narrow);
        self.finish_frame(&ctx, t0, out);
    }

    fn finish_frame(&mut self, ctx: &egui::Context, t0: Instant, out: Vec<Command>) {
        let any = !out.is_empty();
        for cmd in out {
            self.model.run(cmd);
        }
        if self.model.reset_layout {
            self.model.reset_layout = false;
            self.dock = default_dock();
            self.dock_narrow = narrow_dock();
        }
        if self.autosave && self.last_check.elapsed() >= Duration::from_secs(1) {
            self.last_check = Instant::now();
            self.save_now();
        }
        if any {
            ctx.request_repaint();
        }
        if self.model.is_pending() {
            // The worker repaints when it answers; this covers an answer that beat the first frame.
            ctx.request_repaint_after(Duration::from_millis(16));
        }
        self.flush_deferred();
        self.max_frame = self.max_frame.max(t0.elapsed());
    }

    /// Draws the bars and the four panels one under the other, without the dock. Only for tests
    /// that check our own widgets for accessibility: egui_dock 0.23 names none of its splitters.
    pub fn draw_flat(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        theme::apply(&ctx);
        self.model.bind_ctx(&ctx);
        let mut out: Vec<Command> = Vec::new();
        self.handle_keys(&ctx, &mut out);
        self.model.refresh();
        panels::top_bar(ui, &mut self.model, &mut out);
        panels::status_bar(ui, &self.model);
        let mut ignored = explorer::ExplorerOut::default();
        let mut viewer = Viewer {
            model: &self.model,
            out: &mut out,
            explorer: &mut ignored,
            tabs: Default::default(),
        };
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                for mut tab in PANEL_ORDER {
                    ui.push_id(tab.title(), |ui| {
                        ui.set_height(260.0);
                        viewer.ui(ui, &mut tab);
                    });
                }
            });
        });
        panels::revision_picker(&ctx, &mut self.model, &mut out);
        for cmd in out {
            self.model.run(cmd);
        }
    }

    /// Hides a region (the leaf holding Explorer for the left, History for the bottom) and keeps
    /// its tabs; the next call puts them back as the left or bottom split of the main surface.
    pub fn toggle(&mut self, region: Region) {
        // Below NARROW_WIDTH the narrow dock is drawn; hiding in the wide one would show nothing
        // and lose the region on widening (REVIEW-SHELL2 SH2-4).
        if self.narrow_last {
            self.model.status = "widen the window to hide or show regions".into();
            return;
        }
        let (anchor, slot) = match region {
            Region::Left => (Tab::Explorer, &mut self.hidden_left),
            Region::Bottom => (Tab::History, &mut self.hidden_bottom),
        };
        if let Some(tabs) = slot.take() {
            let tabs: Vec<Tab> = tabs
                .into_iter()
                .filter(|t| self.dock.find_tab(t).is_none())
                .collect();
            if tabs.is_empty() {
                return;
            }
            put_back(&mut self.dock, region, tabs);
            self.model.status = match region {
                Region::Left => "left region shown".into(),
                Region::Bottom => "bottom region shown".into(),
            };
            return;
        }
        let Some(path) = self.dock.find_tab(&anchor) else {
            // A closed Explorer or History (or a layout saved before S2) comes back with the same
            // key (REVIEW-SHELL2 SH2-2).
            put_back(&mut self.dock, region, vec![anchor]);
            self.model.status = format!("{} shown", anchor.title());
            return;
        };
        let tabs: Vec<Tab> = match &self.dock[path.surface][path.node] {
            egui_dock::Node::Leaf(leaf) => leaf.tabs().to_vec(),
            _ => vec![anchor],
        };
        // The Queue stays: a region that holds it is never hidden.
        if tabs.contains(&Tab::Queue) {
            self.model.status = "the Queue is in that region; it is not hidden".into();
            return;
        }
        for t in &tabs {
            if let Some(p) = self.dock.find_tab(t) {
                self.dock.remove_tab(p);
            }
        }
        *slot = Some(tabs);
        self.model.status = match region {
            Region::Left => "left region hidden (Ctrl+B shows it)".into(),
            Region::Bottom => "bottom region hidden (Ctrl+J shows it)".into(),
        };
    }

    fn dock_mut(&mut self, narrow: bool) -> &mut DockState<Tab> {
        if narrow {
            &mut self.dock_narrow
        } else {
            &mut self.dock
        }
    }

    /// A click on a tab or inside a leaf makes that panel the keyboard focus.
    fn sync_focus_from_dock(&mut self, narrow: bool) {
        let found = self.dock_mut(narrow).find_active_focused().map(|(_, t)| *t);
        if let Some(t) = found {
            if t != self.last_dock_focus {
                self.last_dock_focus = t;
                self.model.focus = t;
            }
        }
    }

    /// Puts a tab that is hidden or closed back into the drawn dock: a hidden region is shown
    /// again, a closed History comes back at the bottom, any other closed tab beside the Queue.
    fn reveal_tab(&mut self, t: Tab, narrow: bool) {
        if narrow && self.dock_narrow.find_tab(&t).is_none() {
            if let Some(q) = self.dock_narrow.find_tab(&Tab::Queue) {
                self.dock_narrow.main_surface_mut()[q.node].append_tab(t);
            }
        }
        let has = |slot: &Option<Vec<Tab>>| slot.as_ref().is_some_and(|v| v.contains(&t));
        let hidden = if has(&self.hidden_left) {
            Some(Region::Left)
        } else if has(&self.hidden_bottom) {
            Some(Region::Bottom)
        } else {
            None
        };
        if self.dock.find_tab(&t).is_some() {
            return;
        }
        match hidden {
            // The narrow dock has no regions; the wide one stays as the user left it.
            Some(r) => {
                if !narrow {
                    self.toggle(r);
                }
            }
            None if t == Tab::History => put_back(&mut self.dock, Region::Bottom, vec![t]),
            None => {
                if let Some(q) = self.dock.find_tab(&Tab::Queue) {
                    self.dock.main_surface_mut()[q.node].append_tab(t);
                }
            }
        }
    }

    /// Gives keyboard focus to a panel and shows its tab.
    pub fn focus_tab(&mut self, tab: Tab) {
        self.model.focus = tab;
        self.last_dock_focus = tab;
        for dock in [&mut self.dock, &mut self.dock_narrow] {
            if let Some(path) = dock.find_tab(&tab) {
                let _ = dock.set_active_tab(path);
                dock.set_focused_node_and_surface(path.node_path());
            }
        }
    }

    fn close_focused_tab(&mut self, narrow: bool) {
        if !std::mem::take(&mut self.model.close_focused) {
            return;
        }
        let tab = self.model.focus;
        if tab == Tab::Queue {
            self.model.set_error("The Queue cannot be closed".into());
            return;
        }
        let dock = self.dock_mut(narrow);
        if let Some(path) = dock.find_tab(&tab) {
            dock.remove_tab(path);
            self.model.status = format!("closed {}", tab.title());
            self.model.status_is_error = false;
            self.focus_tab(Tab::Queue);
        } else {
            self.model.set_error(format!("{} is not open", tab.title()));
        }
    }

    /// Key bindings of `pulse::command::CATALOG` that the window owns.
    fn handle_keys(&mut self, ctx: &egui::Context, out: &mut Vec<Command>) {
        let m = &mut self.model;
        // While the project dialog is over an open repository, the keys of the panels behind it
        // are not acted on (REVIEW-SHELL1 SH1-5); F1, Ctrl+O and Esc still work.
        let over = m.open_dialog && m.session.is_some();
        // The open suggestions list takes the arrows and Enter before anything else.
        suggest::keys(ctx, m);
        ctx.input_mut(|i| {
            if over {
                return;
            }
            if i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::Num0) {
                out.push(Command::ResetLayout);
            }
            if i.consume_key(Modifiers::COMMAND, Key::K) {
                m.focus_filter = true;
            }
            if i.consume_key(Modifiers::COMMAND, Key::R) {
                m.picker_open = true;
                m.focus_rev = true;
            }
            if i.consume_key(Modifiers::COMMAND, Key::S) {
                out.push(Command::Capture);
            }
            if i.consume_key(Modifiers::COMMAND, Key::W) {
                m.close_focused = true;
            }
            // Only over the docked panels: on the start card there is nothing to toggle, and a
            // held request would fire after the next open (REVIEW-SHELL2 SH2-3).
            if m.session.is_some() && i.consume_key(Modifiers::COMMAND, Key::B) {
                m.toggle_region = Some(Region::Left);
            }
            if m.session.is_some() && i.consume_key(Modifiers::COMMAND, Key::J) {
                m.toggle_region = Some(Region::Bottom);
            }
            if i.consume_key(Modifiers::NONE, Key::F5) {
                m.refresh_requested = true;
            }
        });
        ctx.input_mut(|i| {
            if i.consume_key(Modifiers::NONE, Key::F1) {
                m.help_open = !m.help_open;
            }
            if i.consume_key(Modifiers::COMMAND, Key::O) {
                m.open_dialog = true;
                m.focus_open = true;
                m.rescan_projects();
            }
        });
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            m.picker_open = false;
            m.help_open = false;
            m.open_dialog = false;
            ctx.memory_mut(|mem| {
                if let Some(id) = mem.focused() {
                    mem.surrender_focus(id);
                }
            });
        }
        // The project dialog (docs/SHELL.md) takes the arrows and Enter, also while its filter
        // field has focus; the panels behind it get no keys.
        if m.session.is_none() || m.open_dialog {
            // Enter belongs to a focused button (REVIEW-SHELL1 SH1-3); the dialog takes it only
            // from its two text fields or when nothing has focus.
            let other_focus = ctx.memory(|mem| mem.focused().is_some())
                && !m.path_field_focused
                && !m.filter_field_focused;
            let typing = m.path_field_focused || m.filter_field_focused;
            let (down, up, enter, delete) = ctx.input_mut(|i| {
                (
                    i.consume_key(Modifiers::NONE, Key::ArrowDown),
                    i.consume_key(Modifiers::NONE, Key::ArrowUp),
                    !other_focus && i.consume_key(Modifiers::NONE, Key::Enter),
                    !typing && !other_focus && i.consume_key(Modifiers::NONE, Key::Delete),
                )
            });
            // Delete removes the selected pinned project from the list (SH1-2).
            if delete {
                let pinned = m
                    .visible_projects()
                    .get(m.project_sel)
                    .filter(|e| {
                        matches!(
                            e.origin,
                            pulse::projects::Origin::Pinned | pulse::projects::Origin::Both(_)
                        )
                    })
                    .map(|e| e.path.clone());
                if let Some(p) = pinned {
                    m.remove_project(&p);
                }
            }
            let n = m.visible_projects().len();
            m.project_scroll |= down || up;
            // An arrow moves from the path field to the list.
            if (down || up) && m.path_field_focused {
                m.path_field_focused = false;
                ctx.memory_mut(|mem| {
                    if let Some(id) = mem.focused() {
                        mem.surrender_focus(id);
                    }
                });
            }
            if down && n > 0 {
                m.project_sel = (m.project_sel + 1).min(n - 1);
            }
            if up {
                m.project_sel = m.project_sel.saturating_sub(1);
            }
            if enter && m.path_field_focused && !m.open_text.trim().is_empty() {
                let t = m.open_text.clone();
                m.open_repo(&t);
            } else if enter {
                m.open_selected_project();
            }
            return;
        }
        // Only a text field keeps the keys. Another focused widget (egui moves focus on Tab and
        // the arrows) is dropped: panel focus is ours, see `Model::focus`.
        if ctx.text_edit_focused() {
            return;
        }
        ctx.memory_mut(|mem| {
            if let Some(id) = mem.focused() {
                mem.surrender_focus(id);
            }
        });
        if ctx.input_mut(|i| i.consume_key(Modifiers::SHIFT, Key::Questionmark)) {
            m.help_open = !m.help_open;
        }
        let focus = m.focus;
        let mut cycle: i32 = 0;
        ctx.input_mut(|i| {
            if i.consume_key(Modifiers::SHIFT, Key::Tab) {
                cycle = -1;
            } else if i.consume_key(Modifiers::NONE, Key::Tab) {
                cycle = 1;
            }
            let next = i.consume_key(Modifiers::NONE, Key::J)
                || i.consume_key(Modifiers::NONE, Key::ArrowDown);
            let prev = i.consume_key(Modifiers::NONE, Key::K)
                || i.consume_key(Modifiers::NONE, Key::ArrowUp);
            let home = i.consume_key(Modifiers::NONE, Key::Home);
            let end = i.consume_key(Modifiers::NONE, Key::End);
            let enter = i.consume_key(Modifiers::NONE, Key::Enter);
            match focus {
                Tab::Queue => {
                    let rows: Vec<String> = match m.queue_view() {
                        Some(Ok(q)) => q.rows.iter().map(|r| r.id.clone()).collect(),
                        _ => vec![],
                    };
                    if next {
                        out.push(Command::SelectNext);
                    }
                    if prev {
                        out.push(Command::SelectPrev);
                    }
                    if home {
                        out.extend(rows.first().cloned().map(Command::Select));
                    }
                    if end {
                        out.extend(rows.last().cloned().map(Command::Select));
                    }
                }
                Tab::Evidence => {
                    if next {
                        m.move_ev_cursor(EvStep::Next);
                    }
                    if prev {
                        m.move_ev_cursor(EvStep::Prev);
                    }
                    if home {
                        m.move_ev_cursor(EvStep::Home);
                    }
                    if end {
                        m.move_ev_cursor(EvStep::End);
                    }
                    if enter {
                        let ids = m.support_ids();
                        if let Some(id) = m.ev_cursor.and_then(|c| ids.get(c)) {
                            out.push(Command::Select(id.clone()));
                        }
                    }
                }
                Tab::Explorer | Tab::Inspector | Tab::History | Tab::Relations => {}
            }
            if i.consume_key(Modifiers::NONE, Key::A) {
                out.push(Command::ToggleAuthorFilter);
            }
            if i.consume_key(Modifiers::NONE, Key::E) {
                out.push(Command::ToggleReadyFilter);
            }
        });
        if cycle != 0 {
            let at = PANEL_ORDER.iter().position(|t| *t == focus).unwrap_or(0) as i32;
            let to = (at + cycle).rem_euclid(PANEL_ORDER.len() as i32) as usize;
            self.focus_tab(PANEL_ORDER[to]);
        }
    }
}

impl eframe::App for PulseApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.draw(ui);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.save_now();
        if let Some(c) = &self.control {
            c.shutdown();
        }
    }
}

/// Muted or rose text for one status line.
pub fn status_text(m: &Model) -> RichText {
    if m.status_is_error {
        // The word, not only the colour, says it is an error.
        RichText::new(format!("Error: {}", m.status)).color(ROSE)
    } else {
        RichText::new(&m.status).color(MUTED)
    }
}

/// Amber, for corrections after the viewed revision.
pub fn amber(text: impl Into<String>) -> RichText {
    RichText::new(text.into()).color(AMBER)
}
