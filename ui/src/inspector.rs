//! The right and bottom panels: Inspector, Evidence and History (docs/THEME-COMPARE.md D6, D7).
//! Pure drawing of `pulse::view` answers; clicks become `Command`s in `out`.
#![allow(unused_imports)]
use crate::panels::*;
use crate::theme::{AMBER, CARD, LINE, MINT, MUTED, ROSE, SELECTION, SKY};
use crate::widgets::{id_label, record_row, record_row_status, section_caption, value_chip};
use crate::{amber, status_text, Model, PanelAction, Tab};
use eframe::egui::{
    self, Color32, CornerRadius, Frame, Label, Margin, RichText, Sense, Stroke, TextEdit,
};
use pulse::command::Command;
use pulse::view::{Inspector, Presence, QueueRow, RevKind, RevSpec};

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

/// The absent state of Evidence and History: one muted line. The rose box is the Inspector's.
fn absent_line(ui: &mut egui::Ui, id: &str, at: &str) {
    ui.label(muted(format!("{id} is absent at {at}")).size(crate::theme::size::SMALL));
}

fn absent_box(ui: &mut egui::Ui, id: &str, at: &str) {
    Frame::new()
        .stroke(Stroke::new(1.5, ROSE))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                // The default fonts have no "absent" glyph, so the icon is painted.
                let (rect, _) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), Sense::hover());
                let c = rect.center();
                ui.painter().circle_stroke(c, 7.0, Stroke::new(1.8, ROSE));
                ui.painter().line_segment(
                    [c + egui::vec2(-5.0, 5.0), c + egui::vec2(5.0, -5.0)],
                    Stroke::new(1.8, ROSE),
                );
                ui.label(
                    RichText::new(format!("{id} is absent at {at}"))
                        .color(ROSE)
                        .size(15.0),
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
                .font(crate::widgets::ID_FONT())
                .color(crate::theme::TEXT_STRONG),
        );
        if let Some(k) = &i.kind {
            ui.label(muted(kind_word(k)).size(crate::theme::size::SMALL));
        }
    });
    for w in &i.warnings {
        ui.label(amber(w));
    }
}

/// The full-width primary button of the prototype; as "Open C-017" it shows the record's links.
fn relations_button(ui: &mut egui::Ui, acts: &mut Vec<PanelAction>) {
    if crate::widgets::primary_button(ui, "Show relations")
        .on_hover_text("Show what this record rests on and what rests on it")
        .clicked()
    {
        acts.push(PanelAction::FocusTab(Tab::Relations));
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
    ui.painter().rect_filled(r, 0.0, LINE);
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
    ui.add_space(crate::theme::space::XS);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = COLUMN_GAP;
        ui.allocate_ui(egui::vec2(LABEL_COLUMN, 16.0), |ui| {
            ui.set_min_width(LABEL_COLUMN);
            ui.label(muted(field));
        });
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing =
                egui::vec2(crate::theme::space::S, crate::theme::space::XS);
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
                if id_label(ui, id, kind).clicked() {
                    out.push(Command::Select(id.clone()));
                }
            }
        });
    });
    ui.add_space(crate::theme::space::XS);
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
    let text = RichText::new(format!("{n} status change{s} \u{2197}"))
        .size(12.0)
        .color(crate::theme::LINK);
    let r = ui.add(Label::new(text).sense(Sense::click()).selectable(false));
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
    let answer = m.inspector.as_ref().map(|(_, a)| a);
    inspector_panel(ui, m, answer, m.loading_inspector(), true, out, acts);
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
    let answer = m.records.get(id).map(|(_, a)| a);
    let loading = m
        .pending_record
        .as_ref()
        .filter(|(_, r)| r == id)
        .map(|(rev, _)| format!("loading {id} at {}\u{2026}", m.rev_short(rev)));
    inspector_panel(ui, m, answer, loading, false, out, acts);
}

fn inspector_panel(
    ui: &mut egui::Ui,
    m: &Model,
    answer: Option<&Result<Inspector, String>>,
    loading: Option<String>,
    own: bool,
    out: &mut Vec<Command>,
    acts: &mut Vec<PanelAction>,
) {
    if let Some(t) = &loading {
        ui.label(muted(t));
    }
    let Some(ans) = answer else {
        if loading.is_none() {
            empty_state(ui);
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
            ui.label(RichText::new(format!("Error: {e}")).color(ROSE));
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
                .show(ui, |ui| inspector_body(ui, m, i, own, out, acts));
        });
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
    own: bool,
    out: &mut Vec<Command>,
    acts: &mut Vec<PanelAction>,
) {
    if m.ui.revision != RevSpec::Head {
        // A record tab shows no corrections, so its banner only says which revision it shows.
        let text = if own {
            format!(
                "Viewing {}; later corrections shown in amber",
                m.revision_label()
            )
        } else {
            format!("Viewing {}", m.revision_label())
        };
        Frame::new()
            .stroke(Stroke::new(1.0, AMBER))
            .fill(AMBER.gamma_multiply(0.12))
            .corner_radius(CornerRadius::same(4))
            .inner_margin(Margin::symmetric(10, 4))
            .show(ui, |ui| {
                ui.add(Label::new(amber(text).size(crate::theme::size::SMALL)).truncate());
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
                font_id: crate::fonts::semibold(crate::theme::size::TITLE),
                color: crate::theme::TEXT_STRONG,
                ..Default::default()
            },
        );
        job.wrap.max_rows = 3;
        ui.add(Label::new(job).wrap()).on_hover_text(t);
    }
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        if let Some(st) = &i.status {
            status_pill(ui, st);
        }
        if own {
            history_link(ui, i, acts);
        }
        if own && m.pending_retro.is_some() {
            ui.label(muted("loading corrections\u{2026}"));
        }
        if let Some((_, Ok(r))) = m.retro.as_ref().filter(|_| own) {
            if r.status_changed {
                let now = r.now.status.as_deref().unwrap_or("absent");
                ui.label(amber(format!("later correction: {now}")));
            }
        }
    });
    if let Some((_, Err(e))) = m.retro.as_ref().filter(|_| own) {
        ui.label(RichText::new(format!("Error: cannot show later corrections: {e}")).color(ROSE));
    }
    // The statement, or the body's first paragraph with the list it introduces, under the title.
    if let Some(st) = &i.statement {
        ui.label(crate::theme::leaded(st, crate::theme::TEXT_SECONDARY, 1.6));
        ui.add_space(6.0);
    } else if let Some(b) = i.body.as_deref().and_then(first_paragraph) {
        ui.label(crate::theme::leaded(&b, crate::theme::TEXT_SECONDARY, 1.6));
        ui.add_space(6.0);
    }
    ui.add_space(4.0);
    if i.presence == Presence::Present {
        if own {
            relations_button(ui, acts);
        } else if crate::widgets::primary_button(ui, "Select record").clicked() {
            out.push(Command::Select(i.id.clone()));
        }
    }
    ui.add_space(6.0);
    // The declared links are listed only for the record the Relations answer is about.
    if own || direct_relations(m, i).is_some() {
        relations_list(ui, m, i, out);
    }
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
                    field_value(ui, m, v, out);
                    ui.end_row();
                }
            });
    }
}

/// A field value: a list as chips (record ids as links), a record id as a link, else text.
fn field_value(ui: &mut egui::Ui, m: &Model, v: &str, out: &mut Vec<Command>) {
    let one = |ui: &mut egui::Ui, x: &str, out: &mut Vec<Command>| {
        if looks_like_id(x) {
            let kind = outline_item(m, x).map_or("", |(k, _)| k);
            if id_label(ui, x, kind).clicked() {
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
        ui.add(Label::new(x).wrap());
    }
}

/// Wider than this, Evidence puts its three sections side by side.
const EVIDENCE_COLUMNS_FROM: f32 = 700.0;

pub fn evidence(ui: &mut egui::Ui, m: &Model, out: &mut Vec<Command>, acts: &mut Vec<PanelAction>) {
    let loading = m.loading_inspector();
    if let Some(t) = &loading {
        ui.label(muted(t));
    }
    let Some((_, ans)) = &m.inspector else {
        if loading.is_none() {
            empty_state(ui);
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
            ui.label(RichText::new(format!("Error: {e}")).color(ROSE));
            return;
        }
    };
    if let Presence::Absent { at } = &i.presence {
        absent_line(ui, &i.id, at);
        return;
    }
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            if ui.available_width() > EVIDENCE_COLUMNS_FROM {
                ui.columns(3, |cols| {
                    rests_on(&mut cols[0], m, i, out, acts);
                    rests_on_it(&mut cols[1], m, i, out);
                    cited_in_prose(&mut cols[2], m, i, out);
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
                ui.add_space(crate::theme::space::L + crate::theme::space::S);
                ui.label(
                    muted(format!("also supports: {}", s.also_supports.join(", ")))
                        .size(crate::theme::size::SMALL),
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
    let font = egui::FontId::monospace(11.0);
    let galley = ui.painter().layout_no_wrap(commit.to_owned(), font, MUTED);
    let size = galley.size() + egui::vec2(12.0, 6.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(4), CARD);
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, MUTED);
    let t = commit.to_owned();
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, t.clone()));
}

pub fn history(ui: &mut egui::Ui, m: &Model) {
    let loading = m.loading_inspector();
    if let Some(t) = &loading {
        ui.label(muted(t));
    }
    let Some((_, ans)) = &m.inspector else {
        if loading.is_none() {
            empty_state(ui);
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
            ui.label(RichText::new(format!("Error: {e}")).color(ROSE));
            return;
        }
    };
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
                    crate::theme::size::SECTION,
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
    use super::first_paragraph;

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
