mod comparison_actions;
pub(super) use comparison_actions::Actions as ComparisonActions;
mod checks_overview;
mod claim_compare;
mod claim_impact;
mod claim_page;
mod dashboard;
mod data_schema;
mod decisions;
mod document;
mod editor_strip;
mod experiments;
mod explorer;
mod figures;
mod formula;
mod help_page;
mod history_page;
mod independence;
mod lab_overview;
mod map_page;
mod measurements;
mod missing_folder;
mod old_results;
mod page_sections;
mod pages;
mod parts_overlay;
pub(in crate::solution) mod problems;
mod project_head;
mod project_overview;
mod project_status;
mod provenance;
mod record_page;
mod relationships;
mod resume;
mod start_summary;
pub(super) use start_summary::says_made_up;
mod review_page;
mod review_queue;
pub(super) use resume::SavedResume;
mod thing_card;
mod todo;
mod trust;
mod visit_changes;
mod where_used;
mod window_guide;
mod work_demo;
mod work_log;
mod workbench;
mod workbench_navigation;
use super::controls::TopRequest;
use super::look::{command_center, logo, title_bar};
use super::*;
use navigation::{BoardState, BrowserTarget, Focus, HistoryStep};
use parts_overlay::PartId;
use std::collections::BTreeSet;
use widgets::{action, card, identifier, metric, series, Lang};
use workbench::TreeTarget;
use workbench_layout::{LayoutCommand, PageKind, Panel, Place};
pub(super) use workbench_navigation::{Page, Workbench};
use workbench_navigation::{ReturnFocus, SplitPane};
use workbench_palette::{Action as PaletteAction, Palette};

/// The name of a record in its tab and in the lists.
fn record_label(w: &SolutionView, d: &Document) -> String {
    let project = w
        .manifest
        .nodes
        .iter()
        .find(|n| n.id == d.node)
        .map_or(d.node.as_str(), |n| n.name.as_str());
    format!("{} · {project} · {}", d.id, d.repo)
}

struct Board<'a> {
    w: &'a SolutionView,
    graph: &'a relations::RelationshipIndex,
    routes: &'a mut routes::Routes,
    lineage: &'a mut lineage::Panel,
    l: Lang,
    nav: &'a Navigation,
    out: Option<Navigate>,
    has_editorial: bool,
    links: Option<(inbox::Selection, Option<String>)>,
    scope: BTreeSet<String>,
    scope_node: String,
    browser_focus: Option<BrowserTarget>,
    browser_origin: Option<BrowserTarget>,
    browser_search: Option<egui::Id>,
    history_focus: Option<lineage::HistoryTarget>,
    history_origin: Option<lineage::HistoryTarget>,
    experiment_result_focus: bool,
    tree_action: Option<explorer::Intent>,
    tree_selection: Option<TreeTarget>,
    /// The page in front, which Details follows when nothing is selected in the tree.
    open_page: Option<Page>,
    detail_action: Option<(TreeTarget, explorer::Action)>,
    page_out: Option<(Page, egui::Id)>,
    page_panel: Option<Panel>,
    restore_utility: Option<(Panel, Page)>,
    start_pages: resume::StartPages,
    lab_file: Option<String>,
    start_changes: Option<&'a Changes>,
    start_basis: &'a Basis,
    acknowledge_visit: bool,
    can_acknowledge_visit: bool,
    restore_work_focus: bool,
    tasks: Option<&'a checks::state::Tasks>,
    requester: &'a str,
    store_action: Option<pulse::verification::Action>,
    /// Another action is still running, so a new one would be dropped.
    busy: bool,
    open_checks: bool,
    staleness: Option<&'a pulse::solution::staleness::Staleness>,
    layout: &'a workbench_layout::Layout,
    show_parts_request: bool,
    /// Record issues and items that need a decision, as the status bar counts them.
    attention: (usize, usize),
    /// A panel a page asks the window to show.
    panel_request: Option<Panel>,
    draft_request: bool,
    draft_sample: Option<pulse::verification::FrozenSample>,
    /// Study and scope for a claim draft, from a narrower range typed on a page.
    draft_scope: Option<(String, String)>,
    /// Completed reads of the check database, and which review journal is attached.
    reads: (u64, u64),
}

#[allow(clippy::large_enum_variant)] // one value per frame; boxing buys nothing
enum SplitAction {
    Activate,
    Open(Page, Option<egui::Id>),
    Step(bool),
    Close,
}
pub(super) fn attention_counts(
    w: &SolutionView,
    tasks: Option<&[pulse::verification::Task]>,
    staleness: Option<&pulse::solution::staleness::Staleness>,
) -> (usize, usize) {
    problems::counts(w, tasks, staleness)
}

/// Over the limit among the checks the panel lists: its scope, its database, its freshness.
fn over_limit(b: &Board<'_>, ui: &Ui) -> usize {
    let tasks = b.tasks.map(|tasks| tasks.all());
    let made = (
        problems::made(b.w, tasks, b.staleness, b.l),
        b.scope.clone(),
    );
    *review_queue::kept(ui, egui::Id::unique("checks-over-count"), made, || {
        checks_overview::over_now(&checks_overview::collect(b.w, tasks, &b.scope, b.staleness))
    })
}

/// The open tasks of the scope, counted once per read.
fn open_tasks(b: &Board<'_>, ui: &Ui) -> usize {
    let tasks = b.tasks.map(|tasks| tasks.all());
    let made = (
        problems::made(b.w, tasks, b.staleness, b.l),
        b.scope.clone(),
    );
    *review_queue::kept(ui, egui::Id::unique("open-tasks-count"), made, || {
        todo::open(b.l, b.w, tasks.unwrap_or_default(), &b.scope)
    })
}

/// The lab's checks as the files alone answer them, for the status bar.
pub(super) fn lab_checks(
    ui: &Ui,
    w: &SolutionView,
    l: Lang,
    tasks: Option<&[pulse::verification::Task]>,
    staleness: Option<&pulse::solution::staleness::Staleness>,
) -> Option<String> {
    let made = problems::made(w, tasks, staleness, l);
    let line = review_queue::kept(ui, egui::Id::unique("lab-checks-line"), made, || {
        let scope = w.manifest.scope(&w.manifest.entry);
        let rows = checks_overview::collect(w, None, &scope, None);
        // Only a saved check can be out of date: the rows the Checks panel marks.
        let old = checks_overview::collect(w, tasks, &scope, staleness)
            .iter()
            .filter(|row| row.outdated)
            .count();
        let mut parts = Vec::new();
        if !rows.is_empty() {
            parts.push(format!(
                "{} · {}",
                checks_overview::counted_words(l, &rows),
                l.t(
                    "from the files, not a saved run",
                    "z plików, nie z zapisanego przebiegu"
                )
            ));
        }
        // After the words about the files, which do not hold for it.
        if old > 0 {
            parts.push(format!(
                "{}: {old}",
                l.t(
                    "saved checks out of date",
                    "nieaktualne zapisane sprawdzenia"
                )
            ));
        }
        (!parts.is_empty()).then(|| {
            format!(
                "{}: {}",
                l.t("Lab checks", "Sprawdzenia laboratorium"),
                parts.join(" · ")
            )
        })
    });
    (*line).clone()
}

/// What the history file says against a claim, for as many results as say it.
pub(super) fn disagreeing(l: Lang, results: usize) -> String {
    match results {
        1 => l
            .t("a result disagrees", "jeden wynik się nie zgadza")
            .into(),
        n if l.0 => format!("wyniki się nie zgadzają: {n}"),
        n => format!("{n} results disagree"),
    }
}

/// A tab's id comes from the page it shows, so closing a neighbour moves neither focus nor hover.
fn tab_id(tab: &Page) -> egui::Id {
    // The same parts as `Page::same_tab`.
    let shown = match tab {
        Page::Sample(location, run) => format!(
            "{run:?} {:?}",
            location
                .experiment
                .as_ref()
                .and_then(|focus| focus.sample.as_ref())
        ),
        Page::Workspace(PageKind::Data, location) if location.experiment.is_some() => format!(
            "data {} {:?}",
            location.node,
            location.experiment.as_ref().map(|focus| &focus.id)
        ),
        other => format!("{other:?}"),
    };
    egui::Id::unique(("editor-tab", "workbench", shown))
}

impl Studio {
    /// The part of the top bar that moves through the research; `board_contents` takes up what
    /// was asked in the same frame.
    pub(super) fn board_items(&mut self, ui: &mut Ui, l: Lang, w: &SolutionView, narrow: bool) {
        use crate::icons::Icon;
        let can_back = !self.nav.history.is_empty() || self.workbench.segment.can_step(false);
        let can_forward = !self.nav.forward.is_empty() || self.workbench.segment.can_step(true);
        let back = ui
            .add_enabled_ui(can_back, |ui| {
                title_bar::tool(ui, Icon::Back, l.t("Back", "Wstecz"), false)
            })
            .inner
            .on_hover_text("Alt+←");
        if back.clicked() {
            let keyboard = !back.clicked_by(egui::PointerButton::Primary);
            self.top_request = Some(TopRequest::Back { keyboard });
        }
        let forward = ui
            .add_enabled_ui(can_forward, |ui| {
                title_bar::tool(ui, Icon::Forward, l.t("Forward", "Dalej"), false)
            })
            .inner
            .on_hover_text("Alt+→");
        if forward.clicked() {
            self.top_request = Some(TopRequest::Forward);
        }
        logo::show(ui, !narrow);
        if narrow {
            let words = l.t("Browse", "Przeglądaj");
            let browse = title_bar::button(ui, Icon::Explorer, words, words, false)
                .on_hover_text(l.t("Search research · Ctrl+K", "Szukaj w badaniach · Ctrl+K"));
            self.browse_id = Some(browse.id);
            if browse.clicked() {
                self.top_request = Some(TopRequest::Browse);
            }
        }
        let palette = l.t("Palette", "Paleta");
        let search = if narrow {
            title_bar::tool(ui, Icon::Search, palette, false)
        } else {
            let room = ui.available_width() - title_bar::trailing_width(ui) - 12.;
            let width = command_center::width_for(ui.ctx().content_rect().width())
                .min(room)
                .max(120.);
            ui.add_space(((room - width) / 2.).max(0.));
            let words = l.t("Search or type a command", "Szukaj lub wpisz polecenie");
            let entry = &w.manifest.entry;
            let node = w.manifest.nodes.iter().find(|n| &n.id == entry);
            let title = node.map_or(entry.as_str(), |n| &n.name);
            let lab = format!("{} {title}", l.t("Lab", "Lab"));
            command_center::show(ui, words, &lab, palette, width)
        };
        if search.on_hover_text("Ctrl+P").clicked() {
            self.top_request = Some(TopRequest::Palette);
        }
    }

    pub(super) fn board(&mut self, ui: &mut Ui, l: Lang, w: &Arc<SolutionView>) {
        self.routes.poll(ui);
        let scope = ui.make_persistent_id((
            "solution-board",
            &w.manifest.lab_id,
            &w.manifest.solution_id,
        ));
        ui.scope_builder(egui::UiBuilder::new().scope_id(scope), |ui| {
            self.board_contents(ui, l, w);
        });
        self.routes.start(ui, w, &self.reviews);
        self.project_lineage(w);
    }

    fn board_contents(&mut self, ui: &mut Ui, l: Lang, w: &Arc<SolutionView>) {
        let changed_sources = self.changes.as_ref().map_or(0, |changes| {
            changes
                .repositories
                .len()
                .max(usize::from(changes.manifest_changed))
        });
        let state_id = ui.make_persistent_id("solution-navigation");
        let restore_records_focus = self.take_records_focus();
        let mut state = BoardState::take(ui, w, &self.nav, state_id);
        let mut workbench = std::mem::take(&mut self.workbench);
        workbench.reconcile(w, &self.nav);
        self.resume_workbench(w, &mut workbench);
        // A journal that has just arrived is shown, also when a tab is in front (#40).
        if self.reviews.take_show() {
            let hidden = match workbench.segment.page() {
                Some(page) => !matches!(page, Page::Workspace(PageKind::Review, _)),
                None => workbench.segment.run().is_some(),
            };
            let review = Page::Workspace(PageKind::Review, self.nav.current.clone());
            if hidden && workbench.open(review, None) {
                self.nav.forward.clear();
                self.drawer = false;
            }
        }
        let layout_key = format!("{}/{}", w.manifest.lab_id, w.manifest.solution_id);
        let palette_id = ui.make_persistent_id("workbench-palette");
        let mut window = self
            .prefs
            .layouts
            .get(&layout_key)
            .and_then(SavedEntry::known)
            .cloned()
            .unwrap_or_default();
        let initial_layout = window.clone();
        let mut palette = ui
            .data_mut(|d| d.remove_temp::<Palette>(palette_id))
            .unwrap_or_default();
        let mut previous_panels = (
            window.visible(Place::Left),
            window.active(Place::Left),
            window.visible(Place::Right),
            window.visible(Place::Bottom),
            window.active(Place::Bottom),
        );
        let mut command = palette.shortcut(ui.ctx());
        let narrow = ui.available_width() < workbench_layout::NARROW;
        if !palette.is_open() {
            if let Some(action) = workbench_layout::layout_shortcut(ui) {
                if narrow && action == LayoutCommand::Toggle(Place::Left) {
                    state.toggle_drawer(&mut self.drawer);
                    if self.drawer != window.visible(Place::Left) {
                        window.apply(action);
                    }
                } else if hidden_bottom(narrow, action, &window) {
                    self.drawer = false;
                    window.apply(LayoutCommand::Enlarge(Place::Bottom));
                } else {
                    window.apply(action);
                    if let (true, LayoutCommand::Show(panel)) = (narrow, action) {
                        self.drawer = panel.place() == Place::Left;
                        if !self.drawer && window.enlarged() != Some(panel.place()) {
                            window.apply(LayoutCommand::Enlarge(panel.place()));
                        }
                    }
                }
            }
        }
        let page = workbench.segment.page().cloned();
        let scope_node = page
            .as_ref()
            .map_or(self.nav.current.node.as_str(), Page::node)
            .to_owned();
        let run = workbench.segment.run().cloned();
        let active_tab = page.clone().or_else(|| {
            run.as_ref()
                .map(|target| Page::Sample(self.nav.current.clone(), target.clone()))
        });
        if let Some(tab @ Page::Sample(..)) = &active_tab {
            workbench.tab(tab.clone());
        }
        let return_focus = workbench.focus.take();
        if let Some(ReturnFocus::Tree(origin)) = &return_focus {
            workbench.explorer.restore(origin.clone());
            window.apply(LayoutCommand::Show(Panel::Lab));
            self.drawer = narrow;
        }
        let restore_work_focus = matches!(return_focus, Some(ReturnFocus::WorkPanel));
        if let Some(ReturnFocus::UtilityPanel(panel, _)) = &return_focus {
            window.apply(LayoutCommand::Show(*panel));
            if narrow {
                self.drawer = panel.place() == Place::Left;
                if !self.drawer && window.enlarged() != Some(panel.place()) {
                    window.apply(LayoutCommand::Enlarge(panel.place()));
                }
            }
        }
        if restore_work_focus {
            window.apply(LayoutCommand::Show(Panel::Work));
            if narrow && window.enlarged() != Some(Place::Bottom) {
                window.apply(LayoutCommand::Enlarge(Place::Bottom));
            }
        }
        let tree_selection = workbench.segment.selection().cloned();
        // A history page is about its experiment's claim, so the tree chooses the claim's row. Only
        // the tree: saved places and pins keep following the experiment.
        let history = match active_tab.as_ref() {
            Some(Page::Workspace(PageKind::History, at)) => at
                .experiment
                .as_ref()
                .and_then(|focus| w.view.experiments.get(&focus.id)),
            _ => None,
        };
        let tree_active = history.map_or_else(
            || explorer::active_target(w, active_tab.as_ref(), &self.nav.current),
            |experiment| TreeTarget::Claim(workbench::ClaimKey::new(experiment)),
        );
        if !palette.is_open()
            && workbench.preview.is_none()
            && state.search_keys(ui, narrow, &mut self.drawer, &mut window)
        {
            previous_panels.0 = window.visible(Place::Left);
            previous_panels.1 = window.active(Place::Left);
        }
        if matches!(state.focus, Some(Focus::Browser(BrowserTarget::Search))) {
            window.apply(LayoutCommand::Show(Panel::Find));
        }
        let focus = state.focus.take();
        let restore_dashboard = matches!(focus, Some(Focus::Dashboard));
        let mut recovered_dashboard = false;
        let restore_content = matches!(focus, Some(Focus::Content));
        let history_focus = match &focus {
            Some(Focus::ExperimentHistory(target)) => Some(target.clone()),
            _ => None,
        };
        let experiment_result_focus = matches!(focus, Some(Focus::ExperimentResult));
        let mut browser_focus = match focus {
            Some(Focus::Browser(target)) => Some(target),
            Some(Focus::Content) if !narrow && self.nav.current.document.is_none() => {
                Some(BrowserTarget::location(&self.nav.current))
            }
            _ => None,
        };
        if window.active(Place::Left) == Panel::Lab && return_focus.is_none() {
            if let Some(BrowserTarget::Study(node)) = &browser_focus {
                let target = explorer::active_target(w, None, &self.nav.current);
                if matches!(&target, TreeTarget::Study(project) if project == node)
                    && workbench.explorer.reveal(w, &target, l).is_some()
                {
                    browser_focus = None;
                }
            }
        }
        let can_acknowledge_visit = self.can_acknowledge_workbench_visit(w);
        if let Err(e) = self
            .attention
            .update(w, self.checks.reading(), self.checks.read_tasks())
        {
            self.error(e);
        }
        let attention = self.attention.counts();
        // Each recent page is checked against its sources, so only while Start is on screen.
        let start_on_screen = [
            active_tab.as_ref(),
            workbench.split.as_ref().map(|split| &split.current),
            workbench.preview.as_ref(),
        ]
        .into_iter()
        .flatten()
        .any(|page| page.kind() == PageKind::Start);
        let recent = if start_on_screen {
            self.recent_pages(w)
        } else {
            Vec::new()
        };
        let mut b = Board {
            graph: self.reviews.graph(w),
            routes: &mut self.routes,
            lineage: &mut self.lineage,
            w,
            l,
            nav: &self.nav,
            has_editorial: self.inbox.has_editorial(),
            links: None,
            out: (!palette.is_open() && workbench.preview.is_none())
                .then(|| super::navigation::history_shortcut(ui))
                .flatten(),
            scope: w.manifest.scope(&scope_node),
            scope_node,
            browser_focus,
            browser_origin: None,
            browser_search: None,
            history_focus,
            history_origin: None,
            experiment_result_focus,
            tree_action: None,
            tree_selection,
            open_page: active_tab.clone(),
            detail_action: None,
            page_out: None,
            page_panel: None,
            restore_utility: match &return_focus {
                Some(ReturnFocus::UtilityPanel(panel, page)) => Some((*panel, page.clone())),
                _ => None,
            },
            lab_file: self
                .opened_from
                .manifest_path()
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().into_owned()),
            start_pages: resume::StartPages {
                target: self
                    .resume_fallback
                    .is_none()
                    .then(|| workbench.resumable_page(w, &self.nav.current))
                    .flatten(),
                recent,
                open: workbench
                    .tabs
                    .iter()
                    .filter(|page| page.kind() != PageKind::Start)
                    .cloned()
                    .collect(),
            },
            start_changes: self.changes.as_ref(),
            start_basis: &self.basis,
            acknowledge_visit: false,
            can_acknowledge_visit,
            restore_work_focus,
            tasks: self.checks.read_tasks(),
            reads: (self.checks.reading(), self.reviews.serial()),
            staleness: self.attention.staleness(),
            requester: self.checks.requester(),
            store_action: None,
            busy: self.pending.is_some(),
            open_checks: false,
            layout: &initial_layout,
            show_parts_request: false,
            attention,
            panel_request: None,
            draft_request: false,
            draft_sample: None,
            draft_scope: None,
        };
        let mut counts = workbench_layout::Counts {
            changed: changed_sources,
            review: review_queue::judgeable(&review_queue::listed(&b, ui)),
            attention: attention.0 + attention.1,
            over: over_limit(&b, ui),
            open_tasks: open_tasks(&b, ui),
            said: Default::default(),
            queue: 0,
            work: usize::from(work_demo::waiting(ui, w, &b.scope_node)),
        };
        let mut open_settings = false;
        let mut next_page = None;
        let mut close_page = None;
        let mut open_sample = None;
        let mut sample_view_origin = None;
        let mut tree_native_origin = None;
        let mut tree_destination = None;
        let mut restore_drawer = true;
        const PANELS: &[Panel] = &[
            Panel::Lab,
            Panel::Find,
            Panel::Changes,
            Panel::Checks,
            Panel::Review,
            Panel::Records,
            Panel::Problems,
            Panel::Results,
            Panel::Work,
            Panel::Decisions,
            Panel::Tasks,
            Panel::Log,
            Panel::Details,
        ];
        let draw_tabs = |ui: &mut Ui, b: &mut Board<'_>, picks: &mut editor_strip::Picks| {
            for key in &b.nav.tabs {
                if let Some(d) = w.view.documents.get(key) {
                    let active = page.is_none() && b.nav.current.document.as_ref() == Some(key);
                    let label = b.label(d);
                    let shown = editor_strip::tab(
                        ui,
                        l,
                        egui::Id::unique(("editor-tab", key)),
                        crate::solution::workbench_palette::kind_look(PageKind::Record),
                        &label,
                        &label,
                        active,
                    );
                    if active && restore_content {
                        shown.response.request_focus();
                    }
                    if shown.response.clicked() {
                        b.out = Some(Navigate::Document(key.clone()));
                    }
                    if shown.close.is_some_and(|close| close.clicked()) {
                        b.out = Some(Navigate::Close(key.clone()))
                    }
                }
            }
            for tab in &workbench.tabs {
                let title = tab.title(l, w);
                let name = format!(
                    "{} · {title}",
                    if tab.kind() == PageKind::Claim {
                        l.t("Claim tab", "Karta tezy")
                    } else {
                        l.t("Tab", "Karta")
                    }
                );
                let active = active_tab
                    .as_ref()
                    .is_some_and(|active| active.same_tab(tab));
                let label = workbench_navigation::tab_label(l, w, &workbench.tabs, tab);
                let shown = editor_strip::tab(
                    ui,
                    l,
                    tab_id(tab),
                    editor_strip::page_look(w, tab),
                    &label,
                    &name,
                    active,
                );
                if active && restore_content && return_focus.is_none() {
                    shown.response.request_focus();
                }
                if shown.response.clicked() && active_tab.as_ref() != Some(tab) {
                    picks.open = Some((tab.clone(), Some(ReturnFocus::Button(shown.response.id))));
                }
                if shown.close.is_some_and(|close| close.clicked()) {
                    picks.close = Some(tab.clone());
                }
            }
        };
        let mut picks = editor_strip::Picks::default();
        let mut parts: Vec<(PartId, egui::Rect)> = Vec::new();
        let home = |kind| {
            Page::Workspace(
                kind,
                pulse::command::Location {
                    node: w.manifest.entry.clone(),
                    ..Default::default()
                },
            )
        };
        match self.top_request.take() {
            Some(TopRequest::Back { keyboard }) => {
                b.out = Some(Navigate::Back);
                restore_drawer = keyboard;
            }
            Some(TopRequest::Forward) => b.out = Some(Navigate::Forward),
            Some(TopRequest::Browse) => {
                state.toggle_drawer(&mut self.drawer);
                if self.drawer && !window.visible(Place::Left) {
                    window.apply(LayoutCommand::Show(window.active(Place::Left)));
                }
            }
            Some(TopRequest::Palette) => palette.open(ui.ctx(), workbench_palette::Mode::Pages),
            Some(TopRequest::Help(id)) => b.page_out = Some((home(PageKind::Help), id)),
            Some(TopRequest::Attention) => b.panel_request = Some(Panel::Problems),
            Some(TopRequest::Details) => window.apply(LayoutCommand::Toggle(Place::Right)),
            Some(TopRequest::Bottom) => {
                let toggle = LayoutCommand::Toggle(Place::Bottom);
                if hidden_bottom(narrow, toggle, &window) {
                    self.drawer = false;
                    window.apply(LayoutCommand::Enlarge(Place::Bottom));
                } else {
                    window.apply(toggle);
                    if narrow && window.visible(Place::Bottom) {
                        self.drawer = false;
                        window.apply(LayoutCommand::Enlarge(Place::Bottom));
                    }
                }
            }
            Some(TopRequest::Parts) => command = Some(PaletteAction::ShowParts),
            Some(TopRequest::Start(id)) => b.page_out = Some((home(PageKind::Start), id)),
            Some(TopRequest::Split) => command = Some(PaletteAction::Split),
            Some(TopRequest::Reset) => window.apply(LayoutCommand::Reset),
            None => {}
        }
        if let Some(id) = self
            .browse_id
            .filter(|_| restore_content && self.nav.current.document.is_none())
        {
            ui.memory_mut(|memory| memory.request_focus(id));
        }
        let area = ui.available_rect_before_wrap();
        let places = frame_of(area, &window, workbench.split.is_some());
        let heading = b
            .title(
                page.as_ref()
                    .map_or(self.nav.current.node.as_str(), Page::node),
            )
            .to_string();
        if narrow {
            tab_row(ui, |ui| {
                project_name(ui, &heading);
                draw_tabs(ui, &mut b, &mut picks);
            });
        } else {
            look::workbench::paint(ui.painter(), &places);
        }
        if narrow {
            let row = egui::Rect::from_min_size(
                ui.cursor().min,
                egui::vec2(ui.available_width(), look::workbench::RAIL_ROW),
            );
            ui.painter().rect_filled(row, 0.0, theme::CHROME());
        }
        if narrow {
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), 26.),
                egui::Layout::left_to_right(egui::Align::Min),
                |ui| {
                    workbench_layout::compact_rail(
                        ui,
                        l,
                        &mut window,
                        &[
                            Panel::Lab,
                            Panel::Find,
                            Panel::Changes,
                            Panel::Records,
                            Panel::Problems,
                            Panel::Work,
                            Panel::Details,
                        ],
                        &mut self.drawer,
                        &counts,
                    )
                },
            );
            let (left, active, right, bottom, active_bottom) = previous_panels;
            if (left, active) != (window.visible(Place::Left), window.active(Place::Left)) {
                self.drawer = window.visible(Place::Left);
            }
            if (bottom, active_bottom)
                != (window.visible(Place::Bottom), window.active(Place::Bottom))
                && window.visible(Place::Bottom)
            {
                self.drawer = false;
                if window.enlarged() != Some(Place::Bottom) {
                    window.apply(LayoutCommand::Enlarge(Place::Bottom));
                }
            } else if right != window.visible(Place::Right) && window.visible(Place::Right) {
                self.drawer = false;
                if window.enlarged() != Some(Place::Right) {
                    window.apply(LayoutCommand::Enlarge(Place::Right));
                }
            }
        }
        if let Some(ReturnFocus::Button(id)) = &return_focus {
            ui.memory_mut(|memory| memory.request_focus(*id));
        }
        let mut compare = None;
        let mut pin_comparison = false;
        let mut inspect_record = None;
        let inline_details = narrow && window.visible(Place::Right);
        let comparisons = &workbench.comparisons;
        let tab_comparison = |location: &pulse::command::Location| {
            comparisons
                .iter()
                .find(|(loc, _)| loc == location)
                .map(|(_, panel)| panel)
        };
        let mut content =
            |ui: &mut Ui,
             b: &mut Board<'_>,
             lists: &mut lists::Lists,
             comparison: &mut Option<Box<comparison::ComparisonPanel>>| {
                let current = &b.nav.current;
                let explorer_scroll = match &page {
                    Some(Page::Explorer(target, _)) => format!("{target:?}"),
                    _ => String::new(),
                };
                let key = (
                    "content",
                    &current.node,
                    &current.document,
                    page.as_ref().map(|page| match page {
                        Page::Claim(key) => (key.experiment.as_str(), "claim", ""),
                        Page::ClaimCompare(key) => (key.experiment.as_str(), "claim-compare", ""),
                        Page::ClaimImpact(key) => (key.experiment.as_str(), "claim-impact", ""),
                        Page::Review(key) => (key.task.as_str(), "review", key.finding.as_str()),
                        Page::Finding(key, finding) => {
                            (key.experiment.as_str(), "finding", finding.as_str())
                        }
                        Page::Run(key, target) => {
                            (key.experiment.as_str(), "run", target.run.as_str())
                        }
                        Page::Sample(location, target) => {
                            (location.node.as_str(), "sample", target.run.as_str())
                        }
                        Page::Explorer(_, location) => {
                            (location.node.as_str(), "object", explorer_scroll.as_str())
                        }
                        Page::Workspace(kind, location) => (
                            location.node.as_str(),
                            kind.title(Lang(false)),
                            location.document.as_deref().unwrap_or(""),
                        ),
                    }),
                    current
                        .experiment
                        .as_ref()
                        .map(|experiment| (&experiment.id, &experiment.view)),
                );
                scroll(ui, key, |ui| {
                    // A document brings its own margin.
                    if let Some(Page::Claim(key)) = &page {
                        if let Some((finding, id)) = claim_page::show(b, ui, key) {
                            next_page = Some((
                                Page::Finding(key.clone(), finding),
                                Some(ReturnFocus::Button(id)),
                            ));
                        }
                        return;
                    }
                    look::stack::page(ui, |ui| {
                        let restore_link = matches!(return_focus, Some(ReturnFocus::Link));
                        match &page {
                            // Drawn above, without the margin of a page.
                            Some(Page::Claim(_)) => return,
                            Some(Page::Review(key)) => {
                                review_page::show(b, ui, key);
                                return;
                            }
                            Some(Page::ClaimImpact(key)) => {
                                claim_impact::show(b, ui, key);
                                return;
                            }
                            Some(Page::ClaimCompare(key)) => {
                                claim_compare::show(b, ui, key);
                                return;
                            }
                            Some(Page::Finding(key, finding)) => {
                                if let Some(exp) = key.resolve(w) {
                                    if let Some(target) =
                                        lineage::finding_page(ui, l, exp, finding, restore_link)
                                    {
                                        next_page = Some((
                                            Page::Run(key.clone(), target),
                                            Some(ReturnFocus::Link),
                                        ));
                                    }
                                    record_page::section(b, ui, key, finding);
                                    independence::section(b, ui, key, finding);
                                    trust::section(
                                        b,
                                        ui,
                                        &TreeTarget::Finding(key.clone(), finding.clone()),
                                        trust::Room::Page,
                                    );
                                } else {
                                    ui.label(l.t(
                                        "Declared finding unavailable",
                                        "Zadeklarowany wynik niedostępny",
                                    ));
                                }
                                return;
                            }
                            Some(Page::Run(key, target)) => {
                                if let Some(exp) = key.resolve(w) {
                                    if let Some(focus) =
                                        lineage::run_page(ui, l, exp, target, restore_link)
                                    {
                                        open_sample = Some(target.clone());
                                        b.out = Some(Navigate::Experiment {
                                            node: target.node.clone(),
                                            focus,
                                        });
                                    }
                                    record_page::run_section(b, ui, key, target);
                                } else {
                                    ui.label(l.t(
                                        "Declared run unavailable",
                                        "Zadeklarowany przebieg niedostępny",
                                    ));
                                }
                                return;
                            }
                            Some(Page::Sample(location, target)) => {
                                let restore_view = match &return_focus {
                                    Some(ReturnFocus::View(view)) => Some(view.as_str()),
                                    _ => None,
                                };
                                if let Some(focus) =
                                    b.workbench_sample(ui, target, location, restore_view)
                                {
                                    sample_view_origin =
                                        Some(ReturnFocus::View(focus.view.clone()));
                                    open_sample = Some(target.clone());
                                    b.out = Some(Navigate::Experiment {
                                        node: target.node.clone(),
                                        focus,
                                    });
                                }
                                return;
                            }
                            Some(Page::Explorer(target, _)) => {
                                b.draw_explorer_details(ui, target, explorer::Surface::Page);
                                return;
                            }
                            Some(Page::Workspace(kind, location)) => {
                                match kind {
                                    PageKind::Compare => {
                                        if let Some(panel) =
                                            tab_comparison(location).or_else(|| {
                                                comparison
                                                    .as_deref()
                                                    .filter(|c| c.matches(location))
                                            })
                                        {
                                            if panel.show(ui, l) {
                                                close_page = page.clone();
                                            }
                                        } else {
                                            ui.label(l.t(
                                                "Choose a saved comparison from a document.",
                                                "Wybierz zapis do porównania na karcie dokumentu.",
                                            ));
                                        }
                                    }
                                    PageKind::Review => {
                                        crate::widgets::record_title(ui, kind.title(l));
                                        if let Some(cmd) = self.reviews.display(ui, l, w) {
                                            b.out = Some(cmd);
                                        }
                                    }
                                    _ => b.workspace_page(ui, *kind, location),
                                }
                                return;
                            }
                            None => {}
                        }
                        if let Some(target) = &run {
                            let restore_view = match &return_focus {
                                Some(ReturnFocus::View(view)) => Some(view.as_str()),
                                _ => None,
                            };
                            if let Some(focus) =
                                b.workbench_sample(ui, target, current, restore_view)
                            {
                                sample_view_origin = Some(ReturnFocus::View(focus.view.clone()));
                                open_sample = Some(target.clone());
                                b.out = Some(Navigate::Experiment {
                                    node: target.node.clone(),
                                    focus,
                                });
                            }
                            return;
                        }
                        b.path_report(ui);
                        if let Some(cmd) = self.reviews.display(ui, l, w) {
                            b.out = Some(cmd)
                        }
                        if let Some(d) = b
                            .nav
                            .current
                            .document
                            .as_ref()
                            .and_then(|k| w.view.documents.get(k))
                        {
                            Board::document_title(ui, d);
                            let records = widgets::reveal_focus(
                                ui.button(l.t("Open in Records", "Otwórz w rekordach")),
                            );
                            if records.clicked() {
                                next_page = Some((
                                    Page::Workspace(PageKind::Record, current.clone()),
                                    Some(ReturnFocus::Button(records.id)),
                                ));
                            }
                            if let Some(target) = records::Target::resolve(w, d) {
                                if records::button(ui, l, restore_records_focus) {
                                    inspect_record = Some(target);
                                }
                            }
                            match self.comparison_actions.show(
                                ui,
                                l,
                                current,
                                self.pending.is_none(),
                                &self.prefs,
                                &self.save_path,
                            ) {
                                Some(comparison_actions::Action::Compare(path)) => {
                                    compare = Some(path)
                                }
                                Some(comparison_actions::Action::Changed)
                                    if comparison.as_ref().is_some_and(|c| c.matches(current)) =>
                                {
                                    *comparison = None;
                                }
                                _ => {}
                            }
                            if comparison
                                .as_ref()
                                .is_some_and(|c| c.matches(&b.nav.current) && c.show(ui, l))
                            {
                                *comparison = None;
                                self.comparison_actions.closed(ui);
                            }
                            if comparison.as_ref().is_some_and(|c| c.matches(current)) {
                                let button = widgets::reveal_focus(ui.button(
                                    l.t("Open comparison in tab", "Otwórz porównanie w karcie"),
                                ));
                                if button.clicked() {
                                    pin_comparison = true;
                                    next_page = Some((
                                        Page::Workspace(PageKind::Compare, current.clone()),
                                        Some(ReturnFocus::Button(button.id)),
                                    ));
                                }
                            }
                            b.document(ui, d)
                        } else {
                            let m = &w.manifest;
                            b.relationships(
                                ui,
                                relations::EntityKind::Study,
                                &format!("{}/{}/{}", m.lab_id, m.solution_id, b.nav.current.node),
                            );
                            let rows = lists.dashboard(w, &b.nav.current.node, &b.scope);
                            let mut shown = false;
                            for kind in layout::visible(
                                &w.manifest.widgets,
                                &self.prefs.hidden,
                                b.nav.current.experiment.is_some(),
                                self.basis != Basis::Previous,
                            ) {
                                let focus_heading = restore_dashboard && !shown;
                                shown = true;
                                ui.push_id(kind as u8, |ui| {
                                    let title = if kind == Widget::Changes {
                                        self.basis.title(l)
                                    } else {
                                        l.title(kind)
                                    };
                                    widgets::dashboard_card(ui, title, focus_heading, |ui| {
                                        if kind == Widget::Changes && self.changes.is_none() {
                                            if self.basis == Basis::Unavailable {
                                                ui.weak(l.t(
                                                    "Check the saved snapshot in Setup.",
                                                    "Sprawdź zapis w konfiguracji.",
                                                ));
                                            } else {
                                                ui.weak(l.t("First load", "Pierwszy odczyt"));
                                            }
                                        } else {
                                            b.widget(ui, kind, self.changes.as_ref(), rows);
                                        }
                                    });
                                });
                            }
                            if !shown && layout::empty(ui, l) {
                                layout::restore(&mut self.prefs.hidden, &w.manifest.widgets);
                                recovered_dashboard = true;
                                ui.ctx().request_repaint();
                            }
                        }
                        if inline_details {
                            look::label(ui, l.t("Details", "Szczegóły"));
                            explorer::pane(b, ui)
                        }
                    })
                });
            };
        let right = window.visible(Place::Right);
        let bottom = window.visible(Place::Bottom);
        let enlarged = window.enlarged();
        let left_panel = window.active(Place::Left);
        let bottom_panel = window.active(Place::Bottom);
        // The example of work waiting is said only where its list or its page is in front.
        let show_work = bottom && bottom_panel == Panel::Work
            || page
                .as_ref()
                .is_some_and(|page| page.kind() == PageKind::Followups);
        counts.said = workbench_layout::Said::new(
            l,
            counts.changed,
            attention,
            lab_checks(ui, w, l, b.tasks.map(|tasks| tasks.all()), b.staleness),
            show_work && work_demo::waiting(ui, w, &b.scope_node),
        );
        let mut utility_page = None;
        let mut split_action = None;
        // The card in the page is not a dialog; only where it lies over a panel is the panel off.
        let workbench_preview_open =
            workbench.preview.is_some() && (narrow || places.center.is_none());
        let render_left = |ui: &mut Ui,
                           b: &mut Board<'_>,
                           query: &mut String,
                           global: &mut bool,
                           lists: &mut lists::Lists,
                           tree: &mut explorer::State,
                           utility_page: &mut Option<Page>| {
            match left_panel {
                Panel::Lab => {
                    if workbench_preview_open {
                        ui.disable();
                    }
                    let tasks = b.tasks.map(|tasks| tasks.all());
                    let problems = problems::cached(ui, b.w, tasks, b.staleness, l);
                    tree.attention = explorer::Attention::new(&problems);
                    b.tree_action = tree.draw(
                        ui,
                        l,
                        w,
                        b.tree_selection.as_ref(),
                        &tree_active,
                        b.start_changes,
                    );
                    if inline_details && b.tree_selection.is_some() {
                        look::stack::side(ui, |ui| explorer::pane(b, ui));
                    }
                }
                Panel::Find => {
                    look::stack::fold(ui, |ui| {
                        b.browser(ui, w, query, global, lists, |ui, b| {
                            if workbench_preview_open {
                                ui.disable();
                            }
                            crate::solution::look::label(ui, l.t("In the tree", "W drzewie"));
                            let found =
                                tree.find(ui, l, w, b.tree_selection.as_ref(), b.start_changes);
                            if found.is_some() {
                                b.tree_action = found;
                            }
                        });
                    });
                }
                Panel::Records => b.record_list(ui, lists, utility_page),
                Panel::Changes => visit_changes::show(b, ui),
                Panel::Checks => checks_overview::show_panel(b, ui),
                Panel::Review => {
                    look::stack::fold(ui, |ui| {
                        review_queue::show(b, ui);
                        ui.separator();
                        if ui
                            .button(l.t("Open review page", "Otwórz stronę ocen"))
                            .clicked()
                        {
                            *utility_page =
                                Some(Page::Workspace(PageKind::Review, b.nav.current.clone()));
                        }
                        if let Some(cmd) = self.reviews.display(ui, l, w) {
                            b.out = Some(cmd);
                        }
                    });
                }
                _ => {}
            }
        };
        let split_focus = workbench
            .split
            .as_mut()
            .and_then(|split| split.focus.take());
        let mut render_secondary =
            |ui: &mut Ui,
             b: &mut Board<'_>,
             split: &SplitPane,
             comparison: Option<&comparison::ComparisonPanel>| {
                let item = &split.current;
                if let Some(action) = editor_strip::split_head(ui, b, split) {
                    split_action = Some(action);
                }
                scroll(ui, "split", |ui| {
                    let mut split_page = |ui: &mut Ui| {
                        if let Some(id) = split_focus {
                            ui.memory_mut(|m| m.request_focus(id));
                        }
                        let primary = b.out.take();
                        let primary_page = b.page_out.take();
                        let next = match item {
                            Page::Workspace(PageKind::Compare, loc) => {
                                if let Some(panel) = tab_comparison(loc)
                                    .or_else(|| comparison.filter(|panel| panel.matches(loc)))
                                {
                                    if panel.show(ui, l) {
                                        split_action = Some(SplitAction::Close);
                                    }
                                } else {
                                    ui.label(
                                        l.t("Comparison unavailable", "Porównanie niedostępne"),
                                    );
                                }
                                None
                            }
                            Page::Workspace(PageKind::Review, _) => {
                                b.out = self.reviews.display(ui, l, w);
                                None
                            }
                            _ => pages::secondary(ui, b, item),
                        };
                        if let Some((page, origin)) = next {
                            split_action = Some(SplitAction::Open(page, origin));
                        } else if let Some((page, id)) = b.page_out.take() {
                            split_action = Some(SplitAction::Open(page, Some(id)));
                        } else if let Some(action) = b.out.take() {
                            let mut nav = Navigation::default();
                            nav.current = pages::context(w, item, &b.nav.current);
                            if nav.apply(w, action).is_ok() {
                                split_action = Some(SplitAction::Open(
                                    pages::native_page(&nav.current),
                                    ui.memory(|m| m.focused()),
                                ));
                            }
                        }
                        b.out = primary;
                        b.page_out = primary_page;
                    };
                    // A document brings its own margin.
                    match item {
                        Page::Claim(_) => split_page(ui),
                        _ => look::stack::page(ui, &mut split_page),
                    }
                });
            };
        parts.push((
            PartId::TopBar,
            self.title_rect.unwrap_or(egui::Rect::NOTHING),
        ));
        let center_kind = active_tab
            .as_ref()
            .map_or_else(|| pages::native_page(&self.nav.current).kind(), Page::kind);
        help_page::track(ui.ctx(), center_kind, b.tree_selection.as_ref());
        // With no tab in front a project shows its measurements, and the window parts name those.
        let shown_kind = if active_tab.is_none() && center_kind == PageKind::Project {
            PageKind::Data
        } else {
            center_kind
        };
        // What was chosen on the quick look, when it stood in the page; and whether a page shows.
        let mut quick = None;
        let mut page_shown = false;
        if narrow {
            let size = ui.available_size();
            // The status line stands under the part, one gap further down.
            let gap = ui.spacing().item_spacing.y;
            let height = (size.y - look::status_bar::height() - gap).max(20.);
            let part = if self.drawer {
                PartId::Panel(window.active(Place::Left))
            } else if bottom && enlarged == Some(Place::Bottom) {
                PartId::Panel(bottom_panel)
            } else if right && enlarged == Some(Place::Right) {
                PartId::Panel(window.active(Place::Right))
            } else {
                PartId::Page(shown_kind)
            };
            let area = ui.allocate_ui_with_layout(
                egui::vec2(size.x, height),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_max_height(height);
                    if self.drawer {
                        workbench_layout::panel_controls(
                            ui,
                            l,
                            &mut window,
                            Place::Left,
                            PANELS,
                            &counts,
                            |_| {},
                        );
                        self.drawer &= window.visible(Place::Left);
                        body(ui, places_rows(left_panel), |ui| {
                            scroll(ui, "drawer", |ui| {
                                render_left(
                                    ui,
                                    &mut b,
                                    &mut self.query,
                                    &mut self.global,
                                    &mut self.lists,
                                    &mut workbench.explorer,
                                    &mut utility_page,
                                )
                            })
                        });
                    } else if bottom && enlarged == Some(Place::Bottom) {
                        workbench_layout::panel_controls(
                            ui,
                            l,
                            &mut window,
                            Place::Bottom,
                            PANELS,
                            &counts,
                            |ui| {
                                if bottom_panel == Panel::Problems {
                                    problems::scope_switch(ui, l, w);
                                }
                            },
                        );
                        body(ui, places_rows(bottom_panel), |ui| {
                            scroll(ui, "workbench-bottom", |ui| {
                                b.bottom_panel(ui, bottom_panel)
                            })
                        });
                    } else if right && enlarged == Some(Place::Right) {
                        workbench_layout::panel_controls(
                            ui,
                            l,
                            &mut window,
                            Place::Right,
                            PANELS,
                            &counts,
                            |_| {},
                        );
                        body(ui, true, |ui| {
                            scroll(ui, "compact-details", |ui| {
                                look::stack::side(ui, |ui| explorer::pane(&mut b, ui))
                            })
                        });
                    } else {
                        page_shown = true;
                        let item = workbench.preview.as_ref();
                        editor_strip::under_path(ui, &mut b, page.as_ref(), |ui, b| {
                            quick = editor_strip::quick_look_in_page(ui, l, w, item);
                            page_sections::primary(ui, |ui| {
                                content(ui, b, &mut self.lists, &mut self.comparison)
                            });
                        });
                    }
                },
            );
            parts.push((part, area.response.rect));
        } else {
            let (left_panel, right_panel) =
                (window.active(Place::Left), window.active(Place::Right));
            let mut rail = region(ui, "rail", places.rail, egui::Vec2::ZERO);
            egui::ScrollArea::vertical()
                .id_salt("activity-rail")
                .show(&mut rail, |ui| {
                    open_settings |= workbench_layout::rail(ui, l, &mut window, PANELS, &counts);
                });
            parts.push((PartId::Rail, places.rail));
            if let Some(rect) = places.left {
                let mut side = region(ui, "left", rect, egui::Vec2::ZERO);
                let at = if workbench.show_parts {
                    parts_overlay::room(&mut side, l, PartId::Panel(left_panel))
                } else {
                    rect
                };
                workbench_layout::panel_controls(
                    &mut side,
                    l,
                    &mut window,
                    Place::Left,
                    PANELS,
                    &counts,
                    |_| {},
                );
                body(&mut side, places_rows(left_panel), |ui| {
                    scroll(ui, "browser", |ui| {
                        render_left(
                            ui,
                            &mut b,
                            &mut self.query,
                            &mut self.global,
                            &mut self.lists,
                            &mut workbench.explorer,
                            &mut utility_page,
                        )
                    })
                });
                parts.push((PartId::Panel(left_panel), at));
            }
            if let Some(center) = places.center {
                let body = center;
                let (first, second) = if workbench.split.is_some() {
                    let middle = body.center().x;
                    (
                        body.with_max_x(middle - 0.5),
                        Some(body.with_min_x(middle + 0.5)),
                    )
                } else {
                    (body, None)
                };
                let mut main = region(ui, "page", first, egui::Vec2::ZERO);
                let shown = window.visible(Place::Right);
                let ((), (split, details)) = look::editor_group::top(
                    &mut main,
                    "editor",
                    |ui| draw_tabs(ui, &mut b, &mut picks),
                    |ui| {
                        let split = editor_strip::split_tool(ui, l, workbench.split.is_some());
                        (split, editor_strip::details_tool(ui, l, shown))
                    },
                );
                picks.split |= split;
                if details {
                    window.apply(LayoutCommand::Toggle(Place::Right));
                    ui.ctx().request_repaint();
                }
                let show_parts = workbench.show_parts;
                let mut at = first;
                page_shown = true;
                let item = workbench.preview.as_ref();
                editor_strip::under_path(&mut main, &mut b, page.as_ref(), |ui, b| {
                    quick = editor_strip::quick_look_in_page(ui, l, w, item);
                    if show_parts {
                        at = parts_overlay::room(ui, l, PartId::Page(shown_kind));
                    }
                    page_sections::primary(ui, |ui| {
                        content(ui, b, &mut self.lists, &mut self.comparison)
                    });
                });
                parts.push((PartId::Page(shown_kind), at));
                if let (Some(rect), Some(item)) = (second, &workbench.split) {
                    ui.painter().vline(
                        rect.left() - 0.5,
                        rect.y_range(),
                        egui::Stroke::new(1.0, theme::LINE()),
                    );
                    let mut beside = region(ui, "beside", rect, egui::Vec2::ZERO);
                    render_secondary(&mut beside, &mut b, item, self.comparison.as_deref());
                    parts.push((PartId::Page(item.current.kind()), rect));
                }
            }
            if let Some(rect) = places.right {
                let mut side = region(ui, "right", rect, egui::Vec2::ZERO);
                let at = if workbench.show_parts {
                    parts_overlay::room(&mut side, l, PartId::Panel(right_panel))
                } else {
                    rect
                };
                workbench_layout::panel_controls(
                    &mut side,
                    l,
                    &mut window,
                    Place::Right,
                    PANELS,
                    &counts,
                    |_| {},
                );
                body(&mut side, true, |ui| {
                    scroll(ui, "provenance", |ui| {
                        look::stack::side(ui, |ui| explorer::pane(&mut b, ui))
                    })
                });
                parts.push((PartId::Panel(right_panel), at));
            }
            if let Some(rect) = places.bottom {
                let mut low = region(ui, "bottom", rect, egui::Vec2::ZERO);
                workbench_layout::panel_controls(
                    &mut low,
                    l,
                    &mut window,
                    Place::Bottom,
                    PANELS,
                    &counts,
                    |ui| {
                        if bottom_panel == Panel::Problems {
                            problems::scope_switch(ui, l, w);
                        }
                    },
                );
                let at = if workbench.show_parts {
                    parts_overlay::room(&mut low, l, PartId::Panel(bottom_panel))
                } else {
                    rect
                };
                body(&mut low, places_rows(bottom_panel), |ui| {
                    scroll(ui, "workbench-bottom", |ui| {
                        b.bottom_panel(ui, bottom_panel)
                    })
                });
                parts.push((PartId::Panel(bottom_panel), at));
            }
        }
        if picks.split {
            command = Some(PaletteAction::Split);
        }
        if let Some(open) = picks.open.take() {
            next_page = Some(open);
        }
        if picks.close.is_some() {
            close_page = picks.close.take();
        }
        match (split_action, workbench.split.as_mut()) {
            (Some(SplitAction::Activate), Some(split)) => {
                let current = active_tab
                    .clone()
                    .unwrap_or_else(|| pages::native_page(&self.nav.current));
                next_page = Some((std::mem::replace(&mut split.current, current), None));
            }
            (Some(SplitAction::Open(page, origin)), Some(split)) => split.open(page, origin),
            (Some(SplitAction::Step(forward)), Some(split)) => split.step(forward),
            (Some(SplitAction::Close), _) => workbench.split = None,
            _ => {}
        }
        if let Some((item, origin)) = b.page_out.take() {
            let focus = if let Some(panel) = b.page_panel {
                ReturnFocus::UtilityPanel(panel, item.clone())
            } else if item.kind() == PageKind::Followups && bottom_panel == Panel::Work {
                ReturnFocus::WorkPanel
            } else {
                ReturnFocus::Button(origin)
            };
            next_page = Some((item, Some(focus)));
        }
        if let Some(item) = utility_page {
            next_page = Some((item, None));
        }
        let selected_title = b.tree_selection.as_ref().map(|target| {
            let title = explorer::title(l, w, target);
            match target {
                TreeTarget::Claim(_) => {
                    let (claim, version) = editor_strip::spoken(l, &title);
                    version.map_or(claim.clone(), |version| format!("{claim}, {version}"))
                }
                _ => title,
            }
        });
        let mut foot = (!narrow).then(|| region(ui, "status", places.status, egui::Vec2::ZERO));
        let status = foot
            .as_mut()
            .unwrap_or(ui)
            .scope(|ui| workbench_layout::status(ui, l, w, selected_title));
        parts.push((PartId::Status, status.response.rect));
        if !narrow {
            ui.advance_cursor_after_rect(area);
        }
        if let Some(panel) = b.panel_request.take() {
            window.apply(LayoutCommand::Show(panel));
            if narrow {
                self.drawer = panel.place() == Place::Left;
                if !self.drawer && window.enlarged() != Some(panel.place()) {
                    window.apply(LayoutCommand::Enlarge(panel.place()));
                }
            }
            ui.ctx().request_repaint();
        }
        if open_settings {
            self.drafts.shown = false;
            self.settings = true;
            ui.ctx().request_repaint();
        }
        self.inspect = inspect_record;
        state.search_field = b.browser_search;
        if state.search_field.is_some() {
            state.focus = b.browser_focus.take().map(Focus::Browser);
        }
        if recovered_dashboard {
            state.focus = Some(Focus::Dashboard);
        }
        let tree_intent = b.tree_action.take().or_else(|| {
            b.detail_action.take().map(|(target, action)| {
                explorer::Intent::Invoke(target, action, Box::new(workbench.explorer.origin()))
            })
        });
        if let Some(intent) = tree_intent {
            match intent {
                explorer::Intent::Select(target) => workbench.segment.select(target),
                explorer::Intent::Invoke(target, action, origin) => {
                    use explorer::Dispatch;
                    let origin = *origin;
                    match explorer::dispatch(w, &target, action) {
                        Some(Dispatch::Navigate(cmd)) => {
                            tree_native_origin = Some(ReturnFocus::Tree(origin));
                            tree_destination = Some(target);
                            b.out = Some(cmd);
                        }
                        Some(Dispatch::Page(page)) => {
                            next_page = Some((page, Some(ReturnFocus::Tree(origin))));
                            tree_destination = Some(target);
                        }
                        Some(Dispatch::Peek(page)) => {
                            workbench.preview = Some(page);
                            workbench.preview_return = None;
                            workbench.preview_tree_return = Some(origin);
                        }
                        Some(Dispatch::Source(file, page)) => {
                            workbench.explorer.reveal(w, &file, l);
                            window.apply(LayoutCommand::Show(Panel::Lab));
                            next_page = Some((page, Some(ReturnFocus::Tree(origin))));
                            tree_destination = Some(file);
                        }
                        Some(Dispatch::Setup(repo)) => {
                            workbench.focus = Some(ReturnFocus::Tree(origin));
                            self.setup_source = Some(repo);
                            self.settings = true;
                        }
                        None => {}
                    }
                }
            }
            ui.ctx().request_repaint();
        }
        let current = self.nav.current.clone();
        let selected = workbench
            .segment
            .selection()
            .filter(|target| !matches!(target, TreeTarget::Study(node) if node == &current.node))
            .and_then(|target| explorer::open_page(w, target))
            .or_else(|| active_tab.clone())
            .unwrap_or_else(|| pages::native_page(&current));
        if palette.is_open() {
            if workbench.palette_items.is_empty() {
                // The page in front, not `current`: opening a tab does not move that one.
                let front = active_tab
                    .clone()
                    .unwrap_or_else(|| pages::native_page(&current));
                let here = pages::context(w, &front, &current);
                workbench.palette_items = pages::palette_items(w, l, &here, &selected);
                let page = match &front {
                    Page::Claim(key) => key.resolve(w).map(|experiment| {
                        let alias = &experiment.evaluation.claim.alias;
                        format!("{} {alias}", l.t("Claim", "Teza"))
                    }),
                    _ => None,
                }
                .unwrap_or_else(|| front.title(l, w));
                workbench.palette_items.extend(workbench_palette::parts(
                    l,
                    &page,
                    page_sections::list(ui.ctx())
                        .into_iter()
                        .map(|section| (section.title, section.icon)),
                ));
                if can_acknowledge_visit {
                    workbench.palette_items.push(workbench_palette::Item {
                        title: l
                            .t("I have seen these changes", "Widziałem te zmiany")
                            .into(),
                        detail: String::new(),
                        aliases: l
                            .t("Widziałem te zmiany", "I have seen these changes")
                            .into(),
                        action: PaletteAction::SeenChanges,
                        shown: workbench_palette::command_shown(
                            &PaletteAction::SeenChanges,
                            l.t("I have seen these changes", "Widziałem te zmiany"),
                            l,
                        ),
                    });
                }
            }
            command = palette.draw(ui.ctx(), l, &workbench.palette_items);
        } else {
            workbench.palette_items.clear();
        }
        let mut reload = false;
        if let Some(action) = command {
            let origin = ui.memory(|m| m.focused()).map(ReturnFocus::Button);
            match action {
                PaletteAction::OpenDocument(key) => b.out = Some(Navigate::Document(key)),
                PaletteAction::Part(title) => page_sections::go(ui.ctx(), &title),
                PaletteAction::OpenProjected(page) | PaletteAction::OpenPoint(page) => {
                    next_page = Some((page, origin))
                }
                PaletteAction::OpenPage(
                    PageKind::Claim
                    | PageKind::Impact
                    | PageKind::Finding
                    | PageKind::Run
                    | PageKind::Object,
                ) => {
                    if !matches!(selected, Page::Workspace(..)) {
                        next_page = Some((selected.clone(), origin));
                    }
                }
                PaletteAction::OpenPage(kind) => {
                    let mut location = pages::context(w, &selected, &current);
                    if matches!(kind, PageKind::Lab | PageKind::Start) {
                        location.node.clone_from(&w.manifest.entry);
                    }
                    pin_comparison = kind == PageKind::Compare;
                    next_page = Some((Page::Workspace(kind, location), origin));
                }
                PaletteAction::Layout(action) => {
                    if narrow && action == LayoutCommand::Toggle(Place::Left) {
                        state.toggle_drawer(&mut self.drawer);
                        if self.drawer != window.visible(Place::Left) {
                            window.apply(action);
                        }
                    } else if hidden_bottom(narrow, action, &window) {
                        self.drawer = false;
                        window.apply(LayoutCommand::Enlarge(Place::Bottom));
                    } else {
                        window.apply(action);
                    }
                    if narrow {
                        match action {
                            LayoutCommand::Show(panel) if panel.place() == Place::Left => {
                                self.drawer = true
                            }
                            LayoutCommand::Toggle(Place::Left) => {
                                self.drawer = window.visible(Place::Left)
                            }
                            LayoutCommand::Show(panel) => {
                                self.drawer = false;
                                if window.enlarged() != Some(panel.place()) {
                                    window.apply(LayoutCommand::Enlarge(panel.place()));
                                }
                            }
                            _ => {}
                        }
                    }
                }
                PaletteAction::Split => {
                    if narrow {
                        self.message = l
                            .t(
                                "Splitting needs a wider window.",
                                "Podział wymaga szerszego okna.",
                            )
                            .into();
                        self.failed = false;
                    } else if workbench.split.is_some() {
                        workbench.split = None;
                    } else {
                        workbench.split = Some(SplitPane::new(
                            active_tab
                                .clone()
                                .unwrap_or_else(|| pages::native_page(&current)),
                        ));
                    }
                }
                PaletteAction::OpenSelected => next_page = Some((selected.clone(), origin)),
                PaletteAction::PeekSelected => {
                    workbench.preview_tree_return = None;
                    workbench.preview_return = ui.memory(|m| m.focused());
                    workbench.preview = Some(selected.clone());
                }
                PaletteAction::FindSelected => {
                    next_page = Some((
                        Page::Workspace(PageKind::Graph, pages::context(w, &selected, &current)),
                        origin,
                    ))
                }
                PaletteAction::FixSelected => {
                    problems::offer_fixes(ui.ctx());
                    window.apply(LayoutCommand::Show(Panel::Problems));
                    if narrow && window.enlarged() != Some(Place::Bottom) {
                        window.apply(LayoutCommand::Enlarge(Place::Bottom));
                        self.drawer = false;
                    }
                }
                PaletteAction::ShowParts => workbench.show_parts = !workbench.show_parts,
                PaletteAction::OpenSettings => {
                    self.drafts.shown = false;
                    self.settings = true;
                }
                PaletteAction::Reload => reload = true,
                PaletteAction::SeenChanges => b.acknowledge_visit = true,
                PaletteAction::Back => b.out = Some(Navigate::Back),
                PaletteAction::Forward => b.out = Some(Navigate::Forward),
                PaletteAction::ClosePage => {
                    close_page = active_tab.clone();
                    if close_page.is_none() {
                        b.out = current.document.clone().map(Navigate::Close);
                    }
                }
            }
            ui.ctx().request_repaint();
        }
        if let Some(item) = &workbench.preview {
            let chosen = match quick {
                Some(chosen) => chosen,
                // Chosen after the page was drawn: the card stands in it from the next frame.
                None if page_shown => {
                    ui.ctx().request_repaint();
                    editor_strip::Quick::Stay
                }
                None => editor_strip::quick_look_over(ui, l, w, item, &parts),
            };
            if chosen == editor_strip::Quick::Open {
                next_page = Some((
                    item.clone(),
                    workbench.preview_return.take().map(ReturnFocus::Button),
                ));
                workbench.preview = None;
                workbench.preview_tree_return = None;
                ui.ctx().request_repaint();
            } else if chosen == editor_strip::Quick::Close
                || (!palette.is_open() && ui.input(|input| input.key_pressed(egui::Key::Escape)))
            {
                workbench.preview = None;
                if let Some(id) = workbench.preview_return.take() {
                    ui.memory_mut(|m| m.request_focus(id));
                }
                if let Some(origin) = workbench.preview_tree_return.take() {
                    workbench.explorer.restore(origin);
                    ui.ctx().request_repaint();
                }
            }
        }
        if b.show_parts_request {
            workbench.show_parts = true;
        }
        if workbench.show_parts {
            // The bars get no strip: they are too thin to carry one without hiding what is in them.
            parts.retain(|(part, _)| {
                !matches!(part, PartId::TopBar | PartId::Rail | PartId::Status)
            });
            if parts_overlay::show(ui, l, &parts) {
                workbench.show_parts = false;
            }
        } else {
            parts_overlay::closed(ui.ctx());
        }
        if let Some(tab) = close_page {
            if page.as_ref().is_some_and(|active| active.same_tab(&tab)) {
                // Back past the earlier places of the same tab; the strip drops it below.
                while workbench
                    .segment
                    .page()
                    .is_some_and(|shown| shown.same_tab(&tab))
                {
                    if !workbench.step(false) {
                        workbench.leave(&tab);
                    }
                }
            } else if active_tab
                .as_ref()
                .is_some_and(|active| active.same_tab(&tab))
            {
                b.out = Some(Navigate::Node(current.node.clone()));
            }
            workbench.tabs.retain(|other| !other.same_tab(&tab));
            ui.ctx().request_repaint();
        }
        let Board {
            links,
            out,
            history_origin,
            browser_origin,
            acknowledge_visit,
            store_action,
            open_checks,
            draft_request,
            draft_sample,
            draft_scope,
            ..
        } = b;
        if let Some((page, origin)) = next_page {
            if narrow {
                if let Some(place) = window.enlarged() {
                    window.apply(LayoutCommand::Enlarge(place));
                }
            }
            if pin_comparison {
                if let Page::Workspace(PageKind::Compare, loc) = &page {
                    if let Some(panel) = self.comparison.as_ref().filter(|panel| panel.matches(loc))
                    {
                        workbench.remember_comparison(loc, panel);
                    }
                }
            }
            if workbench.open(page, origin) {
                self.nav.forward.clear();
            }
            if let Some(target) = tree_destination.take() {
                workbench.segment.select(target);
            }
            self.drawer = false;
            ui.ctx().request_repaint();
        }
        if widgets::content_asked(ui) && narrow {
            if let Some(place) = window.enlarged() {
                window.apply(LayoutCommand::Enlarge(place));
            }
        }
        if acknowledge_visit {
            self.acknowledge_workbench_visit(w);
        }
        if reload && self.pending.is_none() {
            self.reload();
        }
        if let Some(action) = store_action {
            self.run_store(w, Some(action));
        }
        if open_checks {
            self.drafts.shown = false;
            self.settings = false;
            self.inbox.close();
            self.checks.shown = true;
        }
        if draft_request && self.replay.is_none() {
            self.drafts.shown = true;
            self.settings = false;
            self.checks.shown = false;
            self.inbox.close();
        }
        if let Some((study, scope)) = draft_scope.filter(|_| self.replay.is_none()) {
            if let Err(e) = self.draft_with_scope(w, &study, &scope) {
                self.error(e)
            }
        }
        if let Some(sample) = draft_sample {
            if let Err(e) = self.draft_from_finding(w, &sample) {
                self.error(e)
            }
        }
        if let Some(path) = compare {
            self.compare_archive(w, path);
        } else if let Some((selection, experiment)) = links {
            if let Err(e) = self.inspect_links(w, l, selection, experiment.as_deref()) {
                self.error(e)
            }
        } else if let Some(mut cmd) = out {
            let history_step = match cmd {
                Navigate::Back => Some(HistoryStep::Back { restore_drawer }),
                Navigate::Forward => Some(HistoryStep::Forward),
                _ => None,
            };
            if history_step.is_some() && workbench.step(matches!(cmd, Navigate::Forward)) {
                self.drawer = narrow && matches!(workbench.focus, Some(ReturnFocus::Tree(_)));
                if narrow && workbench.segment.page().is_some() {
                    if let Some(place) = window.enlarged() {
                        window.apply(LayoutCommand::Enlarge(place));
                    }
                }
                ui.ctx().request_repaint();
                ui.data_mut(|data| {
                    data.insert_temp(state_id, state);
                    data.insert_temp(palette_id, palette);
                });
                if window != initial_layout {
                    self.prefs
                        .layouts
                        .insert(layout_key, SavedEntry::Known(window));
                }
                self.remember_workbench(w, &workbench);
                self.workbench = workbench;
                return;
            }
            let origin = history_origin.map(Focus::ExperimentHistory).or_else(|| {
                if narrow {
                    browser_origin.map(Focus::Browser)
                } else {
                    None
                }
            });
            let previous = self.nav.current.clone();
            workbench.capture_tree(tree_native_origin.as_ref());
            let switch = match &cmd {
                Navigate::Node(node)
                    if page.as_ref().map_or(previous.node.as_str(), Page::node) != node =>
                {
                    Some(node.clone())
                }
                _ => None,
            };
            if let Some(node) = &switch {
                if let Some(target) = workbench.project_target(&previous, node) {
                    cmd = target;
                }
            }
            let sample_run = open_sample;
            let activates_native = matches!(
                cmd,
                Navigate::Node(_) | Navigate::Document(_) | Navigate::Experiment { .. }
            );
            if let Err(e) = self.nav.apply(w, cmd) {
                self.error(e)
            } else if previous != self.nav.current || history_step.is_none() {
                let changed_location = previous != self.nav.current;
                if !changed_location
                    && activates_native
                    && workbench.show_native(sample_run.clone(), tree_native_origin.clone())
                {
                    self.nav.forward.clear();
                }
                self.drawer = state.moved(&self.nav, previous, history_step, origin) && narrow;
                {
                    if changed_location
                        && matches!(page, Some(Page::Run(..)))
                        && sample_run.is_some()
                    {
                        workbench.segment.set_focus(ReturnFocus::Link);
                    } else if let Some(origin) = sample_view_origin {
                        workbench.segment.set_focus(origin);
                    } else if changed_location {
                        if let Some(origin) = tree_native_origin {
                            workbench.segment.set_focus(origin);
                        }
                    }
                    workbench.moved(&self.nav, history_step, sample_run);
                    if let Some(node) = switch {
                        workbench.restore_project(&node);
                        if let Some(target) = workbench.segment.selection().cloned() {
                            workbench.explorer.reveal(w, &target, l);
                            workbench.explorer.cancel_focus();
                        }
                    } else if let Some(target) = tree_destination.take() {
                        workbench.segment.select(target);
                    }
                    workbench.capture_tree(None);
                    self.drawer |= narrow && matches!(workbench.focus, Some(ReturnFocus::Tree(_)));
                }
                ui.ctx().request_repaint();
            }
        }
        ui.data_mut(|data| {
            data.insert_temp(state_id, state);
            data.insert_temp(palette_id, palette);
        });
        if window != initial_layout {
            self.prefs
                .layouts
                .insert(layout_key, SavedEntry::Known(window));
        }
        self.remember_workbench(w, &workbench);
        self.workbench = workbench;
    }
}

/// The sizes of the places (`components/shell/window.json` of the mockup). The sides give way
/// only when the pages would keep less than `CENTER_LEAST`.
pub(super) const LEFT_WIDTH: f32 = 300.;
pub(super) const RIGHT_WIDTH: f32 = 320.;
pub(super) const BOTTOM_HEIGHT: f32 = 230.;
pub(super) const CENTER_LEAST: f32 = 420.;

/// Where the places of the research window stand, for what the layout shows.
fn frame_of(
    area: egui::Rect,
    window: &workbench_layout::Layout,
    split: bool,
) -> look::workbench::Frame {
    let size = area.size();
    let enlarged = window.enlarged();
    let width = |place| {
        window.visible(place).then(|| match place {
            _ if enlarged == Some(place) => size.x * 0.40,
            Place::Right => RIGHT_WIDTH,
            _ => LEFT_WIDTH,
        })
    };
    let bottom = window.visible(Place::Bottom).then(|| {
        if enlarged == Some(Place::Bottom) {
            size.y * 0.57
        } else {
            BOTTOM_HEIGHT.min(size.y * 0.4)
        }
    });
    look::workbench::frame(
        area,
        &look::workbench::Open {
            status: look::status_bar::height(),
            left: width(Place::Left),
            right: width(Place::Right),
            bottom,
            center_least: if split { 540. } else { CENTER_LEAST },
            ..Default::default()
        },
    )
}

/// In a narrow window an open bottom panel shows only when it takes the page.
fn hidden_bottom(narrow: bool, action: LayoutCommand, window: &workbench_layout::Layout) -> bool {
    narrow
        && action == LayoutCommand::Toggle(Place::Bottom)
        && window.visible(Place::Bottom)
        && window.enlarged() != Some(Place::Bottom)
}

/// A place of the window: ids of its own, drawn and clipped inside `rect`.
pub(super) fn region(ui: &mut Ui, salt: &str, rect: egui::Rect, margin: egui::Vec2) -> Ui {
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .scope_id(ui.scope_id().with(("place", salt)))
            .max_rect(rect.shrink2(margin))
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    child
}

/// The body of a panel that does not place its own rows yet, inside a margin.
fn padded(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(8, 6))
        .show(ui, add);
}

/// The body of a panel under its head, with nothing between them. A panel whose rows reach the
/// edges (`own`) gets the whole place; each of its parts keeps its own distance from the edges.
fn body(ui: &mut Ui, own: bool, add: impl FnOnce(&mut Ui)) {
    ui.add_space(-ui.spacing().item_spacing.y);
    // What stands in a panel is dense, wherever the panel stands.
    look::dense(ui, |ui| {
        if own {
            add(ui);
        } else {
            padded(ui, add);
        }
    });
}

/// The panels that keep their own distance from the edges, as the mockup does: rows and heads
/// reach them, and sentences bring the inset of `look::stack`. Only Details is not listed: it
/// stands in the right place and takes its inset from `look::stack::side`.
fn places_rows(panel: Panel) -> bool {
    matches!(
        panel,
        Panel::Lab
            | Panel::Find
            | Panel::Records
            | Panel::Changes
            | Panel::Checks
            | Panel::Review
            | Panel::Problems
            | Panel::Results
            | Panel::Decisions
            | Panel::Tasks
            | Panel::Log
            | Panel::Work
    )
}

/// The open pages in one row that scrolls sideways.
/// The project before the tabs of a narrow window: clear of the edge, and whole or not at all.
fn project_name(ui: &mut Ui, name: &str) {
    ui.add_space(theme::space::M());
    let words = egui::WidgetText::from(egui::RichText::new(name).strong());
    let wrap = Some(egui::TextWrapMode::Extend);
    let width = words.into_galley(ui, wrap, f32::INFINITY, egui::TextStyle::Body);
    let room = egui::Rect::from_min_size(ui.cursor().min, width.size());
    let clip = ui.clip_rect();
    if look::editor_tab::shown_in_part(ui, room) {
        ui.set_clip_rect(egui::Rect::NOTHING);
    }
    ui.strong(name);
    ui.set_clip_rect(clip);
}

fn tab_row(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    egui::ScrollArea::horizontal()
        .id_salt("compact-tabs")
        .max_height(crate::solution::look::editor_tab::height())
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                // The row is as tall as a tab from the start, so what comes first sits level with it.
                ui.set_min_height(crate::solution::look::editor_tab::height());
                add(ui)
            });
        });
}

fn scroll(ui: &mut Ui, id: impl std::hash::Hash + std::fmt::Debug, draw: impl FnOnce(&mut Ui)) {
    egui::ScrollArea::vertical()
        .id_salt(id)
        .auto_shrink([false, false])
        .show(ui, draw);
}

impl Board<'_> {
    fn utility_link(&mut self, ui: &mut Ui, panel: Panel, label: &str, page: Page) {
        let response = widgets::reveal_focus(ui.link(label));
        self.utility_follow(response, panel, page);
    }

    /// What a link or an entry that leads to a page does, however it is drawn.
    fn utility_follow(&mut self, response: egui::Response, panel: Panel, page: Page) {
        if self
            .restore_utility
            .as_ref()
            .is_some_and(|(source, target)| {
                // One tab holds every point of a data set, but each point has its own link.
                *source == panel
                    && (*target == page
                        || matches!(page, Page::Sample(..)) && target.same_tab(&page))
            })
        {
            self.restore_utility = None;
            response.request_focus();
            response.scroll_to_me(None);
        }
        if response.clicked() {
            self.page_out = Some((page, response.id));
            self.page_panel = Some(panel);
        }
    }

    fn draw_explorer_details(
        &mut self,
        ui: &mut Ui,
        target: &TreeTarget,
        surface: explorer::Surface,
    ) {
        if surface == explorer::Surface::Page {
            if let TreeTarget::DeclaredData(_, key) = target {
                if data_schema::show(ui, self.l, self.w, key) {
                    return;
                }
            }
        }
        if let Some((target, action, _)) = explorer::details(ui, self.l, self.w, target, surface) {
            self.detail_action = Some((target, action));
        }
    }

    fn title(&self, id: &str) -> String {
        self.w
            .manifest
            .nodes
            .iter()
            .find(|n| n.id == id)
            .map_or_else(|| id.to_owned(), |n| n.name.clone())
    }
    fn label(&self, d: &Document) -> String {
        record_label(self.w, d)
    }
    fn row(&mut self, ui: &mut Ui, key: &str) {
        self.document_row(ui, key, false);
    }

    fn document_row(&mut self, ui: &mut Ui, key: &str, browser: bool) {
        let d = &self.w.view.documents[key];
        let label = self.label(d);
        let title = d.fields.get("title").cloned();
        ui.push_id(key, |ui| {
            let selected = self.nav.current.document.as_deref() == Some(key);
            let command = Navigate::Document(key.to_owned());
            if browser {
                let mut row = look::result_row::ResultRow::new(&label);
                row.icon = Some((
                    crate::icons::of(crate::icons::Thing::File),
                    look::Ink::Other,
                ));
                row.detail = title.as_deref().unwrap_or_default();
                row.selected = selected;
                self.browser_action(ui, &row, command, BrowserTarget::Document(key.into()));
            } else {
                action(ui, selected, &label, command, &mut self.out);
                if let Some(title) = &title {
                    ui.weak(title);
                }
            }
        });
    }
    fn browser(
        &mut self,
        ui: &mut Ui,
        w: &Arc<SolutionView>,
        q: &mut String,
        all: &mut bool,
        lists: &mut lists::Lists,
        tree: impl FnOnce(&mut Ui, &mut Self),
    ) {
        let l = self.l;
        let search = widgets::reveal_focus(ui.add(
            egui::TextEdit::singleline(q)
                .hint_text(l.t("Search…", "Szukaj…"))
                .desired_width(f32::INFINITY),
        )).accessible_name(l.t("Search research", "Szukaj w badaniach")).on_hover_text(l.t(
            "Ctrl+K · Search documents, experiments, claims, studies, views, or exact sample IDs",
            "Ctrl+K · Szukaj dokumentów, eksperymentów, twierdzeń, badań, widoków lub dokładnego ID próbki",
        ));
        self.browser_search = Some(search.id);
        if self.browser_focus == Some(BrowserTarget::Search) {
            Self::restore_browser_focus(search.clone());
            self.browser_focus = None;
        }
        let scope_changed =
            widgets::reveal_focus(ui.checkbox(all, l.t("Whole solution", "Całe rozwiązanie")))
                .changed();
        if search.changed() || scope_changed {
            self.browser_focus = None;
        }
        where_used::show(self, ui, q);
        tree(ui, self);
        let scope = if *all {
            &self.w.manifest.entry
        } else {
            &self.nav.current.node
        };
        let hits = match lists.search(ui.ctx(), w, scope, q) {
            lists::Status::Ready(hits) => hits,
            lists::Status::Searching => {
                ui.label(l.t("Searching research…", "Wyszukiwanie w badaniach…"));
                return;
            }
            lists::Status::Unavailable => {
                ui.label(l.t("Search unavailable", "Wyszukiwanie niedostępne"));
                if self.browser_focus.take().is_some() {
                    Self::restore_browser_focus(search);
                }
                return;
            }
        };
        if !self.w.manifest.experiments.is_empty() {
            let hits = &hits.experiments;
            crate::solution::look::label(
                ui,
                &format!(
                    "{} · {}",
                    l.t("Experiment results", "Wyniki eksperymentów"),
                    hits.len()
                ),
            );
            let page = ("experiment-results", scope, q.trim());
            if let Some(BrowserTarget::Experiment(id, view, sample)) = &self.browser_focus {
                if let Some(rank) = hits.iter().position(|hit| {
                    &hit.experiment == id && &hit.view == view && &hit.sample == sample
                }) {
                    widgets::show_item(ui, page, rank);
                }
            }
            let range = widgets::page_with_labels(
                ui,
                page,
                hits.len(),
                l.t("Previous experiments", "Poprzednie eksperymenty"),
                l.t("Next experiments", "Następne eksperymenty"),
            );
            for hit in &hits[range] {
                self.experiment_hit(ui, hit);
            }
        }
        let hits = &hits.documents;
        crate::solution::look::label(
            ui,
            &format!("{} · {}", l.t("Documents", "Dokumenty"), hits.len()),
        );
        let page = (&scope, q.as_str());
        if let Some(BrowserTarget::Document(key)) = &self.browser_focus {
            if let Some(rank) = hits.iter().position(|hit| hit == key) {
                widgets::show_item(ui, page, rank);
            }
        }
        let range = widgets::page(ui, l, page, hits.len());
        for k in &hits[range] {
            self.document_row(ui, k, true);
        }
        if self.browser_focus.take().is_some() {
            Self::restore_browser_focus(search);
        }
    }

    fn experiment_hit(&mut self, ui: &mut Ui, hit: &lists::ExperimentHit) {
        use pulse::command::ExperimentFocus;

        let detail = hit.claim.as_ref().map_or_else(
            || hit.study.clone(),
            |claim| format!("{} · {claim}", hit.study),
        );
        let label = if let Some(sample) = &hit.sample {
            format!("{} · {} · {sample}", hit.experiment, hit.view)
        } else if hit.view.is_empty() {
            format!(
                "{} · {}",
                hit.experiment,
                self.l.t("Unavailable", "Niedostępny")
            )
        } else {
            format!("{} · {}", hit.experiment, hit.view)
        };
        let selected = self.nav.current.experiment.as_ref().is_some_and(|focus| {
            focus.id == hit.experiment && focus.view == hit.view && focus.sample == hit.sample
        });
        ui.push_id((&hit.experiment, &hit.view, &hit.sample), |ui| {
            let mut row = look::result_row::ResultRow::new(&label);
            row.icon = Some((
                crate::icons::of(crate::icons::Thing::Experiment),
                look::Ink::Experiment,
            ));
            row.detail = &detail;
            row.selected = selected;
            self.browser_action(
                ui,
                &row,
                Navigate::Experiment {
                    node: hit.node.clone(),
                    focus: ExperimentFocus {
                        id: hit.experiment.clone(),
                        view: hit.view.clone(),
                        sample: hit.sample.clone(),
                        rank: None,
                    },
                },
                BrowserTarget::Experiment(
                    hit.experiment.clone(),
                    hit.view.clone(),
                    hit.sample.clone(),
                ),
            );
        });
    }

    fn browser_action(
        &mut self,
        ui: &mut Ui,
        row: &look::result_row::ResultRow<'_>,
        command: Navigate,
        target: BrowserTarget,
    ) {
        let response = look::result_row::result_row(ui, row);
        if self.browser_focus.as_ref() == Some(&target) {
            Self::restore_browser_focus(response.clone());
            self.browser_focus = None;
        }
        if response.clicked() {
            self.out = Some(command);
            self.browser_origin = Some(target);
        }
    }

    fn restore_browser_focus(response: egui::Response) {
        response.request_focus();
        response.scroll_to_me(None);
    }
}
