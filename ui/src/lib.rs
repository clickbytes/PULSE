//! PULSE window: app state and drawing. Draws `pulse::view`; never reads git itself and changes
//! its state only through `pulse::command::apply`. The binary (`main.rs`) is thin so tests can
//! drive the app without a window.
pub mod control;
pub mod devtool;
mod explorer;
mod fonts;
mod graph;
mod icons;
mod inspector;
mod keys;
mod model;
mod panels;
mod shell;
mod solution;
mod suggest;
pub mod theme;
pub mod themes;
mod widgets;
mod worker;
mod written_path;

use eframe::egui::{self, Key, Modifiers, RichText};
use egui_dock::{DockArea, DockState, NodeIndex, TabViewer};
pub use model::*;
use pulse::command::{apply, Command};
use pulse::state::State;
use pulse::view::{
    Inspector, Presence, QueueFilter, QueueView, RetroView, RevSpec, Revision, Session, UiState,
};
use serde_json::Value;
pub use shell::*;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use theme::{AMBER, ROSE, TEXT_3};
use worker::{Done, Job, Kind, Poll, Worker};
pub use written_path::write_paths_from;

/// The window: dock layout plus the model.
pub struct PulseApp {
    pub dock: DockState<TabId>,
    /// Used instead of `dock` below `NARROW_WIDTH`; never saved.
    pub dock_narrow: DockState<TabId>,
    /// Tabs of a region hidden with Ctrl+B (left) or Ctrl+J (bottom), to put back on the next press
    /// (docs/SHELL.md S2). The saved layout has them in place, so a restart shows every region.
    pub hidden_left: Option<Vec<TabId>>,
    pub hidden_bottom: Option<Vec<TabId>>,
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
    last_dock_focus: TabId,
    reopen_research: bool,
    /// The repository drawn in the frame of the lab window (`solution/repo`); off by default.
    repo_frame: solution::repo::RepoFrame,
}

/// How often an idle window asks whether HEAD moved.
const HEAD_CHECK: Duration = Duration::from_secs(10);

/// Below this window width the right-hand tabs collapse into one leaf under the Queue.
pub const NARROW_WIDTH: f32 = 900.0;

impl PulseApp {
    pub fn open_solution(&mut self, manifest: &Path, map: &Path) {
        self.model.solution.open_mapped(manifest, map);
    }

    pub fn new(repo: Option<&Path>) -> PulseApp {
        let file = repo.filter(|p| solution::is_manifest(p));
        let mut model = Model::new(repo.filter(|_| file.is_none()));
        if let Some(path) = file {
            model.solution.open(path);
        }
        PulseApp {
            dock: default_dock(),
            dock_narrow: narrow_dock(),
            hidden_left: None,
            hidden_bottom: None,
            narrow_last: false,
            model,
            last_saved: None,
            last_check: Instant::now(),
            autosave: false,
            max_frame: Duration::ZERO,
            control: None,
            deferred: Vec::new(),
            last_dock_focus: Tab::Queue.into(),
            reopen_research: false,
            repo_frame: Default::default(),
        }
    }

    /// Draws a plain repository in the new frame instead of the dock.
    pub fn set_repo_frame(&mut self, on: bool) {
        self.repo_frame.on = on;
        if on {
            self.focus_front_record();
        }
    }

    /// A record page that came back with the saved state has the keys, as its tab has in the dock.
    fn focus_front_record(&mut self) {
        let front = self.repo_frame.front().filter(|t| t.record.is_some());
        if let Some(tab) = front.cloned() {
            self.repo_focus(&tab);
        }
    }

    /// The tabs in the middle of the new frame.
    pub fn repo_tabs(&self) -> &[TabId] {
        self.repo_frame.tabs()
    }

    /// Opens the window state from `state_path` (if any): repository, revision, selection,
    /// filter and layout come back. An unreadable state is not used and says so; the file is then
    /// left alone, never overwritten.
    pub fn with_state(repo: Option<&Path>, state_path: Option<PathBuf>) -> PulseApp {
        Self::with_launch(repo, None, state_path)
    }

    pub fn with_mapped_solution_state(
        manifest: &Path,
        mapping: &Path,
        state_path: Option<PathBuf>,
    ) -> PulseApp {
        Self::with_launch(Some(manifest), Some(mapping), state_path)
    }

    fn with_launch(
        repo: Option<&Path>,
        mapping: Option<&Path>,
        state_path: Option<PathBuf>,
    ) -> PulseApp {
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
        let solution = repo_path.as_deref().filter(|p| solution::is_manifest(p));
        let mut app = PulseApp::new(if solution.is_some() {
            saved.repo.as_deref()
        } else {
            repo_path.as_deref()
        });
        app.repo_frame.on = std::env::var_os("PULSE_NEW_FRAME").is_some_and(|v| v == "1");
        if let Some(prefs) = saved.layout.as_ref().and_then(|v| v.get("solutions")) {
            app.model.solution.restore(prefs);
        }
        if store.is_some() {
            app.model
                .solution
                .set_workbench_visit_location(state_path.as_deref());
        }
        app.autosave = state_path.is_some();
        app.model.store = store;
        if let Some(path) = solution {
            if let Some(mapping) = mapping {
                app.model.solution.open_mapped(path, mapping);
            } else {
                app.model.solution.open(path);
            }
        } else if repo.is_none() {
            app.reopen_research = app.model.solution.has_last_live();
            if !app.reopen_research && repo_path.is_none() {
                app.model.solution.start_if_registered();
            }
        }
        if had_saved && (same_repo || solution.is_some()) {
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
                match serde_json::from_value::<DockState<TabId>>(dock_value) {
                    Ok(mut d) if d.find_kind(Tab::Queue).is_some() => {
                        drop_duplicate_records(&mut d);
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
                if let Err(e) = app.repo_frame.restore(layout.get("repo_frame"), &app.model) {
                    // Said only where the new frame is drawn; the old one does not use it.
                    if app.repo_frame.on && !note.as_ref().is_some_and(|(_, error)| *error) {
                        note = Some((e, true));
                    }
                }
                if layout.get("repo_frame").is_none() {
                    let records: Vec<TabId> = app
                        .dock
                        .iter_all_tabs()
                        .filter(|(_, t)| t.record.is_some())
                        .map(|(_, t)| t.clone())
                        .collect();
                    let active = app
                        .dock
                        .find_active_focused()
                        .map(|(_, t)| t.clone())
                        .filter(|t| t.record.is_some())
                        .or_else(|| records.last().cloned());
                    app.repo_frame.adopt(records, active);
                }
            }
        }
        // The narrow dock is not serialized; seed its record tabs from the restored wide layout,
        // then carry the saved active tab into both layouts.
        app.sync_narrow_record_tabs();
        if !app.repo_frame.on {
            if let Some((_, active)) = app.dock.find_active_focused() {
                let active = active.clone();
                app.focus_id(&active);
            }
        } else {
            app.focus_front_record();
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
        let mut state = serde_json::json!({
            "ui": ui.to_value(),
            "queue": val(m.queue.as_ref().map(|(_, a)| a)),
            "inspector": val(m.inspector.as_ref().map(|(_, a)| a)),
            "retro": val(m.retro.as_ref().map(|(_, a)| a)),
            "revisions": serde_json::to_value(&m.revisions).unwrap_or(Value::Null),
        });
        if self.repo_frame.on {
            state["window"] = self
                .repo_frame
                .control_window(m.graph_target.as_deref(), m.help_open);
        }
        state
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

    /// `open` and `show` exist only where the new frame is drawn over a repository.
    fn control_frame(&self) -> Result<(), (control::Kind, String)> {
        if !self.repo_frame.on {
            let words = "this needs the new frame";
            return Err((control::Kind::NotAvailable, words.into()));
        }
        if self.model.session.is_none() {
            return Err((control::Kind::Refused, "no repository is open".into()));
        }
        Ok(())
    }

    fn control_open(&mut self, target: control::Target) -> control::Outcome {
        use control::Target;
        self.control_frame()?;
        match target {
            Target::Record(id) => {
                self.model.help_open = false;
                self.repo_apply(&PanelAction::OpenRecord(id));
            }
            Target::Relations(id) => {
                self.model.help_open = false;
                self.repo_apply(&PanelAction::ShowRelations(id));
            }
            Target::Help => self.model.help_open = true,
        }
        Ok(serde_json::json!({"applied": true}))
    }

    fn control_show(&mut self, panel: control::PanelName) -> control::Outcome {
        use control::PanelName;
        self.control_frame()?;
        let tab = match panel {
            PanelName::Records => Tab::Explorer,
            PanelName::Queue => Tab::Queue,
            PanelName::History => Tab::History,
            PanelName::Details => Tab::Inspector,
        };
        self.repo_focus(&TabId::from(tab));
        Ok(serde_json::json!({"applied": true}))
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
            if self.model.solution.active && !matches!(&req.op, UiOp::Screenshot) {
                let _ = req.reply.send(Reply::Done(Err((
                    control::Kind::NotAvailable,
                    "repository controls are inactive in solution view".into(),
                ))));
                continue;
            }
            match req.op {
                // Answered once the views match the state, so a `state` after a `command` shows
                // what that command caused (see `flush_deferred`).
                UiOp::State => self.deferred.push(req),
                UiOp::Command(cmd) => {
                    let r = self.control_command(cmd);
                    let _ = req.reply.send(Reply::Done(r));
                }
                UiOp::Open(target) => {
                    let r = self.control_open(target);
                    let _ = req.reply.send(Reply::Done(r));
                }
                UiOp::Show(panel) => {
                    let r = self.control_show(panel);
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
                let t: Vec<TabId> = t
                    .iter()
                    .filter(|x| dock.find_tab(x).is_none())
                    .cloned()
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
            l["solutions"] = self.model.solution.saved_value();
            if let Some(frame) = self.repo_frame.saved_value() {
                l["repo_frame"] = frame;
            }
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

    /// The records that have a tab in the dock that is drawn, each once.
    fn record_tabs(&self, narrow: bool) -> Vec<String> {
        let dock = if narrow {
            &self.dock_narrow
        } else {
            &self.dock
        };
        let mut ids: Vec<String> = Vec::new();
        for (_, t) in dock.iter_all_tabs() {
            if let Some(r) = &t.record {
                if !ids.contains(r) {
                    ids.push(r.clone());
                }
            }
        }
        ids
    }

    /// Draws one frame into `ui`. Used by the window and by headless tests.
    pub fn draw(&mut self, ui: &mut egui::Ui) {
        let t0 = Instant::now();
        let ctx = ui.ctx().clone();
        self.model.bind_ctx(&ctx);
        self.service_control(&ctx);
        if std::mem::take(&mut self.reopen_research) {
            self.model.solution.reopen_last_live();
        }
        theme::apply(&ctx);
        if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL | Modifiers::SHIFT, Key::O))
            || (self.model.solution.can_return_from_records()
                && !ctx.any_popup_open()
                && !ctx.text_edit_focused()
                && ctx.input_mut(|i| i.consume_key(Modifiers::ALT, Key::ArrowLeft)))
        {
            self.model.solution.resume_research();
        }
        if self.model.solution.active {
            if self.repo_frame.on {
                self.model.search_open = false;
                self.model.picker_open = false;
                solution::repo::over_lab_keys(&ctx, &mut self.model);
            }
            self.model.solution.draw(ui);
            // Only ever set with the new face on: the menu keeps its old way otherwise.
            if self.repo_frame.on && solution::repo::projects_asked(&ctx) {
                self.model.open_dialog = true;
                self.model.focus_open = true;
                self.model.rescan_projects();
                ctx.request_repaint();
            }
            if self.repo_frame.on {
                solution::repo::over_lab(&ctx, &mut self.model);
            }
            if let Some(target) = self.model.solution.inspect.take() {
                let result = self
                    .model
                    .install_record(target.path, target.revision, &target.id);
                match result {
                    Ok(()) => {
                        self.model.open_dialog = false;
                        self.model.solution.entered_records();
                        self.open_record_tab(&target.id);
                    }
                    Err(e) => self.model.solution.error(e),
                }
            }
            self.finish_frame(&ctx, t0, Vec::new());
            return;
        }
        let mut out: Vec<Command> = Vec::new();
        self.handle_keys(&ctx, &mut out);
        if self.repo_frame.on {
            self.draw_repo(ui, t0, out);
            return;
        }
        let narrow_now = ctx.content_rect().width() < NARROW_WIDTH;
        self.apply_requests(Phase::FrameStart, narrow_now);
        self.model.want_outline = self.dock.find_kind(Tab::Explorer).is_some()
            || self.dock_narrow.find_kind(Tab::Explorer).is_some();
        // Either dock: the narrow one is drawn below NARROW_WIDTH.
        self.model.want_graph = self.dock.find_kind(Tab::Relations).is_some()
            || self.dock_narrow.find_kind(Tab::Relations).is_some();
        self.model.want_records = self.record_tabs(ctx.content_rect().width() < NARROW_WIDTH);
        self.model.refresh();
        self.check_head_when_due(&ctx);
        let narrow = ctx.content_rect().width() < NARROW_WIDTH;
        if narrow != self.narrow_last {
            let focused = self.last_dock_focus.clone();
            if self.dock_mut(narrow).find_tab(&focused).is_some() {
                self.focus_id(&focused);
            } else {
                self.focus_tab(Tab::Queue);
            }
        }
        self.narrow_last = narrow;

        if self.model.session.is_none() {
            // No repository: the start card is the whole window.
            panels::status_bar(ui, &self.model, &self.last_dock_focus);
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(theme::CHROME()))
                .show(ui, |ui| panels::start_screen(ui, &mut self.model));
            panels::help_overlay(&ctx, &mut self.model);
            devtool::show(&ctx, &mut self.model.devtool);
            self.finish_frame(&ctx, t0, Vec::new());
            return;
        }
        panels::top_bar(ui, &mut self.model, &mut out);
        if self.model.solution.active {
            self.finish_frame(&ctx, t0, Vec::new());
            ctx.request_repaint();
            return;
        }
        panels::status_bar(ui, &self.model, &self.last_dock_focus);
        panels::rail(ui, &mut self.model);
        panels::breadcrumbs(ui, &mut self.model, &self.last_dock_focus);
        let mut ex = explorer::ExplorerOut::default();
        let mut acts: Vec<PanelAction> = Vec::new();
        let mut closed: Vec<TabId> = Vec::new();
        let last_focus = self.last_dock_focus.clone();
        {
            let mut viewer = Viewer {
                model: &self.model,
                out: &mut out,
                acts: &mut acts,
                closed: &mut closed,
                explorer: &mut ex,
                tabs: Default::default(),
            };
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(theme::CHROME()))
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
                        widgets::name_tab(
                            ui.ctx(),
                            &response,
                            widgets::tab_name(tab.title(), viewer.badge(&tab)),
                            active,
                        );
                        widgets::paint_tab(
                            ui,
                            &response,
                            widgets::TabMark {
                                title: tab.title(),
                                icon: viewer.icon(&tab),
                                record: tab.record.is_some(),
                                badge: viewer.badge(&tab),
                                closeable: viewer.is_closeable(&tab),
                                active,
                                // The keyboard focus (Model::focus), not the active tab of a region.
                                focused: last_focus == tab,
                            },
                        );
                    }
                });
        }
        for tab in closed {
            self.close_record_tab(&tab);
        }
        self.sync_focus_from_dock(narrow);
        if !acts.is_empty() {
            self.apply_actions(std::mem::take(&mut acts), narrow);
            ctx.request_repaint();
        }
        if ex.add_project {
            self.model.open_dialog = true;
            self.model.focus_open = true;
            self.model.rescan_projects();
        }
        // Requests made with `&mut Model` (keys, Ctrl+K, the rail): the region toggles and the
        // records to open, in the order they were made.
        if self.apply_requests(Phase::AfterDock, narrow) {
            ctx.request_repaint();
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
        devtool::show(&ctx, &mut self.model.devtool);
        self.apply_requests(Phase::FrameEnd, narrow);
        // Last, so that a tab opened or closed in this frame counts when a waiting `state` request
        // is answered.
        self.model.want_records = self.record_tabs(narrow);
        self.finish_frame(&ctx, t0, out);
    }

    fn finish_frame(&mut self, ctx: &egui::Context, t0: Instant, out: Vec<Command>) {
        let any = !out.is_empty();
        for cmd in out {
            self.model.run(cmd);
        }
        let narrow = self.narrow_last;
        self.apply_requests(Phase::Finish, narrow);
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
        panels::status_bar(ui, &self.model, &self.last_dock_focus);
        let mut ignored = explorer::ExplorerOut::default();
        let mut acts: Vec<PanelAction> = Vec::new();
        let mut closed: Vec<TabId> = Vec::new();
        let mut viewer = Viewer {
            model: &self.model,
            out: &mut out,
            acts: &mut acts,
            closed: &mut closed,
            explorer: &mut ignored,
            tabs: Default::default(),
        };
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                for kind in PANEL_ORDER {
                    let mut tab = TabId::from(kind);
                    ui.push_id(kind.title(), |ui| {
                        ui.set_height(260.0);
                        viewer.ui(ui, &mut tab);
                    });
                }
            });
        });
        panels::revision_picker(&ctx, &mut self.model, &mut out);
        self.apply_actions(acts, false);
        for cmd in out {
            self.model.run(cmd);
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
        RichText::new(format!("Error: {}", m.status)).color(ROSE())
    } else {
        RichText::new(&m.status).color(TEXT_3())
    }
}

/// Amber, for corrections after the viewed revision.
pub fn amber(text: impl Into<String>) -> RichText {
    RichText::new(text.into()).color(AMBER())
}
