//! The dock: tabs, regions, layouts and the viewer that draws each tab.
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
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

    /// The tab's icon.
    pub(crate) fn icon(self) -> crate::icons::Icon {
        crate::icons::for_tab(self.title())
    }
}

/// What the dock holds: a panel (`record: None`) or a record tab, the Inspector of one record
/// that stays open whatever the selection is (docs/SHELL.md S4). It is saved as the plain panel
/// name ("Queue") for a panel, as `{"kind": .., "record": ..}` for a record tab, and a layout
/// that holds only the plain names still loads.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "TabRepr", into = "TabRepr")]
pub struct TabId {
    pub kind: Tab,
    pub record: Option<String>,
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
enum TabRepr {
    Plain(Tab),
    Record { kind: Tab, record: String },
}

impl TryFrom<TabRepr> for TabId {
    type Error = String;

    /// A record tab is an Inspector with an id; any other layout is refused (the window then
    /// starts with the default one and says so).
    fn try_from(r: TabRepr) -> Result<Self, String> {
        match r {
            TabRepr::Plain(kind) => Ok(TabId { kind, record: None }),
            TabRepr::Record { kind, record } => {
                if kind != Tab::Inspector {
                    return Err(format!("a record tab must be an Inspector, not {kind:?}"));
                }
                if record.trim().is_empty() {
                    return Err("a record tab needs a record id".to_string());
                }
                Ok(TabId {
                    kind,
                    record: Some(record),
                })
            }
        }
    }
}

impl From<TabId> for TabRepr {
    fn from(t: TabId) -> Self {
        match t.record {
            None => TabRepr::Plain(t.kind),
            Some(record) => TabRepr::Record {
                kind: t.kind,
                record,
            },
        }
    }
}

impl From<Tab> for TabId {
    fn from(kind: Tab) -> Self {
        TabId { kind, record: None }
    }
}

impl TabId {
    /// The record tab of `id`.
    pub fn record(id: &str) -> Self {
        TabId {
            kind: Tab::Inspector,
            record: Some(id.to_string()),
        }
    }

    /// The tab's title: the panel's name, or the record's id.
    pub fn title(&self) -> &str {
        self.record.as_deref().unwrap_or_else(|| self.kind.title())
    }
}

/// Keeps the first tab of each record: a saved layout may name one record twice.
pub(crate) fn drop_duplicate_records(dock: &mut DockState<TabId>) {
    let mut seen: Vec<String> = Vec::new();
    let mut dup: Vec<TabId> = Vec::new();
    for (_, t) in dock.iter_all_tabs() {
        if let Some(r) = &t.record {
            if seen.contains(r) {
                dup.push(t.clone());
            } else {
                seen.push(r.clone());
            }
        }
    }
    // `dup` holds one entry per extra copy; each removal takes the last copy found.
    for t in dup {
        let last = dock
            .iter_all_tabs()
            .filter(|(_, x)| **x == t)
            .map(|(p, _)| p)
            .last();
        if let Some(p) = last {
            dock.remove_tab(p);
        }
    }
}

/// Finds panels by kind in a dock of `TabId`s (a record tab is not the panel of its kind).
pub trait DockExt {
    fn find_kind(&self, kind: Tab) -> Option<egui_dock::TabPath>;
    /// The tab of record `id`, if open.
    fn find_record(&self, id: &str) -> Option<egui_dock::TabPath>;
}

impl DockExt for DockState<TabId> {
    fn find_kind(&self, kind: Tab) -> Option<egui_dock::TabPath> {
        self.find_tab(&TabId::from(kind))
    }

    fn find_record(&self, id: &str) -> Option<egui_dock::TabPath> {
        self.find_tab(&TabId::record(id))
    }
}

/// What a panel asks for while it draws from `&Model`: the shell applies these after the dock
/// is drawn (no interior mutability in the model).
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum PanelAction {
    /// Bring a panel's tab forward (the Inspector's Relations button, its History link).
    FocusTab(Tab),
    /// The Relations tab's hop count (1 or 2).
    SetHops(usize),
    /// The Relations tab's zoom; `None` fits the graph to the canvas.
    SetZoom(Option<f32>),
    /// The Queue scrolled the selected row into view; the one-shot request is spent.
    SelectionScrolled,
    /// The Evidence panel scrolled its highlighted card into view.
    EvidenceScrolled,
    /// Give record `id` a tab of its own, or focus the one it has. The one route to a record tab:
    /// a double click in the Explorer and Shift+Enter in the Ctrl+K list both come here.
    OpenRecord(String),
    /// Show relations for a particular document, independent of list selection.
    ShowRelations(String),
    /// Return from a document's relations to its record tab.
    FocusRecord(String),
    /// Hide or show a region (Ctrl+B, Ctrl+J, the rail).
    ToggleRegion(Region),
    /// Close the focused tab (Ctrl+W).
    CloseFocused,
    /// F5: read HEAD again and drop the cached answers.
    Refresh,
    /// Back to the default layout.
    ResetLayout,
    /// Bring this very tab forward.
    Activate(TabId),
    /// Close this very tab.
    CloseTab(TabId),
}

/// The point of the frame at which a queued request is applied (`PulseApp::apply_requests`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Phase {
    /// Before the views are refreshed, so the new HEAD is asked for in the same frame.
    FrameStart,
    /// After the dock is drawn and the panels' own actions are applied.
    AfterDock,
    /// After the dialogs, once the keyboard focus has been synced from the dock.
    FrameEnd,
    /// After the frame's commands have run.
    Finish,
}

impl PanelAction {
    fn phase(&self) -> Phase {
        match self {
            PanelAction::Refresh => Phase::FrameStart,
            PanelAction::CloseFocused => Phase::FrameEnd,
            PanelAction::ResetLayout => Phase::Finish,
            _ => Phase::AfterDock,
        }
    }
}

/// The two regions that hide and come back (docs/SHELL.md S2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Region {
    Left,
    Bottom,
}

pub(crate) const PANEL_ORDER: [Tab; 4] = [Tab::Queue, Tab::Inspector, Tab::Evidence, Tab::History];

/// The layout value in the state file: the dock plus the recent repositories.
pub fn encode_layout<T: serde::Serialize>(dock: &T, recent: &[PathBuf]) -> Result<Value, String> {
    let mut d = serde_json::to_value(dock).map_err(|e| e.to_string())?;
    finite_rects(&mut d);
    let recent: Vec<String> = recent.iter().map(|p| p.display().to_string()).collect();
    Ok(serde_json::json!({"dock": d, "recent": recent}))
}

pub(crate) fn split_layout(layout: &Value) -> (Value, Vec<PathBuf>) {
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
pub(crate) fn finite_rects(v: &mut Value) {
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

pub(crate) fn narrow_dock() -> DockState<TabId> {
    let mut dock = DockState::new(vec![Tab::Queue.into(), Tab::Relations.into()]);
    dock.main_surface_mut().split_below(
        NodeIndex::root(),
        0.60,
        vec![
            Tab::Inspector.into(),
            Tab::Evidence.into(),
            Tab::History.into(),
        ],
    );
    dock
}

/// Puts hidden tabs back as the left split of the upper part (or of everything) or the bottom split.
pub(crate) fn put_back(dock: &mut DockState<TabId>, region: Region, tabs: Vec<TabId>) {
    // The bottom region sits under the Queue's leaf, as in the default layout.
    let centre = dock.find_kind(Tab::Queue).map(|p| p.node);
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
pub(crate) fn clamp_sidebar(dock: &mut DockState<TabId>) {
    let Some(path) = dock.find_kind(Tab::Explorer) else {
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
pub(crate) fn clamp_inspector(dock: &mut DockState<TabId>) {
    let Some(path) = dock.find_kind(Tab::Inspector) else {
        return;
    };
    let evidence = dock.find_kind(Tab::Evidence).map(|p| p.node);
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
pub(crate) fn default_dock() -> DockState<TabId> {
    let mut dock = DockState::new(vec![Tab::Queue.into(), Tab::Relations.into()]);
    let s = dock.main_surface_mut();
    // egui_dock returns [old, new]; `fraction` is the share of the left (or top) child, which for
    // split_left is the new node (checked on the snapshot, whatever the doc comment says).
    // The side columns take the full height and the timeline sits under the centre only, as in
    // the prototype.
    let [rest, _left] = s.split_left(NodeIndex::root(), 0.17, vec![Tab::Explorer.into()]);
    let [centre, right] = s.split_right(rest, 0.6, vec![Tab::Inspector.into()]);
    s.split_below(centre, 0.8, vec![Tab::History.into()]);
    s.split_below(right, 0.70, vec![Tab::Evidence.into()]);
    dock
}

pub(crate) struct Viewer<'a> {
    pub(crate) model: &'a Model,
    pub(crate) out: &'a mut Vec<Command>,
    /// What the panels ask of the shell; applied by `PulseApp::apply_actions`.
    pub(crate) acts: &'a mut Vec<PanelAction>,
    /// Record tabs closed with their own button this frame; the other dock drops them too.
    pub(crate) closed: &'a mut Vec<TabId>,
    /// A project the Explorer asked to open; opened after the dock is drawn.
    pub(crate) explorer: &'a mut explorer::ExplorerOut,
    /// The tab buttons drawn this frame, for `widgets::paint_tab` after the dock.
    pub(crate) tabs: std::cell::RefCell<Vec<(TabId, egui::Response)>>,
}

impl Viewer<'_> {
    /// The Queue's badge: the rows of the unfiltered queue, once known.
    pub(crate) fn badge(&self, tab: &TabId) -> Option<usize> {
        match &self.model.base {
            Some((_, Ok(q))) if *tab == TabId::from(Tab::Queue) => Some(q.rows.len()),
            _ => None,
        }
    }

    /// The tab's icon: the panel's, or the kind icon of the record once its kind is known.
    pub(crate) fn icon(&self, tab: &TabId) -> crate::icons::Icon {
        match &tab.record {
            Some(id) => self
                .model
                .record_kind(id)
                .map_or(crate::icons::Icon::Inspector, |k| widgets::kind_icon(&k)),
            None => tab.kind.icon(),
        }
    }
}

impl TabViewer for Viewer<'_> {
    type Tab = TabId;

    fn title(&mut self, tab: &mut TabId) -> egui::WidgetText {
        widgets::tab_title(tab.title(), tab.record.is_some(), self.badge(tab))
    }

    fn on_tab_button(&mut self, tab: &mut TabId, response: &egui::Response) {
        self.tabs.borrow_mut().push((tab.clone(), response.clone()));
    }

    fn id(&mut self, tab: &mut TabId) -> egui::Id {
        egui::Id::unique(("pulse-tab", tab.kind.title(), tab.record.clone()))
    }

    fn on_close(&mut self, tab: &mut TabId) -> egui_dock::tab_viewer::OnCloseResponse {
        if tab.record.is_some() {
            self.closed.push(tab.clone());
        }
        egui_dock::tab_viewer::OnCloseResponse::Close
    }

    /// The Queue is the only route to pending questions; it has no close button at all (X7).
    fn is_closeable(&self, tab: &TabId) -> bool {
        tab.kind != Tab::Queue
    }

    fn ui(&mut self, ui: &mut egui::Ui, tab: &mut TabId) {
        // Keyboard focus shows on the tab (the accent title, theme::dock_style), not as an
        // outline round the panel.
        // Every docked panel on PANEL, the colour of its active tab, so a tab and its panel read as
        // one piece; the chrome round them is CHROME (docs/THEME.md, look round 3). The graph
        // paints its own CHROME canvas inside the Relations panel.
        let fill = theme::PANEL();
        ui.painter()
            .rect_filled(ui.max_rect(), egui::CornerRadius::ZERO, fill);
        let frame = egui::Frame::new()
            .fill(fill)
            .inner_margin(egui::Margin::symmetric(12, 10));
        frame.show(ui, |ui| match (tab.kind, &tab.record) {
            (Tab::Inspector, Some(id)) => {
                panels::record_inspector(ui, self.model, id, self.out, self.acts)
            }
            (Tab::Explorer, _) => {
                panels::explorer(ui, self.model, self.explorer, self.out, self.acts)
            }
            (Tab::Queue, _) => panels::queue(ui, self.model, self.out, self.acts),
            (Tab::Inspector, _) => panels::inspector(ui, self.model, self.out, self.acts),
            (Tab::Evidence, _) => panels::evidence(ui, self.model, self.out, self.acts),
            (Tab::History, _) => panels::history(ui, self.model),
            (Tab::Relations, _) => graph::relations(ui, self.model, self.out, self.acts),
        });
    }
}

impl PulseApp {
    /// Hides a region (the leaf holding Explorer for the left, History for the bottom) and keeps
    /// its tabs; the next call puts them back as the left or bottom split of the main surface.
    pub fn toggle(&mut self, region: Region) {
        // In the narrow layout Ctrl+B reveals Explorer as a bottom tab; the full-width layout
        // keeps its independent left-region behavior.
        if self.narrow_last {
            if region == Region::Left {
                let tab = TabId::from(Tab::Explorer);
                if let Some(path) = self.dock_narrow.find_tab(&tab) {
                    self.dock_narrow.remove_tab(path);
                    if self.last_dock_focus == tab {
                        self.focus_id(&TabId::from(Tab::Queue));
                    }
                    self.model.status = "Explorer hidden".into();
                } else if let Some(host) = self
                    .dock_narrow
                    .find_kind(Tab::Inspector)
                    .or_else(|| self.dock_narrow.find_kind(Tab::Queue))
                {
                    self.dock_narrow[host.surface][host.node].append_tab(tab.clone());
                    self.focus_id(&tab);
                    self.model.status = "Explorer shown".into();
                }
            } else {
                self.model.status = "widen the window to hide or show the bottom region".into();
            }
            return;
        }
        let (anchor, slot) = match region {
            Region::Left => (Tab::Explorer, &mut self.hidden_left),
            Region::Bottom => (Tab::History, &mut self.hidden_bottom),
        };
        let anchor_tab = TabId::from(anchor);
        if let Some(tabs) = slot.take() {
            let tabs: Vec<TabId> = tabs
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
        let Some(path) = self.dock.find_tab(&anchor_tab) else {
            // A closed Explorer or History (or a layout saved before S2) comes back with the same
            // key (REVIEW-SHELL2 SH2-2).
            put_back(&mut self.dock, region, vec![anchor_tab]);
            self.model.status = format!("{} shown", anchor.title());
            return;
        };
        let tabs: Vec<TabId> = match &self.dock[path.surface][path.node] {
            egui_dock::Node::Leaf(leaf) => leaf.tabs().to_vec(),
            _ => vec![anchor_tab],
        };
        // The Queue stays: a region that holds it is never hidden.
        if tabs.contains(&TabId::from(Tab::Queue)) {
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

    /// Applies what the panels asked for in this frame.
    pub(crate) fn apply_actions(&mut self, acts: Vec<PanelAction>, narrow: bool) {
        for a in acts {
            self.apply_action(a, narrow);
        }
    }

    /// Applies the requests queued in the model (`Model::request`) that belong to `phase`, in the
    /// order they were made; the others stay queued for their own point of the frame. Says whether
    /// any was applied.
    pub(crate) fn apply_requests(&mut self, phase: Phase, narrow: bool) -> bool {
        let (now, later): (Vec<_>, Vec<_>) = std::mem::take(&mut self.model.requests)
            .into_iter()
            .partition(|a| a.phase() == phase);
        self.model.requests = later;
        let any = !now.is_empty();
        for a in now {
            self.apply_action(a, narrow);
        }
        any
    }

    /// The one place an action takes effect, whether a panel returned it or code holding
    /// `&mut Model` queued it.
    fn apply_action(&mut self, a: PanelAction, narrow: bool) {
        if self.repo_frame.on && self.repo_apply(&a) {
            return;
        }
        match a {
            PanelAction::FocusTab(t) => {
                if t == Tab::Relations {
                    self.model.graph_target = None;
                    self.model.graph_return = None;
                }
                self.reveal_tab(t, narrow);
                self.focus_tab(t);
            }
            PanelAction::SetHops(h) => self.model.graph_hops = h,
            PanelAction::SetZoom(z) => self.model.graph_zoom = z,
            PanelAction::SelectionScrolled => self.model.scroll_to_selected = false,
            PanelAction::EvidenceScrolled => self.model.ev_scroll = false,
            PanelAction::OpenRecord(id) => self.open_record_tab(&id),
            PanelAction::ShowRelations(id) => {
                self.model.graph_target = Some(id);
                self.model.graph_return = self.model.graph_target.clone();
                self.reveal_tab(Tab::Relations, narrow);
                self.focus_tab(Tab::Relations);
            }
            PanelAction::FocusRecord(id) => {
                self.model.graph_target = None;
                self.model.graph_return = None;
                self.open_record_tab(&id);
            }
            PanelAction::ToggleRegion(r) => self.toggle(r),
            PanelAction::CloseFocused => self.close_focused_tab(narrow),
            PanelAction::Refresh => self.model.refresh_head(),
            PanelAction::Activate(t) => self.focus_id(&t),
            PanelAction::CloseTab(t) => self.close_record_tab(&t),
            PanelAction::ResetLayout => {
                self.model.graph_target = None;
                self.model.graph_return = None;
                self.dock = default_dock();
                self.dock_narrow = narrow_dock();
            }
        }
    }

    pub(crate) fn dock_mut(&mut self, narrow: bool) -> &mut DockState<TabId> {
        if narrow {
            &mut self.dock_narrow
        } else {
            &mut self.dock
        }
    }

    /// Removes a record tab from both docks (a tab closed in one must not come back when the
    /// window is resized) and forgets it as the focused tab.
    pub(crate) fn close_record_tab(&mut self, tab: &TabId) {
        if self.model.graph_return.as_deref() == tab.record.as_deref() {
            self.model.graph_return = None;
        }
        if self.model.graph_target.as_deref() == tab.record.as_deref() {
            self.model.graph_target = None;
        }
        for dock in [&mut self.dock, &mut self.dock_narrow] {
            while let Some(path) = dock.find_tab(tab) {
                dock.remove_tab(path);
            }
        }
        if self.last_dock_focus == *tab {
            self.last_dock_focus = Tab::Queue.into();
            self.model.focus = Tab::Queue;
        }
    }

    /// A click on a tab or inside a leaf makes that panel the keyboard focus.
    pub(crate) fn sync_focus_from_dock(&mut self, narrow: bool) {
        // A focused record tab that is gone (closed with its own button): the Queue has the focus.
        let gone = {
            let tab = self.last_dock_focus.clone();
            tab.record.is_some() && self.dock_mut(narrow).find_tab(&tab).is_none()
        };
        if gone {
            self.last_dock_focus = Tab::Queue.into();
            self.model.focus = Tab::Queue;
        }
        let found = self
            .dock_mut(narrow)
            .find_active_focused()
            .map(|(_, t)| t.clone());
        if let Some(t) = found {
            if t != self.last_dock_focus {
                self.model.focus = t.kind;
                self.last_dock_focus = t;
            }
        }
    }

    /// Puts a tab that is hidden or closed back into the drawn dock: a hidden region is shown
    /// again, a closed History comes back at the bottom, any other closed tab beside the Queue.
    pub(crate) fn reveal_tab(&mut self, t: Tab, narrow: bool) {
        let t = TabId::from(t);
        if narrow && self.dock_narrow.find_tab(&t).is_none() {
            if let Some(q) = self.dock_narrow.find_kind(Tab::Queue) {
                self.dock_narrow.main_surface_mut()[q.node].append_tab(t.clone());
            }
        }
        let has = |slot: &Option<Vec<TabId>>| slot.as_ref().is_some_and(|v| v.contains(&t));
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
            None if t.kind == Tab::History => put_back(&mut self.dock, Region::Bottom, vec![t]),
            None => {
                if let Some(q) = self.dock.find_kind(Tab::Queue) {
                    self.dock.main_surface_mut()[q.node].append_tab(t);
                }
            }
        }
    }

    /// Gives keyboard focus to a panel and shows its tab.
    pub fn focus_tab(&mut self, tab: Tab) {
        self.focus_id(&TabId::from(tab));
    }

    /// `focus_tab` for any tab, a record tab included.
    pub(crate) fn focus_id(&mut self, tab: &TabId) {
        if self.repo_frame.on {
            self.repo_focus(tab);
            return;
        }
        self.model.focus = tab.kind;
        self.last_dock_focus = tab.clone();
        for dock in [&mut self.dock, &mut self.dock_narrow] {
            if let Some(path) = dock.find_tab(tab) {
                let _ = dock.set_active_tab(path);
                dock.set_focused_node_and_surface(path.node_path());
            }
        }
    }

    /// Opens record `id` in the center beside Queue (or Relations / Inspector in a custom
    /// layout), in both docks. Existing saved positions are retained and focused in place.
    pub fn open_record_tab(&mut self, id: &str) {
        if self.repo_frame.on {
            self.repo_open(id);
            return;
        }
        let tab = TabId::record(id);
        for dock in [&mut self.dock, &mut self.dock_narrow] {
            if dock.find_tab(&tab).is_some() {
                continue;
            }
            let host = dock
                .find_kind(Tab::Queue)
                .or_else(|| dock.find_kind(Tab::Relations))
                .or_else(|| dock.find_kind(Tab::Inspector));
            if let Some(h) = host {
                dock[h.surface][h.node].append_tab(tab.clone());
            }
        }
        self.focus_id(&tab);
    }

    /// Rebuilds the non-persisted narrow dock's record tabs from the restored wide layout.
    /// The wide layout remains the source of truth for saved placement and custom surfaces.
    pub(crate) fn sync_narrow_record_tabs(&mut self) {
        let records: Vec<TabId> = self
            .dock
            .iter_all_tabs()
            .filter_map(|(_, tab)| tab.record.as_ref().map(|_| tab.clone()))
            .collect();
        for tab in records {
            if self.dock_narrow.find_tab(&tab).is_some() {
                continue;
            }
            let host = self
                .dock_narrow
                .find_kind(Tab::Queue)
                .or_else(|| self.dock_narrow.find_kind(Tab::Relations))
                .or_else(|| self.dock_narrow.find_kind(Tab::Inspector));
            if let Some(path) = host {
                self.dock_narrow[path.surface][path.node].append_tab(tab);
            }
        }
    }

    fn close_focused_tab(&mut self, narrow: bool) {
        // A focused record tab is closed, not the Inspector panel of the same kind.
        let tab = if self.last_dock_focus.kind == self.model.focus {
            self.last_dock_focus.clone()
        } else {
            TabId::from(self.model.focus)
        };
        if tab.kind == Tab::Queue {
            self.model.set_error("The Queue cannot be closed".into());
            return;
        }
        if tab.record.is_some() && self.dock_mut(narrow).find_tab(&tab).is_some() {
            self.close_record_tab(&tab);
            self.model.status = format!("closed {}", tab.title());
            self.model.status_is_error = false;
            self.focus_tab(Tab::Queue);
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
}
