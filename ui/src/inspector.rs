//! The right and bottom panels: Inspector, Evidence and History (docs/THEME-COMPARE.md D6, D7).
//! Pure drawing of `pulse::view` answers; clicks become `Command`s in `out`.
#![allow(unused_imports)]
use crate::panels::*;
use crate::theme::{AMBER, CARD, LINE, MINT, MUTED, ROSE, SELECTION, SKY};
use crate::{amber, status_text, Model, Tab};
use eframe::egui::{
    self, Color32, CornerRadius, Frame, Label, Margin, RichText, Sense, Stroke, TextEdit,
};
use pulse::command::Command;
use pulse::view::{Inspector, Presence, QueueRow, RevKind, RevSpec};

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
