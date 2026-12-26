use super::{
    board::Page,
    widgets::Lang,
    workbench_layout::{layout_bindings, LayoutCommand, PageKind, Panel, Place},
    Ui,
};
use crate::icons::Icon;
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
    /// The project, kept only where another row would read the same without it.
    pub project: Option<String>,
    /// The short name the lab file gives the thing.
    pub name: Option<String>,
    /// What a command or a part is, shown after its name (beside the keys, too).
    pub about: String,
    /// A sign of its own, when that of its page or command says less.
    pub icon: Option<(Icon, Ink)>,
    /// Belongs to a project that is not in front: listed only when typed.
    pub elsewhere: bool,
    /// Its project is named only while the row of its twin is listed too.
    pub beside_twin: bool,
}

impl Shown {
    /// The second line. `about` is what the command does; a page row says it only among commands.
    fn second(&self, commands: bool, with_project: bool) -> String {
        let words = if !self.about.is_empty() && (commands || self.detail.is_empty()) {
            &self.about
        } else {
            &self.detail
        };
        [
            self.project.as_deref().filter(|_| with_project),
            self.name.as_deref(),
            Some(words.as_str()),
        ]
        .into_iter()
        .flatten()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" · ")
    }
}

impl Item {
    /// The picture of its row and the colour of it.
    pub(super) fn look(&self) -> (Icon, Ink) {
        match &self.shown {
            Some(shown) if shown.disagrees => (Icon::Conflicts, Ink::Conflict),
            Some(Shown {
                icon: Some(look), ..
            }) => *look,
            _ => looks::row(&self.action),
        }
    }
}

/// What a command does, for those whose name does not say it.
fn about(action: &Action, l: Lang) -> Option<&'static str> {
    Some(match action {
        Action::Layout(LayoutCommand::Show(Panel::Changes)) => {
            l.t("Changes since you last looked", "Zmiany od ostatniego razu")
        }
        Action::Layout(LayoutCommand::Show(Panel::Log)) => l.t(
            "What PULSE read and calculated",
            "Co PULSE przeczytał i policzył",
        ),
        Action::OpenProjected(Page::ClaimCompare(_)) => {
            l.t("Opens the comparison page", "Otwiera stronę porównania")
        }
        Action::OpenProjected(Page::ClaimImpact(_)) => l.t(
            "Changes nothing; shows what a draft would touch",
            "Niczego nie zmienia; pokazuje, czego dotknąłby szkic",
        ),
        Action::SeenChanges => l.t(
            "Saves that you saw them. It is not a review.",
            "Zapisuje, że zostały obejrzane. To nie jest ocena.",
        ),
        Action::Reload => l.t(
            "Reads the lab's files again",
            "Czyta pliki laboratorium od nowa",
        ),
        _ => return None,
    })
}

/// The row of a command that has something to say about itself.
pub(super) fn command_shown(action: &Action, title: &str, l: Lang) -> Option<Shown> {
    about(action, l).map(|about| Shown {
        label: title.to_owned(),
        about: about.to_owned(),
        ..Default::default()
    })
}

/// The rows after "@": the headings the open page registered, which "On this page" lists too.
pub(super) fn parts(
    l: Lang,
    page: &str,
    sections: impl Iterator<Item = (String, Icon)>,
) -> Vec<Item> {
    sections
        .map(|(title, icon)| Item {
            title: title.clone(),
            detail: String::new(),
            aliases: String::new(),
            shown: Some(Shown {
                label: title.clone(),
                about: format!("{} {page}", l.t("part of", "część:")),
                icon: Some((icon, Ink::Muted)),
                ..Default::default()
            }),
            action: Action::Part(title),
        })
        .collect()
}

/// The keys as they are written on a keyboard.
pub(super) fn keys_worded(ctx: &Context, shortcut: &KeyboardShortcut) -> String {
    ctx.format_shortcut(shortcut).replace("Backslash", "\\")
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
        let title = l.t(self.english, self.polish);
        let mut aliases = l.t(self.polish, self.english).to_owned();
        if self.action == Action::Split {
            // The name it had before, so typing it still finds it.
            aliases.push_str("\nSplit editor\nPodziel obszar kart");
        }
        Item {
            title: title.into(),
            detail: keys_worded(ctx, &self.shortcut),
            aliases,
            action: self.action.clone(),
            shown: command_shown(&self.action, title, l),
        }
    }
}

const BINDINGS: &[Binding] = &[
    Binding::new(
        Action::Split,
        "Split the page in two",
        "Podziel stronę na dwie",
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
        LayoutCommand::Show(panel) => return show_title(panel, l),
        LayoutCommand::Toggle(place) | LayoutCommand::Enlarge(place) => place_name(place, l),
        LayoutCommand::Reset => return l.t("Reset layout", "Przywróć układ").into(),
    };
    let verb = if matches!(action, LayoutCommand::Enlarge(_)) {
        l.t("Enlarge", "Powiększ")
    } else if matches!(action, LayoutCommand::Toggle(Place::Right)) {
        l.t("Show or hide", "Pokaż lub ukryj")
    } else {
        l.t("Show or hide the", "Pokaż lub ukryj")
    };
    format!("{verb} {panel}")
}

fn place_name(place: Place, l: Lang) -> &'static str {
    match place {
        Place::Left => l.t("left panel", "lewy panel"),
        Place::Bottom => l.t("bottom panel", "dolny panel"),
        Place::Right => l.t("Details", "Szczegóły"),
    }
}

fn show_title(panel: Panel, l: Lang) -> String {
    match panel {
        Panel::Lab => l.t("Show the lab", "Pokaż laboratorium"),
        Panel::Find => l.t("Show Find", "Pokaż szukanie"),
        Panel::Changes => l.t("Show what changed", "Pokaż, co się zmieniło"),
        Panel::Checks => l.t("Show the checks", "Pokaż sprawdzenia"),
        Panel::Review => l.t(
            "Show what is waiting for your judgement",
            "Pokaż, co czeka na Twoją ocenę",
        ),
        Panel::Records => l.t("Show the records", "Pokaż rekordy"),
        Panel::Problems => l.t("Show what needs attention", "Pokaż, co wymaga uwagi"),
        Panel::Results => l.t("Show the check results", "Pokaż wyniki sprawdzeń"),
        Panel::Decisions => l.t("Show the decisions", "Pokaż decyzje"),
        Panel::Tasks => l.t("Show the to-do list", "Pokaż listę zadań"),
        Panel::Log => l.t("Show the log", "Pokaż dziennik"),
        Panel::Work => l.t("Show the AI at work", "Pokaż pracę AI"),
        Panel::Details => l.t("Show Details", "Pokaż Szczegóły"),
        Panel::Queue | Panel::History => {
            return format!("{} · {}", l.t("Show panel", "Pokaż panel"), panel.title(l));
        }
    }
    .into()
}

/// The name a layout command had before, so typing it still finds the command.
fn old_title(action: LayoutCommand, l: Lang) -> Option<String> {
    match action {
        LayoutCommand::Show(panel) => Some(format!(
            "{} · {}",
            l.t("Show panel", "Pokaż panel"),
            panel.title(l)
        )),
        LayoutCommand::Toggle(place) => Some(format!(
            "{} {}",
            l.t("Toggle", "Pokaż lub ukryj"),
            place_name(place, l)
        )),
        LayoutCommand::Enlarge(_) | LayoutCommand::Reset => None,
    }
}

/// Every name a layout command is found by, one to a line: the other language's and the old ones.
fn layout_aliases(action: LayoutCommand, l: Lang) -> String {
    let other = Lang(!l.0);
    [
        Some(layout_title(action, other)),
        old_title(action, l),
        old_title(action, other),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join("\n")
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
        // Backspace in an empty field leaves the mode, as removing its mark did.
        let leave = self.mode != Mode::Pages
            && self.query.is_empty()
            && ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Backspace));
        if leave {
            self.mode = Mode::Pages;
            self.cursor = 0;
        }
        let mark = match self.mode {
            Mode::Commands => Some((">", l.t("Commands", "Polecenia"))),
            Mode::Points => Some((":", l.t("Points", "Punkty"))),
            Mode::Parts => Some((
                l.t("parts", "części"),
                l.t("Parts of this page", "Części tej strony"),
            )),
            Mode::Pages => None,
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
        // A mark at the start of the field names the mode and is not part of what is searched.
        if let Some((mode, rest)) = marked(&self.query) {
            let end = rest.chars().count();
            self.mode = mode;
            self.query = rest;
            if let Some(mut state) = egui::text_edit::TextEditState::load(ui.ctx(), input_id) {
                let caret = egui::text::CCursorRange::one(egui::text::CCursor::new(end));
                state.cursor.set_char_range(Some(caret));
                state.store(ui.ctx(), input_id);
            }
            ui.ctx().request_repaint();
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
        let (mode, query) = (self.mode, self.query.as_str());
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
                .map(|action| {
                    let title = layout_title(action, l);
                    let run = Action::Layout(action);
                    Item {
                        detail: layout
                            .iter()
                            .find(|(bound, _)| *bound == action)
                            .map(|(_, shortcut)| keys_worded(ui.ctx(), shortcut))
                            .unwrap_or_default(),
                        aliases: layout_aliases(action, l),
                        shown: command_shown(&run, &title, l),
                        title,
                        action: run,
                    }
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
            .map(|(_, shortcut)| keys_worded(ui.ctx(), shortcut))
            .collect();
        let help_keys = keys_worded(ui.ctx(), &KeyboardShortcut::new(Modifiers::NONE, Key::F1));
        // Whole rows only, so the list never ends in half a row; 442 holds seventeen.
        let room = (ui.ctx().content_rect().height() * 0.56).min(442.0);
        let height = (room / palette_list::ROW).floor().max(2.0) * palette_list::ROW;
        ui.add_space(2.0);
        // The hidden twin of another project leaves the row of the one in front without a double.
        let alone: Vec<bool> = results
            .iter()
            .map(|item| {
                item.shown.as_ref().is_some_and(|shown| {
                    shown.beside_twin
                        && !results.iter().any(|other| {
                            !std::ptr::eq(*other, *item)
                                && other.shown.as_ref().is_some_and(|twin| {
                                    twin.label == shown.label && twin.name == shown.name
                                })
                        })
                })
            })
            .collect();
        egui::ScrollArea::vertical()
            .max_height(height)
            // The area of a dialog starts 400 high, which would cut the list between two rows.
            .min_scrolled_height(height)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for (index, item) in results.into_iter().enumerate() {
                    ui.push_id(index, |ui| {
                        let caption = if item.detail.is_empty() {
                            item.title.clone()
                        } else {
                            format!("{} · {}", item.title, item.detail)
                        };
                        let keys = if item.action == Action::OpenPage(PageKind::Help) {
                            Some(help_keys.as_str())
                        } else {
                            formatted
                                .contains(&item.detail)
                                .then_some(item.detail.as_str())
                        };
                        let commands = mode == Mode::Commands;
                        let second = item
                            .shown
                            .as_ref()
                            .map(|shown| shown.second(commands, !alone[index]));
                        let (mut icon, ink) = item.look();
                        // Among commands the comparison is what is done, not the page it opens.
                        if commands
                            && matches!(item.action, Action::OpenProjected(Page::ClaimCompare(_)))
                        {
                            icon = Icon::Branch;
                        }
                        let response =
                            palette_list::row(
                                ui,
                                &palette_list::Row {
                                    icon: Some(icon),
                                    ink,
                                    label: item.shown.as_ref().map_or(&item.title, |s| &s.label),
                                    detail: match (&second, keys) {
                                        (Some(second), _) => second,
                                        (None, Some(_)) => "",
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

/// Comparing, narrowing and Help open a page, and are commands too.
fn is_command_page(action: &Action) -> bool {
    matches!(
        action,
        Action::OpenProjected(Page::ClaimCompare(_) | Page::ClaimImpact(_))
            | Action::OpenPage(PageKind::Help)
    )
}

/// The mode a mark at the start stands for, and what is left without it.
fn marked(query: &str) -> Option<(Mode, String)> {
    let typed = query.trim_start();
    let mode = match typed.chars().next()? {
        '>' => Mode::Commands,
        ':' => Mode::Points,
        '@' => Mode::Parts,
        _ => return None,
    };
    Some((mode, typed[1..].trim_start().to_owned()))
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
                if item.shown.as_ref().is_some_and(|shown| shown.elsewhere) {
                    return None;
                }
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
                    // A command's other names rank as its name does.
                    let others = (!page)
                        .then(|| item.aliases.split('\n').map(fold))
                        .into_iter()
                        .flatten();
                    let rank = std::iter::once(title.clone())
                        .chain(others)
                        .map(|name| {
                            if name == query {
                                0
                            } else if name.starts_with(&query) {
                                1
                            } else {
                                2
                            }
                        })
                        .min()
                        .unwrap_or(2);
                    (rank, item)
                })
        })
        .collect::<Vec<_>>();
    // With nothing typed the rows stand in the mockup's order; typed queries keep theirs.
    ranked.sort_by_key(|(rank, item)| {
        let place = match mode {
            Mode::Commands if query.is_empty() => command_place(&item.action),
            Mode::Pages if query.is_empty() => page_place(&item.action),
            _ => 0,
        };
        (*rank, place)
    });
    ranked.into_iter().map(|(_, item)| item).collect()
}

/// The order of the pages of the mockup's "go to" list; the things of the lab stay before them.
fn page_place(action: &Action) -> u8 {
    match action {
        Action::OpenPage(PageKind::Start) => 1,
        Action::OpenPage(PageKind::Graph) => 2,
        Action::OpenPage(PageKind::History) => 3,
        Action::OpenProjected(Page::ClaimCompare(_)) => 4,
        Action::OpenPage(PageKind::Review) => 5,
        Action::OpenPage(PageKind::Lab) => 6,
        Action::OpenProjected(Page::Workspace(PageKind::Project, _)) => 7,
        Action::OpenPage(PageKind::Framework) => 8,
        Action::OpenPage(_)
        | Action::OpenProjected(Page::ClaimImpact(_) | Page::Workspace(PageKind::Formula, _)) => 9,
        _ => 0,
    }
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
        Action::OpenPage(PageKind::Help) => 16,
        Action::Layout(Show(Panel::Log)) => 17,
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
