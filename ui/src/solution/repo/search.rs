//! Search, commands and the revision, across the top: the bar, and the search dialog it opens.
mod picker;
mod words;

use super::super::{
    look::{self, command_center, dialog, logo, palette_list, title_bar},
    widgets::Lang,
    workbench_layout,
};
use super::{records::kind_ink, Cx};
use crate::{icons::Icon, suggest, Model};
use eframe::egui::{self, vec2, Context, Id, Key, Response, Ui};
use pulse::command::Command;

/// The widest the folder name and the revision may be; in a narrow window, the second number.
const NAME_WIDTH: (f32, f32) = (220.0, 120.0);
const REVISION_WIDTH: (f32, f32) = (220.0, 130.0);
/// With less room than this the search box is only its icon.
const BOX_LEAST: f32 = 120.0;
const LIST_MOST: f32 = 442.0;
const FIELD: &str = "repo-find-field";

#[derive(Default)]
pub(super) struct State {
    /// The highlight of the last frame: the list scrolls only when it moves.
    picked: Option<usize>,
}

pub(super) fn show(ui: &mut Ui, state: &mut State, cx: &mut Cx<'_>) {
    bar(ui, cx);
    // Ctrl+K, or a press on the box.
    if cx.m.focus_filter {
        cx.m.search_open = true;
        cx.m.picker_open = false;
        cx.m.help_open = false;
    }
    if cx.m.search_open && (cx.m.picker_open || cx.m.open_dialog || cx.m.help_open) {
        leave(cx.m);
    }
    if cx.m.open_dialog || cx.m.help_open {
        cx.m.picker_open = false;
    }
    // A lab chosen or returned to leaves this face; no dialog is drawn over it.
    if cx.m.solution.active {
        return;
    }
    let ctx = ui.ctx().clone();
    if cx.m.search_open {
        find(&ctx, state, cx);
    }
    // Closed, the list is still told each frame of the revision and the repository, as the old
    // window's is; else the next opening takes a change made in between for one of its own and
    // forgets the filter to restore.
    if !cx.m.search_open {
        suggest::track(cx.m, Id::unique(FIELD), false, |_| None);
    }
    if cx.m.picker_open {
        picker::show(&ctx, cx);
    }
}

fn bar(ui: &mut Ui, cx: &mut Cx<'_>) {
    let narrow = ui.ctx().content_rect().width() < workbench_layout::NARROW;
    egui::Panel::top("repo-topbar")
        .exact_size(title_bar::HEIGHT)
        .frame(egui::Frame::NONE)
        .show_separator_line(false)
        .show(ui, |ui| {
            title_bar::show(ui, |ui| parts(ui, cx, narrow));
        });
}

fn parts(ui: &mut Ui, cx: &mut Cx<'_>, narrow: bool) {
    let l = cx.l;
    let m = &mut *cx.m;
    let width = |sizes: (f32, f32)| if narrow { sizes.1 } else { sizes.0 };
    logo::show(ui, !narrow);
    if m.solution.can_return_from_records() {
        let words = l.t("Back to Research", "Wróć do badań");
        if title_bar::button(ui, Icon::Back, words, words, false)
            .on_hover_text("Alt+←")
            .clicked()
        {
            m.solution.resume_research();
        }
    }
    if let Some(name) = m.repo.as_ref().and_then(|p| p.file_name()) {
        let words = look::text(name.to_string_lossy(), 12.0, true);
        ui.allocate_ui(vec2(width(NAME_WIDTH), title_bar::side()), |ui| {
            ui.add(egui::Label::new(words).truncate());
        });
    }
    let open = l.t("Open\u{2026}", "Otwórz\u{2026}");
    if title_bar::button(ui, Icon::Open, open, open, m.open_dialog).clicked() {
        m.open_dialog = !m.open_dialog;
        m.focus_open = m.open_dialog;
        if m.open_dialog {
            m.rescan_projects();
        }
    }
    let revision = if m.session.is_some() {
        format!("{} \u{b7} {}", m.revision_label(), m.short_commit())
    } else {
        l.t("no repository", "brak repozytorium").to_owned()
    };
    let font = look::font(12.0, true);
    let shown = crate::panels::fit_text(ui, &revision, &font, width(REVISION_WIDTH));
    let mut response = title_bar::button(ui, Icon::Head, &shown, &revision, m.picker_open);
    if shown != revision {
        response = response.on_hover_text(&revision);
    }
    if response.clicked() {
        m.picker_open = !m.picker_open;
        m.focus_rev = m.picker_open;
    }
    search_box(ui, l, m);
}

/// The box says what narrows the Queue, so a filter is seen also while the Queue is not.
fn search_box(ui: &mut Ui, l: Lang, m: &mut Model) {
    let mut on = Vec::new();
    // The words of the Queue's own buttons.
    if m.ui.filter.only_author {
        on.push(l.t("Needs author", "Czeka na autora"));
    }
    if m.ui.filter.only_ready {
        on.push(l.t("Ready", "Gotowe"));
    }
    if !m.filter_text.trim().is_empty() {
        on.push(m.filter_text.trim());
    }
    let usual = l.t(
        "Search records or run a command",
        "Szukaj rekordów lub wpisz polecenie",
    );
    let (words, name) = if on.is_empty() {
        (usual.to_owned(), usual.to_owned())
    } else {
        let words = on.join(" \u{b7} ");
        let name = format!("{usual} \u{b7} {words}");
        (words, name)
    };
    let room = ui.available_width() - 12.0;
    let response = if room < BOX_LEAST {
        let lit = m.search_open || !on.is_empty();
        title_bar::tool(ui, Icon::Search, &name, lit).on_hover_text(&words)
    } else {
        let width = command_center::width_for(ui.ctx().content_rect().width())
            .min(room)
            .max(BOX_LEAST);
        ui.add_space(((room - width) / 2.0).max(0.0));
        command_center::show(ui, &words, "Ctrl+K", &name, width)
    };
    if response.clicked() {
        // As Ctrl+K, so that Esc restores the filter whichever way the dialog was opened.
        m.suggest_filter_before
            .get_or_insert_with(|| m.ui.filter.text.clone());
        m.focus_filter = true;
    }
}

/// The dialog closes and the typed filter stays.
fn leave(m: &mut Model) {
    m.search_open = false;
    m.suggest_filter_before = None;
}

fn surrender(ctx: &Context) {
    ctx.memory_mut(|mem| {
        if let Some(id) = mem.focused() {
            mem.surrender_focus(id);
        }
    });
    ctx.request_repaint();
}

/// The height of a list in a dialog: whole rows only.
fn list_height(ctx: &Context) -> f32 {
    let room = (ctx.content_rect().height() * 0.56).min(LIST_MOST);
    (room / palette_list::ROW).floor().max(2.0) * palette_list::ROW
}

fn find(ctx: &Context, state: &mut State, cx: &mut Cx<'_>) {
    let response = dialog::search(ctx, Id::unique("repo-find"), |ui| contents(ui, state, cx));
    let done = response.inner;
    // Esc was read by the window before; what is left to close it is a press outside.
    if done || response.should_close() {
        leave(cx.m);
        surrender(ctx);
    }
}

/// True when the dialog has done its work.
fn contents(ui: &mut Ui, state: &mut State, cx: &mut Cx<'_>) -> bool {
    let l = cx.l;
    let id = Id::unique(FIELD);
    let name = l.t(
        "Search records or run a command",
        "Szukaj rekordów lub wpisz polecenie",
    );
    let hint = l.t(
        "An identifier, words of a title or a command",
        "Identyfikator, słowa z tytułu lub polecenie",
    );
    let field = palette_list::field(ui, None, &mut cx.m.filter_text, id, hint, name);
    if std::mem::take(&mut cx.m.focus_filter) {
        crate::panels::focus_and_select_all(ui.ctx(), &field, &cx.m.filter_text);
    }
    if field.changed() {
        cx.out
            .push(Command::SetFilterText(cx.m.filter_text.clone()));
    }
    let also: suggest::Also = if l.0 { words::polish } else { |_| None };
    if let Some((item, in_tab)) = suggest::track(cx.m, id, true, also) {
        suggest::run(cx.m, item, in_tab, cx.out);
        return true;
    }
    if field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
        if let Some(t) = crate::panels::enter_filter(cx.m, cx.out) {
            let words = l.t("not an identifier", "to nie jest identyfikator");
            cx.m.status = format!("{words}: {t}");
            cx.m.status_is_error = false;
        }
        return true;
    }

    let selected = cx.m.suggest.selected;
    let moved = state.picked != selected;
    state.picked = selected;
    let items = cx.m.suggest.items.clone();
    let mut clicked = None;
    if !items.is_empty() {
        let height = list_height(ui.ctx());
        egui::ScrollArea::vertical()
            .id_salt("repo-find-rows")
            .max_height(height)
            // The area of a dialog starts 400 high, which would cut the list between two rows.
            .min_scrolled_height(height)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for (index, item) in items.into_iter().enumerate() {
                    let at = selected == Some(index);
                    let response = row(ui, l, &item, at);
                    if moved && at {
                        response.scroll_to_me(None);
                    }
                    if response.clicked() {
                        clicked = Some(item);
                    }
                }
            });
    }
    ui.add_space(4.0);
    let Some(item) = clicked else {
        return false;
    };
    suggest::close(cx.m);
    suggest::run(cx.m, item, false, cx.out);
    true
}

fn row(ui: &mut Ui, l: Lang, item: &suggest::Item, at: bool) -> Response {
    let command = l.t("Command", "Polecenie");
    let (icon, ink, label, detail, keys, name) = match item {
        suggest::Item::Record { id, title, kind } => (
            Some(crate::widgets::kind_icon(kind)),
            kind_ink(kind),
            id.clone(),
            title.as_str(),
            None,
            format!("{} {id}", l.t("Suggestion", "Podpowiedź")),
        ),
        suggest::Item::Window { name, key, .. } => {
            let (words, help) = words::command(l, name);
            let label = format!("{command} {words}");
            (
                None,
                look::Ink::Muted,
                words,
                help,
                (!key.is_empty()).then_some(*key),
                label,
            )
        }
        suggest::Item::Dev { name, help } => (
            None,
            look::Ink::Muted,
            (*name).to_owned(),
            *help,
            None,
            format!("{command} {name}"),
        ),
    };
    palette_list::row(
        ui,
        &palette_list::Row {
            icon,
            ink,
            label: &label,
            detail,
            keys,
            badge: None,
            name: &name,
            at,
        },
    )
}
