//! The panels: pure drawing of `pulse::view` answers. Clicks and keys become `Command`s in `out`.
use crate::theme::{AMBER, CARD, LINE, MINT, MUTED, ROSE, SELECTION, SKY};
use crate::{amber, status_text, Model, Tab};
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

fn problems_text(n: usize) -> String {
    if n == 1 {
        "1 file could not be read".to_string()
    } else {
        format!("{n} files could not be read")
    }
}

fn kind_word(kind: &str) -> String {
    match kind {
        "questions" => "question",
        "tasks" => "task",
        "decisions" => "decision",
        "claims" => "claim",
        "sources" => "source",
        "iterations" => "iteration",
        other => other,
    }
    .to_string()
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

/// A pill with the status as text (never colour alone). As in the prototype: a dark tint of the
/// colour with pale text, no outline when filled; an outline only for neutral labels.
fn pill(ui: &mut egui::Ui, text: &str, color: Color32, filled: bool) {
    let (fill, stroke) = if filled {
        (color.gamma_multiply(0.2), Stroke::NONE)
    } else {
        (
            Color32::TRANSPARENT,
            Stroke::new(1.0, color.gamma_multiply(0.6)),
        )
    };
    let text_color = if filled { lighten(color) } else { color };
    Frame::new()
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(9))
        .inner_margin(Margin::symmetric(7, 1))
        .show(ui, |ui| {
            ui.add(Label::new(RichText::new(text).color(text_color).size(11.0)).selectable(false));
        });
}

/// A paler version of a colour, for text on its own tint.
fn lighten(c: Color32) -> Color32 {
    let l = |v: u8| ((v as u16 * 2 + 255) / 3) as u8;
    Color32::from_rgb(l(c.r()), l(c.g()), l(c.b()))
}

fn status_pill(ui: &mut egui::Ui, status: &str) {
    pill(ui, status, status_color(status), true);
}

fn kind_color(kind: &str) -> Color32 {
    match kind_letter(kind).as_str() {
        "Q" => SKY,
        "T" => MINT,
        "D" => AMBER,
        "C" => SELECTION,
        _ => MUTED,
    }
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
                .fill(crate::theme::HEADER)
                .inner_margin(Margin::symmetric(12, 6))
                .stroke(Stroke::new(1.0, LINE)),
        )
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                logo(ui);
                ui.label(
                    RichText::new("PULSE")
                        .font(crate::fonts::semibold(15.0))
                        .extra_letter_spacing(2.0)
                        .color(SELECTION),
                );
                if let Some(name) = m.repo.as_ref().and_then(|p| p.file_name()) {
                    ui.label(muted(name.to_string_lossy()));
                }
                ui.add_space(16.0);

                let rev_text = if m.session.is_some() {
                    format!("{} \u{b7} {}", m.revision_label(), m.short_commit())
                } else {
                    "no repository".to_string()
                };
                if ui.button("Open\u{2026}").clicked() {
                    m.open_dialog = !m.open_dialog;
                    m.focus_open = m.open_dialog;
                    if m.open_dialog {
                        m.rescan_projects();
                    }
                }
                if ui.button(rev_text).clicked() {
                    m.picker_open = !m.picker_open;
                    m.focus_rev = m.picker_open;
                }

                let filter = ui.add(
                    TextEdit::singleline(&mut m.filter_text)
                        .hint_text("Filter\u{2026} (Ctrl+K)")
                        .desired_width(300.0)
                        .margin(egui::Margin::symmetric(8, 3)),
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
                        // Rule: the record is selected. If it is among the rows the filter
                        // shows, the filter text stays (it narrowed the queue to it). If it is not
                        // in the queue (a claim, say), the text is cleared, so the queue does not
                        // show "0 shown" next to a record that was found.
                        let id = t.to_uppercase();
                        let in_rows = matches!(m.queue_view(),
                            Some(Ok(q)) if q.rows.iter().any(|r| r.id == id));
                        out.push(Command::Select(id));
                        if !in_rows {
                            out.push(Command::SetFilterText(String::new()));
                        }
                    } else if !t.is_empty() {
                        // The text only filters; say why Enter did not select anything.
                        m.status = format!("not an identifier: {t}");
                        m.status_is_error = false;
                    }
                }

                // A failed count is shown as an error, never as 0.
                let (base, count_error) = match m.base.as_ref().map(|(_, v)| v) {
                    Some(Ok(b)) => (
                        b.rows.iter().filter(|r| is_author(r)).count().to_string(),
                        None,
                    ),
                    Some(Err(e)) => ("?".to_string(), Some(e.clone())),
                    None => ("?".to_string(), None),
                };
                let a = m.ui.filter.only_author;
                let state = if a { "on" } else { "off" };
                let author_chip = chip(format!("Needs author \u{b7} {base} ({state})"), a, AMBER);
                if ui.add(author_chip).clicked() {
                    out.push(Command::ToggleAuthorFilter);
                }
                let r = m.ui.filter.only_ready;
                let state = if r { "on" } else { "off" };
                if ui.add(chip(format!("Ready ({state})"), r, MINT)).clicked() {
                    out.push(Command::ToggleReadyFilter);
                }
                if let Some(e) = count_error {
                    ui.label(RichText::new("Error: count unavailable").color(ROSE))
                        .on_hover_text(e);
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
        (
            lighten(color),
            color.gamma_multiply(0.2),
            color.gamma_multiply(0.5),
        )
    } else {
        (MUTED, Color32::TRANSPARENT, crate::theme::INPUT_LINE)
    };
    egui::Button::new(RichText::new(text).size(12.0).color(fg))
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
                if let Some(e) = &m.revisions_error {
                    ui.label(
                        RichText::new(format!("Error: cannot list revisions: {e}")).color(ROSE),
                    );
                }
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
    // The prototype's violet footer: 24 px, pale text at 11.5 px.
    let pale = Color32::from_rgb(0xe6, 0xe1, 0xf7);
    egui::Panel::bottom("statusbar")
        .exact_size(24.0)
        .frame(
            Frame::new()
                .fill(crate::theme::STATUS_BAR)
                .inner_margin(Margin::symmetric(11, 3)),
        )
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                if let Some(p) = &m.repo {
                    ui.label(
                        RichText::new(p.display().to_string())
                            .size(11.5)
                            .color(pale),
                    );
                }
                let c = m.short_commit();
                if !c.is_empty() {
                    ui.label(mono(c).size(11.5).color(pale));
                }
                if !m.status.is_empty() {
                    ui.label(status_text(m));
                }
                if let Some(n) = m.head_note() {
                    ui.label(muted(n));
                }
            });
        });
}

enum Item<'a> {
    Head(String),
    Row(&'a QueueRow),
}

pub fn queue(ui: &mut egui::Ui, m: &Model, out: &mut Vec<Command>) {
    let loading = m.loading_queue();
    if let Some(t) = &loading {
        ui.label(muted(t));
    }
    let q = match m.queue_view() {
        None => {
            if loading.is_none() {
                ui.label(muted("No repository opened."));
            }
            return;
        }
        Some(Err(e)) => {
            ui.label(RichText::new(format!("Error: cannot read repository: {e}")).color(ROSE));
            return;
        }
        Some(Ok(q)) => q,
    };
    if loading.is_some() {
        ui.disable();
    }
    ui.label(muted(format!("{} shown of {}", q.rows.len(), q.total)));
    if !q.problems.is_empty() {
        let list: Vec<String> = q
            .problems
            .iter()
            .map(|(p, r)| format!("{p}: {r}"))
            .collect();
        ui.label(RichText::new(problems_text(q.problems.len())).color(ROSE))
            .on_hover_text(list.join("\n"));
    }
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
            .column(Column::exact(92.0))
            .column(Column::exact(84.0))
            .column(Column::remainder().clip(true))
            .column(Column::exact(64.0));
        if loading.is_none() && m.scroll_to_selected.take() {
            if let Some(i) = scroll_idx {
                table = table.scroll_to_row(i + 1, None);
            }
        }
        table
            .header(24.0, |mut h| {
                for t in ["ID", "STATUS", "TITLE", "NEEDS"] {
                    h.col(|ui| {
                        ui.label(crate::theme::caption(t));
                    });
                }
            })
            .body(|body| {
                body.rows(ROW_H, items.len(), |mut row| match &items[row.index()] {
                    Item::Head(t) => {
                        row.col(|ui| {
                            ui.add(
                                Label::new(
                                    RichText::new(t)
                                        .font(crate::fonts::semibold(12.0))
                                        .color(crate::theme::CAPTION),
                                )
                                .wrap_mode(egui::TextWrapMode::Extend),
                            );
                        });
                        for _ in 0..3 {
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
                            ui.horizontal(|ui| {
                                ui.add_space(6.0);
                                // The id prefix says the kind; the colour and the tooltip repeat it.
                                ui.add(
                                    Label::new(mono(&r.id).color(kind_color(&r.kind)))
                                        .selectable(false),
                                )
                                .on_hover_text(kind_word(&r.kind));
                            });
                        });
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

fn header(ui: &mut egui::Ui, m: &Model, i: &Inspector) {
    ui.horizontal(|ui| {
        ui.label(mono(&i.id).size(20.0).strong());
        if let Some(k) = &i.kind {
            pill(ui, &kind_word(k), MUTED, false);
        }
        if let Some(s) = &i.status {
            status_pill(ui, s);
        }
        // As "Open C-017" in prototypes/PULSE_SEED.html: show this record's links as a graph.
        if i.presence == pulse::view::Presence::Present {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .small_button("Show relations")
                    .on_hover_text("Show what this record rests on and what rests on it")
                    .clicked()
                {
                    m.focus_request.set(Some(crate::Tab::Relations));
                }
            });
        }
    });
    for w in &i.warnings {
        ui.label(amber(w));
    }
}

/// `[S-0001, S-0003]` as its items when every item looks like an identifier.
fn id_list(v: &str) -> Option<Vec<String>> {
    let inner = v.trim().strip_prefix('[')?.strip_suffix(']')?;
    let items: Vec<String> = inner
        .split(',')
        .map(|x| x.trim().trim_matches('"').to_string())
        .filter(|x| !x.is_empty())
        .collect();
    (!items.is_empty() && items.iter().all(|x| looks_like_id(x))).then_some(items)
}

pub fn inspector(ui: &mut egui::Ui, m: &Model, out: &mut Vec<Command>) {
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
            header(ui, m, i);
            if m.pending_retro.is_some() {
                ui.label(muted("loading corrections\u{2026}"));
            }
            if let Some((_, Err(e))) = &m.retro {
                ui.label(
                    RichText::new(format!("Error: cannot show later corrections: {e}")).color(ROSE),
                );
            }
            if let Some((_, Ok(r))) = &m.retro {
                if r.status_changed {
                    let now = r.now.status.as_deref().unwrap_or("absent");
                    ui.label(amber(format!("later correction: {now}")));
                }
            }
            if let Some(t) = &i.title {
                ui.add(Label::new(crate::theme::heading(t, 16.0)));
            }
            // First paragraph of the body, without heading lines.
            let body_first: Option<String> = i.body.as_deref().and_then(|b| {
                let text = b
                    .lines()
                    .filter(|l| !l.trim_start().starts_with('#'))
                    .collect::<Vec<_>>()
                    .join("\n");
                text.split("\n\n")
                    .map(str::trim)
                    .find(|p| !p.is_empty())
                    .map(str::to_string)
            });
            if let Some(s) = &i.statement {
                card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(s);
                });
            } else if let Some(b) = &body_first {
                card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new("body (no Statement section)")
                            .small()
                            .color(MUTED),
                    );
                    ui.label(b);
                });
            }
            let shown: Vec<&(String, String)> = i
                .fields
                .iter()
                .filter(|(k, v)| {
                    let v = v.trim().trim_matches('"');
                    !["id", "kind", "title", "status"].contains(&k.as_str())
                        && !v.is_empty()
                        && v != "[]"
                })
                .collect();
            if !shown.is_empty() {
                egui::Grid::new("fields").num_columns(2).show(ui, |ui| {
                    for (k, v) in shown {
                        ui.label(muted(k));
                        match id_list(v) {
                            Some(ids) => {
                                ui.horizontal_wrapped(|ui| {
                                    for id in &ids {
                                        id_link(ui, id, out);
                                    }
                                });
                            }
                            None => {
                                ui.add(Label::new(v.trim().trim_matches('"')).wrap());
                            }
                        }
                        ui.end_row();
                    }
                });
            }
        });
}

fn section(ui: &mut egui::Ui, title: String) {
    ui.add_space(4.0);
    ui.label(crate::theme::heading(title, 14.0));
}

pub fn evidence(ui: &mut egui::Ui, m: &Model, out: &mut Vec<Command>) {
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
            for (idx, s) in i.support.iter().enumerate() {
                let here = m.focus == Tab::Evidence && m.ev_cursor == Some(idx);
                let frame = if here {
                    card().stroke(Stroke::new(1.5, SELECTION))
                } else {
                    card()
                };
                let shown = frame.show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        id_link(ui, &s.id, out);
                        match (&s.status, &s.kind) {
                            (Some(st), _) => status_pill(ui, st),
                            (None, Some(k)) => pill(ui, &kind_word(k), MUTED, false),
                            _ => {}
                        }
                        if s.missing {
                            pill(ui, "missing", ROSE, true);
                        }
                    });
                    if let Some(t) = &s.title {
                        // At most two lines: cut by length, the full title is in the tooltip.
                        let max = ((ui.available_width() / 7.0) * 2.0) as usize;
                        let shown = if t.chars().count() > max {
                            format!(
                                "{}\u{2026}",
                                t.chars().take(max.saturating_sub(1)).collect::<String>()
                            )
                        } else {
                            t.clone()
                        };
                        ui.add(Label::new(shown).wrap()).on_hover_text(t);
                    }
                    if !s.also_supports.is_empty() {
                        ui.label(muted(format!(
                            "also supports: {}",
                            s.also_supports.join(", ")
                        )));
                    }
                });
                if here && m.ev_scroll.take() {
                    shown.response.scroll_to_me(None);
                }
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

/// The start dialog (docs/SHELL.md, slice 1): the user's projects, a filter, a path field that
/// opens or adds, and the recent repositories. Used as the whole window when no repository is open,
/// and as a dialog (Ctrl+O, the "Open..." button) when one is.
pub fn open_card(ui: &mut egui::Ui, m: &mut Model) {
    use pulse::projects::{Health, Origin};
    card()
        .inner_margin(Margin::same(20))
        .show(ui, |ui| {
            ui.set_width(720.0);
            ui.horizontal(|ui| {
                ui.label(crate::theme::heading("Projects", 18.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let f = ui.add(
                        TextEdit::singleline(&mut m.project_filter)
                            .hint_text("filter")
                            .desired_width(200.0),
                    );
                    if f.changed() {
                        m.project_sel = 0;
                    }
                    m.filter_field_focused = f.has_focus();
                });
            });
            ui.horizontal(|ui| {
                ui.label(muted("Open a research repository"));
                ui.label(muted("\u{b7} choose one of your projects, or type a path"));
            });
            ui.add_space(8.0);
            let rows: Vec<pulse::projects::Entry> =
                m.visible_projects().into_iter().cloned().collect();
            if m.project_scan.entries.is_empty() {
                ui.label(muted(
                    "No projects yet. Type a folder below and add it as a project, or add a \
                     projects folder: its git repositories are listed on their own.",
                ));
            } else if rows.is_empty() {
                ui.label(muted("No project matches the filter."));
            }
            let mut open_row = None;
            let mut remove = None;
            egui::ScrollArea::vertical()
                .max_height(320.0)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    for (i, e) in rows.iter().enumerate() {
                        let selected = i == m.project_sel;
                        let ok = e.health == Health::Repository;
                        let fill = if selected {
                            crate::theme::ROW_SELECTED
                        } else {
                            Color32::TRANSPARENT
                        };
                        // The row's click is registered before its contents, so the Remove button
                        // inside it wins its own clicks (REVIEW-SHELL1 SH1-1).
                        let r = ui
                            .scope_builder(egui::UiBuilder::new().sense(Sense::click()), |ui| {
                        Frame::new()
                            .fill(fill)
                            .inner_margin(Margin::symmetric(8, 4))
                            .stroke(Stroke::NONE)
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let name = RichText::new(&e.name).strong().color(if ok {
                                        Color32::WHITE
                                    } else {
                                        MUTED
                                    });
                                    let cell = |ui: &mut egui::Ui, w: f32, l: Label| {
                                        ui.allocate_ui_with_layout(
                                            egui::vec2(w, 18.0),
                                            egui::Layout::left_to_right(egui::Align::Center),
                                            |ui| {
                                                ui.set_width(w);
                                                ui.add(l.truncate())
                                            },
                                        );
                                    };
                                    cell(ui, 170.0, Label::new(name));
                                    cell(
                                        ui,
                                        340.0,
                                        Label::new(mono(short_path(&e.path, 36)).color(MUTED)),
                                    );
                                    let origin = match &e.origin {
                                        Origin::Pinned => "pinned".to_string(),
                                        Origin::Root(r) => folder_name(r),
                                        Origin::Both(r) => format!("pinned \u{b7} {}", folder_name(r)),
                                    };
                                    ui.label(muted(origin));
                                    match e.health {
                                        Health::Repository => {}
                                        Health::Missing => {
                                            ui.label(RichText::new("missing").color(ROSE));
                                        }
                                        Health::NotARepository => {
                                            ui.label(RichText::new("not a repository").color(AMBER));
                                        }
                                    }
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if matches!(e.origin, Origin::Pinned | Origin::Both(_))
                                                && ui
                                                    .small_button("Remove")
                                                    .on_hover_text("remove from the list (the folder stays on disk)")
                                                    .clicked()
                                            {
                                                remove = Some(e.path.clone());
                                            }
                                        },
                                    );
                                });
                            });
                            })
                            .response;
                        if r.clicked() {
                            m.project_sel = i;
                            open_row = Some(i);
                        }
                        if selected && std::mem::take(&mut m.project_scroll) {
                            r.scroll_to_me(None);
                        }
                    }
                });
            if let Some(p) = remove {
                m.remove_project(&p);
            } else if let Some(i) = open_row {
                m.project_sel = i;
                m.open_selected_project();
            }
            ui.add_space(10.0);
            ui.separator();
            ui.horizontal(|ui| {
                let edit = ui.add(
                    TextEdit::singleline(&mut m.open_text)
                        .hint_text("Path to a folder")
                        .desired_width(400.0),
                );
                m.path_field_focused = edit.has_focus();
                // The path field starts with the keys only when there is no project to choose.
                if std::mem::take(&mut m.focus_open) && m.project_scan.entries.is_empty() {
                    edit.request_focus();
                }
                // The primary action, filled in the accent as the prototype's primary buttons.
                let open = egui::Button::new(RichText::new("Open").color(Color32::WHITE))
                    .fill(crate::theme::ACCENT)
                    .stroke(Stroke::NONE);
                if ui.add(open).on_hover_text("open the typed path (Enter)").clicked() {
                    let t = m.open_text.clone();
                    m.open_repo(&t);
                }
                if ui.button("Add project").on_hover_text("pin this folder to the list").clicked() {
                    m.add_project(false);
                }
                if ui
                    .button("Add folder")
                    .on_hover_text("list the git repositories directly inside this folder")
                    .clicked()
                {
                    m.add_project(true);
                }
            });
            if let Some((text, err)) = &m.project_note {
                ui.label(RichText::new(text).color(if *err { ROSE } else { MINT }));
            }
            if m.status_is_error && !m.status.is_empty() {
                ui.add_space(4.0);
                ui.label(RichText::new(format!("Error: {}", m.status)).color(ROSE));
            }
            let roots = m.projects.roots.clone();
            let problems = m.project_scan.problems.clone();
            if !roots.is_empty() {
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(muted("Projects folders:"));
                    for r in roots {
                        let problem = problems.iter().find(|p| p.root == r);
                        let text = r.display().to_string();
                        match problem {
                            Some(p) => ui.label(
                                mono(format!("{text} ({})", p.message)).color(ROSE),
                            ),
                            None => ui.label(mono(text).color(MUTED)),
                        };
                        if ui
                            .small_button("Remove")
                            .on_hover_text("remove this projects folder from the list (it stays on disk)")
                            .clicked()
                        {
                            m.remove_project(&r);
                        }
                    }
                });
            }
            if !m.recent.is_empty() {
                ui.add_space(8.0);
                ui.label(muted("Recent"));
                let recent = m.recent.clone();
                for p in recent {
                    let text = p.display().to_string();
                    let r = ui.add(Label::new(mono(&text).color(SELECTION)).sense(Sense::click()));
                    if r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        m.open_text = text.clone();
                        m.open_repo(&text);
                    }
                }
            }
            ui.add_space(12.0);
            ui.label(muted(
                "Up/Down choose, Enter open (in the path field: the typed path), Ctrl+O this dialog. \
                 In a repository: J/K move in the queue, Ctrl+K filter, Ctrl+R revision, F5 read HEAD, F1 all keys",
            ));
        });
}

/// A path cut in the middle so that its last folders stay visible: `D:\\Git\\…\\projects\\seed`.
fn short_path(p: &std::path::Path, max: usize) -> String {
    let full = p.display().to_string();
    if full.chars().count() <= max {
        return full;
    }
    let tail: String = {
        let v: Vec<char> = full.chars().collect();
        v[v.len() - (max - 4)..].iter().collect()
    };
    let head: String = full.chars().take(3).collect();
    format!("{head}\u{2026}{tail}")
}

fn folder_name(p: &std::path::Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| p.display().to_string())
}

/// The Explorer tab (docs/SHELL.md S2, S3): drawn by `explorer.rs`. Its projects requests come
/// back in `req`; record clicks are `Command`s in `out`.
pub fn explorer(
    ui: &mut egui::Ui,
    m: &Model,
    req: &mut crate::explorer::ExplorerOut,
    out: &mut Vec<Command>,
) {
    crate::explorer::show(ui, m, req, out);
}

/// The activity rail (UX.md): fixed, never docked, so a route to the queue is never lost.
pub fn rail(ui: &mut egui::Ui, m: &mut Model) {
    egui::Panel::left("rail")
        .exact_size(46.0)
        .resizable(false)
        .frame(
            Frame::new()
                .fill(crate::theme::RAIL)
                .inner_margin(Margin::symmetric(4, 8))
                .stroke(Stroke::new(1.0, LINE)),
        )
        .show(ui, |ui| {
            ui.vertical_centered(|ui| {
                rail_item(ui, Icon::Flask, "Research (this view)", true, true);
                if rail_item(ui, Icon::Folder, "Projects (Ctrl+O)", false, true) {
                    m.open_dialog = true;
                    m.focus_open = true;
                    m.rescan_projects();
                }
                if rail_item(
                    ui,
                    Icon::Clock,
                    "History: hide or show (Ctrl+J)",
                    false,
                    true,
                ) {
                    m.toggle_region = Some(crate::Region::Bottom);
                }
                rail_item(
                    ui,
                    Icon::Branch,
                    "LINKZ: arrives with milestone M4",
                    false,
                    false,
                );
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                    if rail_item(ui, Icon::Help, "All keys (F1)", m.help_open, true) {
                        m.help_open = !m.help_open;
                    }
                    if rail_item(
                        ui,
                        Icon::Panel,
                        "Explorer: hide or show (Ctrl+B)",
                        false,
                        true,
                    ) {
                        m.toggle_region = Some(crate::Region::Left);
                    }
                });
            });
        });
}

/// Icons of the rail, drawn with lines: the theme font has no icon glyphs.
#[derive(Clone, Copy)]
enum Icon {
    Flask,
    Folder,
    Clock,
    Branch,
    Panel,
    Help,
}

/// One rail button: a 34 px square with a drawn icon, a hover text that is also its
/// accessible name, and a mark on the left when it is the active view.
fn rail_item(ui: &mut egui::Ui, icon: Icon, label: &str, on: bool, enabled: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(34.0, 34.0), egui::Sense::click());
    let resp = if enabled {
        resp
    } else {
        resp.on_disabled_hover_text(label)
    };
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
    let color = if !enabled {
        LINE
    } else if on || resp.hovered() {
        SELECTION
    } else {
        MUTED
    };
    if on {
        ui.painter()
            .rect_filled(rect.shrink(2.0), 6.0, crate::theme::CARD);
    }
    match icon_path(icon) {
        Some((name, d)) => {
            // The prototype's own outline icons (prototypes/PULSE_SEED.html, `paths`), drawn by
            // egui_extras' SVG loader and tinted per state.
            let svg = format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="white" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="{d}"/></svg>"#
            );
            let at = egui::Rect::from_center_size(rect.center(), egui::vec2(20.0, 20.0));
            egui::Image::from_bytes(format!("bytes://pulse-icon-{name}.svg"), svg.into_bytes())
                .tint(color)
                .paint_at(ui, at);
        }
        None => draw_icon(ui.painter(), rect.center(), icon, Stroke::new(1.5, color)),
    }
    ui.add_space(4.0);
    let clicked = enabled && resp.clicked();
    resp.on_hover_text(label);
    clicked
}

/// The prototype's SVG path for an icon (24 x 24, stroke 1.75), when it has one.
fn icon_path(icon: Icon) -> Option<(&'static str, &'static str)> {
    Some(match icon {
        Icon::Flask => ("flask", "M9 3h6M10 3v7L4 20q0 1 2 1h12q2 0 2-1l-6-10V3M8 14h8"),
        Icon::Folder => ("folder", "M3 19V5h7l2 3h9v11Z"),
        Icon::Clock => ("clock", "M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M12 7v5l4 2"),
        Icon::Branch => (
            "branch",
            "M6 2v13m0 0a3 3 0 1 0 0 6 3 3 0 1 0 0-6ZM18 3a3 3 0 1 0 0 6 3 3 0 1 0 0-6ZM18 9q0 6-9 8",
        ),
        Icon::Panel => ("panel", "M3 4h18v16H3ZM15 4v16"),
        Icon::Help => return None,
    })
}

fn draw_icon(p: &egui::Painter, c: egui::Pos2, icon: Icon, st: Stroke) {
    use egui::{pos2, vec2, Pos2};
    let at = |x: f32, y: f32| -> Pos2 { c + vec2(x, y) };
    let line = |pts: &[Pos2]| p.add(egui::Shape::line(pts.to_vec(), st));
    match icon {
        Icon::Flask => {
            line(&[
                at(-3.0, -8.0),
                at(-3.0, -2.0),
                at(-8.0, 7.0),
                at(8.0, 7.0),
                at(3.0, -2.0),
                at(3.0, -8.0),
            ]);
            line(&[at(-5.0, -8.0), at(5.0, -8.0)]);
            line(&[at(-5.5, 3.0), at(5.5, 3.0)]);
        }
        Icon::Folder => {
            line(&[
                at(-8.0, 6.0),
                at(-8.0, -6.0),
                at(-3.0, -6.0),
                at(-1.0, -4.0),
                at(8.0, -4.0),
                at(8.0, 6.0),
                at(-8.0, 6.0),
            ]);
        }
        Icon::Clock => {
            p.circle_stroke(c, 7.5, st);
            line(&[at(0.0, -4.5), at(0.0, 0.0), at(3.5, 2.0)]);
        }
        Icon::Branch => {
            p.circle_stroke(at(-4.0, -6.0), 2.0, st);
            p.circle_stroke(at(-4.0, 6.0), 2.0, st);
            p.circle_stroke(at(5.0, -3.0), 2.0, st);
            line(&[at(-4.0, -4.0), at(-4.0, 4.0)]);
            line(&[at(5.0, -1.0), at(5.0, 1.0), at(-2.0, 4.0)]);
        }
        Icon::Panel => {
            let r = egui::Rect::from_center_size(c, vec2(16.0, 14.0));
            p.rect_stroke(r, 2.0, st, egui::StrokeKind::Inside);
            line(&[
                pos2(r.left() + 5.5, r.top()),
                pos2(r.left() + 5.5, r.bottom()),
            ]);
        }
        Icon::Help => {
            p.circle_stroke(c, 7.5, st);
            p.text(
                c,
                egui::Align2::CENTER_CENTER,
                "?",
                egui::FontId::proportional(11.0),
                st.color,
            );
        }
    }
}

/// The pulse mark before the name in the top bar.
fn logo(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(22.0, 18.0), egui::Sense::hover());
    let c = rect.center();
    let pts: Vec<egui::Pos2> = [
        (-11.0, 0.0),
        (-5.0, 0.0),
        (-2.0, -7.0),
        (2.0, 7.0),
        (5.0, 0.0),
        (11.0, 0.0),
    ]
    .iter()
    .map(|&(x, y)| c + egui::vec2(x, y))
    .collect();
    ui.painter()
        .add(egui::Shape::line(pts, Stroke::new(2.0, SELECTION)));
}

/// The strip over the docked panels: where you are (project / revision / record), and the
/// region switches on the right, as "Hide inspector" in prototypes/PULSE_SEED.html.
pub fn breadcrumbs(ui: &mut egui::Ui, m: &mut Model) {
    egui::Panel::top("breadcrumbs")
        .exact_size(28.0)
        .frame(
            Frame::new()
                .fill(crate::theme::BG)
                .inner_margin(Margin::symmetric(12, 4))
                .stroke(Stroke::new(1.0, LINE)),
        )
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                let sep = |ui: &mut egui::Ui| ui.label(RichText::new("/").color(LINE));
                let name = m.repo.as_ref().map(|p| folder_name(p)).unwrap_or_default();
                ui.label(muted(name));
                sep(ui);
                ui.label(muted(format!(
                    "{} {}",
                    m.revision_label(),
                    m.short_commit()
                )));
                sep(ui);
                match m.ui.selected.as_deref() {
                    Some(id) => ui.label(mono(id).color(SELECTION)),
                    None => ui.label(muted("Queue")),
                };
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let b = |t: &str| egui::Button::new(RichText::new(t).size(12.0)).small();
                    if ui
                        .add(b("History (Ctrl+J)"))
                        .on_hover_text("Hide or show the bottom region")
                        .clicked()
                    {
                        m.toggle_region = Some(crate::Region::Bottom);
                    }
                    if ui
                        .add(b("Explorer (Ctrl+B)"))
                        .on_hover_text("Hide or show the left region")
                        .clicked()
                    {
                        m.toggle_region = Some(crate::Region::Left);
                    }
                });
            });
        });
}

/// The whole window while no repository is open.
pub fn start_screen(ui: &mut egui::Ui, m: &mut Model) {
    ui.vertical_centered(|ui| {
        ui.add_space((ui.available_height() * 0.22).max(24.0));
        open_card(ui, m);
    });
}

/// F1 or "?": every key of the command catalogue, with its help.
pub fn help_overlay(ctx: &egui::Context, m: &mut Model) {
    if !m.help_open {
        return;
    }
    let mut open = true;
    egui::Window::new("Keys")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .default_width(620.0)
        .show(ctx, |ui| {
            // Wide enough that most lines fit on one row; scrolls when the window is short.
            ui.set_width(600.0);
            ui.label(muted("F1 or ? opens this list, Esc closes it."));
            ui.add_space(4.0);
            let max_h = (ctx.content_rect().height() - 240.0).max(160.0);
            egui::ScrollArea::vertical()
                .max_height(max_h)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    egui::Grid::new("keys")
                        .num_columns(2)
                        .spacing([18.0, 7.0])
                        .striped(true)
                        .min_col_width(130.0)
                        .show(ui, |ui| {
                            for c in pulse::command::CATALOG {
                                ui.label(mono(c.key).color(SELECTION));
                                ui.add(Label::new(c.help).wrap());
                                ui.end_row();
                            }
                        });
                });
        });
    if !open {
        m.help_open = false;
    }
}
