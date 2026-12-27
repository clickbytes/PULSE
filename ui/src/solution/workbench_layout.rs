use super::{
    look::{activity_bar, panel, side_panel, status_bar, title_bar, Ink},
    widgets::Lang,
    SolutionView,
};
use crate::{icons, theme};
use eframe::egui::{self, Key, KeyboardShortcut, Modifiers, Ui};
use icons::Icon;
use serde::{de::Error as _, Deserialize, Deserializer, Serialize};

mod follows;
pub(super) use follows::Follows;

/// Below this window width there is one place at a time (the pages and their old margins).
pub(super) const NARROW: f32 = crate::NARROW_WIDTH + 28.;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Place {
    Left,
    Bottom,
    Right,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Panel {
    Lab,
    Find,
    Changes,
    Checks,
    Review,
    Records,
    Problems,
    Results,
    Decisions,
    Tasks,
    Log,
    Work,
    Details,
    /// The repository face only (`solution/repo`), as is `History`.
    Queue,
    History,
}

struct PanelSpec {
    panel: Panel,
    place: Place,
    icon: Icon,
    en: &'static str,
    pl: &'static str,
    key: Option<Key>,
}

impl PanelSpec {
    const fn new(
        panel: Panel,
        place: Place,
        icon: Icon,
        en: &'static str,
        pl: &'static str,
        key: Option<Key>,
    ) -> Self {
        Self {
            panel,
            place,
            icon,
            en,
            pl,
            key,
        }
    }
}

const PANELS: &[PanelSpec] = &[
    PanelSpec::new(
        Panel::Lab,
        Place::Left,
        Icon::Folder,
        "Lab",
        "Laboratorium",
        Some(Key::E),
    ),
    PanelSpec::new(
        Panel::Find,
        Place::Left,
        Icon::Search,
        "Find",
        "Szukaj",
        Some(Key::F),
    ),
    PanelSpec::new(
        Panel::Changes,
        Place::Left,
        Icon::Branch,
        "What changed",
        "Co się zmieniło",
        Some(Key::G),
    ),
    PanelSpec::new(
        Panel::Checks,
        Place::Left,
        Icon::Check,
        "Checks",
        "Sprawdzenia",
        None,
    ),
    PanelSpec::new(
        Panel::Review,
        Place::Left,
        Icon::Queue,
        "To review",
        "Do oceny",
        None,
    ),
    PanelSpec::new(
        Panel::Records,
        Place::Left,
        Icon::File,
        "Records",
        "Rekordy",
        None,
    ),
    PanelSpec::new(
        Panel::Problems,
        Place::Bottom,
        Icon::Conflicts,
        "Needs attention",
        "Wymaga uwagi",
        Some(Key::M),
    ),
    PanelSpec::new(
        Panel::Results,
        Place::Bottom,
        Icon::Check,
        "Check results",
        "Wyniki sprawdzeń",
        None,
    ),
    PanelSpec::new(
        Panel::Decisions,
        Place::Bottom,
        Icon::Branch,
        "Decisions",
        "Decyzje",
        None,
    ),
    PanelSpec::new(
        Panel::Tasks,
        Place::Bottom,
        Icon::Check,
        "To do",
        "Do zrobienia",
        None,
    ),
    PanelSpec::new(
        Panel::Log,
        Place::Bottom,
        Icon::File,
        "Log",
        "Dziennik",
        None,
    ),
    PanelSpec::new(
        Panel::Work,
        Place::Bottom,
        Icon::Play,
        "AI at work",
        "Praca AI",
        None,
    ),
    PanelSpec::new(
        Panel::Queue,
        Place::Bottom,
        Icon::Queue,
        "Queue",
        "Kolejka",
        None,
    ),
    PanelSpec::new(
        Panel::History,
        Place::Bottom,
        Icon::History,
        "History",
        "Historia",
        None,
    ),
    PanelSpec::new(
        Panel::Details,
        Place::Right,
        Icon::Inspector,
        "Details",
        "Szczegóły",
        None,
    ),
];

impl Panel {
    fn spec(self) -> &'static PanelSpec {
        PANELS
            .iter()
            .find(|spec| spec.panel == self)
            .expect("registered panel")
    }

    /// The panels of the lab window, as its help and guide list them. The repository face has
    /// its own list (`of_repository`), so its two panels do not belong here.
    pub fn all() -> impl Iterator<Item = Self> {
        PANELS
            .iter()
            .map(|spec| spec.panel)
            .filter(|panel| !matches!(panel, Self::Queue | Self::History))
    }

    /// The panels of the repository face (`solution/repo`).
    pub fn of_repository() -> &'static [Self] {
        &[Self::Records, Self::Queue, Self::History, Self::Details]
    }

    pub fn title(self, l: Lang) -> &'static str {
        let spec = self.spec();
        l.t(spec.en, spec.pl)
    }

    pub fn place(self) -> Place {
        self.spec().place
    }

    pub fn icon(self) -> Icon {
        self.spec().icon
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum PageKind {
    Start,
    Lab,
    Project,
    Claim,
    Record,
    Object,
    Finding,
    Run,
    Data,
    Formula,
    History,
    Compare,
    Impact,
    Followups,
    Graph,
    Review,
    Help,
    Framework,
}

const PAGES: &[(PageKind, &str, &str)] = &[
    (PageKind::Start, "Start", "Początek"),
    (PageKind::Lab, "Lab overview", "Przegląd laboratorium"),
    (PageKind::Project, "Project", "Projekt"),
    (PageKind::Claim, "Claim", "Teza"),
    (PageKind::Record, "Record", "Rekord"),
    (PageKind::Object, "Object details", "Szczegóły obiektu"),
    (PageKind::Finding, "Finding", "Wynik"),
    (PageKind::Run, "Run", "Przebieg"),
    (PageKind::Data, "Measurements", "Pomiary"),
    (PageKind::Formula, "Formula", "Formuła"),
    (PageKind::History, "History", "Historia"),
    (PageKind::Compare, "Compare", "Porównaj"),
    (PageKind::Impact, "Narrowing the claim", "Zawężenie tezy"),
    (PageKind::Followups, "Follow-ups", "Dalsze kroki"),
    (PageKind::Graph, "Map of connections", "Mapa powiązań"),
    (PageKind::Review, "To review", "Do oceny"),
    (PageKind::Help, "Help", "Pomoc"),
    (
        PageKind::Framework,
        "How the window is built",
        "Jak zbudowane jest okno",
    ),
];

impl PageKind {
    pub fn all() -> impl Iterator<Item = Self> {
        PAGES.iter().map(|(page, _, _)| *page)
    }

    pub fn title(self, l: Lang) -> &'static str {
        let (_, en, pl) = PAGES
            .iter()
            .find(|(page, _, _)| *page == self)
            .expect("registered page");
        l.t(en, pl)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum LayoutCommand {
    Show(Panel),
    Toggle(Place),
    Enlarge(Place),
    Reset,
}

pub(super) fn layout_bindings() -> impl Iterator<Item = (LayoutCommand, KeyboardShortcut)> {
    let command = Modifiers::COMMAND;
    let command_shift = command | Modifiers::SHIFT;
    [
        (
            LayoutCommand::Toggle(Place::Left),
            KeyboardShortcut::new(command, Key::B),
        ),
        (
            LayoutCommand::Toggle(Place::Bottom),
            KeyboardShortcut::new(command, Key::J),
        ),
        (
            LayoutCommand::Toggle(Place::Right),
            KeyboardShortcut::new(Modifiers::NONE, Key::F4),
        ),
        (
            LayoutCommand::Reset,
            KeyboardShortcut::new(command_shift, Key::Num0),
        ),
    ]
    .into_iter()
    .chain(PANELS.iter().filter_map(move |spec| {
        spec.key.map(|key| {
            (
                LayoutCommand::Show(spec.panel),
                KeyboardShortcut::new(command_shift, key),
            )
        })
    }))
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Region {
    panel: Panel,
    open: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub(super) struct Layout {
    left: Region,
    bottom: Region,
    right: Region,
    enlarged: Option<Place>,
}

impl<'de> Deserialize<'de> for Layout {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct SavedLayout {
            left: Option<Region>,
            bottom: Option<Region>,
            right: Option<Region>,
            enlarged: Option<Place>,
        }

        let saved = SavedLayout::deserialize(deserializer)?;
        let defaults = Self::default();
        let layout = Self {
            left: saved.left.unwrap_or(defaults.left),
            bottom: saved.bottom.unwrap_or(defaults.bottom),
            right: saved.right.unwrap_or(defaults.right),
            enlarged: saved.enlarged,
        };
        for place in [Place::Left, Place::Bottom, Place::Right] {
            if layout.active(place).place() != place {
                return Err(D::Error::custom("panel in an incompatible layout region"));
            }
        }
        if layout.enlarged.is_some_and(|place| !layout.visible(place)) {
            return Err(D::Error::custom("enlarged layout region is closed"));
        }
        Ok(layout)
    }
}

impl Default for Layout {
    fn default() -> Self {
        Self {
            left: Region {
                panel: Panel::Lab,
                open: true,
            },
            bottom: Region {
                panel: Panel::Problems,
                open: true,
            },
            right: Region {
                panel: Panel::Details,
                open: true,
            },
            enlarged: None,
        }
    }
}

impl Layout {
    /// Where the places of the repository face stand before anybody moved them.
    pub fn repository() -> Self {
        let open = |panel| Region { panel, open: true };
        Self {
            left: open(Panel::Records),
            bottom: open(Panel::Queue),
            right: open(Panel::Details),
            enlarged: None,
        }
    }

    fn region(&self, place: Place) -> &Region {
        match place {
            Place::Left => &self.left,
            Place::Bottom => &self.bottom,
            Place::Right => &self.right,
        }
    }

    fn region_mut(&mut self, place: Place) -> &mut Region {
        match place {
            Place::Left => &mut self.left,
            Place::Bottom => &mut self.bottom,
            Place::Right => &mut self.right,
        }
    }

    pub fn visible(&self, place: Place) -> bool {
        self.region(place).open
    }

    pub fn active(&self, place: Place) -> Panel {
        self.region(place).panel
    }

    pub fn enlarged(&self) -> Option<Place> {
        self.enlarged
    }

    pub fn apply(&mut self, command: LayoutCommand) {
        match command {
            LayoutCommand::Show(panel) => {
                let place = panel.place();
                *self.region_mut(place) = Region { panel, open: true };
                if self.enlarged != Some(place) {
                    self.enlarged = None;
                }
            }
            LayoutCommand::Toggle(place) => {
                let region = self.region_mut(place);
                region.open = !region.open;
                if !region.open && self.enlarged == Some(place) {
                    self.enlarged = None;
                }
            }
            LayoutCommand::Enlarge(place) => {
                self.region_mut(place).open = true;
                self.enlarged = if self.enlarged == Some(place) {
                    None
                } else {
                    Some(place)
                };
            }
            LayoutCommand::Reset => *self = Self::default(),
        }
    }
}

/// One opener per supported panel, with a selected state and accessible name.
/// What is counted on the rail and the panel tabs; a panel without a count has nothing to count.
#[derive(Clone, Debug, Default)]
pub(super) struct Counts {
    /// Folders that changed since the last visit.
    pub changed: usize,
    /// Items that wait for a judgement.
    pub review: usize,
    /// Missing information and things that need a decision.
    pub attention: usize,
    /// Checks over their limit.
    pub over: usize,
    /// Open tasks.
    pub open_tasks: usize,
    /// Rows of the unfiltered queue of a repository.
    pub queue: usize,
    /// Decisions the example of an AI at work waits for.
    pub work: usize,
    /// The words that say the counts, on the tabs and the icons of the panels.
    pub said: Said,
}

/// What a panel says about itself in its hint and its description. The status bar names only the
/// open thing and the folders, so the quiet counts are said here.
#[derive(Clone, Debug, Default)]
pub(super) struct Said {
    problems: Option<String>,
    changes: Option<String>,
    checks: Option<String>,
    work: Option<String>,
}

impl Said {
    pub(super) fn new(
        l: Lang,
        changed: usize,
        (issues, decisions): (usize, usize),
        checks: Option<String>,
        work_waiting: bool,
    ) -> Self {
        let attention = [
            (issues, missing(l, issues)),
            (
                decisions,
                match decisions {
                    1 => l.t("needs your decision", "do Twojej decyzji"),
                    _ => l.t("need your decision", "do Twojej decyzji"),
                },
            ),
        ]
        .into_iter()
        .filter(|(count, _)| *count > 0)
        .map(|(count, words)| format!("{count} {words}"))
        .collect::<Vec<_>>()
        .join(" · ");
        Self {
            problems: (!attention.is_empty()).then_some(attention),
            changes: (changed > 0).then(|| format!("{} · {changed}", Panel::Changes.title(l))),
            checks,
            work: work_waiting.then(|| {
                l.t(
                    "AI example · 1 awaiting your decision",
                    "Przykład AI · 1 sprawa czeka na decyzję",
                )
                .into()
            }),
        }
    }

    fn of(&self, panel: Panel) -> Option<&str> {
        match panel {
            Panel::Problems => self.problems.as_deref(),
            Panel::Changes => self.changes.as_deref(),
            // The lab's checks are listed by the Checks place; their results have a tab below.
            Panel::Checks | Panel::Results => self.checks.as_deref(),
            Panel::Work => self.work.as_deref(),
            _ => None,
        }
    }
}

/// Gives a part a description for a screen reader, the same words as its hint.
fn describe(ui: &Ui, response: &egui::Response, words: Option<&str>) {
    if let Some(words) = words {
        ui.ctx()
            .accesskit_node_builder(response.id, |node| node.set_description(words));
    }
}

fn count_of(panel: Panel, counts: &Counts) -> Option<usize> {
    match panel {
        Panel::Changes => Some(counts.changed),
        Panel::Review => Some(counts.review),
        Panel::Problems => Some(counts.attention),
        Panel::Results => Some(counts.over),
        Panel::Tasks => Some(counts.open_tasks),
        Panel::Queue => Some(counts.queue),
        Panel::Work => Some(counts.work),
        _ => None,
    }
    .filter(|count| *count > 0)
}

/// The label of the column of icons where the title has a word wider than the column.
fn short_title(l: Lang, panel: Panel) -> Option<&'static str> {
    match panel {
        Panel::Lab => Some("Lab"),
        Panel::Checks => Some(l.t("Checks", "Kontrole")),
        _ => None,
    }
}

/// The column with every panel it can offer, for a test of its words.
#[cfg(test)]
pub(super) fn rail_of_every_panel(ui: &mut Ui, polish: bool) {
    let every: Vec<Panel> = PANELS.iter().map(|spec| spec.panel).collect();
    let mut layout = Layout::default();
    rail(ui, Lang(polish), &mut layout, &every, &Counts::default());
}

fn rail_name(l: Lang, title: &str) -> String {
    if l.0 {
        format!("Panel {title}")
    } else {
        format!("{title} panel")
    }
}

fn rail_hint(title: &str, count: Option<usize>) -> String {
    count.map_or_else(|| title.into(), |count| format!("{title} · {count}"))
}

fn pick(layout: &mut Layout, drawer: Option<&mut bool>, panel: Panel, selected: bool) {
    let place = panel.place();
    if let Some(drawer) = drawer.filter(|_| place == Place::Left) {
        *drawer = !selected;
    }
    layout.apply(if selected && layout.visible(place) {
        LayoutCommand::Toggle(place)
    } else {
        LayoutCommand::Show(panel)
    });
}

/// The column of icons: what the left place can show, and the settings at the foot, which are
/// asked for by the returned value.
pub(super) fn rail(
    ui: &mut Ui,
    l: Lang,
    layout: &mut Layout,
    available: &[Panel],
    counts: &Counts,
) -> bool {
    let seen: &Layout = layout;
    let (mut picked, mut settings) = (None, false);
    activity_bar::show(
        ui,
        |ui| {
            for spec in PANELS
                .iter()
                .filter(|spec| spec.place == Place::Left && available.contains(&spec.panel))
            {
                let title = spec.panel.title(l);
                let count = count_of(spec.panel, counts);
                let badge = count.map(|count| count.to_string());
                let said = counts.said.of(spec.panel);
                let hint = match said {
                    Some(said) if said.starts_with(title) => said.to_owned(),
                    Some(said) => format!("{title} · {said}"),
                    None => rail_hint(title, count),
                };
                let item = activity_bar::Item {
                    icon: spec.icon,
                    label: title,
                    short: short_title(l, spec.panel),
                    name: &rail_name(l, title),
                    hint: &hint,
                    active: seen.visible(spec.place) && seen.active(spec.place) == spec.panel,
                    badge: badge.as_deref(),
                };
                let response = activity_bar::item(ui, &item);
                describe(ui, &response, said);
                if response.clicked() {
                    picked = Some((spec.panel, item.active));
                }
            }
        },
        |ui| {
            let item = activity_bar::Item {
                icon: Icon::Gear,
                label: l.t("Settings", "Ustawienia"),
                short: Some(l.t("Options", "Opcje")),
                name: l.t("Setup", "Konfiguracja"),
                hint: l.t("Setup", "Konfiguracja"),
                active: false,
                badge: None,
            };
            settings = activity_bar::item(ui, &item).clicked();
        },
    );
    if let Some((panel, selected)) = picked {
        pick(layout, None, panel, selected);
    }
    settings
}

pub(super) fn compact_rail(
    ui: &mut Ui,
    l: Lang,
    layout: &mut Layout,
    available: &[Panel],
    drawer: &mut bool,
    counts: &Counts,
) {
    ui.spacing_mut().item_spacing.x = 2.;
    let mut picked = None;
    for spec in PANELS.iter().filter(|spec| available.contains(&spec.panel)) {
        let title = spec.panel.title(l);
        // The bottom panel is open by default and shows here only when it takes the page.
        let visible = match spec.place {
            Place::Left => *drawer,
            Place::Bottom => layout.enlarged() == Some(Place::Bottom),
            Place::Right => layout.visible(spec.place),
        };
        let selected = visible && layout.active(spec.place) == spec.panel;
        let count = count_of(spec.panel, counts).filter(|_| spec.panel == Panel::Changes);
        let said = counts.said.of(spec.panel);
        let hint = match said {
            Some(said) if said.starts_with(title) => said.to_owned(),
            Some(said) => format!("{title} · {said}"),
            None => rail_hint(title, count),
        };
        let response =
            title_bar::tool(ui, spec.icon, &rail_name(l, title), selected).on_hover_text(hint);
        describe(ui, &response, said);
        if let Some(count) = count {
            ui.painter().text(
                response.rect.right_top() + egui::vec2(-1., 0.),
                egui::Align2::RIGHT_TOP,
                if count > 99 {
                    "99+".into()
                } else {
                    count.to_string()
                },
                super::look::font(9., true),
                theme::AMBER(),
            );
        }
        if response.clicked() {
            picked = Some((spec.panel, selected));
        }
    }
    if let Some((panel, selected)) = picked {
        pick(layout, Some(drawer), panel, selected);
        if !selected && panel.place() == Place::Bottom {
            *drawer = false;
            if layout.enlarged() != Some(Place::Bottom) {
                layout.apply(LayoutCommand::Enlarge(Place::Bottom));
            }
        }
    }
}

/// The tools of the Lab panel stand in its head; the tree takes the chosen one as it draws.
#[derive(Clone, Copy)]
pub(super) enum TreeTool {
    Reveal,
    Collapse,
}

pub(super) fn take_tree_tool(ctx: &egui::Context) -> Option<TreeTool> {
    ctx.data_mut(|data| data.remove_temp::<Option<TreeTool>>(egui::Id::unique("lab-panel-tool")))
        .flatten()
}

/// A tool in the head of Details, taken by the Details pane in the same or the next frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::solution) enum DetailsTool {
    Open,
    Peek,
    Uses,
}

pub(in crate::solution) fn take_details_tool(ctx: &egui::Context) -> Option<DetailsTool> {
    ctx.data_mut(|data| data.remove_temp::<Option<DetailsTool>>(egui::Id::unique("details-tool")))
        .flatten()
}

/// Whether the head with the tools stands over Details in this pass. The head of a side is drawn
/// before its body; a window without one keeps the buttons under Details.
pub(in crate::solution) fn details_head_drawn(ctx: &egui::Context) -> bool {
    let drawn = ctx.data(|data| data.get_temp::<u64>(egui::Id::unique("details-head-pass")));
    drawn == Some(ctx.cumulative_pass_nr())
}

/// What the thing shown in Details can do: open, quick look, uses. The pane says it; the head,
/// drawn before the pane, reads it in the next pass.
pub(in crate::solution) fn set_details_can(ctx: &egui::Context, can: [bool; 3]) {
    let id = egui::Id::unique("details-can");
    if ctx.data(|data| data.get_temp::<[bool; 3]>(id)) != Some(can) {
        ctx.data_mut(|data| data.insert_temp(id, can));
        ctx.request_repaint();
    }
}

/// Their names are those the buttons under Details had. A tool the thing shown has no use for
/// is drawn but cannot be pressed.
fn details_tools(ui: &mut Ui, l: Lang) {
    let pass = ui.ctx().cumulative_pass_nr();
    ui.ctx()
        .data_mut(|data| data.insert_temp(egui::Id::unique("details-head-pass"), pass));
    let can = ui
        .ctx()
        .data(|data| data.get_temp::<[bool; 3]>(egui::Id::unique("details-can")))
        .unwrap_or([true; 3]);
    let mut chosen = None;
    let tools = [
        (
            DetailsTool::Open,
            Icon::Enter,
            l.t("Open selected item", "Otwórz wybraną pozycję"),
        ),
        (
            DetailsTool::Peek,
            Icon::Corners,
            l.t("Peek selected item", "Podejrzyj wybraną pozycję"),
        ),
        (
            DetailsTool::Uses,
            Icon::Search,
            l.t("Find uses", "Znajdź użycia"),
        ),
    ];
    for ((tool, icon, name), can) in tools.into_iter().zip(can) {
        let drawn = ui.add_enabled(can, |ui: &mut Ui| side_panel::tool(ui, icon, name, false));
        if drawn.clicked() {
            chosen = Some(tool);
        }
    }
    if let Some(chosen) = chosen {
        ui.ctx()
            .data_mut(|data| data.insert_temp(egui::Id::unique("details-tool"), Some(chosen)));
    }
}

fn tree_tools(ui: &mut Ui, l: Lang) {
    let mut chosen = None;
    let reveal = l.t("Reveal active page", "Pokaż otwartą stronę");
    if side_panel::tool(ui, Icon::Target, reveal, false).clicked() {
        chosen = Some(TreeTool::Reveal);
    }
    let collapse = l.t("Collapse all", "Zwiń wszystko");
    if side_panel::tool(ui, Icon::CollapseAll, collapse, false).clicked() {
        chosen = Some(TreeTool::Collapse);
    }
    if let Some(chosen) = chosen {
        ui.ctx()
            .data_mut(|data| data.insert_temp(egui::Id::unique("lab-panel-tool"), Some(chosen)));
    }
}

/// The head of a place: the tabs of the bottom panel or the title of a side, and its tools.
pub(super) fn panel_controls(
    ui: &mut Ui,
    l: Lang,
    layout: &mut Layout,
    place: Place,
    available: &[Panel],
    counts: &Counts,
    mut lead: impl FnMut(&mut Ui),
) {
    ui.push_id(place as u8, |ui| {
        let active = layout.active(place);
        let title = active.title(l);
        let enlarged = layout.enlarged() == Some(place);
        let mut tools = |ui: &mut Ui| {
            if active == Panel::Lab {
                tree_tools(ui, l);
            }
            // The tools act on the lab's Details; a repository has its own buttons in the panel.
            if active == Panel::Details && available.contains(&Panel::Lab) {
                details_tools(ui, l);
            }
            let (icon, size) = if enlarged {
                (
                    Icon::Shrink,
                    l.t("Restore panel size", "Przywróć rozmiar panelu"),
                )
            } else {
                (Icon::Corners, l.t("Enlarge panel", "Powiększ panel"))
            };
            let mut command = None;
            // The mockup's Details head has no tool to enlarge the panel, and its quick look is
            // drawn with the same four corners. The command stays in the palette; the way back
            // from an enlarged panel stays here.
            let sizes = enlarged || active != Panel::Details;
            if sizes && side_panel::tool(ui, icon, &format!("{size} · {title}"), false).clicked() {
                command = Some(LayoutCommand::Enlarge(place));
            }
            let hide = l.t("Hide panel", "Ukryj panel");
            if side_panel::tool(ui, Icon::Close, &format!("{hide} · {title}"), false).clicked() {
                command = Some(LayoutCommand::Toggle(place));
            }
            command
        };
        let command = match place {
            Place::Left => side_panel::head(ui, side_panel::Side::Left, title, |ui| {
                lead(ui);
                tools(ui)
            }),
            Place::Right => side_panel::head(ui, side_panel::Side::Right, title, |ui| {
                lead(ui);
                tools(ui)
            }),
            Place::Bottom => {
                let shown: Vec<Panel> = PANELS
                    .iter()
                    .map(|spec| spec.panel)
                    .filter(|panel| panel.place() == place && available.contains(panel))
                    // The log is opened by a command and has a tab only while it is shown.
                    .filter(|panel| *panel != Panel::Log || active == Panel::Log)
                    .collect();
                let words: Vec<(String, Option<String>)> = shown
                    .iter()
                    .map(|panel| {
                        (
                            format!("{} · {}", l.t("Panel tab", "Karta panelu"), panel.title(l)),
                            count_of(*panel, counts).map(|count| count.to_string()),
                        )
                    })
                    .collect();
                let tabs: Vec<panel::Tab<'_>> = shown
                    .iter()
                    .zip(&words)
                    .map(|(panel, (name, count))| panel::Tab {
                        label: match panel {
                            Panel::Results => l.t("Checks", "Sprawdzenia"),
                            panel => panel.title(l),
                        },
                        name,
                        hint: counts.said.of(*panel).unwrap_or(match panel {
                            // The number of this tab counts what an example waits for.
                            Panel::Work if count.is_some() => l.t(
                                "Example · simulated activity",
                                "Przykład · działanie symulowane",
                            ),
                            _ => "",
                        }),
                        count: count.as_deref(),
                        ink: Ink::Muted,
                        active: *panel == active,
                    })
                    .collect();
                let (clicked, command) = panel::head(ui, &tabs, &mut lead, &mut tools);
                clicked
                    .map(|index| LayoutCommand::Show(shown[index]))
                    .or(command)
            }
        };
        if let Some(command) = command {
            layout.apply(command);
        }
    });
}

pub(super) fn layout_shortcut(ui: &Ui) -> Option<LayoutCommand> {
    if ui.ctx().text_edit_focused() || ui.ctx().any_popup_open() {
        return None;
    }
    ui.input_mut(|input| {
        layout_bindings()
            .find_map(|(action, shortcut)| input.consume_shortcut(&shortcut).then_some(action))
    })
}

/// The line at the foot: the open thing, then the folders. What waits is said by the tabs and
/// icons of the panels (`Said`); only lost data stands here beside the folders.
pub(super) fn status(ui: &mut Ui, l: Lang, w: &SolutionView, selected: Option<String>) {
    // The narrow window keeps one line of status.
    let wide = ui.available_width() >= NARROW;
    let mut entries: Vec<(Option<Icon>, String, &str, Option<Ink>)> = Vec::new();
    if let Some(selected) = selected.filter(|_| wide) {
        let hint = l.t("What you are looking at", "Na co teraz patrzysz");
        entries.push((Some(Icon::Head), selected, hint, None));
    }
    let end = entries.len();
    let unavailable = w.view.unavailable.len();
    if unavailable > 0 {
        let words = l.t("unavailable", "niedostępnych");
        entries.push((None, format!("{unavailable} {words}"), "", Some(Ink::Amber)));
    }
    // PULSE only reads the files it was pointed at; what it writes are new files that were
    // asked for and its own stores.
    let hint = l.t(
        "On this computer · your files are not changed. PULSE reads your files. It writes its own stores and new files you ask for.",
        "Na tym komputerze · twoje pliki nie są zmieniane. PULSE czyta twoje pliki. Zapisuje własne bazy i nowe pliki, o które poprosisz.",
    );
    entries.push((
        Some(crate::icons::of(crate::icons::Thing::Folder)),
        folders_found(l, w),
        hint,
        None,
    ));
    let items: Vec<status_bar::Item<'_>> = entries
        .iter()
        .map(|(icon, text, hint, tone)| status_bar::Item {
            icon: *icon,
            text,
            hint,
            tone: *tone,
            click: false,
        })
        .collect();
    status_bar::show(ui, &items, end);
}

pub(super) fn folders_found(l: Lang, w: &SolutionView) -> String {
    let total = w.manifest.repositories.len();
    let found = total.saturating_sub(w.view.unavailable.len());
    if l.0 {
        format!("Znalezione foldery: {found} z {total}")
    } else {
        format!("{found} of {total} folders found")
    }
}

fn missing(l: Lang, count: usize) -> &'static str {
    match count {
        1 => l.t("thing is missing", "brak w zapisie"),
        _ => l.t("things are missing", "braki w zapisie"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{kittest::Queryable, Harness};

    #[test]
    fn show_uses_registry_place_and_preserves_the_other_selection() {
        let mut layout = Layout::default();
        layout.apply(LayoutCommand::Show(Panel::Find));
        layout.apply(LayoutCommand::Show(Panel::Decisions));
        assert_eq!(layout.active(Place::Left), Panel::Find);
        assert_eq!(layout.active(Place::Bottom), Panel::Decisions);
        assert!(layout.visible(Place::Bottom));
        layout.apply(LayoutCommand::Toggle(Place::Bottom));
        assert!(!layout.visible(Place::Bottom));
        layout.apply(LayoutCommand::Toggle(Place::Bottom));
        assert_eq!(layout.active(Place::Bottom), Panel::Decisions);
    }

    #[test]
    fn enlarge_restore_hide_and_reset_are_consistent() {
        let mut layout = Layout::default();
        layout.apply(LayoutCommand::Enlarge(Place::Bottom));
        assert!(layout.visible(Place::Bottom));
        assert_eq!(layout.enlarged(), Some(Place::Bottom));
        layout.apply(LayoutCommand::Enlarge(Place::Bottom));
        assert_eq!(layout.enlarged(), None);
        layout.apply(LayoutCommand::Enlarge(Place::Right));
        layout.apply(LayoutCommand::Toggle(Place::Right));
        assert_eq!(layout.enlarged(), None);
        layout.apply(LayoutCommand::Reset);
        assert_eq!(layout, Layout::default());
    }

    #[test]
    fn saved_layout_round_trips_and_defaults_missing_regions() {
        let mut layout = Layout::default();
        layout.apply(LayoutCommand::Show(Panel::Find));
        layout.apply(LayoutCommand::Show(Panel::Decisions));
        layout.apply(LayoutCommand::Enlarge(Place::Right));
        let saved = serde_json::to_value(&layout).unwrap();
        assert_eq!(saved["right"]["panel"], "details");
        assert_eq!(serde_json::from_value::<Layout>(saved).unwrap(), layout);

        let defaults = serde_json::from_value::<Layout>(serde_json::json!({})).unwrap();
        assert_eq!(defaults, Layout::default());
        assert_eq!(defaults.active(Place::Right), Panel::Details);
        assert!(defaults.visible(Place::Right));
    }

    #[test]
    fn saved_layout_refuses_wrong_panels_and_hidden_enlarged_regions() {
        let wrong_panel = serde_json::json!({"right": {"panel": "lab", "open": true}});
        // Every region is open by default, so a closed one has to be written out.
        let closed_region = serde_json::json!({
            "bottom": {"panel": "problems", "open": false},
            "enlarged": "bottom"
        });
        for invalid in [wrong_panel, closed_region] {
            assert!(serde_json::from_value::<Layout>(invalid).is_err());
        }
    }

    #[test]
    fn registry_titles_cover_supported_panels_and_pages_in_both_languages() {
        assert_eq!(Panel::all().count(), 13);
        assert_eq!(PageKind::all().count(), 18);
        for lang in [Lang(false), Lang(true)] {
            assert!(Panel::all().all(|panel| !panel.title(lang).is_empty()));
            assert!(PageKind::all().all(|page| !page.title(lang).is_empty()));
        }
    }

    #[test]
    fn rail_and_keyboard_dispatch_the_same_panel_commands() {
        let mut harness = Harness::builder()
            .with_context_setup(theme::apply)
            .build_ui_state(
                |ui, layout: &mut Layout| {
                    if let Some(command) = layout_shortcut(ui) {
                        layout.apply(command);
                    }
                    rail(
                        ui,
                        Lang(false),
                        layout,
                        &[Panel::Lab, Panel::Find, Panel::Problems],
                        &Counts::default(),
                    );
                },
                Layout::default(),
            );
        harness.get_by_label("Find panel").click();
        harness.run();
        assert_eq!(harness.state().active(Place::Left), Panel::Find);

        harness.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::M);
        harness.run();
        assert!(harness.state().visible(Place::Bottom));
        assert_eq!(harness.state().active(Place::Bottom), Panel::Problems);

        harness.key_press_modifiers(Modifiers::COMMAND, Key::J);
        harness.run();
        assert!(!harness.state().visible(Place::Bottom));
    }
}
