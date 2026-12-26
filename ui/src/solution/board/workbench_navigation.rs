use super::{
    review_page::ReviewKey,
    workbench::{ClaimKey, TreeTarget},
    *,
};
use crate::solution::workbench_layout::PageKind;
use pulse::command::{ExperimentFocus, Location};
use std::{collections::BTreeMap, sync::Weak};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(in crate::solution) enum Page {
    Claim(ClaimKey),
    ClaimCompare(ClaimKey),
    ClaimImpact(ClaimKey),
    Finding(ClaimKey, String),
    Review(ReviewKey),
    Run(ClaimKey, lineage::HistoryTarget),
    Sample(Location, lineage::HistoryTarget),
    Explorer(TreeTarget, Location),
    Workspace(PageKind, Location),
}

impl Page {
    pub fn kind(&self) -> PageKind {
        match self {
            Self::Claim(_) => PageKind::Claim,
            Self::ClaimCompare(_) => PageKind::Compare,
            Self::ClaimImpact(_) => PageKind::Impact,
            Self::Finding(..) => PageKind::Finding,
            Self::Review(_) => PageKind::Review,
            Self::Run(..) => PageKind::Run,
            Self::Sample(..) => PageKind::Data,
            Self::Explorer(..) => PageKind::Object,
            Self::Workspace(kind, _) => *kind,
        }
    }

    pub fn node(&self) -> &str {
        match self {
            Self::Claim(key)
            | Self::ClaimCompare(key)
            | Self::ClaimImpact(key)
            | Self::Finding(key, _)
            | Self::Run(key, _) => &key.node,
            Self::Review(key) => &key.node,
            Self::Workspace(_, location) | Self::Explorer(_, location) => &location.node,
            Self::Sample(location, _) => &location.node,
        }
    }

    pub fn title(&self, l: Lang, w: &SolutionView) -> String {
        match self {
            Self::Claim(key) => key.label(),
            Self::ClaimCompare(key) | Self::ClaimImpact(key) => {
                format!("{} · {}", self.kind().title(l), key.label())
            }
            Self::Finding(_, id) => id.clone(),
            Self::Review(key) => format!(
                "{} · {} {}",
                PageKind::Review.title(l),
                l.t("point", "punkt"),
                key.sample
            ),
            Self::Run(_, run) => run.run.clone(),
            Self::Sample(location, _) => location
                .experiment
                .as_ref()
                .and_then(point_or_view)
                .map_or_else(|| PageKind::Data.title(l).into(), str::to_owned),
            Self::Explorer(target @ TreeTarget::DeclaredData(node, _), _) => {
                format!(
                    "{} · {}",
                    explorer::title(l, w, target),
                    explorer::title(l, w, &TreeTarget::Study(node.clone()))
                )
            }
            Self::Explorer(target, _) => explorer::title(l, w, target),
            Self::Workspace(
                PageKind::History,
                Location {
                    experiment: Some(focus),
                    ..
                },
            ) if w.view.experiments.contains_key(&focus.id) => {
                let alias = &w.view.experiments[&focus.id].evaluation.claim.alias;
                format!("{} {alias}", l.t("History of claim", "Historia tezy"))
            }
            Self::Workspace(kind, location) => {
                let id = match kind {
                    PageKind::Formula => {
                        location.experiment.as_ref().map(|focus| focus.id.as_str())
                    }
                    PageKind::Data => location.experiment.as_ref().and_then(point_or_view),
                    PageKind::Record => location
                        .document
                        .as_ref()
                        .and_then(|key| w.view.documents.get(key))
                        .map(|d| d.id.as_str()),
                    _ => None,
                };
                let title = kind.title(l);
                let project = (*kind == PageKind::Project)
                    .then(|| w.manifest.nodes.iter().find(|n| n.id == location.node))
                    .flatten();
                match (project, id) {
                    (Some(project), _) => format!("{title} {}", project.name),
                    (None, Some(id)) => format!("{title} · {id}"),
                    (None, None) => title.to_owned(),
                }
            }
        }
    }

    fn normalize(&mut self) {
        if let Self::Workspace(kind, location) = self {
            if matches!(kind, PageKind::Record | PageKind::Graph | PageKind::History) {
                location.sample = None;
                if *kind == PageKind::Record {
                    location.experiment = None;
                } else if let Some(experiment) = &mut location.experiment {
                    experiment.view.clear();
                    experiment.sample = None;
                    experiment.rank = None;
                }
            }
            if matches!(
                kind,
                PageKind::Lab
                    | PageKind::Project
                    | PageKind::Review
                    | PageKind::Help
                    | PageKind::Framework
                    | PageKind::Start
                    | PageKind::Followups
            ) {
                location.document = None;
                location.sample = None;
                location.experiment = None;
            }
            if *kind == PageKind::Formula {
                location.document = None;
                location.sample = None;
                if let Some(experiment) = &mut location.experiment {
                    experiment.view.clear();
                    experiment.sample = None;
                    experiment.rank = None;
                }
            }
        }
    }

    pub fn same_tab(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Sample(a, run), Self::Sample(b, other_run)) => {
                run == other_run
                    && a.experiment.as_ref().and_then(|e| e.sample.as_ref())
                        == b.experiment.as_ref().and_then(|e| e.sample.as_ref())
            }
            (Self::Workspace(PageKind::Data, a), Self::Workspace(PageKind::Data, b)) => {
                match (&a.experiment, &b.experiment) {
                    (Some(x), Some(y)) => a.node == b.node && x.id == y.id,
                    _ => self == other,
                }
            }
            _ => self == other,
        }
    }
}

/// The name of a tab as the tab bar shows it.
pub(super) fn tab_label(l: Lang, w: &SolutionView, tabs: &[Page], tab: &Page) -> String {
    let title = tab.title(l, w);
    if let Page::Finding(key, id) = tab {
        let target = TreeTarget::Finding(key.clone(), id.clone());
        // A bare code does not say what kind of thing the tab holds.
        let name = explorer::naming(w, &target).name.map(str::to_owned);
        return name.unwrap_or_else(|| format!("{} {title}", l.t("Result", "Wynik")));
    }
    if let Page::ClaimCompare(key) = tab {
        // Two comparisons keep the codes that tell them apart.
        let shared = tabs
            .iter()
            .any(|other| other != tab && matches!(other, Page::ClaimCompare(_)));
        // The page also counts local checks, which are not known here: only a history that lists
        // the version just before is sure to name the same pair as the page.
        let versions = key.resolve(w).and_then(|experiment| {
            let now = experiment.evaluation.claim.revision;
            super::claim_compare::declared(experiment)?
                .revision_history
                .iter()
                .any(|entry| entry.revision == now - 1)
                .then_some((now - 1, now))
        });
        if let Some((before, now)) = versions.filter(|_| !shared) {
            let words = l.t("Compare version", "Porównanie wersji");
            return format!("{words} {before} {} {now}", l.t("and", "i"));
        }
    }
    if matches!(tab, Page::Claim(_)) {
        let (claim, _) = super::editor_strip::spoken(l, &title);
        // Two versions of one claim keep the number that tells them apart.
        let shared = tabs.iter().any(|other| {
            other != tab
                && matches!(other, Page::Claim(_))
                && super::editor_strip::spoken(l, &other.title(l, w)).0 == claim
        });
        if !shared {
            return claim;
        }
    }
    title
}

/// The point a page of measurements shows, else its view; an empty name is none.
fn point_or_view(focus: &ExperimentFocus) -> Option<&str> {
    focus
        .sample
        .as_deref()
        .filter(|sample| !sample.is_empty())
        .or(Some(focus.view.as_str()))
        .filter(|id| !id.is_empty())
}

#[allow(clippy::large_enum_variant)] // one value per frame; boxing buys nothing
#[derive(Clone)]
pub(super) enum ReturnFocus {
    Tree(explorer::TreeReturn),
    Button(egui::Id),
    UtilityPanel(Panel, Page),
    WorkPanel,
    Link,
    View(String),
}

#[derive(Clone, Default)]
struct Visit {
    page: Option<Page>,
    run: Option<lineage::HistoryTarget>,
    selection: Option<TreeTarget>,
    focus: Option<ReturnFocus>,
    tree: Option<explorer::TreeReturn>,
}

// Each native location can contain a sequence of projected pages. Native
// navigation still validates and stores the experiment view and sample cursor.
#[derive(Clone, Default)]
pub(super) struct Segment {
    current: Visit,
    back: Vec<Visit>,
    forward: Vec<Visit>,
}

impl Segment {
    pub fn page(&self) -> Option<&Page> {
        self.current.page.as_ref()
    }
    pub fn selection(&self) -> Option<&TreeTarget> {
        self.current.selection.as_ref()
    }
    pub fn run(&self) -> Option<&lineage::HistoryTarget> {
        self.current.run.as_ref()
    }
    pub fn select(&mut self, target: TreeTarget) {
        self.current.selection = Some(target);
    }
    pub fn set_focus(&mut self, focus: ReturnFocus) {
        self.current.focus = Some(focus);
    }
    pub fn can_step(&self, forward: bool) -> bool {
        if forward {
            !self.forward.is_empty()
        } else {
            !self.back.is_empty()
        }
    }

    fn open(
        &mut self,
        page: Option<Page>,
        run: Option<lineage::HistoryTarget>,
        origin: Option<ReturnFocus>,
    ) -> bool {
        if self.current.page == page && self.current.run == run {
            return false;
        }
        self.current.focus = origin;
        let next = Visit {
            page,
            run,
            selection: self.current.selection.clone(),
            focus: None,
            tree: None,
        };
        self.back.push(std::mem::replace(&mut self.current, next));
        self.forward.clear();
        true
    }

    fn step(&mut self, forward: bool) -> bool {
        let (from, to) = if forward {
            (&mut self.forward, &mut self.back)
        } else {
            (&mut self.back, &mut self.forward)
        };
        let Some(next) = from.pop() else { return false };
        to.push(std::mem::replace(&mut self.current, next));
        true
    }
}

#[derive(Default)]
pub(in crate::solution) struct Workbench {
    workspace: Weak<SolutionView>,
    position: Option<(usize, Location)>,
    prior: BTreeMap<usize, Segment>,
    pub(super) segment: Segment,
    projects: BTreeMap<String, (Location, Visit)>,
    pub tabs: Vec<Page>,
    pub(super) split: Option<SplitPane>,
    pub(super) explorer: explorer::State,
    pub preview: Option<Page>,
    pub(super) preview_return: Option<egui::Id>,
    pub(super) preview_tree_return: Option<explorer::TreeReturn>,
    pub(super) palette_items: Vec<workbench_palette::Item>,
    pub(super) comparisons: Vec<(Location, comparison::ComparisonPanel)>,
    pub show_parts: bool,
    pub(super) focus: Option<ReturnFocus>,
    /// The page the window put in front by itself, until a page is opened.
    unasked: Option<Page>,
}

#[derive(Clone)]
pub(super) struct SplitPane {
    pub current: Page,
    pub focus: Option<egui::Id>,
    back: Vec<(Page, Option<egui::Id>)>,
    forward: Vec<(Page, Option<egui::Id>)>,
}

impl SplitPane {
    pub fn new(current: Page) -> Self {
        Self {
            current,
            focus: None,
            back: Vec::new(),
            forward: Vec::new(),
        }
    }

    pub fn open(&mut self, next: Page, origin: Option<egui::Id>) {
        if self.current != next {
            self.back
                .push((std::mem::replace(&mut self.current, next), origin));
            self.forward.clear();
        }
    }

    pub fn can_step(&self, forward: bool) -> bool {
        if forward {
            !self.forward.is_empty()
        } else {
            !self.back.is_empty()
        }
    }

    pub fn step(&mut self, forward: bool) {
        let (from, to) = if forward {
            (&mut self.forward, &mut self.back)
        } else {
            (&mut self.back, &mut self.forward)
        };
        if let Some((page, focus)) = from.pop() {
            to.push((
                std::mem::replace(&mut self.current, page),
                self.focus.take(),
            ));
            self.focus = focus;
        }
    }
}

impl Workbench {
    pub(super) fn resumable_page(&self, _w: &SolutionView, current: &Location) -> Option<Page> {
        match self.segment.page() {
            Some(Page::Workspace(PageKind::Start, _)) => self
                .segment
                .back
                .iter()
                .rev()
                .filter_map(|visit| visit.page.as_ref())
                .find(|page| page.kind() != PageKind::Start)
                .or_else(|| self.tabs.iter().find(|page| page.kind() == PageKind::Claim))
                .cloned()
                .or_else(|| Some(super::pages::native_page(current))),
            Some(page) => Some(page.clone()),
            None => self
                .segment
                .run()
                .map(|run| Page::Sample(current.clone(), run.clone()))
                .or_else(|| Some(super::pages::native_page(current))),
        }
    }

    pub(super) fn restore_resume(
        &mut self,
        page: Option<Page>,
        selection: Option<TreeTarget>,
        run: Option<lineage::HistoryTarget>,
        w: &Arc<SolutionView>,
        nav: &Navigation,
    ) {
        self.reconcile(w, nav);
        // Start stays a tab over a restart; the saved page opens in front of it.
        self.tab(Page::Workspace(
            PageKind::Start,
            Location {
                node: w.manifest.entry.clone(),
                ..Location::default()
            },
        ));
        if let Some(page) = page {
            self.open(page, None);
        }
        self.segment.current.run = run;
        self.segment.current.selection = selection;
        self.unasked = self.segment.page().cloned();
    }

    /// The page in front as one to list among the recent ones; none while it is the page the
    /// window put there by itself.
    pub(super) fn opened_page(&self, current: &Location) -> Option<Page> {
        let page = self.segment.page().cloned().unwrap_or_else(|| {
            self.segment.run().map_or_else(
                || super::pages::native_page(current),
                |run| Page::Sample(current.clone(), run.clone()),
            )
        });
        (self.unasked.as_ref() != Some(&page)).then_some(page)
    }

    pub fn unavailable_pin(
        &self,
        old: &SolutionView,
        new: &SolutionView,
        l: Lang,
    ) -> Option<String> {
        let current = self.segment.page();
        let run = match current {
            Some(Page::Sample(_, run)) => Some(run),
            _ => self.segment.run(),
        };
        let sample_run = run.and_then(|run| {
            let exp = old.view.experiments.get(&run.experiment)?;
            Some(TreeTarget::Run(ClaimKey::new(exp), run.clone()))
        });
        let active =
            current.map(|page| explorer::active_target(old, Some(page), &Location::default()));
        let target = sample_run
            .as_ref()
            .into_iter()
            .chain(active.as_ref())
            .chain(self.segment.selection())
            .find(|target| explorer::lost_pin(old, new, target))?;
        Some(format!(
            "{} · {}",
            l.t("Pinned version unavailable", "Przypięta wersja niedostępna"),
            explorer::title(l, old, target)
        ))
    }

    pub(in crate::solution) fn remember_comparison(
        &mut self,
        location: &Location,
        panel: &comparison::ComparisonPanel,
    ) {
        if let Some((_, held)) = self.comparisons.iter_mut().find(|(loc, _)| loc == location) {
            *held = panel.clone();
        } else {
            self.comparisons.push((location.clone(), panel.clone()));
        }
    }

    pub(in crate::solution) fn active_compare_location(&self) -> Option<&Location> {
        match self.segment.page() {
            Some(Page::Workspace(PageKind::Compare, location)) => Some(location),
            _ => None,
        }
    }

    /// The page of the tab in front; a run shown by the location itself has a tab too.
    fn front(&self) -> Option<Page> {
        self.segment.page().cloned().or_else(|| {
            let run = self.segment.run()?;
            let (_, location) = self.position.as_ref()?;
            Some(Page::Sample(location.clone(), run.clone()))
        })
    }

    /// Keeps, after the same lab was read again, the tabs that still name something and the
    /// one in front. `records` are the record tabs from before; the closed names come back.
    pub fn reread(
        &mut self,
        old: &Arc<SolutionView>,
        new: &Arc<SolutionView>,
        nav: &Navigation,
        records: &[String],
        l: Lang,
    ) -> Vec<String> {
        // A workbench that has not drawn this lab may still hold the tabs of another one.
        if self.workspace.as_ptr() != Arc::as_ptr(old) {
            return Vec::new();
        }
        let mut closed: Vec<String> = records
            .iter()
            .filter(|key| !new.view.documents.contains_key(*key))
            .filter_map(|key| old.view.documents.get(key))
            .map(|document| super::record_label(old, document))
            .collect();
        let front = self.front();
        let mut kept = Vec::new();
        for tab in &self.tabs {
            match super::resume::reread_page(tab, old, new) {
                Some(page) => kept.push(page),
                None => closed.push(tab_label(l, old, &self.tabs, tab)),
            }
        }
        let still = front
            .as_ref()
            .and_then(|page| super::resume::reread_page(page, old, new));
        *self = Self {
            workspace: Arc::downgrade(new),
            position: Some((nav.history.len(), nav.current.clone())),
            tabs: kept,
            ..Self::default()
        };
        match (front, still) {
            (_, Some(page)) => self.segment.current.page = Some(page),
            (Some(gone), None) => self.leave(&gone),
            (None, None) => {}
        }
        // Reading again opens nothing, so the page in front is not a newly opened one.
        self.unasked = self.segment.page().cloned();
        closed
    }

    pub fn reconcile(&mut self, w: &Arc<SolutionView>, nav: &Navigation) {
        if self.workspace.as_ptr() != Arc::as_ptr(w) {
            *self = Self {
                workspace: Arc::downgrade(w),
                ..Self::default()
            };
        } else if self
            .position
            .as_ref()
            .is_some_and(|(i, loc)| *i != nav.history.len() || loc != &nav.current)
        {
            self.prior.clear();
            self.segment = Segment::default();
            self.focus = None;
        }
        self.position = Some((nav.history.len(), nav.current.clone()));
    }

    pub(super) fn open(&mut self, mut page: Page, origin: Option<ReturnFocus>) -> bool {
        page.normalize();
        self.unasked = None;
        self.tab(page.clone());
        self.capture_tree(origin.as_ref());
        let opened = self.segment.open(Some(page), None, origin);
        self.capture_tree(None);
        opened
    }

    /// The first view of a lab with nothing saved: a Start tab and a claim tab, the claim
    /// in front. The page in front is set directly, so there is nothing to go back to.
    pub(super) fn open_first_view(&mut self, start: Location, claim: Option<ClaimKey>) {
        let mut front = Page::Workspace(PageKind::Start, start);
        front.normalize();
        self.tab(front.clone());
        if let Some(key) = claim {
            front = Page::Claim(key);
            self.tab(front.clone());
        }
        self.unasked = Some(front.clone());
        self.segment.current.page = Some(front);
    }

    /// The page in front was closed and there is nothing to go back to: the last other tab
    /// comes to the front, else no page. Nothing is added to Back.
    pub(super) fn leave(&mut self, closed: &Page) {
        self.segment.current.page = self
            .tabs
            .iter()
            .rev()
            .find(|tab| !tab.same_tab(closed))
            .cloned();
        self.segment.current.run = None;
    }

    pub(super) fn capture_tree(&mut self, origin: Option<&ReturnFocus>) {
        let snapshot = match origin {
            Some(ReturnFocus::Tree(snapshot)) => snapshot.clone(),
            _ => self.explorer.origin(),
        };
        self.segment.current.tree = Some(snapshot);
    }

    fn restore_tree_context(&mut self) {
        if let Some(snapshot) = self.segment.current.tree.clone() {
            self.explorer.restore_context(snapshot);
        }
    }

    pub(super) fn tab(&mut self, page: Page) {
        if let Some(old) = self.tabs.iter_mut().find(|old| old.same_tab(&page)) {
            *old = page;
        } else {
            self.tabs.push(page);
        }
    }

    pub(super) fn show_native(
        &mut self,
        run: Option<lineage::HistoryTarget>,
        origin: Option<ReturnFocus>,
    ) -> bool {
        let origin = origin.or_else(|| run.as_ref().map(|_| ReturnFocus::Link));
        self.capture_tree(origin.as_ref());
        let opened = self.segment.open(None, run, origin);
        self.capture_tree(None);
        opened
    }

    pub fn step(&mut self, forward: bool) -> bool {
        self.capture_tree(None);
        if !self.segment.step(forward) {
            return false;
        }
        self.unasked = None;
        if let Some(page) = self.segment.page().cloned() {
            self.tab(page);
        }
        self.restore_tree_context();
        self.focus = self.segment.current.focus.clone();
        true
    }

    pub fn moved(
        &mut self,
        nav: &Navigation,
        step: Option<HistoryStep>,
        run: Option<lineage::HistoryTarget>,
    ) {
        let Some((previous, location)) = self
            .position
            .replace((nav.history.len(), nav.current.clone()))
        else {
            return;
        };
        let index = nav.history.len();
        if location == nav.current && previous == index {
            return;
        }
        let next = if step.is_some() {
            self.prior.remove(&index).unwrap_or_default()
        } else {
            self.prior.split_off(&index);
            self.segment.forward.clear();
            Segment {
                current: Visit {
                    run,
                    selection: self.segment.current.selection.clone(),
                    ..Visit::default()
                },
                ..Segment::default()
            }
        };
        let old = std::mem::replace(&mut self.segment, next);
        self.prior.insert(previous, old);
        self.restore_tree_context();
        self.focus = self.segment.current.focus.clone();
    }

    pub fn project_target(&mut self, current: &Location, node: &str) -> Option<Navigate> {
        let current_node = self
            .segment
            .page()
            .map_or(current.node.as_str(), Page::node);
        if current_node == node {
            return None;
        }
        let mut visit = self.segment.current.clone();
        if matches!(&visit.selection, Some(TreeTarget::Study(study)) if study == node) {
            visit.selection = match &visit.page {
                Some(
                    Page::Claim(key)
                    | Page::ClaimCompare(key)
                    | Page::ClaimImpact(key)
                    | Page::Finding(key, _)
                    | Page::Run(key, _),
                ) => Some(TreeTarget::Claim(key.clone())),
                _ => Some(TreeTarget::Study(current_node.into())),
            };
        }
        self.projects
            .insert(current_node.into(), (current.clone(), visit));
        let (location, _) = self.projects.get(node)?;
        Some(if let Some(focus) = &location.experiment {
            Navigate::Experiment {
                node: location.node.clone(),
                focus: focus.clone(),
            }
        } else if let Some(document) = &location.document {
            if let Some(sample) = &location.sample {
                Navigate::DocumentSample {
                    document: document.clone(),
                    sample: sample.clone(),
                }
            } else {
                Navigate::Document(document.clone())
            }
        } else {
            Navigate::Node(location.node.clone())
        })
    }

    pub fn restore_project(&mut self, node: &str) {
        if let Some((_, visit)) = self.projects.get(node) {
            self.segment.current = visit.clone();
            self.focus = visit
                .focus
                .clone()
                .filter(|focus| !matches!(focus, ReturnFocus::Tree(_)));
            self.restore_tree_context();
        } else {
            self.segment.select(TreeTarget::Study(node.into()));
        }
    }
}
