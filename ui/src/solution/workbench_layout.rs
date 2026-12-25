use super::{widgets::Lang, SolutionView};
use crate::{icons, theme, widgets::reveal_focus};
use eframe::egui::{self, Key, KeyboardShortcut, Modifiers, Ui};
use icons::Icon;
use serde::{de::Error as _, Deserialize, Deserializer, Serialize};

mod follows;
pub(super) use follows::Follows;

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
        Icon::Explorer,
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
        Icon::History,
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
        Icon::Evidence,
        "To review",
        "Do oceny",
        None,
    ),
    PanelSpec::new(
        Panel::Records,
        Place::Left,
        Icon::Sources,
        "Records",
        "Rekordy",
        None,
    ),
    PanelSpec::new(
        Panel::Problems,
        Place::Bottom,
        Icon::Alert,
        "Needs attention",
        "Wymaga uwagi",
        Some(Key::M),
    ),
    PanelSpec::new(
        Panel::Results,
        Place::Bottom,
        Icon::Findings,
        "Check results",
        "Wyniki sprawdzeń",
        None,
    ),
    PanelSpec::new(
        Panel::Decisions,
        Place::Bottom,
        Icon::Decisions,
        "Decisions",
        "Decyzje",
        None,
    ),
    PanelSpec::new(
        Panel::Tasks,
        Place::Bottom,
        Icon::Tasks,
        "To do",
        "Do zrobienia",
        None,
    ),
    PanelSpec::new(
        Panel::Log,
        Place::Bottom,
        Icon::Queue,
        "Log",
        "Dziennik",
        None,
    ),
    PanelSpec::new(
        Panel::Work,
        Place::Bottom,
        Icon::Tasks,
        "AI at work",
        "Praca AI",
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

    pub fn all() -> impl Iterator<Item = Self> {
        PANELS.iter().map(|spec| spec.panel)
    }

    pub fn title(self, l: Lang) -> &'static str {
        let spec = self.spec();
        l.t(spec.en, spec.pl)
    }

    pub fn place(self) -> Place {
        self.spec().place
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
    (
        PageKind::Followups,
        "Experiments side by side",
        "Eksperymenty obok siebie",
    ),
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
                open: false,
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
pub(super) fn rail(ui: &mut Ui, l: Lang, layout: &mut Layout, available: &[Panel], changed: usize) {
    show_rail(ui, l, layout, available, None, changed);
}

pub(super) fn compact_rail(
    ui: &mut Ui,
    l: Lang,
    layout: &mut Layout,
    available: &[Panel],
    drawer: &mut bool,
    changed: usize,
) {
    show_rail(ui, l, layout, available, Some(drawer), changed);
}

fn show_rail(
    ui: &mut Ui,
    l: Lang,
    layout: &mut Layout,
    available: &[Panel],
    mut drawer: Option<&mut bool>,
    changed: usize,
) {
    for spec in PANELS.iter().filter(|spec| available.contains(&spec.panel)) {
        let title = spec.panel.title(l);
        let name = if l.0 {
            format!("Panel {title}")
        } else {
            format!("{title} panel")
        };
        let visible = if spec.place == Place::Left {
            drawer
                .as_deref()
                .copied()
                .unwrap_or_else(|| layout.visible(spec.place))
        } else {
            layout.visible(spec.place)
        };
        let selected = visible && layout.active(spec.place) == spec.panel;
        let icon = icons::image_sized(spec.icon, ui.visuals().text_color(), 16.0);
        let response = reveal_focus(ui.add(egui::Button::image(icon).selected(selected)));
        response.widget_info(|| {
            egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), selected, &name)
        });
        let hint = if spec.panel == Panel::Changes && changed > 0 {
            ui.painter().text(
                response.rect.right_top() + egui::vec2(-1., 0.),
                egui::Align2::RIGHT_TOP,
                if changed > 99 {
                    "99+".into()
                } else {
                    changed.to_string()
                },
                egui::FontId::proportional(8.),
                theme::AMBER(),
            );
            format!("{title} · {changed}")
        } else {
            title.into()
        };
        if response.on_hover_text(hint).clicked() {
            if let Some(drawer) = drawer.as_deref_mut().filter(|_| spec.place == Place::Left) {
                *drawer = !selected;
            }
            let command = if selected && layout.visible(spec.place) {
                LayoutCommand::Toggle(spec.place)
            } else {
                LayoutCommand::Show(spec.panel)
            };
            layout.apply(command);
        }
    }
}

pub(super) fn panel_controls(
    ui: &mut Ui,
    l: Lang,
    layout: &mut Layout,
    place: Place,
    available: &[Panel],
) {
    ui.push_id(place as u8, |ui| {
        ui.horizontal_wrapped(|ui| {
            for panel in available
                .iter()
                .copied()
                .filter(|panel| place == Place::Bottom && panel.place() == place)
            {
                let selected = layout.active(place) == panel;
                let title = panel.title(l);
                let name = format!("{} · {title}", l.t("Panel tab", "Karta panelu"));
                if reveal_focus(ui.selectable_label(selected, title))
                    .accessible_name(name)
                    .clicked()
                {
                    layout.apply(LayoutCommand::Show(panel));
                }
            }
            let title = layout.active(place).title(l);
            if place == Place::Left {
                ui.strong(title);
            }
            let (icon, size) = if layout.enlarged() == Some(place) {
                ("↙", l.t("Restore panel size", "Przywróć rozmiar panelu"))
            } else {
                ("↗", l.t("Enlarge panel", "Powiększ panel"))
            };
            if reveal_focus(ui.small_button(icon))
                .accessible_name(format!("{size} · {title}"))
                .on_hover_text(size)
                .clicked()
            {
                layout.apply(LayoutCommand::Enlarge(place));
            }
            let hide = l.t("Hide panel", "Ukryj panel");
            if reveal_focus(ui.small_button("−"))
                .accessible_name(format!("{hide} · {title}"))
                .on_hover_text(hide)
                .clicked()
            {
                layout.apply(LayoutCommand::Toggle(place));
            }
        });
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

pub(super) fn status(
    ui: &mut Ui,
    l: Lang,
    w: &SolutionView,
    changed_sources: usize,
    (issues, decisions): (usize, usize),
    work_waiting: bool,
    selected: Option<String>,
) -> Option<Panel> {
    // The narrow window keeps one line of status.
    let wide = ui.available_width() >= crate::NARROW_WIDTH;
    ui.horizontal_wrapped(|ui| {
        ui.weak(&w.manifest.lab_id);
        if let Some(selected) = selected.filter(|_| wide) {
            ui.label(selected);
        }
        let total = w.manifest.repositories.len();
        let unavailable = w.view.unavailable.len();
        let found = total.saturating_sub(unavailable);
        ui.label(if l.0 {
            format!("Znalezione foldery: {found} z {total}")
        } else {
            format!("{found} of {total} folders found")
        });
        if unavailable > 0 {
            ui.colored_label(
                theme::AMBER(),
                format!("{unavailable} {}", l.t("unavailable", "niedostępnych")),
            );
        }
        let attention = [
            (issues, l.t("missing or broken", "brakujące lub uszkodzone")),
            (decisions, l.t("need your decision", "do Twojej decyzji")),
        ]
        .into_iter()
        .filter(|(count, _)| *count > 0)
        .map(|(count, words)| format!("{count} {words}"))
        .collect::<Vec<_>>()
        .join(" · ");
        let show_problems =
            !attention.is_empty() && reveal_focus(ui.small_button(attention)).clicked();
        let show_changes = changed_sources > 0
            && reveal_focus(
                ui.small_button(format!("{} · {changed_sources}", Panel::Changes.title(l))),
            )
            .clicked();
        let show_checks = wide
            && super::board::lab_checks(w, l).is_some_and(|line| {
                reveal_focus(ui.small_button(line))
                    .on_hover_text(Panel::Checks.title(l))
                    .clicked()
            });
        let show_work = work_waiting
            && reveal_focus(ui.small_button(l.t(
                "AI example · 1 awaiting your decision",
                "Przykład AI · 1 sprawa czeka na decyzję",
            )))
            .clicked();
        if show_problems {
            Some(Panel::Problems)
        } else if show_changes {
            Some(Panel::Changes)
        } else if show_checks {
            Some(Panel::Checks)
        } else {
            show_work.then_some(Panel::Work)
        }
    })
    .inner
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
        let closed_region = serde_json::json!({"enlarged": "bottom"});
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
                        0,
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
