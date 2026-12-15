//! The panels: pure drawing of `pulse::view` answers. Clicks and keys become `Command`s in `out`.
use crate::theme::{AMBER, CARD, LINE, MINT, MUTED, ROSE, SELECTION, SKY};
use crate::{amber, status_text, Model};
use eframe::egui::{
    self, Color32, CornerRadius, Frame, Label, Margin, RichText, Sense, Stroke, TextEdit,
};
use egui_extras::{Column, TableBuilder};
use pulse::command::Command;
use pulse::view::{Inspector, Presence, QueueRow, RevKind, RevSpec};

const ROW_H: f32 = 26.0;

fn is_author(r: &QueueRow) -> bool {
    r.needs.iter().any(|n| n == "author")
}

fn kind_letter(kind: &str) -> String {
    match kind {
        "questions" => "Q".into(),
        "tasks" => "T".into(),
        "decisions" => "D".into(),
        "claims" => "C".into(),
        "registry claim" => "R".into(),
        "sources" => "S".into(),
        "iterations" => "I".into(),
        other => other
            .chars()
            .next()
            .map(|c| c.to_uppercase().to_string())
            .unwrap_or_default(),
    }
}

fn status_color(status: &str) -> Color32 {
    match status {
        "open" => SKY,
        "proposed" => SELECTION,
        "reported" | "accepted" | "done" | "closed" => MINT,
        "withdrawn" | "rejected" => ROSE,
        _ => MUTED,
    }
}

/// A pill with the status as text (never colour alone).
fn pill(ui: &mut egui::Ui, text: &str, color: Color32, filled: bool) {
    let fill = if filled {
        color.gamma_multiply(0.18)
    } else {
        Color32::TRANSPARENT
    };
    Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0, color))
        .corner_radius(CornerRadius::same(9))
        .inner_margin(Margin::symmetric(8, 1))
        .show(ui, |ui| {
            ui.add(Label::new(RichText::new(text).color(color).size(12.0)).selectable(false));
        });
}

fn status_pill(ui: &mut egui::Ui, status: &str) {
    pill(ui, status, status_color(status), status != "proposed");
}

fn kind_chip(ui: &mut egui::Ui, kind: &str) {
    let r = ui.add(
        Label::new(
            RichText::new(kind_letter(kind))
                .monospace()
                .strong()
                .color(MUTED),
        )
        .selectable(false),
    );
    r.on_hover_text(kind);
}

fn mono(text: impl Into<String>) -> RichText {
    RichText::new(text.into()).monospace()
}

fn muted(text: impl Into<String>) -> RichText {
    RichText::new(text.into()).color(MUTED)
}

fn card() -> Frame {
    Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0, LINE))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::same(10))
}

fn empty_state(ui: &mut egui::Ui) {
    ui.vertical_centered(|ui| {
        ui.add_space((ui.available_height() * 0.3).max(8.0));
        ui.label(muted(
            "Select a record in the Queue \u{2014} J/K to move, Ctrl+K to jump to an id",
        ));
    });
}

/// An identifier that selects its record when clicked.
fn id_link(ui: &mut egui::Ui, id: &str, out: &mut Vec<Command>) {
    let r = ui.add(
        Label::new(mono(id).color(SELECTION))
            .sense(Sense::click())
            .selectable(false),
    );
    if r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        out.push(Command::Select(id.to_string()));
    }
}

fn looks_like_id(t: &str) -> bool {
    let Some((a, b)) = t.split_once('-') else {
        return false;
    };
    !a.is_empty()
        && a.chars().all(|c| c.is_ascii_alphabetic())
        && !b.is_empty()
        && b.chars().all(|c| c.is_ascii_digit())
}

pub fn top_bar(ui: &mut egui::Ui, m: &mut Model, out: &mut Vec<Command>) {
    egui::Panel::top("topbar")
        .exact_size(40.0)
        .frame(
            Frame::new()
                .fill(crate::theme::PANEL)
                .inner_margin(Margin::symmetric(12, 6))
                .stroke(Stroke::new(1.0, LINE)),
        )
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.label(RichText::new("PULSE").strong().size(17.0).color(SELECTION));
                if let Some(name) = m.repo.as_ref().and_then(|p| p.file_name()) {
                    ui.label(muted(name.to_string_lossy()));
                }
                ui.add_space(16.0);

                let rev_text = if m.session.is_some() {
                    format!("{} \u{b7} {}", m.revision_label(), m.short_commit())
                } else {
                    "no repository".to_string()
                };
                if ui.button(rev_text).clicked() {
                    m.picker_open = !m.picker_open;
                    m.focus_rev = m.picker_open;
                }

                let filter = ui.add(
                    TextEdit::singleline(&mut m.filter_text)
                        .hint_text("Filter\u{2026} (Ctrl+K)")
                        .desired_width(200.0),
                );
                if std::mem::take(&mut m.focus_filter) {
                    focus_and_select_all(ui.ctx(), &filter, &m.filter_text);
                }
                if filter.changed() {
                    out.push(Command::SetFilterText(m.filter_text.clone()));
                }
                if filter.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    let t = m.filter_text.trim();
                    if looks_like_id(t) {
                        out.push(Command::Select(t.to_uppercase()));
                    }
                }

                let base = match m.base.as_ref().map(|(_, v)| v) {
                    Some(Ok(b)) => b.rows.iter().filter(|r| is_author(r)).count(),
                    _ => 0,
                };
                let a = m.ui.filter.only_author;
                let author_chip = chip(format!("Needs author \u{b7} {base}"), a, AMBER);
                if ui.add(author_chip).clicked() {
                    out.push(Command::ToggleAuthorFilter);
                }
                let r = m.ui.filter.only_ready;
                if ui.add(chip("Ready".into(), r, MINT)).clicked() {
                    out.push(Command::ToggleReadyFilter);
                }
            });
        });
}

/// Focuses a text field with its whole text selected, so typing replaces it.
fn focus_and_select_all(ctx: &egui::Context, r: &egui::Response, text: &str) {
    use egui::text::{CCursor, CCursorRange};
    r.request_focus();
    if let Some(mut st) = egui::text_edit::TextEditState::load(ctx, r.id) {
        let n = text.chars().count();
        st.cursor
            .set_char_range(Some(CCursorRange::two(CCursor::new(0), CCursor::new(n))));
        st.store(ctx, r.id);
    }
}

fn chip(text: String, on: bool, color: Color32) -> egui::Button<'static> {
    let (fg, fill, stroke) = if on {
        (color, color.gamma_multiply(0.18), color)
    } else {
        (MUTED, Color32::TRANSPARENT, LINE)
    };
    egui::Button::new(RichText::new(text).color(fg))
        .fill(fill)
        .stroke(Stroke::new(1.0, stroke))
        .corner_radius(CornerRadius::same(12))
}

/// Revision picker: HEAD, the tags, and a field for any typed revision. Enter applies it.
pub fn revision_picker(ctx: &egui::Context, m: &mut Model, out: &mut Vec<Command>) {
    if !m.picker_open {
        return;
    }
    egui::Area::new(egui::Id::unique("revision-picker"))
        .order(egui::Order::Foreground)
        .fixed_pos(egui::pos2(150.0, 44.0))
        .show(ctx, |ui| {
            Frame::popup(ui.style()).show(ui, |ui| {
                ui.set_min_width(260.0);
                ui.label(muted("Revision"));
                let revs = m.revisions.clone();
                for r in &revs {
                    let text = match r.kind {
                        RevKind::Head => "HEAD".to_string(),
                        RevKind::Tag => r.label.clone(),
                    };
                    let line = format!("{text}  {}", &r.commit[..7.min(r.commit.len())]);
                    let spec = match r.kind {
                        RevKind::Head => RevSpec::Head,
                        RevKind::Tag => RevSpec::Commit(r.label.clone()),
                    };
                    if ui
                        .selectable_label(m.ui.revision == spec, text)
                        .on_hover_text(line)
                        .clicked()
                    {
                        out.push(Command::SetRevision(spec));
                        m.picker_open = false;
                    }
                }
                ui.separator();
                let edit = ui.add(
                    TextEdit::singleline(&mut m.rev_text)
                        .hint_text("typed revision, e.g. 9444f6d^")
                        .desired_width(240.0),
                );
                if std::mem::take(&mut m.focus_rev) {
                    focus_and_select_all(ui.ctx(), &edit, &m.rev_text);
                }
                if edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    let t = m.rev_text.trim().to_string();
                    if !t.is_empty() {
                        out.push(Command::SetRevision(RevSpec::Commit(t)));
                        m.picker_open = false;
                    }
                }
            });
        });
}

pub fn status_bar(ui: &mut egui::Ui, m: &Model) {
    egui::Panel::bottom("statusbar")
        .frame(
            Frame::new()
                .fill(crate::theme::PANEL)
                .inner_margin(Margin::symmetric(12, 4))
                .stroke(Stroke::new(1.0, LINE)),
        )
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                if let Some(p) = &m.repo {
                    ui.label(muted(p.display().to_string()));
                }
                let c = m.short_commit();
                if !c.is_empty() {
                    ui.label(mono(c).color(MUTED));
                }
                if !m.status.is_empty() {
                    ui.label(status_text(m));
                }
            });
        });
}

enum Item<'a> {
    Head(String),
    Row(&'a QueueRow),
}

pub fn queue(ui: &mut egui::Ui, m: &Model, out: &mut Vec<Command>) {
    let q = match m.queue_view() {
        None => {
            ui.label(muted("No repository opened."));
            return;
        }
        Some(Err(e)) => {
            ui.label(RichText::new(format!("Cannot read repository: {e}")).color(ROSE));
            return;
        }
        Some(Ok(q)) => q,
    };
    ui.label(muted(format!("{} shown of {}", q.rows.len(), q.total)));
    let (needs, waiting): (Vec<&QueueRow>, Vec<&QueueRow>) =
        q.rows.iter().partition(|r| is_author(r));
    let mut items: Vec<Item> = vec![];
    if !needs.is_empty() {
        items.push(Item::Head(format!("Needs you ({})", needs.len())));
        items.extend(needs.into_iter().map(Item::Row));
    }
    if !waiting.is_empty() {
        items.push(Item::Head(format!("Waiting ({})", waiting.len())));
        items.extend(waiting.into_iter().map(Item::Row));
    }
    let selected = m.ui.selected.as_deref();
    let scroll_idx = selected.and_then(|s| {
        items
            .iter()
            .position(|i| matches!(i, Item::Row(r) if r.id == s))
    });
    ui.scope(|ui| {
        ui.style_mut().interaction.selectable_labels = false;
        let mut table = TableBuilder::new(ui)
            .striped(true)
            .sense(Sense::click())
            .resizable(false)
            .auto_shrink([false, false])
            .column(Column::exact(104.0))
            .column(Column::exact(34.0))
            .column(Column::exact(92.0))
            .column(Column::remainder().clip(true))
            .column(Column::exact(80.0));
        if m.scroll_to_selected {
            if let Some(i) = scroll_idx {
                table = table.scroll_to_row(i + 1, None);
            }
        }
        table
            .header(24.0, |mut h| {
                for t in ["ID", "KIND", "STATUS", "TITLE", "NEEDS"] {
                    h.col(|ui| {
                        ui.label(RichText::new(t).small().color(MUTED));
                    });
                }
            })
            .body(|body| {
                body.rows(ROW_H, items.len(), |mut row| match &items[row.index()] {
                    Item::Head(t) => {
                        row.col(|ui| {
                            ui.add(
                                Label::new(RichText::new(t).strong().color(MUTED))
                                    .wrap_mode(egui::TextWrapMode::Extend),
                            );
                        });
                        for _ in 0..4 {
                            row.col(|_| {});
                        }
                    }
                    Item::Row(r) => {
                        let sel = selected == Some(r.id.as_str());
                        row.set_selected(sel);
                        row.col(|ui| {
                            if sel {
                                let rect = ui.max_rect();
                                let bar = egui::Rect::from_min_size(
                                    rect.left_top(),
                                    egui::vec2(3.0, rect.height()),
                                );
                                ui.painter().rect_filled(bar, 0.0, SELECTION);
                            }
                            ui.add_space(4.0);
                            ui.add(Label::new(mono(&r.id)));
                        });
                        row.col(|ui| kind_chip(ui, &r.kind));
                        row.col(|ui| status_pill(ui, &r.status));
                        row.col(|ui| {
                            ui.add(Label::new(&r.title).truncate())
                                .on_hover_text(&r.title);
                        });
                        row.col(|ui| {
                            if is_author(r) {
                                pill(ui, "author", AMBER, true);
                            }
                        });
                        if row.response().clicked() {
                            out.push(Command::Select(r.id.clone()));
                        }
                    }
                });
            });
    });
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
        ui.label(mono(&i.id).size(20.0).strong());
        if let Some(k) = &i.kind {
            kind_chip(ui, k);
        }
        if let Some(s) = &i.status {
            status_pill(ui, s);
        }
    });
}

pub fn inspector(ui: &mut egui::Ui, m: &Model) {
    let Some((_, ans)) = &m.inspector else {
        empty_state(ui);
        return;
    };
    let i = match ans {
        Ok(i) => i,
        Err(e) => {
            ui.label(RichText::new(e).color(ROSE));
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
            if m.ui.revision != RevSpec::Head {
                Frame::new()
                    .stroke(Stroke::new(1.0, AMBER))
                    .fill(AMBER.gamma_multiply(0.12))
                    .corner_radius(CornerRadius::same(4))
                    .inner_margin(Margin::symmetric(10, 4))
                    .show(ui, |ui| {
                        ui.label(amber(format!(
                            "Viewing {}; later corrections shown in amber",
                            m.revision_label()
                        )));
                    });
            }
            header(ui, i);
            if let Some((_, Ok(r))) = &m.retro {
                if r.status_changed {
                    let now = r.now.status.as_deref().unwrap_or("absent");
                    ui.label(amber(format!("later correction: {now}")));
                }
            }
            if let Some(t) = &i.title {
                ui.add(Label::new(RichText::new(t).size(17.0).strong()));
            }
            if let Some(s) = &i.statement {
                card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(s);
                });
            }
            if !i.fields.is_empty() {
                egui::Grid::new("fields").num_columns(2).show(ui, |ui| {
                    for (k, v) in &i.fields {
                        ui.label(muted(k));
                        ui.label(v);
                        ui.end_row();
                    }
                });
            }
        });
}

fn section(ui: &mut egui::Ui, title: String) {
    ui.add_space(4.0);
    ui.label(RichText::new(title).strong().size(15.0));
}

pub fn evidence(ui: &mut egui::Ui, m: &Model, out: &mut Vec<Command>) {
    let Some((_, ans)) = &m.inspector else {
        empty_state(ui);
        return;
    };
    let i = match ans {
        Ok(i) => i,
        Err(e) => {
            ui.label(RichText::new(e).color(ROSE));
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
            section(ui, format!("Rests on ({})", i.support.len()));
            if i.support.is_empty() {
                ui.label(muted("none"));
            }
            for s in &i.support {
                card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        id_link(ui, &s.id, out);
                        if let Some(st) = &s.status {
                            status_pill(ui, st);
                        }
                        if s.missing {
                            pill(ui, "missing", ROSE, true);
                        }
                        if let Some(t) = &s.title {
                            ui.add(Label::new(t).truncate());
                        }
                    });
                    if !s.also_supports.is_empty() {
                        ui.label(muted(format!(
                            "also supports: {}",
                            s.also_supports.join(", ")
                        )));
                    }
                });
            }
            section(ui, format!("Rests on it ({})", i.rests_on_it.len()));
            list_or_none(ui, &i.rests_on_it, out);
            section(ui, "Cited in prose (not reliance)".to_string());
            list_or_none(ui, &i.cited_in_prose_by, out);
        });
}

fn list_or_none(ui: &mut egui::Ui, ids: &[String], out: &mut Vec<Command>) {
    if ids.is_empty() {
        ui.label(muted("none"));
    }
    for id in ids {
        id_link(ui, id, out);
    }
}

pub fn history(ui: &mut egui::Ui, m: &Model) {
    let Some((_, ans)) = &m.inspector else {
        empty_state(ui);
        return;
    };
    let i = match ans {
        Ok(i) => i,
        Err(e) => {
            ui.label(RichText::new(e).color(ROSE));
            return;
        }
    };
    if let Presence::Absent { at } = &i.presence {
        absent_box(ui, &i.id, at);
        return;
    }
    if i.history.is_empty() {
        ui.label(muted("no status changes recorded"));
        return;
    }
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for (commit, status) in i.history.iter().rev() {
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(12.0, 16.0), Sense::hover());
                    ui.painter()
                        .circle_filled(rect.center(), 4.0, status_color(status));
                    ui.label(mono(commit).color(MUTED));
                    status_pill(ui, status);
                });
            }
        });
}
