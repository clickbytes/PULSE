//! The list of keys, and "Open selected". The other keys are read by the shell (`ui/src/keys.rs`)
//! before the frame is drawn.
use super::Cx;
use crate::solution::{look, widgets::Lang};
use crate::{theme, PanelAction};
use eframe::egui::{self, Id, Key, Modifiers, Ui};
use pulse::command::{CommandInfo, CATALOG};

#[derive(Default)]
pub(super) struct State {}

/// The column of the keys: the longest of them in the mono face.
const KEY_WIDTH: f32 = 150.0;

pub(super) fn show(ui: &mut Ui, _state: &mut State, cx: &mut Cx<'_>) {
    let ctx = ui.ctx().clone();
    open_selected(&ctx, cx);
    if !cx.m.help_open {
        return;
    }
    let l = cx.l;
    let response = look::dialog::search(&ctx, Id::unique("repo-keys"), |ui| list(ui, l));
    if response.should_close() || response.inner {
        cx.m.help_open = false;
    }
}

/// F12: the selected record gets its tab, as "Open selected" does in the research window.
fn open_selected(ctx: &egui::Context, cx: &mut Cx<'_>) {
    let dialog = cx.m.open_dialog || cx.m.picker_open || cx.m.help_open || cx.m.search_open;
    if cx.m.session.is_none() || dialog {
        return;
    }
    if !ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F12)) {
        return;
    }
    match cx.m.ui.selected.clone() {
        Some(id) => cx.acts.push(PanelAction::OpenRecord(id)),
        None => {
            let words = cx.l.t("nothing is selected", "nic nie jest zaznaczone");
            cx.m.set_error(words.into());
        }
    }
}

/// The groups of the list; true when Close was pressed.
fn list(ui: &mut Ui, l: Lang) -> bool {
    let mut close = false;
    // A low window scrolls the groups; the head and the Close button stay.
    let height = (ui.ctx().content_rect().height() - 200.0).max(120.0);
    egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(16, 12))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            ui.label(look::text(l.t("Keys", "Klawisze"), 15.0, true).color(theme::TEXT()));
            let intro = l.t(
                "F1 or ? opens this list, Esc closes it.",
                "F1 lub ? otwiera tę listę, Esc ją zamyka.",
            );
            ui.label(look::text(intro, 12.0, false).color(theme::TEXT_3()));
            look::hairline(ui);
            // A solid bar: a floating one is not seen until the pointer is over it.
            ui.spacing_mut().scroll = egui::style::ScrollStyle::solid();
            egui::ScrollArea::vertical()
                .max_height(height)
                .min_scrolled_height(height)
                .auto_shrink([false, true])
                .show(ui, |ui| groups(ui, l));
            look::hairline(ui);
            let words = l.t("Close", "Zamknij");
            close = look::button(ui, words, look::ButtonStyle::Outline).clicked();
        });
    close
}

fn groups(ui: &mut Ui, l: Lang) {
    const QUEUE: &[&str] = &[
        "select_next",
        "select_prev",
        "toggle_author_filter",
        "toggle_ready_filter",
    ];
    const FIND: &[&str] = &["set_filter_text", "set_revision", "capture", "refresh"];
    const PANELS: &[&str] = &[
        "reset_layout",
        "open_projects",
        "toggle_left",
        "toggle_bottom",
        "focus_next_panel",
        "close_tab",
        "close_picker",
    ];

    look::label(ui, l.t("Record documents", "Dokumenty rekordów"));
    row(
        ui,
        "Shift+Enter",
        l.t(
            "open the selected record from the Queue or its preview",
            "otwiera wybrany rekord z Kolejki lub z podglądu",
        ),
    );
    row(
        ui,
        "F12",
        l.t("open the selected record", "otwiera wybrany rekord"),
    );
    row(
        ui,
        "Enter / Esc",
        l.t(
            "open Relations from a loaded record tab / return to its document",
            "otwiera Powiązania z karty rekordu / wraca do dokumentu",
        ),
    );
    row(
        ui,
        "Alt+Left / Alt+Right",
        l.t(
            "back and forward between pages",
            "wstecz i dalej między stronami",
        ),
    );
    row(
        ui,
        "Ctrl+\\",
        l.t("split the page in two", "dzieli stronę na dwie"),
    );

    look::label(ui, l.t("Queue", "Kolejka"));
    commands(ui, l, |c| QUEUE.contains(&c.name));
    look::label(ui, l.t("Find and revision", "Szukanie i wersja"));
    commands(ui, l, |c| FIND.contains(&c.name));
    look::label(ui, l.t("Panels and windows", "Panele i okna"));
    commands(ui, l, |c| PANELS.contains(&c.name));
    row(
        ui,
        "F4",
        l.t(
            "hide or show the right region (Details)",
            "ukrywa lub pokazuje prawy obszar (Szczegóły)",
        ),
    );
    if crate::devtool::enabled() {
        row(
            ui,
            "Ctrl+F12",
            l.t("theme developer tool", "narzędzie do motywu"),
        );
        row(
            ui,
            "F11",
            l.t(
                "developer tool: swap themes A and B",
                "narzędzie do motywu: zamienia motywy A i B",
            ),
        );
    }

    // A command in no group is listed last, so no key is lost.
    let other = |c: &CommandInfo| {
        ![QUEUE, FIND, PANELS]
            .iter()
            .any(|names| names.contains(&c.name))
    };
    if CATALOG.iter().any(other) {
        look::label(ui, l.t("Other", "Inne"));
        commands(ui, l, other);
    }
}

fn commands(ui: &mut Ui, l: Lang, wanted: impl Fn(&CommandInfo) -> bool) {
    for command in CATALOG.iter().filter(|c| wanted(c)) {
        row(ui, command.key, help(l, command));
    }
}

fn row(ui: &mut Ui, keys: &str, words: &str) {
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            egui::vec2(KEY_WIDTH, 0.0),
            egui::Layout::left_to_right(egui::Align::Min),
            |ui| {
                ui.set_min_width(KEY_WIDTH);
                let keys = egui::RichText::new(keys)
                    .font(look::mono(12.0))
                    .color(theme::TEXT_2());
                ui.label(keys);
            },
        );
        let words = look::text(words, 13.0, false).color(theme::TEXT());
        ui.add(egui::Label::new(words).wrap());
    });
}

/// What a command of the catalogue does, with the names of this face's regions.
pub(super) fn help(l: Lang, command: &CommandInfo) -> &'static str {
    let english = command.help;
    let (english, polish) = match command.name {
        "select_next" => (english, "następny wiersz kolejki"),
        "select_prev" => (english, "poprzedni wiersz kolejki"),
        "toggle_author_filter" => (english, "pokazuje tylko rekordy, które czekają na autora"),
        "toggle_ready_filter" => (english, "pokazuje tylko rekordy gotowe"),
        "set_filter_text" => (
            english,
            "filtruje po identyfikatorze lub tytule; Enter na pełnym identyfikatorze wybiera rekord, także spoza kolejki",
        ),
        "set_revision" => (
            english,
            "wybiera oglądaną wersję: HEAD, znacznik lub wpisaną, np. 9444f6d^",
        ),
        "capture" => (english, "zamraża wybrany rekord w tej wersji"),
        "reset_layout" => (english, "przywraca domyślny układ paneli"),
        "open_projects" => (
            english,
            "okno projektów: wybór, dodawanie i usuwanie projektów oraz ich folderów (tylko w oknie)",
        ),
        "toggle_left" => (
            "hide or show the left region (Records) and put it back where it was (window only)",
            "ukrywa lub pokazuje lewy obszar (Rekordy) i przywraca go na miejsce (tylko w oknie)",
        ),
        "toggle_bottom" => (
            "hide or show the bottom region (Queue and History) and put it back where it was (window only)",
            "ukrywa lub pokazuje dolny obszar (Kolejka i Historia) i przywraca go na miejsce (tylko w oknie)",
        ),
        "refresh" => (
            english,
            "czyta HEAD na nowo; do tego czasu okno pokazuje commit, który otworzyło (tylko w oknie)",
        ),
        "focus_next_panel" => (
            english,
            "przenosi klawisze do następnego lub poprzedniego panelu (tylko w oknie)",
        ),
        "close_tab" => (
            english,
            "zamyka aktywną kartę; Kolejki nie można zamknąć (tylko w oknie)",
        ),
        "close_picker" => (
            english,
            "zamyka wybór wersji lub pole filtra (tylko w oknie)",
        ),
        // A new command is listed in English until it has its words here.
        _ => (english, english),
    };
    l.t(english, polish)
}
