//! A plain repository drawn in the frame of the lab window, behind `PulseApp::set_repo_frame` or
//! `PULSE_NEW_FRAME=1`. It is fed by the same `Model`, `Command`s and control channel as the dock.
//!
//! One file is one part, and each has one entry `show(ui, state, cx)`. What a part gets in `Cx`:
//! `m` the model; `l` the language (`l.t("English", "Polski")`); `focused` the tab that has the
//! keyboard; `pages` the tabs in the middle and the one in front; `shown` and `pages_shown` what
//! is on screen; `out`, `acts` and `projects`, through which it asks for things.
//!
//! How a part asks:
//! - select a record: `out.push(Command::Select(id))`; filters, revision and capture are commands too;
//! - open a record's tab: `acts.push(PanelAction::OpenRecord(id))`;
//! - open the relations of a record: `PanelAction::ShowRelations(id)`;
//! - show a place: `PanelAction::FocusTab(t)` with `Tab::Explorer` (the records tree), `Tab::Queue`,
//!   `Tab::History`, `Tab::Inspector` or `Tab::Evidence` (Details); `Tab::Relations` opens that tab;
//! - bring a tab forward or close it: `PanelAction::Activate(tab)`, `PanelAction::CloseTab(tab)`;
//! - also `CloseFocused`, `ResetLayout`, `Refresh`, `ToggleRegion`, as in the dock;
//! - open a project or the list of projects: set `projects.open` or `projects.add_project`.
//!
//! A part must not edit this file, `lib.rs` or another part, and keeps what it has to remember in
//! its own `State` (not saved across restarts). Its tests go in `ui/tests/repo_<name>.rs`, with the
//! helper `ui/tests/repo_support/mod.rs`.
mod details;
mod history;
mod keys;
mod open;
pub(crate) use open::{ask_projects, over_lab, over_lab_keys, projects_asked};
mod queue;
mod records;
mod relations;
mod search;
mod status;
mod tabs;

use super::{
    board::{region, BOTTOM_HEIGHT, CENTER_LEAST, LEFT_WIDTH, RIGHT_WIDTH},
    look::{activity_bar, title_bar, workbench},
    widgets::Lang,
    workbench_layout::{self, Counts, Layout, LayoutCommand, Panel, Place},
};
use crate::{
    explorer::ExplorerOut, icons::Icon, theme, Model, PanelAction, Phase, PulseApp, Region, Tab,
    TabId,
};
use eframe::egui::{self, Key, Modifiers, Ui};
use pulse::command::Command;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::time::Instant;

/// The tabs in the middle: record documents and the relations graph.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(super) struct Pages {
    pub open: Vec<TabId>,
    pub active: Option<TabId>,
}

impl Default for Pages {
    fn default() -> Self {
        let relations = TabId::from(Tab::Relations);
        Self {
            open: vec![relations.clone()],
            active: Some(relations),
        }
    }
}

impl Pages {
    fn records(&self) -> Vec<String> {
        self.open
            .iter()
            .filter_map(|tab| tab.record.clone())
            .collect()
    }

    fn has_relations(&self) -> bool {
        self.open.contains(&TabId::from(Tab::Relations))
    }

    /// A saved list may name a panel or one record twice.
    fn clean(&mut self) {
        let mut seen: Vec<TabId> = Vec::new();
        self.open.retain(|tab| {
            let page = tab.record.is_some() || tab.kind == Tab::Relations;
            let first = !seen.contains(tab);
            seen.push(tab.clone());
            page && first
        });
        if !self.active.as_ref().is_some_and(|t| self.open.contains(t)) {
            self.active = self.open.last().cloned();
        }
    }
}

/// What is kept in the state file, under `layout.repo_frame`.
#[derive(Deserialize, Serialize)]
struct Saved {
    layout: Layout,
    pages: Pages,
}

#[derive(Default)]
struct Parts {
    records: records::State,
    queue: queue::State,
    details: details::State,
    history: history::State,
    tabs: tabs::State,
    relations: relations::State,
    open: open::State,
    search: search::State,
    keys: keys::State,
    status: status::State,
}

/// What a part is given.
pub(super) struct Cx<'a> {
    pub m: &'a mut Model,
    pub l: Lang,
    pub focused: &'a TabId,
    pub pages: &'a Pages,
    pub out: &'a mut Vec<Command>,
    pub acts: &'a mut Vec<PanelAction>,
    pub projects: &'a mut ExplorerOut,
    /// The panels on screen, and whether the pages are (a narrow window may cover them).
    pub shown: &'a [Panel],
    pub pages_shown: bool,
}

/// The state of the repository face.
pub(crate) struct RepoFrame {
    pub(crate) on: bool,
    layout: Layout,
    /// The window is narrow: one place at a time.
    narrow: bool,
    /// In a narrow window, the place that stands instead of the pages. Not saved, so a wide
    /// window never inherits it.
    front: Option<Place>,
    pages: Pages,
    /// A saved value this build cannot read; written back as it was.
    unreadable: Option<Value>,
    /// The state file holds the key, so it is kept also while the face is off.
    had_key: bool,
    parts: Parts,
}

impl Default for RepoFrame {
    fn default() -> Self {
        Self {
            on: false,
            layout: Layout::repository(),
            narrow: false,
            front: None,
            pages: Pages::default(),
            unreadable: None,
            had_key: false,
            parts: Parts::default(),
        }
    }
}

impl RepoFrame {
    pub(crate) fn tabs(&self) -> &[TabId] {
        &self.pages.open
    }

    /// The page in front.
    pub(crate) fn front(&self) -> Option<&TabId> {
        self.pages.active.as_ref()
    }

    /// The `window` part of the control channel's `state`.
    pub(crate) fn control_window(&self, relations_of: Option<&str>, help: bool) -> Value {
        let place =
            |p: Place| serde_json::json!({"panel": self.layout.active(p), "open": self.shown(p)});
        let tab = |t: &TabId| match &t.record {
            Some(id) => serde_json::json!({"record": id}),
            None => serde_json::json!({"page": "relations"}),
        };
        serde_json::json!({
            "face": "repository",
            "narrow": self.narrow,
            "places": {
                "left": place(Place::Left),
                "bottom": place(Place::Bottom),
                "right": place(Place::Right),
            },
            "tabs": self.pages.open.iter().map(tab).collect::<Vec<_>>(),
            "active": self.pages.active.as_ref().map(tab),
            "relations_of": relations_of,
            "help": help,
        })
    }

    /// An old saved layout has record tabs and no frame of its own: they are opened once.
    pub(crate) fn adopt(&mut self, records: Vec<TabId>, active: Option<TabId>) {
        for tab in records {
            if !self.pages.open.contains(&tab) {
                self.pages.open.push(tab);
            }
        }
        if let Some(tab) = active.filter(|t| self.pages.open.contains(t)) {
            self.pages.active = Some(tab);
        }
    }

    pub(crate) fn restore(&mut self, saved: Option<&Value>, m: &Model) -> Result<(), String> {
        let Some(value) = saved else {
            return Ok(());
        };
        self.had_key = true;
        match serde_json::from_value::<Saved>(value.clone()) {
            Ok(Saved { layout, mut pages }) => {
                let foreign = [Place::Left, Place::Bottom, Place::Right]
                    .into_iter()
                    .any(|place| !Panel::of_repository().contains(&layout.active(place)));
                self.layout = if foreign {
                    Layout::repository()
                } else {
                    layout
                };
                pages.clean();
                self.pages = pages;
                Ok(())
            }
            Err(e) => {
                self.unreadable = Some(value.clone());
                let words = Lang(m.solution.prefs.pl).t(
                    "saved window state not used: new frame layout",
                    "nie użyto zapisanego stanu okna: układ nowej ramki",
                );
                Err(format!("{words}: {e}"))
            }
        }
    }

    pub(crate) fn saved_value(&self) -> Option<Value> {
        if let Some(value) = &self.unreadable {
            return Some(value.clone());
        }
        if !self.on && !self.had_key {
            return None;
        }
        serde_json::to_value(Saved {
            layout: self.layout.clone(),
            pages: self.pages.clone(),
        })
        .ok()
    }

    fn shown(&self, place: Place) -> bool {
        self.layout.visible(place) && (!self.narrow || self.front == Some(place))
    }

    fn reveal(&mut self, panel: Panel) {
        self.layout.apply(LayoutCommand::Show(panel));
        if self.narrow {
            self.front = Some(panel.place());
        }
    }

    /// In a narrow window, what covers the pages goes away.
    fn show_pages(&mut self) {
        self.front = None;
    }

    /// Ctrl+B, Ctrl+J, F4.
    fn toggle(&mut self, place: Place) {
        if !self.narrow {
            self.layout.apply(LayoutCommand::Toggle(place));
        } else if self.shown(place) {
            self.show_pages();
        } else {
            self.reveal(self.layout.active(place));
        }
    }
}

/// Words the old window says when a region is hidden or shown.
fn region_status(l: Lang, place: Place, shown: bool) -> Option<&'static str> {
    let (en, pl) = match (place, shown) {
        (Place::Left, true) => ("left region shown", "lewy obszar pokazany"),
        (Place::Left, false) => (
            "left region hidden (Ctrl+B shows it)",
            "lewy obszar ukryty (Ctrl+B go pokazuje)",
        ),
        (Place::Bottom, true) => ("bottom region shown", "dolny obszar pokazany"),
        (Place::Bottom, false) => (
            "bottom region hidden (Ctrl+J shows it)",
            "dolny obszar ukryty (Ctrl+J go pokazuje)",
        ),
        (Place::Right, _) => return None,
    };
    Some(l.t(en, pl))
}

/// What a tab is called: the record's id, or the panel's name.
fn tab_name(l: Lang, tab: &TabId) -> &str {
    if let Some(id) = &tab.record {
        return id;
    }
    match tab.kind {
        Tab::Relations => l.t("Relations", "Powiązania"),
        // The sources are a second stop of the keys inside Details.
        Tab::Evidence => l.t("Details · sources", "Szczegóły · źródła"),
        kind => panel_of(kind).title(l),
    }
}

/// The panel that stands for a tab of the dock. Relations is a page; its record is in Details.
fn panel_of(kind: Tab) -> Panel {
    match kind {
        Tab::Explorer => Panel::Records,
        Tab::Queue => Panel::Queue,
        Tab::History => Panel::History,
        Tab::Inspector | Tab::Evidence | Tab::Relations => Panel::Details,
    }
}

/// The body of a panel or a page: the old panels expect this margin and the usual spacing.
fn body(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    ui.spacing_mut().item_spacing = ui.ctx().global_style().spacing.item_spacing;
    egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, add);
}

/// The column of icons: the records tree, and at its foot the projects and the keys.
fn rail(ui: &mut Ui, frame: &mut RepoFrame, cx: &mut Cx<'_>) {
    let l = cx.l;
    activity_bar::show(
        ui,
        |ui| {
            let active = frame.shown(Place::Left);
            let item = activity_bar::Item {
                icon: Icon::File,
                label: Panel::Records.title(l),
                short: None,
                name: l.t("Records panel", "Panel Rekordy"),
                hint: l.t("Records (Ctrl+B)", "Rekordy (Ctrl+B)"),
                active,
                badge: None,
            };
            if activity_bar::item(ui, &item).clicked() {
                frame.toggle(Place::Left);
            }
        },
        |ui| {
            let projects = activity_bar::Item {
                icon: Icon::Projects,
                label: l.t("Projects", "Projekty"),
                short: None,
                name: l.t("Projects (Ctrl+O)", "Projekty (Ctrl+O)"),
                hint: l.t("Projects (Ctrl+O)", "Projekty (Ctrl+O)"),
                active: false,
                badge: None,
            };
            if activity_bar::item(ui, &projects).clicked() {
                cx.projects.add_project = true;
            }
            let keys = activity_bar::Item {
                icon: Icon::Help,
                label: l.t("Keys", "Klawisze"),
                short: None,
                name: l.t("All keys (F1)", "Wszystkie klawisze (F1)"),
                hint: l.t("All keys (F1)", "Wszystkie klawisze (F1)"),
                active: cx.m.help_open,
                badge: None,
            };
            if activity_bar::item(ui, &keys).clicked() {
                cx.m.help_open = !cx.m.help_open;
            }
        },
    );
}

/// The icons as one row, in a narrow window: a second press goes back to the pages.
fn narrow_rail(ui: &mut Ui, frame: &mut RepoFrame, cx: &mut Cx<'_>) {
    let l = cx.l;
    ui.spacing_mut().item_spacing.x = 2.;
    for &panel in Panel::of_repository() {
        let place = panel.place();
        let selected = frame.shown(place) && frame.layout.active(place) == panel;
        let icon = match panel {
            Panel::Queue => Icon::Queue,
            Panel::History => Icon::History,
            Panel::Details => Icon::Inspector,
            _ => Icon::File,
        };
        let title = panel.title(l);
        let name = if l.0 {
            format!("Panel {title}")
        } else {
            format!("{title} panel")
        };
        if title_bar::tool(ui, icon, &name, selected)
            .on_hover_text(title)
            .clicked()
        {
            if selected {
                frame.show_pages();
            } else {
                frame.reveal(panel);
            }
        }
    }
    let projects = l.t("Projects (Ctrl+O)", "Projekty (Ctrl+O)");
    if title_bar::tool(ui, Icon::Projects, projects, false)
        .on_hover_text(projects)
        .clicked()
    {
        cx.projects.add_project = true;
    }
    let keys = l.t("All keys (F1)", "Wszystkie klawisze (F1)");
    if title_bar::tool(ui, Icon::Help, keys, cx.m.help_open)
        .on_hover_text(keys)
        .clicked()
    {
        cx.m.help_open = !cx.m.help_open;
    }
}

impl PulseApp {
    /// One frame of the repository face, after the keys of the window were read.
    pub(crate) fn draw_repo(&mut self, ui: &mut Ui, t0: Instant, mut out: Vec<Command>) {
        let ctx = ui.ctx().clone();
        let narrow = ctx.content_rect().width() < workbench_layout::NARROW;
        self.repo_frame.narrow = narrow;
        if !narrow {
            self.repo_frame.front = None;
        }
        self.apply_requests(Phase::FrameStart, narrow);
        // The search lists records from the outline, also with the tree hidden.
        self.model.want_outline =
            self.repo_frame.layout.visible(Place::Left) || self.model.search_open;
        self.model.want_graph = self.repo_frame.pages.has_relations();
        self.model.want_records = self.repo_frame.pages.records();
        self.model.refresh();
        self.check_head_when_due(&ctx);
        if self.model.session.is_some()
            && !self.model.open_dialog
            && !self.model.search_open
            && !ctx.text_edit_focused()
            && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F4))
        {
            self.repo_frame.toggle(Place::Right);
            ctx.request_repaint();
        }

        // The parts are kept aside while they draw, so the frame's places stay free to change.
        let mut parts = std::mem::take(&mut self.repo_frame.parts);
        let pages = self.repo_frame.pages.clone();
        let focused = self.last_dock_focus.clone();
        let l = Lang(self.model.solution.prefs.pl);
        let mut acts: Vec<PanelAction> = Vec::new();
        let mut projects = ExplorerOut::default();
        let mut pressed: Option<TabId> = None;
        let shown: Vec<Panel> = [Place::Left, Place::Right, Place::Bottom]
            .into_iter()
            .filter(|place| self.repo_frame.shown(*place))
            .map(|place| self.repo_frame.layout.active(place))
            .collect();
        // A panel hidden from its own head leaves `front` set with the pages back on screen.
        let pages_shown = !(narrow
            && self
                .repo_frame
                .front
                .is_some_and(|place| self.repo_frame.shown(place)));
        let mut cx = Cx {
            m: &mut self.model,
            l,
            focused: &focused,
            pages: &pages,
            out: &mut out,
            acts: &mut acts,
            projects: &mut projects,
            shown: &shown,
            pages_shown,
        };
        if cx.m.session.is_none() {
            // No repository: the start card is the whole window.
            // A search asked for here must not open over the next repository.
            cx.m.focus_filter = false;
            cx.m.search_open = false;
            status::show(ui, &mut parts.status, &mut cx);
            open::show(ui, &mut parts.open, &mut cx);
            keys::show(ui, &mut parts.keys, &mut cx);
            crate::devtool::show(&ctx, &mut cx.m.devtool);
            self.repo_frame.parts = parts;
            self.finish_frame(&ctx, t0, Vec::new());
            return;
        }
        search::show(ui, &mut parts.search, &mut cx);
        if cx.m.solution.active {
            self.repo_frame.parts = parts;
            self.finish_frame(&ctx, t0, Vec::new());
            ctx.request_repaint();
            return;
        }
        status::show(ui, &mut parts.status, &mut cx);
        let queue_rows = match &cx.m.base {
            Some((_, Ok(q))) => q.rows.len(),
            _ => 0,
        };
        let counts = Counts {
            queue: queue_rows,
            ..Default::default()
        };
        let frame = &mut self.repo_frame;
        let before = (frame.layout.clone(), frame.front);
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(theme::CHROME()))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                let area = ui.available_rect_before_wrap();
                let size = area.size();
                let enlarged = frame.layout.enlarged();
                let width = |place: Place, usual: f32| {
                    frame.shown(place).then(|| {
                        if enlarged == Some(place) {
                            size.x * 0.40
                        } else {
                            usual
                        }
                    })
                };
                let bottom = frame.shown(Place::Bottom).then(|| {
                    if enlarged == Some(Place::Bottom) {
                        size.y * 0.57
                    } else {
                        BOTTOM_HEIGHT.min(size.y * 0.4)
                    }
                });
                let places = workbench::frame(
                    area,
                    &workbench::Open {
                        narrow,
                        status: 0.0,
                        left: width(Place::Left, LEFT_WIDTH),
                        right: width(Place::Right, RIGHT_WIDTH),
                        bottom,
                        // In a narrow window the bottom place takes the page whenever shown.
                        bottom_large: narrow || enlarged == Some(Place::Bottom),
                        center_least: CENTER_LEAST,
                    },
                );
                workbench::paint(ui.painter(), &places);

                if narrow {
                    let mut row = region(ui, "repo-rail", places.rail, egui::Vec2::ZERO);
                    row.horizontal(|ui| narrow_rail(ui, frame, &mut cx));
                } else {
                    let mut column = region(ui, "repo-rail", places.rail, egui::Vec2::ZERO);
                    egui::ScrollArea::vertical()
                        .id_salt("repo-activity-rail")
                        .show(&mut column, |ui| rail(ui, frame, &mut cx));
                }
                // A click inside a place gives it the keyboard, as a click in the dock did.
                let clicked = ui.input(|i| i.pointer.any_click());
                let mut note = |ui: &Ui, rect: egui::Rect, tab: TabId| {
                    if clicked && ui.rect_contains_pointer(rect) {
                        pressed = Some(tab);
                    }
                };
                if let Some(rect) = places.left {
                    let mut side = region(ui, "repo-left", rect, egui::Vec2::ZERO);
                    workbench_layout::panel_controls(
                        &mut side,
                        l,
                        &mut frame.layout,
                        Place::Left,
                        Panel::of_repository(),
                        &counts,
                        |_| {},
                    );
                    records::show(&mut side, &mut parts.records, &mut cx);
                    note(ui, rect, Tab::Explorer.into());
                }
                if let Some(rect) = places.center {
                    let mut main = region(ui, "repo-page", rect, egui::Vec2::ZERO);
                    let relations_state = &mut parts.relations;
                    tabs::show(&mut main, &mut parts.tabs, &mut cx, &mut |ui, cx| {
                        relations::show(ui, relations_state, cx)
                    });
                    if let Some(tab) = &pages.active {
                        note(ui, rect, tab.clone());
                    }
                }
                if let Some(rect) = places.right {
                    let mut side = region(ui, "repo-right", rect, egui::Vec2::ZERO);
                    workbench_layout::panel_controls(
                        &mut side,
                        l,
                        &mut frame.layout,
                        Place::Right,
                        Panel::of_repository(),
                        &counts,
                        |_| {},
                    );
                    note(ui, rect, Tab::Inspector.into());
                    details::show(&mut side, &mut parts.details, &mut cx);
                }
                if let Some(rect) = places.bottom {
                    let mut low = region(ui, "repo-bottom", rect, egui::Vec2::ZERO);
                    workbench_layout::panel_controls(
                        &mut low,
                        l,
                        &mut frame.layout,
                        Place::Bottom,
                        Panel::of_repository(),
                        &counts,
                        |_| {},
                    );
                    let history = frame.layout.active(Place::Bottom) == Panel::History;
                    body(&mut low, |ui| {
                        if history {
                            history::show(ui, &mut parts.history, &mut cx)
                        } else {
                            queue::show(ui, &mut parts.queue, &mut cx)
                        }
                    });
                    let tab = if history { Tab::History } else { Tab::Queue };
                    note(ui, rect, tab.into());
                }
            });
        open::show(ui, &mut parts.open, &mut cx);
        keys::show(ui, &mut parts.keys, &mut cx);
        crate::devtool::show(&ctx, &mut cx.m.devtool);

        self.repo_frame.parts = parts;
        if (self.repo_frame.layout.clone(), self.repo_frame.front) != before {
            ctx.request_repaint();
        }
        if let Some(tab) = pressed {
            self.repo_set_focus(&tab);
        }
        if !acts.is_empty() {
            self.apply_actions(acts, narrow);
            ctx.request_repaint();
        }
        if projects.add_project {
            self.model.open_dialog = true;
            self.model.focus_open = true;
            self.model.rescan_projects();
            ctx.request_repaint();
        }
        if self.apply_requests(Phase::AfterDock, narrow) {
            ctx.request_repaint();
        }
        if let Some(path) = projects.open {
            let text = path.display().to_string();
            self.model.open_text = text.clone();
            self.model.open_repo(&text);
        }
        self.apply_requests(Phase::FrameEnd, narrow);
        // Last, so that a tab opened or closed in this frame counts for a waiting `state` request.
        self.model.want_records = self.repo_frame.pages.records();
        self.finish_frame(&ctx, t0, out);
    }

    /// What the dock does for an action, done with the places and tabs of this face. False leaves
    /// the action to the shell (it only changes the model).
    pub(crate) fn repo_apply(&mut self, action: &PanelAction) -> bool {
        match action {
            PanelAction::FocusTab(Tab::Relations) => {
                self.model.graph_target = None;
                self.model.graph_return = None;
                self.repo_open_page(Tab::Relations.into());
            }
            PanelAction::FocusTab(tab) => self.repo_focus(&TabId::from(*tab)),
            PanelAction::OpenRecord(id) => self.repo_open(id),
            PanelAction::FocusRecord(id) => {
                self.model.graph_target = None;
                self.model.graph_return = None;
                self.repo_open(id);
            }
            PanelAction::ShowRelations(id) => {
                self.model.graph_target = Some(id.clone());
                self.model.graph_return = Some(id.clone());
                self.repo_open_page(Tab::Relations.into());
            }
            PanelAction::ToggleRegion(region) => {
                let place = match region {
                    Region::Left => Place::Left,
                    Region::Bottom => Place::Bottom,
                };
                self.repo_frame.toggle(place);
                let l = Lang(self.model.solution.prefs.pl);
                if let Some(words) = region_status(l, place, self.repo_frame.shown(place)) {
                    self.model.status = words.into();
                    self.model.status_is_error = false;
                }
            }
            PanelAction::CloseFocused => self.repo_close_focused(),
            PanelAction::ResetLayout => {
                self.model.graph_target = None;
                self.model.graph_return = None;
                self.repo_frame.layout = Layout::repository();
                self.repo_frame.front = None;
                self.repo_frame.pages = Pages::default();
                self.repo_set_focus(&Tab::Queue.into());
            }
            PanelAction::Activate(tab) => self.repo_focus(tab),
            PanelAction::CloseTab(tab) => self.repo_close(tab),
            PanelAction::SetHops(_)
            | PanelAction::SetZoom(_)
            | PanelAction::SelectionScrolled
            | PanelAction::EvidenceScrolled
            | PanelAction::Refresh => return false,
        }
        true
    }

    /// Gives a tab the keyboard without moving anything.
    fn repo_set_focus(&mut self, tab: &TabId) {
        if tab.record.is_some() || tab.kind == Tab::Relations {
            if !self.repo_frame.pages.open.contains(tab) {
                return;
            }
            self.repo_frame.pages.active = Some(tab.clone());
        }
        self.model.focus = tab.kind;
        self.last_dock_focus = tab.clone();
    }

    /// Shows the place or the page of a tab and gives it the keyboard.
    pub(crate) fn repo_focus(&mut self, tab: &TabId) {
        if tab.record.is_some() || tab.kind == Tab::Relations {
            if !self.repo_frame.pages.open.contains(tab) {
                return;
            }
            self.repo_frame.show_pages();
        } else {
            self.repo_frame.reveal(panel_of(tab.kind));
        }
        self.repo_set_focus(tab);
    }

    fn repo_open_page(&mut self, tab: TabId) {
        if !self.repo_frame.pages.open.contains(&tab) {
            self.repo_frame.pages.open.push(tab.clone());
        }
        self.repo_focus(&tab);
    }

    pub(crate) fn repo_open(&mut self, id: &str) {
        self.repo_open_page(TabId::record(id));
    }

    fn repo_close(&mut self, tab: &TabId) {
        let Some(at) = self.repo_frame.pages.open.iter().position(|t| t == tab) else {
            return;
        };
        if tab.record.is_some() {
            if self.model.graph_return == tab.record {
                self.model.graph_return = None;
            }
            if self.model.graph_target == tab.record {
                self.model.graph_target = None;
            }
        }
        let had_keys = self.last_dock_focus == *tab;
        let pages = &mut self.repo_frame.pages;
        pages.open.remove(at);
        let was_front = pages.active.as_ref() == Some(tab);
        if was_front {
            pages.active = pages.open.get(at.saturating_sub(1)).cloned();
        }
        // Closing what was being read goes back to the queue.
        if was_front || had_keys {
            self.repo_focus(&Tab::Queue.into());
        }
    }

    fn repo_close_focused(&mut self) {
        let tab = if self.last_dock_focus.kind == self.model.focus {
            self.last_dock_focus.clone()
        } else {
            TabId::from(self.model.focus)
        };
        let l = Lang(self.model.solution.prefs.pl);
        if tab.record.is_none() && tab.kind == Tab::Queue {
            let words = l.t("The Queue cannot be closed", "Kolejki nie można zamknąć");
            self.model.set_error(words.into());
            return;
        }
        if self.repo_frame.pages.open.contains(&tab) {
            self.repo_close(&tab);
        } else {
            let place = match tab.kind {
                Tab::Explorer => Some(Place::Left),
                Tab::Inspector | Tab::Evidence if tab.record.is_none() => Some(Place::Right),
                Tab::History => Some(Place::Bottom),
                _ => None,
            };
            let Some(place) = place.filter(|p| self.repo_frame.shown(*p)) else {
                let words = l.t("is not open", "nie jest otwarte");
                self.model
                    .set_error(format!("{} {words}", tab_name(l, &tab)));
                return;
            };
            // History shares its place with the Queue, which stays.
            if tab.kind == Tab::History {
                self.repo_frame.reveal(Panel::Queue);
            } else {
                self.repo_frame.toggle(place);
            }
            self.repo_set_focus(&Tab::Queue.into());
        }
        let words = l.t("closed", "zamknięto");
        self.model.status = format!("{words} {}", tab_name(l, &tab));
        self.model.status_is_error = false;
    }
}
