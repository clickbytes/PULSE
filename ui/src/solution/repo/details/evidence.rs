//! The folding sections of Details: declared links, fields, and what the record rests on, what
//! rests on it and who only names it in prose.
use super::super::super::look::{self, tree, Ink};
use super::super::super::widgets::Lang;
use super::super::records::kind_ink;
use super::{muted, State};
use crate::inspector::{direct_relations, outline_item};
use crate::panels::looks_like_id;
use crate::{icons, theme, Model, PanelAction, Tab};
use eframe::egui::{self, Rect, Response, Ui};
use pulse::command::Command;
use pulse::view::Inspector;

/// Where the name of a row starts, so what goes under a row reads as part of it.
const INDENT: f32 = 29.0;
/// The size of a name and its value, and the room between them, as `look::key_value` draws them.
const PAIR: f32 = 13.0;
const PAIR_GAP: f32 = 8.0;

pub(super) fn show(
    ui: &mut Ui,
    state: &mut State,
    l: Lang,
    m: &Model,
    i: &Inspector,
    out: &mut Vec<Command>,
    acts: &mut Vec<PanelAction>,
) {
    let relations = direct_relations(m, i);
    let count = relations.as_ref().map(Vec::len);
    let title = l.t("Links", "Powiązania");
    section(ui, state, "links", title, count, |ui| {
        links(ui, l, m, relations.as_deref(), out, acts)
    });
    // Fields already listed as declared links are not repeated.
    let fields: Vec<&(String, String)> = i
        .fields
        .iter()
        .filter(|(k, v)| {
            let v = v.trim().trim_matches('"');
            !["id", "kind", "title", "status"].contains(&k.as_str())
                && !relations
                    .as_ref()
                    .is_some_and(|rows| rows.iter().any(|(field, _, _)| field == k))
                && !v.is_empty()
                && v != "[]"
        })
        .collect();
    if !fields.is_empty() {
        let title = l.t("Fields", "Pola");
        section(ui, state, "fields", title, None, |ui| {
            for (name, value) in fields {
                field(ui, m, name, value, out);
            }
        });
    }
    // J, K, Home and End must not move a cursor nobody sees.
    if m.ev_scroll && m.focus == Tab::Evidence && m.ev_cursor.is_some() {
        state.folded.remove("rests");
    }
    let title = l.t("Rests on", "Opiera się na");
    let count = Some(i.support.len());
    let mut evidence = section(ui, state, "rests", title, count, |ui| {
        rests_on(ui, l, m, i, out, acts)
    });
    let title = l.t("Rests on it", "Opierają się na nim");
    let count = Some(i.rests_on_it.len());
    evidence = evidence.union(section(ui, state, "rests-on-it", title, count, |ui| {
        listed(ui, l, m, &i.rests_on_it, out)
    }));
    let title = l.t(
        "Cited in prose (not reliance)",
        "Cytowany w tekście (to nie oparcie)",
    );
    evidence = evidence.union(section(ui, state, "cited", title, None, |ui| {
        listed(ui, l, m, &i.cited_in_prose_by, out)
    }));
    // J, K and Enter act on the evidence after a click in it.
    if ui.input(|input| input.pointer.any_click()) && ui.rect_contains_pointer(evidence) {
        acts.push(PanelAction::FocusTab(Tab::Evidence));
    }
}

/// A head that folds and, while open, its body. Returns the room both take.
fn section(
    ui: &mut Ui,
    state: &mut State,
    key: &'static str,
    title: &str,
    count: Option<usize>,
    add: impl FnOnce(&mut Ui),
) -> Rect {
    let top = ui.cursor().top();
    let open = !state.folded.contains(key);
    let count = count.map(|n| n.to_string());
    if look::view_pane::head(ui, title, count.as_deref(), open, false).clicked() {
        if open {
            state.folded.insert(key);
        } else {
            state.folded.remove(key);
        }
    }
    if open {
        look::stack::fold(ui, add);
    }
    Rect::from_x_y_ranges(ui.max_rect().x_range(), top..=ui.min_rect().bottom())
}

fn links(
    ui: &mut Ui,
    l: Lang,
    m: &Model,
    rows: Option<&[(String, String, String)]>,
    out: &mut Vec<Command>,
    acts: &mut Vec<PanelAction>,
) {
    let Some(rows) = rows else {
        let words = l.t(
            "Open Relations to list the links",
            "Otwórz Powiązania, aby zobaczyć listę",
        );
        if look::button(ui, words, look::ButtonStyle::Link).clicked() {
            acts.push(PanelAction::FocusTab(Tab::Relations));
        }
        return;
    };
    if rows.is_empty() {
        muted(ui, l.t("none", "brak"));
    }
    let mut last = None;
    for (field, id, kind) in rows {
        if last != Some(field) {
            muted(ui, field);
            last = Some(field);
        }
        let title = outline_item(m, id).map_or("", |(_, title)| title);
        if row(ui, kind, id, title, false, false).clicked() {
            out.push(Command::Select(id.clone()));
        }
    }
}

/// One field: ids as links, a list as chips, anything else as name and value.
fn field(ui: &mut Ui, m: &Model, name: &str, value: &str, out: &mut Vec<Command>) {
    let value = value.trim();
    let list = value.strip_prefix('[').and_then(|v| v.strip_suffix(']'));
    let single = value.trim_matches('"');
    if list.is_none() && !looks_like_id(single) {
        pair(ui, name, single);
        return;
    }
    muted(ui, name);
    look::row::strip(ui, |ui| {
        for x in list.unwrap_or(single).split(',') {
            let x = x.trim().trim_matches('"').trim_matches('\'');
            if x.is_empty() {
                continue;
            }
            if !looks_like_id(x) {
                look::token(ui, x, Ink::Text);
                continue;
            }
            let kind = outline_item(m, x).map_or("", |(kind, _)| kind);
            if look::token_link(ui, x, kind_ink(kind)).clicked() {
                out.push(Command::Select(x.to_owned()));
            }
        }
    });
}

/// Name left and value right on one line when both fit. `look::key_value` also keeps room for
/// badges, which a field has none of, so it is used only for the value that goes below.
fn pair(ui: &mut Ui, name: &str, value: &str) {
    let width = |words: &str| {
        let font = look::font(PAIR, false);
        let galley = ui
            .painter()
            .layout_no_wrap(words.to_owned(), font, theme::TEXT());
        galley.size().x
    };
    if width(name) + PAIR_GAP + width(value) > ui.available_width() {
        look::key_value(ui, name, value, |_| {});
        return;
    }
    let label = |ui: &mut Ui, words: &str| {
        let words = look::text(words, PAIR, false).color(theme::TEXT());
        ui.add(egui::Label::new(words).wrap());
    };
    look::row::line(ui, |ui| label(ui, name), |ui| label(ui, value));
}

fn rests_on(
    ui: &mut Ui,
    l: Lang,
    m: &Model,
    i: &Inspector,
    out: &mut Vec<Command>,
    acts: &mut Vec<PanelAction>,
) {
    if i.support.is_empty() {
        muted(ui, l.t("none", "brak"));
    }
    for (index, s) in i.support.iter().enumerate() {
        let here = m.focus == Tab::Evidence && m.ev_cursor == Some(index);
        let known = outline_item(m, &s.id);
        let kind = s
            .kind
            .as_deref()
            .or(known.map(|(kind, _)| kind))
            .unwrap_or("");
        let title = if s.missing {
            l.t("missing at this revision", "brak w tej wersji")
        } else {
            s.title
                .as_deref()
                .or(known.map(|(_, title)| title))
                .unwrap_or("")
        };
        let response = row(ui, kind, &s.id, title, here, s.missing);
        if response.clicked() {
            out.push(Command::Select(s.id.clone()));
        }
        if here && m.ev_scroll {
            acts.push(PanelAction::EvidenceScrolled);
            response.scroll_to_me(None);
        }
        let status = if s.missing {
            Some((l.t("missing", "brak rekordu"), Ink::Rose))
        } else {
            s.status
                .as_deref()
                .map(|status| (status, super::super::queue::status_ink(status)))
        };
        if status.is_none() && s.also_supports.is_empty() {
            continue;
        }
        look::row::strip(ui, |ui| {
            ui.add_space(INDENT);
            if let Some((words, ink)) = status {
                look::pill(ui, words, ink);
            }
            if !s.also_supports.is_empty() {
                let words = l.t("also supports", "wspiera też");
                muted(ui, &format!("{words}: {}", s.also_supports.join(", ")));
            }
        });
    }
}

fn listed(ui: &mut Ui, l: Lang, m: &Model, ids: &[String], out: &mut Vec<Command>) {
    if ids.is_empty() {
        muted(ui, l.t("none", "brak"));
    }
    for id in ids {
        let (kind, title) = outline_item(m, id).unwrap_or(("", ""));
        if row(ui, kind, id, title, false, false).clicked() {
            out.push(Command::Select(id.clone()));
        }
    }
}

/// A record on one line: its kind, its id as the name, its title after it.
fn row(ui: &mut Ui, kind: &str, id: &str, title: &str, selected: bool, quiet: bool) -> Response {
    let item = tree::TreeItem {
        level: 0,
        fold: None,
        icon: icons::for_kind(kind),
        ink: kind_ink(kind),
        name: id,
        code: (!title.is_empty()).then_some(title),
        marks: &[],
        selected,
        quiet,
        strong: false,
    };
    let (response, _) = tree::tree_item(ui, &item);
    if title.is_empty() {
        response
    } else {
        response.on_hover_text(title)
    }
}
