//! The window's model: everything the panels read, and how its answers are loaded.
use super::*;

pub(crate) type Answer<T> = Result<T, String>;

#[derive(Clone, Copy)]
pub(crate) enum EvStep {
    Home,
    End,
    Next,
    Prev,
}

/// Everything the panels read. View answers are cached by their inputs and recomputed only when a
/// command changed those inputs (never git in an unchanged frame).
pub struct Model {
    pub(crate) solution: crate::solution::Studio,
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
    /// Queue filter saved when Ctrl+K opens its temporary suggestion search.
    pub(crate) suggest_filter_before: Option<String>,
    pub rev_text: String,
    pub picker_open: bool,
    /// The search dialog of the repository face (`solution::repo::search`).
    pub search_open: bool,
    pub focus_filter: bool,
    /// The dropdown under the filter field (ui/src/suggest.rs).
    pub(crate) suggest: suggest::Suggest,
    /// The DevTool theme editor (debug builds).
    pub devtool: crate::devtool::DevTool,
    pub focus_rev: bool,
    /// Set when the selection changed; the Queue clears it once its table has scrolled.
    pub scroll_to_selected: bool,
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
    pub(crate) pending_scan: Option<std::sync::mpsc::Receiver<(u64, pulse::projects::Scan)>>,
    /// Numbers the scans; an answer for an older number is dropped.
    pub(crate) scan_gen: u64,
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
    /// What code that holds `&mut Model` asks of the shell (a region toggle, F5, closing the
    /// focused tab, opening a record in a tab, a layout reset); see `Model::request`. The shell
    /// applies each at its point of the frame (`PulseApp::apply_requests`).
    pub(crate) requests: Vec<PanelAction>,
    /// Workers of repositories this window has left, being shut down on their own threads.
    pub(crate) retiring: Vec<std::thread::JoinHandle<()>>,
    /// Whether the dialog's filter field had focus in the last frame.
    pub filter_field_focused: bool,
    /// Scroll the selected project row into view once (after an arrow key).
    pub project_scroll: bool,
    /// The panel that has keyboard focus (Tab / Shift+Tab); J/K/Home/End/Enter act on it.
    pub focus: Tab,
    /// Highlighted support card in the Evidence panel (moved with J/K, opened with Enter).
    pub ev_cursor: Option<usize>,
    /// Scroll the highlighted card into view once.
    pub ev_scroll: bool,
    /// Counts git-backed recomputations; tests use it to prove idle frames do no work.
    pub recomputations: usize,
    /// View calls run here, never on the UI thread.
    pub(crate) worker: Option<Worker>,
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
    /// Explicit Relations target from an open record tab; transient and cleared on selection/repo changes.
    pub graph_target: Option<String>,
    /// Origin document to return to after following a graph node.
    pub graph_return: Option<String>,
    /// Whether a Relations tab is in the dock (the graph is asked only then).
    pub want_graph: bool,
    /// How many hops the Relations tab shows (1 or 2); set through `PanelAction::SetHops`.
    pub graph_hops: usize,
    /// The Relations tab's zoom; `None` fits the graph to the canvas.
    pub graph_zoom: Option<f32>,
    /// Inspector answers of the open record tabs, by record id (docs/SHELL.md S4).
    pub records: std::collections::HashMap<String, (RevSpec, Answer<Inspector>)>,
    /// The record tab being loaded; the tabs are loaded one after another.
    pub pending_record: Option<(RevSpec, String)>,
    /// Set by the shell each frame: the records that have a tab in either dock.
    pub want_records: Vec<String>,
    pub pending_inspector: Option<(RevSpec, String)>,
    pub pending_retro: Option<(RevSpec, String)>,
    pub pending_revisions: bool,
    /// The commit HEAD named at the last check, when it differs from the session's.
    pub head_moved: Option<String>,
    pub pending_head: bool,
    pub(crate) last_head_check: Option<Instant>,
    /// The state file; `None` when no file is used or the saved one could not be read.
    pub store: Option<State>,
    /// The selection the last `Capture` froze.
    pub last_captured: Option<Value>,
}

/// How long closing the window, or leaving a repository, waits for a worker thread that is still
/// in a view call.
pub(crate) const SHUTDOWN_WAIT: Duration = Duration::from_secs(5);

impl Drop for Model {
    /// Closing the window waits (at most `SHUTDOWN_WAIT` per worker) until the worker threads have
    /// let go of their repositories, so the folders can be removed afterwards.
    fn drop(&mut self) {
        if let Some(w) = self.worker.take() {
            w.shutdown(SHUTDOWN_WAIT);
        }
        for h in self.retiring.drain(..) {
            let _ = h.join();
        }
    }
}

impl Model {
    /// Record whose graph is shown: an explicit document target takes precedence over selection.
    pub fn graph_id(&self) -> Option<&str> {
        self.graph_target.as_deref().or(self.ui.selected.as_deref())
    }

    /// Matching-revision answer for the graph center, from its tab or the selected Inspector.
    pub fn graph_inspector(&self) -> Option<&Answer<Inspector>> {
        let id = self.graph_id()?;
        let rev = &self.ui.revision;
        self.records
            .get(id)
            .filter(|(r, _)| r == rev)
            .map(|(_, a)| a)
            .or_else(|| {
                self.inspector
                    .as_ref()
                    .filter(|(k, _)| k.0 == *rev && k.1 == id)
                    .map(|(_, a)| a)
            })
    }

    pub fn graph_needs_load(&self) -> bool {
        let Some(id) = self.graph_id() else {
            return false;
        };
        let present =
            matches!(self.graph_inspector(), Some(Ok(i)) if i.presence == Presence::Present);
        present
            && !matches!(&self.graph, Some((k, a)) if k.0 == self.ui.revision && k.1 == id && a.as_ref().map_or(true, |g| g.hops == self.graph_hops))
    }

    pub(crate) fn new(repo: Option<&Path>) -> Model {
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
            suggest_filter_before: None,
            rev_text: String::new(),
            picker_open: false,
            search_open: false,
            solution: Default::default(),
            focus_filter: false,
            suggest: Default::default(),
            devtool: Default::default(),
            focus_rev: false,
            scroll_to_selected: false,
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
            requests: vec![],
            retiring: vec![],
            focus: Tab::Queue,
            ev_cursor: None,
            ev_scroll: false,
            recomputations: 0,
            worker: None,
            pending_queue: None,
            outline: None,
            pending_outline: None,
            want_outline: false,
            graph: None,
            pending_graph: None,
            graph_target: None,
            graph_return: None,
            want_graph: false,
            graph_hops: 2,
            graph_zoom: None,
            pending_base: None,
            records: Default::default(),
            pending_record: None,
            want_records: vec![],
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
        if crate::solution::is_manifest(Path::new(typed.trim())) {
            self.solution.open(Path::new(typed.trim()));
            return;
        }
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
    pub(crate) fn poll_scan(&mut self) {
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
            // The list shows the removal at once (the entry itself, or the repositories of a
            // removed projects folder); the scan that follows confirms it.
            self.project_scan
                .entries
                .retain(|e| e.path != path && e.path.parent() != Some(path));
            self.mark_open_project();
            let n = self.visible_projects().len();
            self.project_sel = self.project_sel.min(n.saturating_sub(1));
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
    pub(crate) fn no_repository(&self) -> String {
        match &self.open_error {
            Some(e) => format!("no repository is open ({e})"),
            None => "no repository is open".into(),
        }
    }

    pub(crate) fn install(&mut self, typed: &str) -> Result<(), String> {
        self.install_source(PathBuf::from(typed), None)
    }

    pub(crate) fn install_record(
        &mut self,
        path: PathBuf,
        revision: String,
        id: &str,
    ) -> Result<(), String> {
        self.install_source(path, Some((revision, id)))
    }

    fn install_source(
        &mut self,
        path: PathBuf,
        record: Option<(String, &str)>,
    ) -> Result<(), String> {
        let session = match Session::open(&path) {
            Ok(s) => s,
            Err(e) => {
                // A repository without a commit opens as a repository, then has no HEAD. Any
                // other failure keeps git's own reason.
                return Err(match pulse::git::Git::open(&path) {
                    Ok(g) if g.commit("HEAD").is_err() => {
                        "This repository has no commits yet".to_string()
                    }
                    Ok(_) => format!("cannot open {}: {e}", path.display()),
                    Err(_) => format!("not a git repository: {}", path.display()),
                });
            }
        };
        let mut next = UiState {
            repo: Some(path.clone()),
            ..UiState::default()
        };
        if let Some((revision, id)) = record {
            // Validate the captured revision before replacing the current Records session.
            apply(
                &mut next,
                &session,
                None,
                Command::SetRevision(RevSpec::Commit(revision)),
            )
            .and_then(|_| apply(&mut next, &session, None, Command::Select(id.into())))
            .map_err(|e| e.to_string())?;
        }
        self.open_error = None;
        if let Some(w) = self.worker.take() {
            // The old worker may be in the middle of a view call: end it on its own thread, so the
            // window does not wait for git (the folder is released once that thread has joined).
            self.retiring.retain(|h| !h.is_finished());
            self.retiring
                .push(std::thread::spawn(move || w.shutdown(SHUTDOWN_WAIT)));
        }
        next.layout = self.ui.layout.take();
        self.ui = next;
        self.reset_view_state();
        if self.ui.selected.is_some() {
            self.scroll_to_selected = true;
            self.status.clear();
            self.status_is_error = false;
        }
        self.revisions = vec![];
        self.revisions_error = None;
        self.last_head_check = None;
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

    /// Forgets every cached view answer and every request on its way (all per-repository view
    /// state). `install` (another repository) and `refresh_head` (F5) both call it, so a cache
    /// added to the model has one place to be listed.
    fn reset_view_state(&mut self) {
        self.suggest_filter_before = None;
        self.graph_target = None;
        self.graph_return = None;
        self.queue = None;
        self.base = None;
        self.inspector = None;
        self.retro = None;
        self.outline = None;
        self.graph = None;
        self.records.clear();
        self.pending_queue = None;
        self.pending_base = None;
        self.pending_inspector = None;
        self.pending_retro = None;
        self.pending_outline = None;
        self.pending_graph = None;
        self.pending_record = None;
        self.head_moved = None;
        self.pending_head = false;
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
        let explicit_selection = matches!(&cmd, Command::Select(_));
        let revision_before = self.ui.revision.clone();
        let is_reset = cmd == Command::ResetLayout;
        let result = match apply(&mut self.ui, &session, self.store.as_mut(), cmd) {
            Ok(effect) => {
                if effect.captured.is_some() {
                    self.last_captured = effect.captured;
                }
                self.status = effect.message.unwrap_or_default();
                self.status_is_error = false;
                if is_reset {
                    self.request(PanelAction::ResetLayout);
                }
                Ok(())
            }
            Err(e) => {
                self.set_error(e.to_string());
                Err(e.to_string())
            }
        };
        if self.ui.selected != before {
            self.scroll_to_selected = true;
            self.ev_cursor = None;
            self.graph_target = None;
        }
        if explicit_selection && result.is_ok() {
            // An explicit selection of the current id is still navigation away from an
            // explicitly targeted document graph; retain graph_return for the Back action.
            self.graph_target = None;
        }
        if self.ui.revision != revision_before {
            self.graph_target = None;
            self.graph_return = None;
            self.suggest_filter_before = None;
        }
        if self.ui.filter.text != self.filter_text {
            self.filter_text = self.ui.filter.text.clone();
        }
        result
    }

    pub(crate) fn revisions_arrived(&mut self, a: Result<Vec<Revision>, String>) {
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
                self.reset_view_state();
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

    /// Keeps the worker busy for `ms` milliseconds, as a view call that is slow to finish would.
    #[doc(hidden)]
    pub fn inject_worker_sleep(&mut self, ms: u64) {
        if let Some(w) = &self.worker {
            w.submit(Kind::Head, Job::TestSleep(ms));
        }
    }

    /// Stops the worker thread for good (a test of the disconnect path).
    #[doc(hidden)]
    pub fn kill_worker(&mut self) {
        if let Some(w) = &self.worker {
            w.quit();
        }
    }

    /// Queues something for the shell to do (code that has `&mut Model` has no dock to act on).
    pub(crate) fn request(&mut self, a: PanelAction) {
        self.requests.push(a);
    }

    /// How many requests wait for the shell (tests check that none is left over).
    #[doc(hidden)]
    pub fn queued_requests(&self) -> usize {
        self.requests.len()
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
        let base_ok = self.base.as_ref().map(|(k, _)| k) == Some(rev)
            && self
                .want_records
                .iter()
                .all(|id| self.records.get(id).map(|(r, _)| r) == Some(rev));
        let graph_ok = !self.want_graph || !self.graph_needs_load();
        let Some(id) = &self.ui.selected else {
            return queue_ok && base_ok && graph_ok;
        };
        let key = (rev.clone(), id.clone());
        let insp_ok = self.inspector.as_ref().map(|(k, _)| k) == Some(&key);
        let present = matches!(&self.inspector, Some((k, Ok(i))) if *k == key && i.presence == Presence::Present);
        let retro_ok =
            *rev == RevSpec::Head || !present || self.retro.as_ref().map(|(k, _)| k) == Some(&key);
        // The Relations tab (in either dock) asks for the graph of a record that is present; the
        // window is not settled while that answer is missing or belongs to another revision,
        // record or hop count (REVIEW-SHELL3 SH3-6).
        queue_ok && base_ok && insp_ok && retro_ok && graph_ok
    }

    /// True while the worker still owes an answer.
    pub fn is_pending(&self) -> bool {
        self.pending_queue.is_some()
            || self.pending_base.is_some()
            || self.pending_outline.is_some()
            || self.pending_graph.is_some()
            || self.pending_inspector.is_some()
            || self.pending_record.is_some()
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

    pub(crate) fn bind_ctx(&self, ctx: &egui::Context) {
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
    pub(crate) fn refresh(&mut self) {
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
                    self.pending_record = None;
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
                (Kind::Record, Done::Inspect(a)) => {
                    if let Some((rev, id)) = self.pending_record.take() {
                        self.records.insert(id, (rev, a));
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
        // Record tabs: forget the answers of closed tabs, then load the next one that is missing
        // or belongs to another revision (the worker keeps one request per kind, so one at a time).
        // An answer of another revision is dropped: the tab says "loading", never the old data.
        self.records
            .retain(|k, (r, _)| self.want_records.contains(k) && *r == rev);
        if self.pending_record.is_none() {
            let next = self
                .want_records
                .iter()
                .find(|id| self.records.get(*id).map(|(r, _)| r) != Some(&rev));
            if let Some(id) = next {
                w.submit(Kind::Record, Job::InspectTab(rev.clone(), id.clone()));
                self.pending_record = Some((rev.clone(), id.clone()));
                self.recomputations += 1;
            }
        }
        // Graph loading is independent of list selection: an open document can own this view.
        if self.want_graph && self.graph_needs_load() {
            if let Some(target) = self.graph_id().map(str::to_owned) {
                let key = (rev.clone(), target.clone());
                if self.pending_graph.as_ref() != Some(&key) {
                    w.submit(
                        Kind::Graph,
                        Job::Graph(rev.clone(), target, self.graph_hops),
                    );
                    self.pending_graph = Some(key);
                    self.recomputations += 1;
                }
            }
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

    /// The kind of record `id` (a kind directory as the Explorer groups them), from the answer of
    /// its tab or, failing that, from the Explorer's outline.
    pub fn record_kind(&self, id: &str) -> Option<String> {
        if let Some((_, Ok(i))) = self.records.get(id) {
            if let Some(k) = &i.kind {
                return Some(k.clone());
            }
        }
        let (_, Ok(o)) = self.outline.as_ref()? else {
            return None;
        };
        o.groups
            .iter()
            .find(|g| g.items.iter().any(|it| it.id == id))
            .map(|g| g.kind.clone())
    }

    pub fn support_ids(&self) -> Vec<String> {
        match &self.inspector {
            Some((_, Ok(i))) => i.support.iter().map(|s| s.id.clone()).collect(),
            _ => vec![],
        }
    }

    /// Moves the Evidence highlight: `Some(delta)` relative, `None` for Home (`to_end` false) / End.
    pub(crate) fn move_ev_cursor(&mut self, step: EvStep) {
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
        self.ev_scroll = true;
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
