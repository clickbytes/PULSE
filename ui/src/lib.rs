//! PULSE window: app state and drawing. Draws `pulse::view`; never reads git itself and changes
//! its state only through `pulse::command::apply`. The binary (`main.rs`) is thin so tests can
//! drive the app without a window.
mod panels;
pub mod theme;

use eframe::egui::{self, Key, Modifiers, RichText};
use egui_dock::{DockArea, DockState, NodeIndex, Style, TabViewer};
use pulse::command::{apply, Command};
use pulse::state::State;
use pulse::view::{
    Inspector, Presence, QueueFilter, QueueView, RetroView, RevSpec, Revision, Session, UiState,
};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use theme::{AMBER, MUTED, ROSE};

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Tab {
    Queue,
    Inspector,
    Evidence,
    History,
}

impl Tab {
    pub fn title(self) -> &'static str {
        match self {
            Tab::Queue => "Queue",
            Tab::Inspector => "Inspector",
            Tab::Evidence => "Evidence",
            Tab::History => "History",
        }
    }
}

type Answer<T> = Result<T, String>;

/// Everything the panels read. View answers are cached by their inputs and recomputed only when a
/// command changed those inputs (never git in an unchanged frame).
pub struct Model {
    pub session: Option<Session>,
    pub repo: Option<PathBuf>,
    pub ui: UiState,
    pub revisions: Vec<Revision>,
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
    pub focus_rev: bool,
    pub scroll_to_selected: bool,
    pub reset_layout: bool,
    pub close_focused: bool,
    pub refresh_requested: bool,
    /// Counts git-backed recomputations; tests use it to prove idle frames do no work.
    pub recomputations: usize,
    /// The state file; `None` when no file is used or the saved one could not be read.
    pub store: Option<State>,
    /// The selection the last `Capture` froze.
    pub last_captured: Option<Value>,
}

impl Model {
    fn new(repo: Option<&Path>) -> Model {
        let mut m = Model {
            session: None,
            repo: repo.map(Path::to_path_buf),
            ui: UiState::default(),
            revisions: vec![],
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
            focus_rev: false,
            scroll_to_selected: false,
            reset_layout: false,
            close_focused: false,
            refresh_requested: false,
            recomputations: 0,
            store: None,
            last_captured: None,
        };
        if let Some(p) = repo {
            match Session::open(p) {
                Ok(s) => {
                    m.revisions = s.revisions().unwrap_or_default();
                    m.session = Some(s);
                    m.ui.repo = Some(p.to_path_buf());
                }
                Err(e) => m.set_error(format!("cannot open {}: {e}", p.display())),
            }
        }
        m
    }

    pub fn set_error(&mut self, msg: String) {
        self.status = msg;
        self.status_is_error = true;
    }

    /// Runs one command through the registry. A refused command leaves the state unchanged and
    /// puts its error on the status bar until the next command.
    pub fn run(&mut self, cmd: Command) {
        let Some(session) = self.session.clone() else {
            self.set_error("no repository is open".into());
            return;
        };
        let before = self.ui.selected.clone();
        let is_reset = cmd == Command::ResetLayout;
        match apply(&mut self.ui, &session, self.store.as_mut(), cmd) {
            Ok(effect) => {
                if effect.captured.is_some() {
                    self.last_captured = effect.captured;
                }
                self.status = effect.message.unwrap_or_default();
                self.status_is_error = false;
                if is_reset {
                    self.reset_layout = true;
                }
            }
            Err(e) => self.set_error(e.to_string()),
        }
        if self.ui.selected != before {
            self.scroll_to_selected = true;
        }
        if self.ui.filter.text != self.filter_text {
            self.filter_text = self.ui.filter.text.clone();
        }
    }

    /// F5: resolve HEAD again, drop every cached answer.
    pub fn refresh_head(&mut self) {
        let Some(s) = self.session.as_mut() else {
            self.set_error("no repository is open".into());
            return;
        };
        match s.refresh() {
            Ok(()) => {
                let short = pulse::git::Git::short(s.head());
                self.queue = None;
                self.base = None;
                self.inspector = None;
                self.retro = None;
                self.status = format!("HEAD is now {short}");
                self.status_is_error = false;
            }
            Err(e) => self.set_error(e.to_string()),
        }
    }

    /// Recomputes the cached answers whose inputs changed.
    fn refresh(&mut self) {
        let Some(s) = self.session.clone() else {
            return;
        };
        let rev = self.ui.revision.clone();
        let qk = (rev.clone(), self.ui.filter.clone());
        if self.queue.as_ref().map(|(k, _)| k) != Some(&qk) {
            let v = s.queue(&qk.0, &qk.1).map_err(|e| e.to_string());
            self.queue = Some((qk, v));
            self.recomputations += 1;
        }
        if self.base.as_ref().map(|(k, _)| k) != Some(&rev) {
            let v = s
                .queue(&rev, &QueueFilter::default())
                .map_err(|e| e.to_string());
            self.base = Some((rev.clone(), v));
            self.recomputations += 1;
        }
        let Some(id) = self.ui.selected.clone() else {
            self.inspector = None;
            self.retro = None;
            return;
        };
        let ik = (rev.clone(), id.clone());
        if self.inspector.as_ref().map(|(k, _)| k) != Some(&ik) {
            let v = s.inspect(&rev, &id).map_err(|e| e.to_string());
            self.inspector = Some((ik.clone(), v));
            self.recomputations += 1;
        }
        let present =
            matches!(&self.inspector, Some((_, Ok(i))) if i.presence == Presence::Present);
        if rev == RevSpec::Head || !present {
            self.retro = None;
        } else if self.retro.as_ref().map(|(k, _)| k) != Some(&ik) {
            let v = s
                .retro(&id, &rev, &RevSpec::Head)
                .map_err(|e| e.to_string());
            self.retro = Some((ik, v));
            self.recomputations += 1;
        }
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
    pub model: Model,
    /// Last value written to the state file, to save only on change.
    last_saved: Option<Value>,
    last_check: Instant,
    /// Save at most once per second while running; tests turn this off and call `save_now`.
    pub autosave: bool,
}

/// Below this window width the right-hand tabs collapse into one leaf under the Queue.
pub const NARROW_WIDTH: f32 = 900.0;

fn narrow_dock() -> DockState<Tab> {
    let mut dock = DockState::new(vec![Tab::Queue]);
    dock.main_surface_mut().split_below(
        NodeIndex::root(),
        0.45,
        vec![Tab::Inspector, Tab::Evidence, Tab::History],
    );
    dock
}

fn default_dock() -> DockState<Tab> {
    let mut dock = DockState::new(vec![Tab::Queue]);
    let [_, right] =
        dock.main_surface_mut()
            .split_right(NodeIndex::root(), 0.45, vec![Tab::Inspector]);
    dock.main_surface_mut()
        .split_below(right, 0.6, vec![Tab::Evidence, Tab::History]);
    dock
}

struct Viewer<'a> {
    model: &'a Model,
    out: &'a mut Vec<Command>,
}

impl TabViewer for Viewer<'_> {
    type Tab = Tab;

    fn title(&mut self, tab: &mut Tab) -> egui::WidgetText {
        tab.title().into()
    }

    fn id(&mut self, tab: &mut Tab) -> egui::Id {
        egui::Id::unique(("pulse-tab", tab.title()))
    }

    /// The Queue is the only route to pending questions; it has no close button at all (X7).
    fn is_closeable(&self, tab: &Tab) -> bool {
        *tab != Tab::Queue
    }

    fn ui(&mut self, ui: &mut egui::Ui, tab: &mut Tab) {
        let frame = egui::Frame::new().inner_margin(egui::Margin::same(10));
        frame.show(ui, |ui| match tab {
            Tab::Queue => panels::queue(ui, self.model, self.out),
            Tab::Inspector => panels::inspector(ui, self.model, self.out),
            Tab::Evidence => panels::evidence(ui, self.model, self.out),
            Tab::History => panels::history(ui, self.model),
        });
    }
}

impl PulseApp {
    pub fn new(repo: Option<&Path>) -> PulseApp {
        PulseApp {
            dock: default_dock(),
            dock_narrow: narrow_dock(),
            model: Model::new(repo),
            last_saved: None,
            last_check: Instant::now(),
            autosave: false,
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
                match serde_json::from_value::<DockState<Tab>>(layout.clone()) {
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
        if let Some((msg, err)) = note {
            if err || app.model.status.is_empty() {
                app.model.status = msg;
                app.model.status_is_error = err;
            }
        }
        app.last_saved = app.model.store.as_ref().and_then(|s| s.ui().cloned());
        app
    }

    fn ui_value(&self) -> Value {
        let mut ui = self.model.ui.clone();
        ui.layout = serde_json::to_value(&self.dock).ok().map(|mut v| {
            finite_rects(&mut v);
            v
        });
        ui.to_value()
    }

    /// Writes the window state if it changed since the last write.
    pub fn save_now(&mut self) {
        let value = self.ui_value();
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

    /// Draws one frame into `ui`. Used by the window and by headless tests.
    pub fn draw(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        theme::apply(&ctx);
        let mut out: Vec<Command> = Vec::new();
        self.handle_keys(&ctx, &mut out);
        if std::mem::take(&mut self.model.refresh_requested) {
            self.model.refresh_head();
        }
        self.model.refresh();
        let narrow = ctx.content_rect().width() < NARROW_WIDTH;

        panels::top_bar(ui, &mut self.model, &mut out);
        panels::status_bar(ui, &self.model);
        {
            let mut viewer = Viewer {
                model: &self.model,
                out: &mut out,
            };
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(theme::BG))
                .show(ui, |ui| {
                    let dock = if narrow {
                        &mut self.dock_narrow
                    } else {
                        &mut self.dock
                    };
                    DockArea::new(dock)
                        .style(Style::from_egui(ui.style()))
                        .show_close_buttons(true)
                        .show_leaf_close_all_buttons(false)
                        .show_leaf_collapse_buttons(false)
                        .show_inside(ui, &mut viewer);
                });
        }
        panels::revision_picker(&ctx, &mut self.model, &mut out);
        self.close_focused_tab(narrow);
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
    }

    fn close_focused_tab(&mut self, narrow: bool) {
        if !std::mem::take(&mut self.model.close_focused) {
            return;
        }
        let dock = if narrow {
            &mut self.dock_narrow
        } else {
            &mut self.dock
        };
        let Some((_, &mut tab)) = dock.find_active_focused() else {
            self.model.set_error("no tab has focus".into());
            return;
        };
        if tab == Tab::Queue {
            self.model.set_error("The Queue cannot be closed".into());
        } else if let Some(path) = dock.find_tab(&tab) {
            dock.remove_tab(path);
            self.model.status = format!("closed {}", tab.title());
            self.model.status_is_error = false;
        }
    }

    /// Key bindings of `pulse::command::CATALOG` that the window owns.
    fn handle_keys(&mut self, ctx: &egui::Context, out: &mut Vec<Command>) {
        let m = &mut self.model;
        ctx.input_mut(|i| {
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
            if i.consume_key(Modifiers::NONE, Key::F5) {
                m.refresh_requested = true;
            }
        });
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            m.picker_open = false;
            ctx.memory_mut(|mem| {
                if let Some(id) = mem.focused() {
                    mem.surrender_focus(id);
                }
            });
        }
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        ctx.input_mut(|i| {
            if i.consume_key(Modifiers::NONE, Key::J)
                || i.consume_key(Modifiers::NONE, Key::ArrowDown)
            {
                out.push(Command::SelectNext);
            }
            if i.consume_key(Modifiers::NONE, Key::K)
                || i.consume_key(Modifiers::NONE, Key::ArrowUp)
            {
                out.push(Command::SelectPrev);
            }
            if i.consume_key(Modifiers::NONE, Key::A) {
                out.push(Command::ToggleAuthorFilter);
            }
            if i.consume_key(Modifiers::NONE, Key::E) {
                out.push(Command::ToggleReadyFilter);
            }
        });
    }
}

impl eframe::App for PulseApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.draw(ui);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.save_now();
    }
}

/// Muted or rose text for one status line.
pub fn status_text(m: &Model) -> RichText {
    let t = RichText::new(&m.status);
    if m.status_is_error {
        t.color(ROSE)
    } else {
        t.color(MUTED)
    }
}

/// Amber, for corrections after the viewed revision.
pub fn amber(text: impl Into<String>) -> RichText {
    RichText::new(text.into()).color(AMBER)
}
