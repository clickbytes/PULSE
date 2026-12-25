use super::{
    board::Page,
    widgets::Lang,
    workbench_layout::{layout_bindings, LayoutCommand, PageKind, Panel, Place},
    Ui,
};
use crate::solution::look::{dialog, palette_list, Ink};
use eframe::egui::{self, Context, Id, Key, KeyboardShortcut, Modifiers};

mod looks;
pub(super) use looks::kind_look;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Mode {
    #[default]
    Pages,
    Commands,
    Parts,
    Points,
}

#[allow(clippy::large_enum_variant)] // one value per choice; boxing buys nothing
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Action {
    OpenPage(PageKind),
    OpenDocument(String),
    OpenProjected(Page),
    Layout(LayoutCommand),
    Split,
    OpenSelected,
    PeekSelected,
    FindSelected,
    FixSelected,
    ShowParts,
    Back,
    Forward,
    ClosePage,
    OpenSettings,
    Reload,
    SeenChanges,
    /// One point of a data view; listed only after ":".
    OpenPoint(Page),
    /// One heading of the open page; listed only after "@".
    Part(String),
}

pub(super) struct Item {
    pub title: String,
    pub detail: String,
    pub aliases: String,
    pub action: Action,
    /// What the row shows, when that says more than its name does.
    pub shown: Option<Shown>,
}

#[derive(Default)]
pub(super) struct Shown {
    pub label: String,
    pub detail: String,
    pub described: bool,
    /// A result that disagrees with its claim: the row has the warning sign.
    pub disagrees: bool,
}

impl Item {
    /// The picture of its row and the colour of it.
    pub(super) fn look(&self) -> (crate::icons::Icon, Ink) {
        let (icon, ink) = looks::row(&self.action);
        if self.shown.as_ref().is_some_and(|shown| shown.disagrees) {
            (crate::icons::Icon::Conflicts, ink)
        } else {
            (icon, ink)
        }
    }
}

struct Binding {
    action: Action,
    english: &'static str,
    polish: &'static str,
    shortcut: KeyboardShortcut,
}

const CTRL_SHIFT: Modifiers = Modifiers::COMMAND.plus(Modifiers::SHIFT);

impl Binding {
    const fn new(
        action: Action,
        english: &'static str,
        polish: &'static str,
        modifiers: Modifiers,
        key: Key,
    ) -> Self {
        Self {
            action,
            english,
            polish,
            shortcut: KeyboardShortcut::new(modifiers, key),
        }
    }

    fn item(&self, ctx: &Context, l: Lang) -> Item {
        Item {
            title: l.t(self.english, self.polish).into(),
            detail: ctx.format_shortcut(&self.shortcut),
            aliases: l.t(self.polish, self.english).into(),
            action: self.action.clone(),
            shown: None,
        }
    }
}

const BINDINGS: &[Binding] = &[
    Binding::new(
        Action::Split,
        "Split editor",
        "Podziel obszar kart",
        Modifiers::COMMAND,
        Key::Backslash,
    ),
    Binding::new(
        Action::PeekSelected,
        "Quick look",
        "Szybki podgląd",
        Modifiers::ALT,
        Key::F12,
    ),
    Binding::new(
        Action::FindSelected,
        "Where is this used?",
        "Gdzie tego użyto?",
        Modifiers::SHIFT,
        Key::F12,
    ),
    Binding::new(
        Action::OpenSelected,
        "Open selected",
        "Otwórz zaznaczenie",
        Modifiers::NONE,
        Key::F12,
    ),
    Binding::new(
        Action::FixSelected,
        "What can I do?",
        "Co mogę zrobić?",
        Modifiers::COMMAND,
        Key::Period,
    ),
    Binding::new(
        Action::ShowParts,
        "Show window parts",
        "Pokaż części okna",
        Modifiers::ALT,
        Key::F,
    ),
    Binding::new(
        Action::Back,
        "Back",
        "Wstecz",
        Modifiers::ALT,
        Key::ArrowLeft,
    ),
    Binding::new(
        Action::Forward,
        "Forward",
        "Dalej",
        Modifiers::ALT,
        Key::ArrowRight,
    ),
    Binding::new(
        Action::ClosePage,
        "Close page",
        "Zamknij stronę",
        Modifiers::COMMAND,
        Key::W,
    ),
];

/// Every command with a key, in the words the palette uses.
pub(super) fn shortcuts(l: Lang) -> Vec<(String, KeyboardShortcut)> {
    let mut all: Vec<_> = [
        (
            l.t("Find a page", "Znajdź stronę"),
            Modifiers::COMMAND,
            Key::P,
        ),
        (
            l.t("Run a command", "Uruchom polecenie"),
            CTRL_SHIFT,
            Key::P,
        ),
        (l.t("Help", "Pomoc"), Modifiers::NONE, Key::F1),
    ]
    .into_iter()
    .map(|(title, modifiers, key)| (title.to_owned(), KeyboardShortcut::new(modifiers, key)))
    .collect();
    all.extend(
        BINDINGS
            .iter()
            .map(|b| (l.t(b.english, b.polish).to_owned(), b.shortcut)),
    );
    all.extend(layout_bindings().map(|(action, shortcut)| (layout_title(action, l), shortcut)));
    all
}

fn layout_title(action: LayoutCommand, l: Lang) -> String {
    let panel = match action {
        LayoutCommand::Show(panel) => {
            return format!("{} · {}", l.t("Show panel", "Pokaż panel"), panel.title(l));
        }
        LayoutCommand::Toggle(place) | LayoutCommand::Enlarge(place) => match place {
            Place::Left => l.t("left panel", "lewy panel"),
            Place::Bottom => l.t("bottom panel", "dolny panel"),
            Place::Right => l.t("Details", "Szczegóły"),
        },
        LayoutCommand::Reset => return l.t("Reset layout", "Przywróć układ").into(),
    };
    let verb = if matches!(action, LayoutCommand::Enlarge(_)) {
        l.t("Enlarge", "Powiększ")
    } else {
        l.t("Toggle", "Pokaż lub ukryj")
    };
    format!("{verb} {panel}")
}

#[derive(Clone, Default)]
pub(super) struct Palette {
    mode: Mode,
    visible: bool,
    focus_input: bool,
    origin: Option<Id>,
    query: String,
    cursor: usize,
}

impl Palette {
    pub(super) fn is_open(&self) -> bool {
        self.visible
    }

    pub(super) fn open(&mut self, ctx: &Context, mode: Mode) {
        if !self.visible {
            self.origin = ctx.memory(|memory| memory.focused());
        }
        self.visible = true;
        self.focus_input = true;
        self.mode = mode;
        self.query.clear();
        self.cursor = 0;
        ctx.request_repaint();
    }

    fn close(&mut self, ctx: &Context) {
        self.visible = false;
        ctx.request_repaint();
    }

    pub(super) fn shortcut(&mut self, ctx: &Context) -> Option<Action> {
        if !self.visible {
            if let Some(id) = self.origin.take() {
                ctx.memory_mut(|memory| memory.request_focus(id));
            }
        }
        if ctx.any_popup_open() {
            return None;
        }
        if ctx.input_mut(|input| input.consume_key(CTRL_SHIFT, Key::P)) {
            self.open(ctx, Mode::Commands);
        } else if ctx.input_mut(|input| input.consume_key(Modifiers::COMMAND, Key::P)) {
            self.open(ctx, Mode::Pages);
        } else if !self.visible && !ctx.text_edit_focused() {
            return ctx.input_mut(|input| {
                if input.consume_key(Modifiers::NONE, Key::F1) {
                    return Some(Action::OpenPage(PageKind::Help));
                }
                BINDINGS
                    .iter()
                    .find(|binding| input.consume_shortcut(&binding.shortcut))
                    .map(|binding| binding.action.clone())
            });
        }
        None
    }

    pub(super) fn draw(&mut self, ctx: &Context, l: Lang, items: &[Item]) -> Option<Action> {
        if !self.visible {
            return None;
        }
        let id = Id::unique("workbench-palette");
        let response = dialog::search(ctx, id, |ui| self.contents(ui, l, items));
        if response.inner.is_some() || response.should_close() {
            self.close(ctx);
        }
        response.inner
    }

    fn contents(&mut self, ui: &mut Ui, l: Lang, items: &[Item]) -> Option<Action> {
        let input_id = ui.make_persistent_id("query");
        let (step, enter) = ui.input_mut(|input| {
            let down = input.consume_key(Modifiers::NONE, Key::ArrowDown);
            let up = input.consume_key(Modifiers::NONE, Key::ArrowUp);
            let enter = input.consume_key(Modifiers::NONE, Key::Enter);
            (i8::from(down) - i8::from(up), enter)
        });
        let typed = self.query.trim_start();
        let mark = match typed.chars().next() {
            Some('>') => Some(Mode::Commands),
            Some(':') => Some(Mode::Points),
            Some('@') => Some(Mode::Parts),
            _ => Some(self.mode),
        };
        let mark = match mark {
            Some(Mode::Commands) => Some((">", l.t("Commands", "Polecenia"))),
            Some(Mode::Points) => Some((":", l.t("Points", "Punkty"))),
            Some(Mode::Parts) => Some(("@", l.t("Parts of this page", "Części tej strony"))),
            _ => None,
        };
        let name = l.t("Search pages and commands", "Szukaj stron i poleceń");
        let hint = l.t(
            "Type to search. Start with > for commands, @ for parts of this page, : for points.",
            "Pisz, aby szukać. Znak > to polecenia, @ części tej strony, : punkty.",
        );
        let editor = palette_list::field(ui, mark, &mut self.query, input_id, hint, name);
        if std::mem::take(&mut self.focus_input) {
            editor.request_focus();
        }
        if editor.changed() {
            self.cursor = 0;
        }
        let modes = [
            (Mode::Pages, l.t("Go to page", "Przejdź do strony")),
            (Mode::Commands, l.t("Commands", "Polecenia")),
            (Mode::Parts, l.t("Parts of this page", "Części tej strony")),
            (Mode::Points, l.t("Points", "Punkty")),
        ];
        let chips = modes.map(|(mode, title)| {
            let name = format!("{} · {title}", l.t("Palette", "Paleta"));
            (title, name, self.mode == mode)
        });
        if let Some(index) = palette_list::chips(ui, &chips) {
            self.open(ui.ctx(), modes[index].0);
        }
        let typed = self.query.trim_start();
        let (mode, query) = if let Some(query) = typed.strip_prefix('>') {
            (Mode::Commands, query)
        } else if let Some(query) = typed.strip_prefix(':') {
            (Mode::Points, query)
        } else if let Some(query) = typed.strip_prefix('@') {
            (Mode::Parts, query)
        } else {
            (self.mode, self.query.as_str())
        };
        let mut commands = BINDINGS
            .iter()
            .map(|binding| binding.item(ui.ctx(), l))
            .collect::<Vec<_>>();
        let layout = layout_bindings().collect::<Vec<_>>();
        commands.extend(
            layout
                .iter()
                .filter_map(|(action, _)| {
                    (!matches!(action, LayoutCommand::Show(_))).then_some(*action)
                })
                .chain(Panel::all().map(LayoutCommand::Show))
                .chain(
                    [Place::Left, Place::Bottom, Place::Right]
                        .into_iter()
                        .map(LayoutCommand::Enlarge),
                )
                .map(|action| Item {
                    title: layout_title(action, l),
                    detail: layout
                        .iter()
                        .find(|(bound, _)| *bound == action)
                        .map(|(_, shortcut)| ui.ctx().format_shortcut(shortcut))
                        .unwrap_or_default(),
                    aliases: layout_title(action, Lang(!l.0)),
                    action: Action::Layout(action),
                    shown: None,
                }),
        );
        let mut results = find_items(mode, query, items.iter().chain(&commands));
        if results.is_empty() {
            ui.weak(l.t("No matches", "Brak wyników"));
            return None;
        }
        let total = results.len();
        results.truncate(100);
        self.cursor = self
            .cursor
            .saturating_add_signed(step as isize)
            .min(results.len() - 1);
        let mut selected = enter.then(|| results[self.cursor].action.clone());
        let formatted: Vec<String> = shortcuts(l)
            .iter()
            .map(|(_, shortcut)| ui.ctx().format_shortcut(shortcut))
            .collect();
        let height = (ui.ctx().content_rect().height() * 0.56).clamp(70.0, 420.0);
        ui.add_space(2.0);
        egui::ScrollArea::vertical()
            .max_height(height)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for (index, item) in results.into_iter().enumerate() {
                    ui.push_id(index, |ui| {
                        let caption = if item.detail.is_empty() {
                            item.title.clone()
                        } else {
                            format!("{} · {}", item.title, item.detail)
                        };
                        let keys = formatted
                            .contains(&item.detail)
                            .then_some(item.detail.as_str());
                        let (icon, ink) = item.look();
                        let response =
                            palette_list::row(
                                ui,
                                &palette_list::Row {
                                    icon: Some(icon),
                                    ink,
                                    label: item.shown.as_ref().map_or(&item.title, |s| &s.label),
                                    detail: match (&item.shown, keys) {
                                        (_, Some(_)) => "",
                                        (Some(shown), None) => &shown.detail,
                                        (None, None) => &item.detail,
                                    },
                                    keys,
                                    badge: item.shown.as_ref().filter(|s| s.described).map(|_| {
                                        (l.t("only described", "tylko opisane"), Ink::Claim)
                                    }),
                                    name: &format!("{} · {caption}", l.t("Palette", "Paleta")),
                                    at: index == self.cursor,
                                },
                            );
                        if step != 0 && index == self.cursor {
                            response.scroll_to_me(None);
                        }
                        if response.clicked() {
                            selected = Some(item.action.clone());
                        }
                    });
                }
            });
        ui.add_space(4.0);
        if total > 100 {
            ui.weak(l.t(
                "Narrow your search to see more results",
                "Zawęź wyszukiwanie, aby zobaczyć dalsze wyniki",
            ));
        }
        selected
    }
}

/// Whether the row goes somewhere; the others are commands.
fn is_page(action: &Action) -> bool {
    matches!(
        action,
        Action::OpenPage(_) | Action::OpenDocument(_) | Action::OpenProjected(_)
    )
}

/// Comparing and narrowing open a page, and are commands too.
fn is_command_page(action: &Action) -> bool {
    matches!(
        action,
        Action::OpenProjected(Page::ClaimCompare(_) | Page::ClaimImpact(_))
    )
}

fn find_items<'a>(mode: Mode, query: &str, items: impl Iterator<Item = &'a Item>) -> Vec<&'a Item> {
    let query = fold(query.trim());
    let mut ranked = items
        .filter_map(|item| {
            if matches!(item.action, Action::OpenPoint(_)) != (mode == Mode::Points)
                || matches!(item.action, Action::Part(_)) != (mode == Mode::Parts)
            {
                return None;
            }
            let page = is_page(&item.action);
            if query.is_empty() {
                return match mode {
                    Mode::Points | Mode::Parts => true,
                    Mode::Pages => page,
                    Mode::Commands => !page || is_command_page(&item.action),
                }
                .then_some((0, item));
            }
            if mode == Mode::Commands && page && !is_command_page(&item.action) {
                return None;
            }
            let title = fold(&item.title);
            let haystack = fold(&format!("{} {} {}", item.title, item.detail, item.aliases));
            query
                .split_whitespace()
                .all(|word| haystack.contains(word))
                .then(|| {
                    let rank = if title == query {
                        0
                    } else if title.starts_with(&query) {
                        1
                    } else {
                        2
                    };
                    (rank, item)
                })
        })
        .collect::<Vec<_>>();
    // With nothing typed the commands stand in the mockup's order; typed queries keep theirs.
    let listed = mode == Mode::Commands && query.is_empty();
    ranked.sort_by_key(|(rank, item)| {
        let place = if listed {
            command_place(&item.action)
        } else {
            0
        };
        (*rank, place)
    });
    ranked.into_iter().map(|(_, item)| item).collect()
}

/// The order of the commands of the mockup's list (`design/mockup/workbench/content/app/palette.json`,
/// "run"; what each does is named in `commands.json`). A command the mockup does not list comes
/// after these and keeps its place.
fn command_place(action: &Action) -> u8 {
    use LayoutCommand::{Show, Toggle};
    match action {
        Action::Layout(Show(Panel::Lab)) => 0,
        Action::Layout(Show(Panel::Find)) => 1,
        Action::Layout(Show(Panel::Changes)) => 2,
        Action::Layout(Show(Panel::Checks)) => 3,
        Action::Layout(Show(Panel::Review)) => 4,
        Action::Layout(Show(Panel::Records)) => 5,
        Action::Layout(Toggle(Place::Left)) => 6,
        Action::Layout(Toggle(Place::Bottom)) => 7,
        Action::Layout(Toggle(Place::Right)) => 8,
        Action::Split => 9,
        Action::Layout(Show(Panel::Problems)) => 10,
        Action::OpenProjected(Page::ClaimCompare(_)) => 11,
        Action::OpenProjected(Page::ClaimImpact(_)) => 12,
        Action::SeenChanges => 13,
        Action::Reload => 14,
        Action::OpenSettings => 15,
        Action::Layout(Show(Panel::Log)) => 16,
        _ => u8::MAX,
    }
}

fn fold(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(|character| match character {
            'ą' => 'a',
            'ć' => 'c',
            'ę' => 'e',
            'ł' => 'l',
            'ń' => 'n',
            'ó' => 'o',
            'ś' => 's',
            'ź' | 'ż' => 'z',
            other => other,
        })
        .collect()
}

#[cfg(test)]
mod tests;
