mod rows;
mod signals;
#[cfg(test)]
mod tests;

use super::*;
use rows::{locate, passes_filter, Row, VisibleRows};

const PAGE_SIZE: usize = 32;
const DISCLOSURE_SIZE: f32 = 20.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
enum Mode {
    #[default]
    Topic,
    Files,
}

impl Mode {
    fn index(self) -> usize {
        usize::from(self == Self::Files)
    }

    fn other(self) -> Self {
        match self {
            Self::Topic => Self::Files,
            Self::Files => Self::Topic,
        }
    }

    fn title(self, l: Lang) -> &'static str {
        match self {
            Self::Topic => l.t("By topic", "Według tematu"),
            Self::Files => l.t("Files", "Pliki"),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct RowKey(Vec<TreeTarget>);

impl RowKey {
    fn ancestors(&self) -> impl Iterator<Item = Self> + '_ {
        (1..self.0.len()).map(|len| Self(self.0[..len].to_vec()))
    }
}

#[derive(Clone, Default)]
struct View {
    branches: Arc<Vec<(RowKey, bool)>>,
    collapse_all: bool,
    filter: String,
    row: Option<RowKey>,
    page: usize,
}

impl View {
    fn set_open(&mut self, key: RowKey, open: bool) {
        let branches = Arc::make_mut(&mut self.branches);
        if let Some((_, held)) = branches.iter_mut().find(|(held, _)| held == &key) {
            *held = open;
        } else {
            branches.push((key, open));
        }
    }
}

#[derive(Clone)]
pub(in crate::solution::board) struct TreeReturn {
    mode: Mode,
    views: [View; 2],
    focus_lab: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(in crate::solution::board) struct SavedTree {
    mode: Mode,
    rows: [Option<RowKey>; 2],
    filters: [String; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::solution::board) enum Action {
    Open,
    OpenRelated(PageKind),
    Peek,
    Uses,
    Source,
    Setup,
}

pub(in crate::solution::board) enum Intent {
    Select(TreeTarget),
    Invoke(TreeTarget, Action, TreeReturn),
}

#[derive(Default)]
pub(in crate::solution::board) struct State {
    mode: Mode,
    views: [View; 2],
    projections: [Option<TreeProjection>; 2],
    visible: [Option<RowCache>; 2],
    restore_focus: bool,
    focus_lab: bool,
    filter_cleared: bool,
    seek: String,
    last_seek: Option<f64>,
}

struct TreeProjection {
    roots: Vec<Arc<Node>>,
    signals: signals::Signals,
}

struct RowCache {
    branches: Arc<Vec<(RowKey, bool)>>,
    collapse_all: bool,
    filter: String,
    polish: bool,
    rows: Arc<VisibleRows>,
}

impl State {
    pub fn saved_position(&self) -> SavedTree {
        SavedTree {
            mode: self.mode,
            rows: std::array::from_fn(|i| self.views[i].row.clone()),
            filters: std::array::from_fn(|i| self.views[i].filter.clone()),
        }
    }

    pub fn restore_position(
        &mut self,
        saved: SavedTree,
        target: Option<&TreeTarget>,
        w: &SolutionView,
        l: Lang,
    ) {
        self.mode = saved.mode;
        for (i, (row, filter)) in saved.rows.into_iter().zip(saved.filters).enumerate() {
            self.views[i].row = row;
            self.views[i].filter = filter;
        }
        if let Some(target) = target {
            self.reveal(w, target, l);
            self.cancel_focus();
        }
    }

    pub fn origin(&self) -> TreeReturn {
        TreeReturn {
            mode: self.mode,
            views: self.views.clone(),
            focus_lab: self.focus_lab,
        }
    }

    pub fn restore(&mut self, origin: TreeReturn) {
        let focus_lab = origin.focus_lab;
        self.restore_context(origin);
        self.focus_lab = focus_lab;
        self.restore_focus = !focus_lab;
    }

    pub fn restore_context(&mut self, origin: TreeReturn) {
        self.mode = origin.mode;
        self.views = origin.views;
        self.cancel_focus();
        self.filter_cleared = false;
        self.seek.clear();
    }

    pub fn cancel_focus(&mut self) {
        self.focus_lab = false;
        self.restore_focus = false;
    }

    fn roots(&mut self, mode: Mode, w: &SolutionView) -> &[Arc<Node>] {
        let projection = self.projections[mode.index()].get_or_insert_with(|| {
            let projected = match mode {
                Mode::Topic => topic::build(w),
                Mode::Files => files::build(w),
            };
            let roots = projected.into_iter().map(Arc::new).collect::<Vec<_>>();
            let signals = signals::Signals::new(w, &roots);
            TreeProjection { roots, signals }
        });
        &projection.roots
    }

    fn visible_rows(&mut self, mode: Mode, l: Lang) -> Arc<VisibleRows> {
        let index = mode.index();
        let view = &self.views[index];
        if let Some(cache) = &self.visible[index] {
            if Arc::ptr_eq(&cache.branches, &view.branches)
                && cache.collapse_all == view.collapse_all
                && cache.filter == view.filter
                && cache.polish == l.0
            {
                return Arc::clone(&cache.rows);
            }
        }
        let roots = self.projections[index]
            .as_ref()
            .map(|p| p.roots.as_slice())
            .unwrap_or_default();
        let rows = Arc::new(VisibleRows::new(roots, l, view));
        self.visible[index] = Some(RowCache {
            branches: Arc::clone(&view.branches),
            collapse_all: view.collapse_all,
            filter: view.filter.clone(),
            polish: l.0,
            rows: Arc::clone(&rows),
        });
        rows
    }

    fn switch_mode(
        &mut self,
        w: &SolutionView,
        mode: Mode,
        selected: Option<&TreeTarget>,
    ) -> (Option<TreeTarget>, Option<RowKey>) {
        let project = selected.and_then(|target| {
            let current = self.views[self.mode.index()].row.as_ref();
            project_context(w, target, current)
        });
        let remembered = self.views[mode.index()].row.clone();
        let roots = self.roots(mode, w);
        let mut translated = None;
        let row = selected.and_then(|selected| {
            locate(roots, selected, remembered.as_ref()).or_else(|| {
                let counterpart = super::actions::counterpart(w, selected)?;
                let row = locate(roots, &counterpart, remembered.as_ref())?;
                translated = Some(counterpart);
                Some(row)
            })
        });
        let context = if row.is_none() {
            project.and_then(|project| locate(roots, &project, remembered.as_ref()))
        } else {
            None
        };
        let view = &mut self.views[mode.index()];
        if translated.is_some() && row != remembered {
            // A newly translated row may be inside a default-collapsed directory.
            // Existing destination occurrences keep their independent branch choices.
            for ancestor in row.iter().flat_map(RowKey::ancestors) {
                view.set_open(ancestor, true);
            }
        }
        view.row = row;
        self.mode = mode;
        self.seek.clear();
        self.cancel_focus();
        self.filter_cleared = false;
        (translated, context)
    }

    pub fn reveal(&mut self, w: &SolutionView, target: &TreeTarget, l: Lang) -> Option<TreeTarget> {
        if target == &TreeTarget::Lab {
            self.focus_lab = true;
            self.restore_focus = false;
            return Some(TreeTarget::Lab);
        }
        let counterpart = super::actions::counterpart(w, target);
        for candidate in std::iter::once(target).chain(counterpart.as_ref()) {
            for mode in [self.mode, self.mode.other()] {
                let view = &self.views[mode.index()];
                let remembered = view.row.clone();
                let filter = view.filter.clone();
                let roots = self.roots(mode, w);
                if let Some(row) = locate(roots, candidate, remembered.as_ref()) {
                    self.filter_cleared = !passes_filter(roots, &row, l, &filter);
                    self.mode = mode;
                    let view = &mut self.views[mode.index()];
                    if self.filter_cleared {
                        view.filter.clear();
                    }
                    for ancestor in row.ancestors() {
                        view.set_open(ancestor, true);
                    }
                    view.row = Some(row);
                    self.restore_focus = true;
                    self.focus_lab = false;
                    return Some(candidate.clone());
                }
            }
        }
        None
    }

    pub fn draw(
        &mut self,
        ui: &mut Ui,
        l: Lang,
        w: &SolutionView,
        selected: Option<&TreeTarget>,
        active: &TreeTarget,
        changes: Option<&Changes>,
    ) -> Option<Intent> {
        let mut intent = None;
        let lab_title = w
            .manifest
            .nodes
            .iter()
            .find(|node| node.id == w.manifest.entry && node.kind == Kind::Group)
            .map_or(w.manifest.lab_id.as_str(), |node| node.name.as_str());
        let lab = ui
            .button(lab_title)
            .accessible_name(l.t("Open lab overview", "Otwórz przegląd laboratorium"))
            .on_hover_text(PageKind::Lab.title(l));
        if std::mem::take(&mut self.focus_lab) {
            lab.request_focus();
            lab.scroll_to_me(None);
        }
        if lab.clicked() {
            let mut origin = self.origin();
            origin.focus_lab = true;
            intent = Some(Intent::Invoke(TreeTarget::Lab, Action::Open, origin));
        }
        let projects = w
            .manifest
            .nodes
            .iter()
            .filter(|node| node.kind == Kind::Research)
            .count();
        let total = w.manifest.repositories.len();
        let found = total.saturating_sub(w.view.unavailable.len());
        ui.weak(if l.0 {
            format!("Projekty: {projects} · znalezione foldery: {found} z {total}")
        } else {
            format!("{projects} projects · {found} of {total} folders found")
        });
        ui.weak(l.t(
            "! folder missing · Limit: over the limit",
            "! brak folderu · Próg: ponad limitem",
        ));
        let mut switched = false;
        let mut context = None;
        ui.horizontal_wrapped(|ui| {
            for mode in [Mode::Topic, Mode::Files] {
                if ui
                    .selectable_label(self.mode == mode, mode.title(l))
                    .clicked()
                    && self.mode != mode
                {
                    let (target, project) = self.switch_mode(w, mode, selected);
                    context = project;
                    if let Some(target) = target {
                        intent = Some(Intent::Select(target));
                    }
                    switched = true;
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            if ui
                .small_button(l.t("Reveal active page", "Pokaż otwartą stronę"))
                .clicked()
            {
                if let Some(target) = self.reveal(w, active, l) {
                    intent = Some(Intent::Select(target));
                    ui.ctx().request_repaint();
                }
            }
            if ui
                .small_button(l.t("Collapse all", "Zwiń wszystko"))
                .clicked()
            {
                let view = &mut self.views[self.mode.index()];
                view.branches = Arc::default();
                view.collapse_all = true;
                view.filter.clear();
                view.page = 0;
                self.filter_cleared = false;
            }
        });
        if self.filter_cleared {
            ui.weak(l.t(
                "Tree filter cleared to reveal the row",
                "Wyczyszczono filtr, aby pokazać wiersz",
            ));
        }
        let mode = self.mode;
        self.roots(mode, w);
        let view = &mut self.views[mode.index()];
        let filter = l.t("Filter tree", "Filtruj drzewo");
        let filter_id = ui.make_persistent_id(("workbench-tree-filter", mode.index()));
        if ui
            .add(
                egui::TextEdit::singleline(&mut view.filter)
                    .id(filter_id)
                    .hint_text(filter)
                    .desired_width(f32::INFINITY),
            )
            .accessible_name(filter)
            .changed()
        {
            view.page = 0;
            self.filter_cleared = false;
        }
        let rows = self.visible_rows(mode, l);
        let signals = &self.projections[mode.index()]
            .as_ref()
            .expect("current tree projection is loaded")
            .signals;
        let view = &mut self.views[mode.index()];
        if rows.len() == 0 {
            ui.weak(if view.filter.is_empty() {
                l.t("No tree entries", "Brak pozycji w drzewie")
            } else {
                l.t("No matching tree entries", "Brak pasujących pozycji")
            });
            return intent;
        }
        let current_row = view.row.as_ref().and_then(|key| rows.rank(key));
        let selected_row = current_row.or_else(|| {
            if view.row.is_none() {
                selected.and_then(|selected| rows.find(0, false, |node| selected == &node.target))
            } else {
                None
            }
        });
        if self.restore_focus || switched {
            if let Some(index) =
                current_row.or_else(|| context.as_ref().and_then(|row| rows.rank(row)))
            {
                view.page = index / PAGE_SIZE;
            }
        }
        let pages = rows.len().div_ceil(PAGE_SIZE);
        view.page = view.page.min(pages - 1);
        if pages > 1 {
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(view.page != 0, egui::Button::new(l.t("Previous", "Wstecz")))
                    .accessible_name(l.t("Previous tree page", "Poprzednia strona drzewa"))
                    .clicked()
                {
                    view.page -= 1;
                }
                ui.weak(format!("{} / {}", view.page + 1, pages));
                if ui
                    .add_enabled(
                        view.page + 1 < pages,
                        egui::Button::new(l.t("Next", "Dalej")),
                    )
                    .accessible_name(l.t("Next tree page", "Następna strona drzewa"))
                    .clicked()
                {
                    view.page += 1;
                }
            });
        }
        let mut focused = None;
        let mut open_target = None;
        let mut peek_target = None;
        let first = view.page * PAGE_SIZE;
        let last = first.saturating_add(PAGE_SIZE).min(rows.len());
        let window = ui.ctx().content_rect();
        let height: f32 = if window.width() < crate::NARROW_WIDTH {
            280.0
        } else {
            360.0
        };
        let height = height.min((window.height() - 230.0).max(96.0));
        egui::ScrollArea::vertical()
            .id_salt(("workbench-tree-rows", mode.index()))
            .max_height(height)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                for index in first..last {
                    let row = rows
                        .get(index)
                        .expect("index belongs to the visible tree page");
                    let open = row.open;
                    // A notice, filter result or page change can add sibling widgets.
                    // Keep each row's focus ID tied to its occurrence across those changes.
                    let row_id = ui.make_persistent_id((
                        "workbench-tree-row",
                        mode.index(),
                        format!("{:?}", row.key),
                    ));
                    let response = ui
                        .scope_builder(egui::UiBuilder::new().scope_id(row_id), |ui| {
                            ui.horizontal(|ui| {
                                ui.add_space(row.key.0.len().saturating_sub(1).min(5) as f32 * 8.);
                                let label = row.node.label(l);
                                if row.node.children.is_empty() {
                                    ui.add_space(DISCLOSURE_SIZE);
                                } else {
                                    let verb = if open {
                                        l.t("Collapse", "Zwiń")
                                    } else {
                                        l.t("Expand", "Rozwiń")
                                    };
                                    let chevron = crate::icons::image_sized(
                                        crate::widgets::chevron_icon(open),
                                        theme::TEXT_3(),
                                        12.0,
                                    );
                                    if ui
                                        .add(
                                            egui::Button::image(chevron)
                                                .min_size(egui::Vec2::splat(DISCLOSURE_SIZE))
                                                .frame_when_inactive(false),
                                        )
                                        .accessible_name(format!("{verb} {label}"))
                                        .clicked()
                                    {
                                        view.set_open(row.key.clone(), !open);
                                        ui.ctx().request_repaint();
                                    }
                                }
                                let code = row.node.code.as_ref().map(|id| id.replace('@', " v"));
                                let mut data = crate::widgets::TreeRow::new(label);
                                data.detail_below = code.as_deref();
                                data.truncate_label = true;
                                data.selected = selected == Some(&row.node.target)
                                    && selected_row == Some(index);
                                data.icon = Some((icon(&row.node.target), crate::theme::TEXT_3()));
                                data.is_id = matches!(
                                    &row.node.target,
                                    TreeTarget::Claim(_)
                                        | TreeTarget::Document(_)
                                        | TreeTarget::Finding(..)
                                        | TreeTarget::Run(..)
                                ) && code.is_none();
                                let signal = signals.get(row.node, row.open).or_else(|| match &row
                                    .node
                                    .target
                                {
                                    TreeTarget::Study(project)
                                        if project_status::changed(changes, project) =>
                                    {
                                        Some(signals::Signal::Changed)
                                    }
                                    _ => None,
                                });
                                if let Some(signal) = signal {
                                    data.pill = Some((signal.badge(l), theme::AMBER()));
                                }
                                let response = crate::widgets::tree_row(ui, data);
                                let response = widgets::reveal_focus(response);
                                let hint = row_tooltip(&row, l, signal);
                                let has_card = thing_card::has_card(&row.node.target);
                                // A screen reader hears the state, or what the card shows.
                                let spoken = signal
                                    .map(|signal| signal.label(l).to_owned())
                                    .or_else(|| has_card.then(|| hint.clone()));
                                if let Some(spoken) = spoken {
                                    ui.ctx().accesskit_node_builder(response.id, |node| {
                                        node.set_description(spoken);
                                    });
                                }
                                if has_card {
                                    response
                                } else {
                                    response.on_hover_text(hint)
                                }
                            })
                            .inner
                        })
                        .inner;
                    let restoring = self.restore_focus && current_row == Some(index);
                    if restoring {
                        response.request_focus();
                        response.scroll_to_me(None);
                        self.restore_focus = false;
                    }
                    match thing_card::attach(ui, l, w, &response, &row.node.target) {
                        Some(thing_card::CardAction::Open) => {
                            view.row = Some(row.key.clone());
                            open_target = Some(row.node.target.clone());
                        }
                        Some(thing_card::CardAction::QuickLook) => {
                            view.row = Some(row.key.clone());
                            peek_target = Some(row.node.target.clone());
                        }
                        _ => {}
                    }
                    if response.double_clicked() {
                        view.row = Some(row.key.clone());
                        open_target = Some(row.node.target.clone());
                        break;
                    }
                    if response.clicked() || (response.gained_focus() && !restoring) {
                        view.row = Some(row.key.clone());
                        response.request_focus();
                        intent = Some(Intent::Select(row.node.target.clone()));
                    }
                    if response.has_focus() && !restoring {
                        ui.memory_mut(|memory| {
                            memory.set_focus_lock_filter(
                                response.id,
                                egui::EventFilter {
                                    horizontal_arrows: true,
                                    vertical_arrows: true,
                                    ..Default::default()
                                },
                            )
                        });
                        focused = Some((index, open));
                    }
                }
            });
        if let Some(target) = open_target {
            return Some(Intent::Invoke(target, Action::Open, self.origin()));
        }
        if let Some(target) = peek_target {
            return Some(Intent::Invoke(target, Action::Peek, self.origin()));
        }
        if let Some((index, open)) = focused {
            let row = rows
                .get(index)
                .expect("focused row belongs to the visible tree page");
            let key = ui.input_mut(|input| {
                [
                    egui::Key::Enter,
                    egui::Key::Space,
                    egui::Key::Home,
                    egui::Key::End,
                    egui::Key::ArrowUp,
                    egui::Key::ArrowDown,
                    egui::Key::ArrowLeft,
                    egui::Key::ArrowRight,
                ]
                .into_iter()
                .find(|&key| input.consume_key(egui::Modifiers::NONE, key))
            });
            let next = match key {
                Some(egui::Key::Enter | egui::Key::Space) => {
                    view.row = Some(row.key.clone());
                    let action = if key == Some(egui::Key::Enter) {
                        Action::Open
                    } else {
                        Action::Peek
                    };
                    return Some(Intent::Invoke(
                        row.node.target.clone(),
                        action,
                        self.origin(),
                    ));
                }
                Some(egui::Key::Home) => Some(0),
                Some(egui::Key::End) => Some(rows.len() - 1),
                Some(egui::Key::ArrowUp) => Some(index.saturating_sub(1)),
                Some(egui::Key::ArrowDown) => Some((index + 1).min(rows.len() - 1)),
                Some(egui::Key::ArrowLeft) if open => {
                    view.set_open(row.key.clone(), false);
                    None
                }
                Some(egui::Key::ArrowLeft) => {
                    let mut parent = row.key.clone();
                    parent.0.pop();
                    rows.rank(&parent)
                }
                Some(egui::Key::ArrowRight) if open => Some(index + 1),
                Some(egui::Key::ArrowRight) if !row.node.children.is_empty() => {
                    view.set_open(row.key.clone(), true);
                    None
                }
                None => self.seek_row(ui, l, &rows, index),
                _ => None,
            };
            if let Some(row) = next.and_then(|next| rows.get(next)) {
                self.views[mode.index()].row = Some(row.key);
                self.restore_focus = true;
                intent = Some(Intent::Select(row.node.target.clone()));
            }
            if key.is_some() || intent.is_some() {
                ui.ctx().request_repaint();
            }
        }
        intent
    }

    fn seek_row(&mut self, ui: &Ui, l: Lang, rows: &VisibleRows, index: usize) -> Option<usize> {
        let (time, text) = ui.input(|input| {
            let text = if input.modifiers.command || input.modifiers.alt {
                String::new()
            } else {
                input
                    .events
                    .iter()
                    .filter_map(|event| match event {
                        egui::Event::Text(text) if text.chars().any(char::is_alphanumeric) => {
                            Some(text.as_str())
                        }
                        _ => None,
                    })
                    .collect()
            };
            (input.time, text)
        });
        if text.is_empty() {
            return None;
        }
        if self.last_seek.is_none_or(|last| time - last > 0.8) {
            self.seek.clear();
        }
        self.last_seek = Some(time);
        self.seek.push_str(&text.to_lowercase());
        rows.find(index + 1, true, |node| {
            rows::starts_with(node, l, &self.seek)
        })
    }
}

fn project_context(
    w: &SolutionView,
    target: &TreeTarget,
    current: Option<&RowKey>,
) -> Option<TreeTarget> {
    if let Some(current) = current.filter(|path| path.0.last() == Some(target)) {
        if let Some(project) = current
            .0
            .iter()
            .rev()
            .find(|target| matches!(target, TreeTarget::Study(_)))
        {
            return Some(project.clone());
        }
    }
    let node = match target {
        TreeTarget::Study(node)
        | TreeTarget::Group(node, _)
        | TreeTarget::Binding(node, ..)
        | TreeTarget::Directory(node, ..)
        | TreeTarget::File(node, ..) => node,
        _ => super::actions::source(w, target)?.0,
    };
    Some(TreeTarget::Study(node.into()))
}

fn row_tooltip(row: &Row<'_>, l: Lang, signal: Option<signals::Signal>) -> String {
    let label = row.node.label(l);
    let path = match &row.node.target {
        TreeTarget::Binding(project, repo, root)
        | TreeTarget::Directory(project, repo, root)
        | TreeTarget::File(project, repo, root) => format!("{project} · {repo}/{root}"),
        _ => row
            .key
            .0
            .iter()
            .filter_map(|key| match key {
                TreeTarget::Study(node) => Some(node.as_str()),
                TreeTarget::Group(_, group) => Some(topic::group_title(l, group)),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join(" / "),
    };
    [
        Some(label),
        (!path.is_empty() && path != label).then_some(path.as_str()),
        row.node.summary.as_deref(),
        signal.map(|signal| signal.label(l)),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join("\n")
}

fn icon(target: &TreeTarget) -> crate::icons::Icon {
    use crate::icons::Icon;
    match target {
        TreeTarget::Lab => Icon::Labs,
        TreeTarget::Study(_) => Icon::Projects,
        TreeTarget::Claim(_) => Icon::Claims,
        TreeTarget::Question(_) => Icon::Questions,
        TreeTarget::Experiment(_) => Icon::Experiments,
        TreeTarget::Run(..) => Icon::History,
        TreeTarget::Finding(..) => Icon::Findings,
        TreeTarget::Dataset(_) | TreeTarget::DeclaredData(..) | TreeTarget::View(..) => {
            Icon::Datasets
        }
        TreeTarget::Binding(..) | TreeTarget::Directory(..) => Icon::Sources,
        TreeTarget::File(..) | TreeTarget::Document(_) => Icon::Evidence,
        TreeTarget::Group(_, group) => match group.as_str() {
            "claims" => Icon::Claims,
            "questions" => Icon::Questions,
            "experiments" => Icon::Experiments,
            "runs" => Icon::History,
            "findings" => Icon::Findings,
            "data" => Icon::Datasets,
            "decisions" => Icon::Decisions,
            "sources" => Icon::Sources,
            "documents" => Icon::Evidence,
            _ => Icon::Projects,
        },
    }
}
