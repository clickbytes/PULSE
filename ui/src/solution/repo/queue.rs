//! The queue, in the bottom panel: the filters, the files that could not be read and the records
//! that wait, those that need the author first.
use super::super::{
    look::{
        self,
        table::{grouped, Line, Rich},
        Ink,
    },
    widgets::Lang,
};
use super::{records::kind_ink, tabs::kind_name, Cx};
use crate::{Model, PanelAction};
use eframe::egui::{self, Sense, Ui};
use pulse::command::Command;
use pulse::view::{QueueRow, QueueView};

const TEXT: f32 = 12.0;
const BUTTON_HEIGHT: f32 = 31.0;
/// The most room the list of unreadable files takes from the rows.
const PROBLEMS_HEIGHT: f32 = 62.0;

#[derive(Default)]
pub(super) struct State {
    problems_open: bool,
    /// The row the pointer chose: it is under the pointer, so it is not scrolled.
    clicked: Option<String>,
}

/// The colour of a status, split as `theme::status_color` splits it.
pub(super) fn status_ink(status: &str) -> Ink {
    match status {
        "proposed" => Ink::Amber,
        "reported" | "accepted" | "done" | "closed" => Ink::Green,
        "withdrawn" | "rejected" | "retracted" | "contested" => Ink::Rose,
        _ => Ink::Muted,
    }
}

pub(super) fn show(ui: &mut Ui, state: &mut State, cx: &mut Cx<'_>) {
    let l = cx.l;
    let m: &Model = cx.m;
    let loading = m.pending_queue.as_ref().map(|(rev, _)| m.rev_short(rev));
    if let Some(rev) = &loading {
        let words = l.t("loading queue at", "wczytywanie kolejki dla");
        note(ui, &format!("{words} {rev}\u{2026}"), Ink::Muted);
    }
    let view = m.queue_view();
    let shown = match view {
        Some(Ok(q)) => Some((q.rows.len(), q.total)),
        _ => None,
    };
    ui.scope(|ui| filters(ui, m, l, cx.out, shown));
    let q = match view {
        None => {
            if loading.is_none() {
                look::empty(
                    ui,
                    l.t("No repository opened.", "Nie otwarto repozytorium."),
                );
            }
            return;
        }
        Some(Err(e)) => {
            let words = l.t(
                "Error: cannot read repository",
                "Błąd: nie można odczytać repozytorium",
            );
            note(ui, &format!("{words}: {e}"), Ink::Rose);
            return;
        }
        Some(Ok(q)) => q,
    };
    ui.add_enabled_ui(loading.is_none(), |ui| {
        if ui.ctx().content_rect().width() < crate::NARROW_WIDTH {
            let words = l.t("Ctrl+B · Show records", "Ctrl+B · Pokaż rekordy");
            note(ui, words, Ink::Muted);
        }
        if !q.problems.is_empty() {
            unreadable(ui, state, l, &q.problems);
        }
        if q.rows.is_empty() {
            let message = if q.total == 0 {
                l.t(
                    "No queue items in this repository yet.",
                    "W tym repozytorium nie ma jeszcze nic w kolejce.",
                )
            } else {
                l.t(
                    "No queue items match the current filters. Clear the filters to see all items.",
                    "Żadna pozycja nie pasuje do filtrów. Wyczyść filtry, aby zobaczyć wszystkie.",
                )
            };
            look::empty(ui, message);
            return;
        }
        rows(ui, state, m, l, q, cx.out, cx.acts);
    });
}

fn note(ui: &mut Ui, words: &str, ink: Ink) {
    let words = look::text(words, TEXT, false).color(ink.color());
    ui.add(egui::Label::new(words).wrap());
}

/// The two filters, and at the right end how many rows they leave.
fn filters(ui: &mut Ui, m: &Model, l: Lang, out: &mut Vec<Command>, shown: Option<(usize, usize)>) {
    // The count is of the queue without filters; a failed one is never shown as 0.
    let (count, failed) = match m.base.as_ref().map(|(_, v)| v) {
        Some(Ok(b)) => (
            b.rows
                .iter()
                .filter(|r| r.needs_author())
                .count()
                .to_string(),
            None,
        ),
        Some(Err(e)) => ("?".to_string(), Some(e.to_string())),
        None => ("?".to_string(), None),
    };
    // The line of the strip is as high as its buttons, so they do not reach above it.
    ui.spacing_mut().interact_size.y = look::tall(BUTTON_HEIGHT);
    look::row::strip_with_end(
        ui,
        |ui| {
            let words = format!("{} · {count}", l.t("Needs author", "Czeka na autora"));
            if look::toggle_button(ui, &words, m.ui.filter.only_author).clicked() {
                out.push(Command::ToggleAuthorFilter);
            }
            let words = l.t("Ready", "Gotowe");
            if look::toggle_button(ui, words, m.ui.filter.only_ready).clicked() {
                out.push(Command::ToggleReadyFilter);
            }
            if let Some(e) = failed {
                let words = l.t("The count could not be read", "Nie można odczytać liczby");
                ui.label(look::text(words, TEXT, false).color(Ink::Rose.color()))
                    .on_hover_text(e);
            }
        },
        |ui| {
            if let Some((rows, total)) = shown {
                let words = if l.0 {
                    format!("Widoczne: {rows} z {total}")
                } else {
                    format!("{rows} shown of {total}")
                };
                ui.label(look::text(words, TEXT, false).color(Ink::Muted.color()));
            }
        },
    );
}

/// How many files could not be read; which ones, on hover or after a click.
fn unreadable(ui: &mut Ui, state: &mut State, l: Lang, problems: &[(String, String)]) {
    let words = if l.0 {
        format!("Nie można odczytać plików: {}", problems.len())
    } else {
        crate::panels::problems_text(problems.len())
    };
    let list: Vec<String> = problems
        .iter()
        .map(|(path, reason)| format!("{path}: {reason}"))
        .collect();
    let words = look::text(words, TEXT, false).color(Ink::Rose.color());
    let response = ui
        .add(egui::Label::new(words).sense(Sense::click()))
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(list.join("\n"));
    if crate::widgets::reveal_focus(response).clicked() {
        state.problems_open = !state.problems_open;
    }
    if state.problems_open {
        egui::ScrollArea::vertical()
            .id_salt("repo-queue-problems")
            .max_height(PROBLEMS_HEIGHT)
            .show(ui, |ui| {
                for line in &list {
                    note(ui, line, Ink::Muted);
                }
            });
    }
}

fn rows(
    ui: &mut Ui,
    state: &mut State,
    m: &Model,
    l: Lang,
    q: &QueueView,
    out: &mut Vec<Command>,
    acts: &mut Vec<PanelAction>,
) {
    let selected = m.ui.selected.as_deref();
    let (needs, waiting): (Vec<_>, Vec<_>) = q
        .rows
        .iter()
        .map(|r| (r, kind_name(l, &r.kind)))
        .partition(|(r, _)| r.needs_author());
    let groups = [
        (l.t("Needs you", "Czeka na ciebie"), needs),
        (l.t("Waiting", "Oczekujące"), waiting),
    ];
    let mut lines = Vec::new();
    // The record of each line; a heading has none.
    let mut order: Vec<Option<&QueueRow>> = Vec::new();
    for (name, group) in &groups {
        if group.is_empty() {
            continue;
        }
        lines.push(Line::Group(format!("{name} ({})", group.len())));
        order.push(None);
        for (r, kind) in group {
            // The author rows are already under their own heading.
            let others = r
                .needs
                .iter()
                .filter(|need| !need.eq_ignore_ascii_case("author"))
                .map(|need| (need.as_str(), Ink::Muted));
            let id = Rich {
                words: &r.id,
                ink: Some(Ink::Text),
                icon: Some((
                    crate::widgets::kind_icon(&r.kind),
                    kind_ink(&r.kind).color(),
                )),
                pills: Vec::new(),
                hint: kind,
            };
            let status = Rich {
                words: &r.status,
                ink: None,
                icon: None,
                pills: std::iter::once((r.status.as_str(), status_ink(&r.status)))
                    .chain(others)
                    .collect(),
                hint: "",
            };
            let title = Rich {
                words: &r.title,
                ink: None,
                icon: None,
                pills: Vec::new(),
                hint: &r.title,
            };
            lines.push(Line::Row {
                cells: vec![id, status, title],
                selected: selected == Some(r.id.as_str()),
            });
            order.push(Some(*r));
        }
    }
    let reveal = m.pending_queue.is_none() && m.scroll_to_selected;
    let mut reveal_at = None;
    if reveal {
        acts.push(PanelAction::SelectionScrolled);
        let clicked = state.clicked.take();
        if clicked.as_deref() != selected {
            reveal_at = order
                .iter()
                .position(|r| r.is_some_and(|r| Some(r.id.as_str()) == selected));
        }
    }
    let titles = ["ID", l.t("STATUS", "STAN"), l.t("TITLE", "TYTUŁ")];
    let Some((index, response)) = grouped(ui, "repo-queue", &titles, &lines, reveal_at) else {
        return;
    };
    let Some(Some(r)) = order.get(index) else {
        return;
    };
    if response.clicked() {
        // A click on the selected row changes nothing, so no later frame would forget it.
        if selected != Some(r.id.as_str()) {
            state.clicked = Some(r.id.clone());
        }
        out.push(Command::Select(r.id.clone()));
    }
    // One click previews; a double click opens the record's own tab.
    if response.double_clicked() {
        acts.push(PanelAction::OpenRecord(r.id.clone()));
    }
}
