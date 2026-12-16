//! The Relations document: the declared links around the selected record, drawn as a small
//! graph (the "Relation graph" of prototypes/PULSE_SEED.html). It reads only
//! `pulse::view::GraphView`; the layout is worked out here, per answer.
//!
//! Layout: the selected record in the middle; what it rests on (it names them) to the left,
//! what rests on it (they name it) to the right, one column per hop. Within a column, nodes are
//! sorted by id. No physics: the same answer always draws the same picture.

use std::collections::{BTreeMap, VecDeque};

use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke};
use pulse::command::Command;
use pulse::view::GraphView;

use crate::theme::{AMBER, CARD, LINE, MINT, MUTED, ROSE, SELECTION, SKY};
use crate::Model;

const COL: f32 = 185.0;
const ROW: f32 = 74.0;
const R: f32 = 17.0;

/// The colour of a record kind, shared with the legend.
pub fn kind_color(kind: &str) -> Color32 {
    match kind {
        "questions" => SKY,
        "tasks" => MINT,
        "decisions" => AMBER,
        "claims" | "registry claim" => SELECTION,
        "sources" => Color32::from_rgb(0x8f, 0xd3, 0xe8),
        "absent" => ROSE,
        _ => MUTED,
    }
}

/// The column of each node: 0 for the centre, negative for what the centre rests on, positive
/// for what rests on it. A node keeps the side it was first reached from, so from the second hop
/// on a column means "reached through that side", not "rests on the centre" (REVIEW-SHELL3 SH3-3).
pub fn columns(g: &GraphView) -> BTreeMap<String, i32> {
    let mut col = BTreeMap::new();
    col.insert(g.center.clone(), 0i32);
    let mut q = VecDeque::from([g.center.clone()]);
    while let Some(n) = q.pop_front() {
        let c = col[&n];
        let mut next: Vec<(String, i32)> = vec![];
        for e in &g.edges {
            // from names to: from rests on to.
            if e.from == n && !col.contains_key(&e.to) {
                let side = if c > 0 { 1 } else { -1 };
                next.push((e.to.clone(), c + side));
            } else if e.to == n && !col.contains_key(&e.from) {
                let side = if c < 0 { -1 } else { 1 };
                next.push((e.from.clone(), c + side));
            }
        }
        next.sort();
        for (id, c) in next {
            if !col.contains_key(&id) {
                col.insert(id.clone(), c);
                q.push_back(id);
            }
        }
    }
    // Nodes not reached through the drawn edges (should not happen) go beside the centre.
    for n in &g.nodes {
        col.entry(n.id.clone()).or_insert(1);
    }
    col
}

/// Node centres in graph space (the centre at x = 0, columns stacked around y = 0).
pub fn layout(g: &GraphView) -> BTreeMap<String, Pos2> {
    let col = columns(g);
    let mut by_col: BTreeMap<i32, Vec<&str>> = BTreeMap::new();
    for n in &g.nodes {
        by_col.entry(col[&n.id]).or_default().push(&n.id);
    }
    let mut at = BTreeMap::new();
    for (c, ids) in by_col {
        let h = (ids.len() as f32 - 1.0) * ROW;
        for (i, id) in ids.iter().enumerate() {
            at.insert(
                id.to_string(),
                pos2(c as f32 * COL, i as f32 * ROW - h / 2.0),
            );
        }
    }
    at
}

fn short(t: &str, n: usize) -> String {
    if t.chars().count() <= n {
        t.to_string()
    } else {
        format!("{}\u{2026}", t.chars().take(n - 1).collect::<String>())
    }
}

/// The Relations tab.
pub fn relations(ui: &mut egui::Ui, m: &Model, out: &mut Vec<Command>) {
    let Some(id) = m.ui.selected.clone() else {
        ui.label(
            egui::RichText::new("Select a record to see what it rests on and what rests on it.")
                .color(MUTED),
        );
        return;
    };
    // Only an answer for this record at this revision: never another revision's links.
    let here = |k: &(pulse::view::RevSpec, String)| k.1 == id && k.0 == m.ui.revision;
    let g = match m.graph.as_ref() {
        Some((k, Ok(g))) if here(k) => g,
        Some((k, Err(e))) if here(k) => {
            ui.label(egui::RichText::new(format!("Error: {e}")).color(ROSE));
            return;
        }
        _ => {
            // The graph is asked only once the Inspector found the record (REVIEW-SHELL3 SH3-2):
            // say why there is nothing, rather than "loading" for ever.
            let at = (m.ui.revision.clone(), id.clone());
            let why = match m.inspector.as_ref() {
                _ if !m.worker_running() => {
                    "the view worker stopped; restart the window".to_string()
                }
                Some((k, Ok(i))) if *k == at && i.presence != pulse::view::Presence::Present => {
                    format!(
                        "{id} is not a record at {}: nothing to draw",
                        m.revision_label()
                    )
                }
                Some((k, Err(e))) if *k == at => format!("Error: {e}"),
                _ => format!("loading relations of {id}\u{2026}"),
            };
            ui.label(egui::RichText::new(why).color(MUTED));
            return;
        }
    };
    ui.horizontal(|ui| {
        for h in [1usize, 2] {
            let on = m.graph_hops.get() == h;
            let t = if h == 1 { "1 hop" } else { "2 hops" };
            if ui.selectable_label(on, t).clicked() {
                m.graph_hops.set(h);
            }
        }
        ui.add_space(8.0);
        ui.label(egui::RichText::new(format!("Relations of {}", g.center)).strong());
        ui.label(
            egui::RichText::new(format!(
                "\u{b7} {} records, {} links, {} hop{}{}",
                g.nodes.len(),
                g.edges.len(),
                g.hops,
                if g.hops == 1 { "" } else { "s" },
                if g.truncated {
                    ", the nearest 60 shown"
                } else {
                    ""
                }
            ))
            .color(MUTED),
        );
    });
    ui.label(
        egui::RichText::new("left: what it names, and onward \u{b7} right: what names it, and onward \u{b7} click a record to select it")
            .size(11.0)
            .color(MUTED),
    );
    let at = layout(g);
    let (min, max) = at.values().fold(
        (pos2(f32::MAX, f32::MAX), pos2(f32::MIN, f32::MIN)),
        |(a, b), p| (a.min(*p), b.max(*p)),
    );
    let size = vec2(max.x - min.x + COL, max.y - min.y + ROW + 20.0);
    egui::ScrollArea::both()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let avail = ui.available_size();
            let (rect, _) = ui.allocate_exact_size(size.max(avail), Sense::hover());
            let origin = rect.center() - vec2((min.x + max.x) / 2.0, (min.y + max.y) / 2.0);
            let p = ui.painter_at(rect);
            let pos = |id: &str| at.get(id).map(|q| origin + q.to_vec2());
            // Edges first, under the nodes, with the field name at the middle.
            for e in &g.edges {
                let (Some(a), Some(b)) = (pos(&e.from), pos(&e.to)) else {
                    continue;
                };
                // A record that names itself has no line to draw.
                if e.from == e.to {
                    continue;
                }
                let d = (b - a).normalized();
                let (a2, b2) = (a + d * R, b - d * (R + 2.0));
                let color = if e.from == g.center || e.to == g.center {
                    MUTED
                } else {
                    LINE
                };
                p.line_segment([a2, b2], Stroke::new(1.2, color));
                let n = vec2(-d.y, d.x) * 4.0;
                p.add(egui::Shape::convex_polygon(
                    vec![b2, b2 - d * 8.0 + n, b2 - d * 8.0 - n],
                    color,
                    Stroke::NONE,
                ));
                // Labels only on the centre's links: the outer ones converge on shared targets and
                // their labels would overlap. Their field is in the node's hover text.
                if e.from != g.center && e.to != g.center {
                    continue;
                }
                let mid = a2 + (b2 - a2) * 0.5;
                p.text(
                    mid - vec2(0.0, 7.0),
                    Align2::CENTER_CENTER,
                    &e.field,
                    FontId::proportional(10.5),
                    MUTED,
                );
            }
            for n in &g.nodes {
                let Some(c) = pos(&n.id) else { continue };
                let color = kind_color(&n.kind);
                let hit = Rect::from_center_size(c + vec2(0.0, 12.0), vec2(COL - 30.0, ROW - 8.0));
                let r = ui
                    .interact(hit, ui.scope_id().with(("graph", &n.id)), Sense::click())
                    .on_hover_text({
                        let links: Vec<String> = g
                            .edges
                            .iter()
                            .filter(|e| e.from == n.id)
                            .map(|e| format!("{} {}", e.field, e.to))
                            .collect();
                        format!(
                            "{} \u{b7} {} \u{b7} {}{}",
                            n.id,
                            n.kind,
                            n.title,
                            if links.is_empty() {
                                String::new()
                            } else {
                                format!("\nnames: {}", links.join(", "))
                            }
                        )
                    });
                r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, n.id.clone()));
                let center = n.id == g.center;
                p.circle_filled(c, R, CARD);
                p.circle_stroke(
                    c,
                    R,
                    Stroke::new(if center || r.hovered() { 2.5 } else { 1.5 }, color),
                );
                if center {
                    p.circle_stroke(c, R + 4.0, Stroke::new(1.0, color.gamma_multiply(0.5)));
                }
                let letter = n.id.chars().next().unwrap_or('?').to_string();
                p.text(
                    c,
                    Align2::CENTER_CENTER,
                    letter,
                    FontId::monospace(13.0),
                    color,
                );
                p.text(
                    c + vec2(0.0, R + 9.0),
                    Align2::CENTER_CENTER,
                    &n.id,
                    FontId::monospace(12.0),
                    color,
                );
                let title = if n.present {
                    short(&n.title, 28)
                } else {
                    "no record at this revision".into()
                };
                p.text(
                    c + vec2(0.0, R + 24.0),
                    Align2::CENTER_CENTER,
                    title,
                    FontId::proportional(11.0),
                    MUTED,
                );
                if r.clicked() && !center && n.present {
                    out.push(Command::Select(n.id.clone()));
                }
            }
            // Legend of the kinds in view.
            let mut kinds: Vec<&str> = g.nodes.iter().map(|n| n.kind.as_str()).collect();
            kinds.sort();
            kinds.dedup();
            let mut x = rect.left() + 10.0;
            let y = rect.bottom() - 12.0;
            for k in kinds {
                p.circle_filled(pos2(x + 4.0, y), 4.0, kind_color(k));
                let w = p.text(
                    pos2(x + 12.0, y),
                    Align2::LEFT_CENTER,
                    k,
                    FontId::proportional(11.0),
                    MUTED,
                );
                x = w.right() + 14.0;
            }
        });
}
