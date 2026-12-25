use super::{
    board::Page,
    widgets::Lang,
    workbench_layout::{layout_bindings, LayoutCommand, PageKind, Panel, Place},
    Ui,
};
use crate::theme;
use eframe::egui::{self, Context, Id, Key, KeyboardShortcut, Modifiers};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Mode {
    #[default]
    Pages,
    Commands,
    Points,
}

#[allow(clippy::large_enum_variant)] // one value per choice; boxing buys nothing
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Action {
    OpenPage(PageKind),
    OpenDocument(String),
    SelectProject(String),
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
}

pub(super) struct Item {
    pub title: String,
    pub detail: String,
    pub aliases: String,
    pub action: Action,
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
        let response = egui::Modal::new(Id::unique("workbench-palette"))
            .show(ctx, |ui| self.contents(ui, l, items));
        if response.inner.is_some() || response.should_close() {
            self.close(ctx);
        }
        response.inner
    }

    fn contents(&mut self, ui: &mut Ui, l: Lang, items: &[Item]) -> Option<Action> {
        ui.set_width((ui.ctx().content_rect().width() - 48.0).clamp(100.0, 530.0));
        let input_id = ui.make_persistent_id("query");
        let (step, enter) = ui.input_mut(|input| {
            let down = input.consume_key(Modifiers::NONE, Key::ArrowDown);
            let up = input.consume_key(Modifiers::NONE, Key::ArrowUp);
            let enter = input.consume_key(Modifiers::NONE, Key::Enter);
            (i8::from(down) - i8::from(up), enter)
        });
        ui.horizontal(|ui| {
            for (mode, title) in [
                (Mode::Pages, l.t("Go to page", "Przejdź do strony")),
                (Mode::Commands, l.t("Commands", "Polecenia")),
                (Mode::Points, l.t("Points", "Punkty")),
            ] {
                if ui
                    .selectable_label(self.mode == mode, title)
                    .accessible_name(format!("{} · {title}", l.t("Palette", "Paleta")))
                    .clicked()
                {
                    self.open(ui.ctx(), mode);
                }
            }
        });
        let name = l.t("Search pages and commands", "Szukaj stron i poleceń");
        let hint = l.t(
            "Type to search. Start with > for commands, : for points.",
            "Pisz, aby szukać. Znak > zaczyna polecenia, : punkty.",
        );
        let editor = ui
            .add(
                egui::TextEdit::singleline(&mut self.query)
                    .id(input_id)
                    .hint_text(hint)
                    .desired_width(f32::INFINITY),
            )
            .accessible_name(name);
        if std::mem::take(&mut self.focus_input) {
            editor.request_focus();
        }
        if editor.changed() {
            self.cursor = 0;
        }
        let typed = self.query.trim_start();
        let (mode, query) = if let Some(query) = typed.strip_prefix('>') {
            (Mode::Commands, query)
        } else if let Some(query) = typed.strip_prefix(':') {
            (Mode::Points, query)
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
        let height = (ui.ctx().content_rect().height() * 0.55).clamp(70.0, 330.0);
        egui::ScrollArea::vertical()
            .max_height(height)
            .show(ui, |ui| {
                for (index, item) in results.into_iter().enumerate() {
                    ui.push_id(index, |ui| {
                        let caption = if item.detail.is_empty() {
                            item.title.clone()
                        } else {
                            format!("{} · {}", item.title, item.detail)
                        };
                        let selectable = index == self.cursor;
                        let button = if let Some(icon) = kind_icon(&item.action) {
                            let image = crate::icons::image_sized(icon, theme::TEXT_3(), 14.0);
                            egui::Button::selectable(selectable, (image, caption.as_str()))
                        } else if item.detail.is_empty() {
                            egui::Button::selectable(selectable, &caption)
                        } else {
                            egui::Button::selectable(selectable, &item.title)
                                .shortcut_text(&item.detail)
                        };
                        let response = ui
                            .add_sized([ui.available_width(), 26.0], button.truncate())
                            .accessible_name(format!("{} · {caption}", l.t("Palette", "Paleta")))
                            .on_hover_text(caption);
                        if step != 0 && index == self.cursor {
                            response.scroll_to_me(None);
                        }
                        if response.clicked() {
                            selected = Some(item.action.clone());
                        }
                    });
                }
            });
        if total > 100 {
            ui.weak(l.t(
                "Narrow your search to see more results",
                "Zawęź wyszukiwanie, aby zobaczyć dalsze wyniki",
            ));
        }
        selected
    }
}

/// The picture of the kind of thing a row goes to; commands have none.
fn kind_icon(action: &Action) -> Option<crate::icons::Icon> {
    use crate::icons::Icon;
    let kind = match action {
        Action::OpenPage(kind) => *kind,
        Action::OpenProjected(page) => page.kind(),
        Action::OpenDocument(_) => PageKind::Record,
        Action::OpenPoint(_) => PageKind::Data,
        Action::SelectProject(_) => PageKind::Project,
        _ => return None,
    };
    Some(match kind {
        PageKind::Claim => Icon::Claims,
        PageKind::Finding => Icon::Findings,
        PageKind::Run => Icon::History,
        PageKind::Data => Icon::Datasets,
        PageKind::Record => Icon::Evidence,
        PageKind::Project => Icon::Projects,
        PageKind::Lab => Icon::Labs,
        PageKind::Help => Icon::Help,
        PageKind::Graph => Icon::Relations,
        _ => Icon::Inspector,
    })
}

/// Whether the row goes somewhere; the others are commands.
fn is_page(action: &Action) -> bool {
    matches!(
        action,
        Action::OpenPage(_) | Action::OpenDocument(_) | Action::OpenProjected(_)
    )
}

fn find_items<'a>(mode: Mode, query: &str, items: impl Iterator<Item = &'a Item>) -> Vec<&'a Item> {
    let query = fold(query.trim());
    let mut ranked = items
        .filter_map(|item| {
            if matches!(item.action, Action::OpenPoint(_)) != (mode == Mode::Points) {
                return None;
            }
            let page = is_page(&item.action);
            if query.is_empty() {
                return (mode == Mode::Points || page == (mode == Mode::Pages))
                    .then_some((0, item));
            }
            if mode == Mode::Commands && page {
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
    ranked.sort_by_key(|(rank, _)| *rank);
    ranked.into_iter().map(|(_, item)| item).collect()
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
