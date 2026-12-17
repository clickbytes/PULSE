//! The right and bottom panels: Inspector, Evidence and History (docs/THEME-COMPARE.md D6, D7).
//! Pure drawing of `pulse::view` answers; clicks become `Command`s in `out`.
#![allow(unused_imports)]
use crate::panels::*;
use crate::theme::{AMBER, LINE, RAISED, ROSE, TEXT, TEXT_3};
use crate::widgets::{id_label, record_row, record_row_status, section_caption, value_chip};
use crate::{amber, status_text, Model, PanelAction, Tab};
use eframe::egui::{
    self, Color32, CornerRadius, Frame, Label, Margin, RichText, Sense, Stroke, TextEdit,
};
use pulse::command::Command;
use pulse::view::{Inspector, Presence, QueueRow, RevKind, RevSpec};

mod document;

// What the panels split between them (decided once, here). The Inspector shows what the record
// itself declares: its fields, and under DIRECT RELATIONS its declared links in both directions.
// A field that is already one of those links is not repeated under FIELDS. Evidence shows the
// reliance view: what the record rests on, what rests on it, and who only cites it in prose,
// with titles. It is a different question from the declared links (support is derived and
// transitive), so its rows are not hidden when the same id also appears under DIRECT RELATIONS.

/// Kind directory and title of a record from the Explorer outline, when it is loaded.
fn outline_item<'a>(m: &'a Model, id: &str) -> Option<(&'a str, &'a str)> {
    let (_, Ok(o)) = m.outline.as_ref()? else {
        return None;
    };
    o.groups.iter().find_map(|g| {
        g.items
            .iter()
            .find(|it| it.id == id)
            .map(|it| (g.kind.as_str(), it.title.as_str()))
    })
}

/// The label column of the FIELDS grid and of DIRECT RELATIONS, and the gap after it: the values
/// of both start at the same x.
const LABEL_COLUMN: f32 = 116.0;
const COLUMN_GAP: f32 = 10.0;

fn empty_panel_context(ui: &mut egui::Ui, m: &Model, panel: &str, guidance: &str) {
    let context = m.ui.selected.as_deref().map_or_else(
        || "No record selected".to_owned(),
        |id| format!("Selection: {id}"),
    );
    ui.vertical_centered(|ui| {
        ui.add_space((ui.available_height() * 0.25).max(8.0));
        ui.label(crate::theme::heading(panel, crate::theme::size::BODY()));
        ui.label(muted(context));
        ui.label(muted(guidance));
    });
}

fn record_context(ui: &mut egui::Ui, record: &Inspector) {
    ui.horizontal_wrapped(|ui| {
        ui.label(muted(format!("{} · {}", record.id, record.commit)));
        if let Some(kind) = &record.kind {
            ui.label(muted(kind_word(kind)));
        }
    });
}

/// The absent state of Evidence and History: one muted line. The rose box is the Inspector's.
fn absent_line(ui: &mut egui::Ui, id: &str, at: &str) {
    ui.label(muted(format!("{id} is absent at {at}")).size(crate::theme::size::SMALL()));
}

fn absent_box(ui: &mut egui::Ui, id: &str, at: &str) {
    Frame::new()
        .stroke(Stroke::new(1.5, ROSE()))
        .corner_radius(CornerRadius::same(crate::theme::radius::CARD()))
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), Sense::hover());
                crate::icons::paint(ui, crate::icons::Icon::Alert, rect, ROSE());
                ui.label(
                    RichText::new(format!("{id} is absent at {at}"))
                        .color(ROSE())
                        .size(crate::theme::size::TITLE()),
                );
            });
        });
}

fn header(ui: &mut egui::Ui, i: &Inspector) {
    ui.horizontal(|ui| {
        // The kind's colour is on the icon only; the id is neutral, the kind word muted.
        if let Some(k) = &i.kind {
            crate::widgets::kind_mark(ui, k, 16.0);
        }
        ui.label(
            RichText::new(&i.id)
                .font(crate::widgets::id_font())
                .color(TEXT()),
        );
        if let Some(k) = &i.kind {
            ui.label(muted(kind_word(k)).size(crate::theme::size::SMALL()));
        }
    });
    for w in &i.warnings {
        ui.label(amber(w));
    }
}

/// The declared links of the record from the Relations answer, when it is for this record at
/// this revision: (field as shown, other id, its kind).
fn direct_relations(m: &Model, i: &Inspector) -> Option<Vec<(String, String, String)>> {
    let (key, ans) = m.graph.as_ref()?;
    let (rev, id) = &m.inspector.as_ref()?.0;
    if key.0 != *rev || key.1 != *id || *id != i.id {
        return None;
    }
    let g = ans.as_ref().ok()?;
    let kind_of = |x: &str| {
        g.nodes
            .iter()
            .find(|n| n.id == x)
            .map(|n| n.kind.clone())
            .unwrap_or_default()
    };
    let mut rows = Vec::new();
    for e in &g.edges {
        if e.from == i.id {
            rows.push((e.field.clone(), e.to.clone(), kind_of(&e.to)));
        } else if e.to == i.id {
            rows.push((
                format!("\u{2190} {}", e.field),
                e.from.clone(),
                kind_of(&e.from),
            ));
        }
    }
    Some(rows)
}

fn hairline(ui: &mut egui::Ui) {
    let (r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(r, 0.0, LINE());
}

fn relations_list(ui: &mut egui::Ui, m: &Model, i: &Inspector, out: &mut Vec<Command>) {
    let gap = ui.spacing().item_spacing.y;
    ui.add_space(6.0);
    section_caption(ui, "DIRECT RELATIONS");
    match direct_relations(m, i) {
        None => {
            ui.label(muted("Open Relations to list the links"));
        }
        Some(rows) if rows.is_empty() => {
            ui.label(muted("none"));
        }
        Some(rows) => {
            // Runs touch; a hairline only separates one field's run from the next.
            ui.spacing_mut().item_spacing.y = 0.0;
            let mut start = 0;
            while start < rows.len() {
                let field = &rows[start].0;
                let end = rows[start..]
                    .iter()
                    .position(|r| r.0 != *field)
                    .map_or(rows.len(), |p| start + p);
                if start > 0 {
                    hairline(ui);
                }
                relation_run(ui, start, &rows[start..end], out);
                start = end;
            }
        }
    }
    ui.spacing_mut().item_spacing.y = gap;
    ui.add_space(8.0);
}

/// One field's links: the field in the label column, its ids left-aligned in the value column
/// (where the FIELDS values start too), wrapping. Each id keeps the field as its accessible label,
/// as a row of its own did; `start` is the run's first index in the list.
fn relation_run(
    ui: &mut egui::Ui,
    start: usize,
    run: &[(String, String, String)],
    out: &mut Vec<Command>,
) {
    let field = &run[0].0;
    ui.add_space(crate::theme::space::XS());
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = COLUMN_GAP;
        ui.allocate_ui(egui::vec2(LABEL_COLUMN, 16.0), |ui| {
            ui.set_min_width(LABEL_COLUMN);
            ui.label(muted(field));
        });
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing =
                egui::vec2(crate::theme::space::S(), crate::theme::space::XS());
            for (n, (_, id, kind)) in run.iter().enumerate() {
                if n > 0 {
                    // The label above names the first id only; the others get the same name
                    // without a second painted copy.
                    let rect = egui::Rect::from_min_size(ui.cursor().min, egui::Vec2::ZERO);
                    let key = ui.make_persistent_id(("relation-field", start + n));
                    let name = field.clone();
                    ui.interact(rect, key, Sense::hover()).widget_info(move || {
                        egui::WidgetInfo::labeled(egui::Role::Label, true, name.clone())
                    });
                }
                let clicked = linked_id(ui, id, kind);
                if clicked {
                    out.push(Command::Select(id.clone()));
                }
            }
        });
    });
    ui.add_space(crate::theme::space::XS());
}

/// A record id with its kind icon in front as one clickable unit, so a wrapping run never splits
/// them. Without a known kind it is the plain `id_label`.
fn linked_id(ui: &mut egui::Ui, id: &str, kind: &str) -> bool {
    if kind.is_empty() {
        return id_label(ui, id).clicked();
    }
    let icon = 16.0;
    let gap = 4.0;
    let galley = ui
        .painter()
        .layout_no_wrap(id.to_string(), crate::widgets::id_font(), TEXT());
    let size = egui::vec2(icon + gap + galley.size().x, galley.size().y.max(icon));
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let mid = rect.center().y;
    let icon_rect = egui::Rect::from_center_size(
        egui::pos2(rect.left() + icon / 2.0, mid),
        egui::Vec2::splat(icon),
    );
    crate::widgets::paint_icon(
        ui,
        crate::widgets::kind_icon(kind),
        icon_rect,
        crate::theme::kind_color(kind),
    );
    let at = egui::pos2(rect.left() + icon + gap, mid - galley.size().y / 2.0);
    ui.painter().galley(at, galley, TEXT());
    let name = id.to_string();
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name.clone()));
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

/// A full-width row of a fixed height, its content centred vertically.
fn row(ui: &mut egui::Ui, height: f32, add: impl FnOnce(&mut egui::Ui)) {
    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), height),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.set_min_size(egui::vec2(ui.available_width(), height));
            add(ui);
        },
    );
}

/// "N status changes" after the pill; a click brings the History tab forward.
fn history_link(ui: &mut egui::Ui, i: &Inspector, acts: &mut Vec<PanelAction>) {
    let n = i.history.len();
    if n == 0 {
        return;
    }
    let s = if n == 1 { "" } else { "s" };
    let name = format!("{n} status change{s} \u{2197}");
    let size = crate::theme::size::SMALL();
    let color = crate::theme::ACCENT_TEXT();
    let r = ui
        .horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let text = RichText::new(format!("{n} status change{s}"))
                .size(size)
                .color(color);
            let l = ui.add(Label::new(text).sense(Sense::click()).selectable(false));
            let (rect, arrow) = ui.allocate_exact_size(egui::Vec2::splat(size), Sense::click());
            crate::icons::paint(ui, crate::icons::Icon::ArrowUpRight, rect, color);
            l.union(arrow)
        })
        .inner;
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name.clone()));
    if r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        acts.push(PanelAction::FocusTab(Tab::History));
    }
}

pub fn inspector(
    ui: &mut egui::Ui,
    m: &Model,
    out: &mut Vec<Command>,
    acts: &mut Vec<PanelAction>,
) {
    // Keep the prior selection's same-revision answer visible while the next selection loads;
    // inspector_panel disables its controls under the loading banner until it is replaced.
    let answer = m
        .inspector
        .as_ref()
        .filter(|((rev, _), _)| rev == &m.ui.revision)
        .map(|(_, answer)| answer);
    inspector_panel(ui, m, answer, m.loading_inspector(), out, acts);
}

/// The Inspector of a record tab (docs/SHELL.md S4): the record's own answer, whatever the
/// selection is. It has no later-corrections banner and no History link, which belong to the
/// selection; its button selects the record.
pub fn record_inspector(
    ui: &mut egui::Ui,
    m: &Model,
    id: &str,
    out: &mut Vec<Command>,
    acts: &mut Vec<PanelAction>,
) {
    let answer = m
        .records
        .get(id)
        .filter(|(rev, _)| rev == &m.ui.revision)
        .map(|(_, a)| a);
    let loading = m
        .pending_record
        .as_ref()
        .filter(|(rev, r)| r == id && rev == &m.ui.revision)
        .map(|(rev, _)| format!("loading {id} at {}\u{2026}", m.rev_short(rev)));
    document::show(ui, m, answer, loading, id, out, acts);
}

fn inspector_panel(
    ui: &mut egui::Ui,
    m: &Model,
    answer: Option<&Result<Inspector, String>>,
    loading: Option<String>,
    out: &mut Vec<Command>,
    acts: &mut Vec<PanelAction>,
) {
    if let Some(t) = &loading {
        ui.label(muted(t));
    }
    let Some(ans) = answer else {
        if loading.is_none() {
            empty_panel_context(
                ui,
                m,
                "Inspector preview",
                "Choose a record in Explorer or Queue",
            );
        }
        return;
    };
    if loading.is_some() {
        // The old record stays, greyed, until the new answer replaces it.
        ui.disable();
    }
    let i = match ans {
        Ok(i) => i,
        Err(e) => {
            ui.label(RichText::new(format!("Error: {e}")).color(ROSE()));
            return;
        }
    };
    if let Presence::Absent { at } = &i.presence {
        absent_box(ui, &i.id, at);
        return;
    }
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            // The panel's own margin is 12 by 10; this brings the body to 18.
            Frame::new()
                .inner_margin(Margin::symmetric(6, 8))
                .show(ui, |ui| inspector_body(ui, m, i, out, acts));
        });
}

/// Markdown as plain text for the Inspector's lead: `[text](target)` becomes `text`, inline
/// backticks and emphasis markers (`**`, `__`, a `*` hugging a word) are dropped.
fn plain_text(md: &str) -> String {
    let chars: Vec<char> = md.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '[' {
            // A link: the text up to "](" and the target up to ")".
            if let Some(close) = chars[i..].iter().position(|&x| x == ']').map(|p| i + p) {
                if chars.get(close + 1) == Some(&'(') {
                    if let Some(end) = chars[close..].iter().position(|&x| x == ')') {
                        out.extend(&chars[i + 1..close]);
                        i = close + end + 1;
                        continue;
                    }
                }
            }
        }
        let next = chars.get(i + 1).copied();
        let drop = match c {
            '`' => true,
            '*' => next != Some(' ') || chars.get(i.wrapping_sub(1)) == Some(&'*'),
            '_' => next == Some('_') || (i > 0 && chars[i - 1] == '_'),
            _ => false,
        };
        if !drop {
            out.push(c);
        }
        i += 1;
    }
    out
}

/// The first paragraph of a body, without heading lines. A paragraph that ends in a colon
/// introduces what follows (a list), so the next paragraph is kept with it.
fn first_paragraph(body: &str) -> Option<String> {
    let text = body
        .lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n");
    let mut paras = text.split("\n\n").map(str::trim).filter(|p| !p.is_empty());
    let first = paras.next()?;
    match paras.next() {
        Some(next) if first.ends_with(':') => Some(format!("{first}\n{next}")),
        _ => Some(first.to_string()),
    }
}

fn inspector_body(
    ui: &mut egui::Ui,
    m: &Model,
    i: &Inspector,
    out: &mut Vec<Command>,
    acts: &mut Vec<PanelAction>,
) {
    if m.ui.revision != RevSpec::Head {
        let text = format!(
            "Viewing {}; later corrections shown in amber",
            m.revision_label()
        );
        Frame::new()
            .stroke(Stroke::new(1.0, AMBER()))
            .fill(AMBER().gamma_multiply(0.12))
            .corner_radius(CornerRadius::same(crate::theme::radius::WIDGET()))
            .inner_margin(Margin::symmetric(10, 4))
            .show(ui, |ui| {
                ui.add(Label::new(amber(text).size(crate::theme::size::SMALL())).truncate());
            });
        ui.add_space(8.0);
    }
    header(ui, i);
    if let Some(t) = &i.title {
        ui.add_space(8.0);
        // At most three lines; the rest is cut and the full title is in the tooltip.
        let mut job = egui::text::LayoutJob::default();
        job.append(
            t,
            0.0,
            egui::TextFormat {
                font_id: crate::fonts::font(crate::fonts::Role::Title),
                color: TEXT(),
                ..Default::default()
            },
        );
        job.wrap.max_rows = 3;
        ui.add(Label::new(job).wrap()).on_hover_text(t);
    }
    ui.add_space(4.0);
    let retro = m
        .retro
        .as_ref()
        .filter(|((revision, id), _)| revision == &m.ui.revision && id == &i.id);
    let retro_loading = m
        .pending_retro
        .as_ref()
        .is_some_and(|(revision, id)| revision == &m.ui.revision && id == &i.id);
    ui.horizontal_wrapped(|ui| {
        if let Some(st) = &i.status {
            status_pill(ui, st);
        }
        history_link(ui, i, acts);
        if retro_loading {
            ui.label(muted("loading corrections\u{2026}"));
        }
        if let Some((_, Ok(r))) = retro {
            if r.status_changed {
                let now = r.now.status.as_deref().unwrap_or("absent");
                ui.label(amber(format!("later correction: {now}")));
            }
        }
    });
    if i.presence == Presence::Present {
        ui.horizontal_wrapped(|ui| {
            let response = crate::widgets::compact_primary_button(ui, "Open in tab")
                .on_hover_text("Open the full record in its own tab");
            if response.clicked() {
                acts.push(PanelAction::OpenRecord(i.id.clone()));
            }
            let secondary = ui
                .button("Show relations")
                .on_hover_text("Show relations for this record");
            if secondary.clicked() {
                acts.push(PanelAction::FocusTab(Tab::Relations));
            }
        });
    }
    if let Some((_, Err(e))) = retro {
        ui.label(RichText::new(format!("Error: cannot show later corrections: {e}")).color(ROSE()));
    }
    // The statement, or the body's first paragraph with the list it introduces, under the title.
    let lead = i
        .statement
        .clone()
        .or_else(|| i.body.as_deref().and_then(first_paragraph));
    if let Some(t) = lead {
        let t = plain_text(&t);
        // At most four lines, as plain text; the whole text is in the tooltip.
        let mut job = egui::text::LayoutJob::default();
        job.append(
            &t,
            0.0,
            egui::TextFormat {
                font_id: egui::FontId::proportional(crate::theme::size::BODY()),
                color: crate::theme::TEXT_2(),
                line_height: Some(crate::theme::size::BODY() * 1.6),
                ..Default::default()
            },
        );
        job.wrap.max_rows = 4;
        ui.add(Label::new(job).wrap()).on_hover_text(&t);
        ui.add_space(6.0);
    }
    ui.add_space(6.0);
    // The declared links are listed only for the record the Relations answer is about.
    relations_list(ui, m, i, out);
    // Fields already listed as declared links are not repeated.
    let declared: Vec<String> = direct_relations(m, i)
        .map(|rows| rows.into_iter().map(|(f, _, _)| f).collect())
        .unwrap_or_default();
    let shown: Vec<&(String, String)> = i
        .fields
        .iter()
        .filter(|(k, v)| {
            let v = v.trim().trim_matches('"');
            !["id", "kind", "title", "status"].contains(&k.as_str())
                && !declared.contains(k)
                && !v.is_empty()
                && v != "[]"
        })
        .collect();
    if !shown.is_empty() {
        section_caption(ui, "FIELDS");
        egui::Grid::new("fields")
            .num_columns(2)
            .spacing([COLUMN_GAP, 6.0])
            .show(ui, |ui| {
                for (k, v) in shown {
                    ui.allocate_ui(egui::vec2(LABEL_COLUMN, 16.0), |ui| {
                        ui.set_min_width(LABEL_COLUMN);
                        ui.label(muted(k));
                    });
                    field_value(ui, v, out);
                    ui.end_row();
                }
            });
    }
}

/// A field value: a list as chips (record ids as links), a record id as a link, else text.
fn field_value(ui: &mut egui::Ui, v: &str, out: &mut Vec<Command>) {
    let one = |ui: &mut egui::Ui, x: &str, out: &mut Vec<Command>| {
        if looks_like_id(x) {
            if id_label(ui, x).clicked() {
                out.push(Command::Select(x.to_string()));
            }
        } else {
            value_chip(ui, x);
        }
    };
    let t = v.trim();
    if let Some(inner) = t.strip_prefix('[').and_then(|x| x.strip_suffix(']')) {
        ui.horizontal_wrapped(|ui| {
            for x in inner.split(',') {
                let x = x.trim().trim_matches('"').trim_matches('\'');
                if !x.is_empty() {
                    one(ui, x, out);
                }
            }
        });
        return;
    }
    let x = t.trim_matches('"');
    if looks_like_id(x) {
        one(ui, x, out);
    } else {
        ui.add(Label::new(RichText::new(x).color(TEXT())).wrap());
    }
}

/// Wider than this, Evidence puts its three sections side by side.
const EVIDENCE_COLUMNS_FROM: f32 = 700.0;

pub fn evidence(ui: &mut egui::Ui, m: &Model, out: &mut Vec<Command>, acts: &mut Vec<PanelAction>) {
    let loading = m.loading_inspector();
    if let Some(t) = &loading {
        ui.label(muted(t));
    }
    let Some((_, ans)) = m
        .inspector
        .as_ref()
        .filter(|((revision, _), _)| revision == &m.ui.revision)
    else {
        if loading.is_none() {
            empty_panel_context(ui, m, "Evidence", "Select a record to inspect its sources");
        }
        return;
    };
    if loading.is_some() {
        // The old record stays, greyed, until the new answer replaces it.
        ui.disable();
    }
    let i = match ans {
        Ok(i) => i,
        Err(e) => {
            ui.label(RichText::new(format!("Error: {e}")).color(ROSE()));
            return;
        }
    };
    record_context(ui, i);
    if let Presence::Absent { at } = &i.presence {
        absent_line(ui, &i.id, at);
        return;
    }
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            if ui.available_width() > EVIDENCE_COLUMNS_FROM {
                // `columns` lays each column out justified, which would stretch the word gaps of
                // wrapped text; each column gets a plain top-down layout instead.
                let plain = egui::Layout::top_down(egui::Align::Min);
                ui.columns(3, |cols| {
                    cols[0].with_layout(plain, |ui| rests_on(ui, m, i, out, acts));
                    cols[1].with_layout(plain, |ui| rests_on_it(ui, m, i, out));
                    cols[2].with_layout(plain, |ui| cited_in_prose(ui, m, i, out));
                });
            } else {
                rests_on(ui, m, i, out, acts);
                rests_on_it(ui, m, i, out);
                cited_in_prose(ui, m, i, out);
            }
        });
}

fn rests_on(
    ui: &mut egui::Ui,
    m: &Model,
    i: &Inspector,
    out: &mut Vec<Command>,
    acts: &mut Vec<PanelAction>,
) {
    section_caption(ui, &format!("Rests on ({})", i.support.len()));
    if i.support.is_empty() {
        ui.label(muted("none"));
    }
    ui.spacing_mut().item_spacing.y = 0.0;
    for (idx, s) in i.support.iter().enumerate() {
        let here = m.focus == Tab::Evidence && m.ev_cursor == Some(idx);
        let from_outline = outline_item(m, &s.id);
        let kind = s
            .kind
            .as_deref()
            .or(from_outline.map(|(k, _)| k))
            .unwrap_or("");
        let title = if s.missing {
            Some("missing at this revision")
        } else {
            s.title.as_deref().or(from_outline.map(|(_, t)| t))
        };
        let status = if s.missing {
            Some("missing")
        } else {
            s.status.as_deref()
        };
        let r = record_row_status(ui, kind, &s.id, title.unwrap_or(""), here, status);
        if let Some(t) = title {
            r.clone().on_hover_text(t);
        }
        if r.clicked() {
            out.push(Command::Select(s.id.clone()));
        }
        if here && m.ev_scroll {
            acts.push(PanelAction::EvidenceScrolled);
            r.scroll_to_me(None);
        }
        if !s.also_supports.is_empty() {
            // Indented to the id of the row above, so it reads as part of that row.
            ui.horizontal(|ui| {
                ui.add_space(crate::theme::space::L() + crate::theme::space::S());
                ui.label(
                    muted(format!("also supports: {}", s.also_supports.join(", ")))
                        .size(crate::theme::size::SMALL()),
                );
            });
        }
    }
}

fn rests_on_it(ui: &mut egui::Ui, m: &Model, i: &Inspector, out: &mut Vec<Command>) {
    section_caption(ui, &format!("Rests on it ({})", i.rests_on_it.len()));
    list_or_none(ui, m, &i.rests_on_it, out);
}

fn cited_in_prose(ui: &mut egui::Ui, m: &Model, i: &Inspector, out: &mut Vec<Command>) {
    section_caption(ui, "Cited in prose (not reliance)");
    list_or_none(ui, m, &i.cited_in_prose_by, out);
}

fn list_or_none(ui: &mut egui::Ui, m: &Model, ids: &[String], out: &mut Vec<Command>) {
    if ids.is_empty() {
        ui.label(muted("none"));
    }
    ui.spacing_mut().item_spacing.y = 0.0;
    for id in ids {
        let (kind, title) = outline_item(m, id).unwrap_or(("", ""));
        if record_row(ui, kind, id, title, false).clicked() {
            out.push(Command::Select(id.clone()));
        }
    }
}

/// A commit hash in a small mono chip, painted so it does not stretch with its row.
fn commit_chip(ui: &mut egui::Ui, commit: &str) {
    let font = crate::fonts::sized(crate::fonts::Role::Mono, crate::theme::size::SMALL());
    let galley = ui
        .painter()
        .layout_no_wrap(commit.to_owned(), font, TEXT_3());
    let size = galley.size() + egui::vec2(12.0, 6.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect_filled(
        rect,
        CornerRadius::same(crate::theme::radius::WIDGET()),
        RAISED(),
    );
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, TEXT_3());
    let t = commit.to_owned();
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, t.clone()));
}

pub fn history(ui: &mut egui::Ui, m: &Model) {
    let loading = m.loading_inspector();
    if let Some(t) = &loading {
        ui.label(muted(t));
    }
    let Some((_, ans)) = m
        .inspector
        .as_ref()
        .filter(|((revision, _), _)| revision == &m.ui.revision)
    else {
        if loading.is_none() {
            empty_panel_context(ui, m, "History", "Select a record to trace status changes");
        }
        return;
    };
    if loading.is_some() {
        // The old record stays, greyed, until the new answer replaces it.
        ui.disable();
    }
    let i = match ans {
        Ok(i) => i,
        Err(e) => {
            ui.label(RichText::new(format!("Error: {e}")).color(ROSE()));
            return;
        }
    };
    record_context(ui, i);
    if let Presence::Absent { at } = &i.presence {
        absent_line(ui, &i.id, at);
        return;
    }
    if i.history.is_empty() {
        ui.label(muted("no status changes recorded"));
        return;
    }
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(crate::theme::heading(
                    "Timeline",
                    crate::theme::size::BODY(),
                ));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(muted(format!(
                        "{} change{}",
                        i.history.len(),
                        if i.history.len() == 1 { "" } else { "s" }
                    )));
                });
            });
            for (commit, status) in i.history.iter().rev() {
                hairline(ui);
                row(ui, 32.0, |ui| {
                    commit_chip(ui, commit);
                    status_pill(ui, status);
                });
            }
        });
}

#[cfg(test)]
mod tests {
    use super::{first_paragraph, plain_text};

    #[test]
    fn markdown_becomes_plain_text() {
        assert_eq!(
            plain_text("1. See [HYPOTHESIS.md](../HYPOTHESIS.md): the **statement**."),
            "1. See HYPOTHESIS.md: the statement."
        );
        assert_eq!(
            plain_text("Run `research.py new` now, *really*."),
            "Run research.py new now, really."
        );
        assert_eq!(
            plain_text("* a bullet and snake_case"),
            "* a bullet and snake_case"
        );
        assert_eq!(plain_text("[broken(link"), "[broken(link");
    }

    #[test]
    fn a_paragraph_ending_in_a_colon_keeps_its_list() {
        let body = "## The item\n\nTwo choices, both the author's:\n\n1. One.\n2. Two.\n\n## Next\n\nLater.";
        assert_eq!(
            first_paragraph(body).unwrap(),
            "Two choices, both the author's:\n1. One.\n2. Two."
        );
    }

    #[test]
    fn a_plain_first_paragraph_stands_alone() {
        assert_eq!(first_paragraph("# T\n\nOne.\n\nTwo.").unwrap(), "One.");
        assert_eq!(first_paragraph("# T\n"), None);
    }
}
