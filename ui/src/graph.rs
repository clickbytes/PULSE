//! The Relations document: the declared links around the selected record, drawn as a small
//! graph (the "Relation graph" of prototypes/PULSE_SEED.html). It reads only
//! `pulse::view::GraphView`; the layout is worked out here, per answer.
//!
//! Layout: the selected record in the middle; what it rests on (it names them) to the left,
//! what rests on it (they name it) to the right, one column per hop. Within a column, nodes are
//! sorted by id. No physics: the same answer always draws the same picture.

// The canvas colours read theme tokens, so they are functions under their constant names.
#![allow(non_snake_case)]
use std::collections::{BTreeMap, VecDeque};

use eframe::egui::{self, pos2, vec2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke};
use pulse::command::Command;
use pulse::view::GraphView;

use crate::theme::{self, ROSE, TEXT_3};
use crate::Model;

const COL: f32 = 185.0;
const ROW: f32 = 82.0;
const R: f32 = 20.0;
/// The selected record's disc.
const R_CENTER: f32 = 26.0;
// Zoom: what "Fit" may choose, what the buttons may reach, and below which titles are hidden.
const FIT_MIN: f32 = 0.7;
const FIT_MAX: f32 = 1.5;
const ZOOM_MIN: f32 = 0.5;
const ZOOM_MAX: f32 = 3.0;
const TITLES_FROM: f32 = 0.8;
/// The strip under the canvas that holds the legend.
const LEGEND: f32 = 24.0;
const HELP: &str = "left: what it names, and onward \u{b7} right: what names it, and onward \u{b7} click a record to select it";

// The canvas (docs/THEME.md section 3): a dark field, a dot grid, a violet glow behind the centre.
fn CANVAS() -> Color32 {
    theme::CHROME()
}
fn DOT() -> Color32 {
    theme::LINE()
}
const GRID: f32 = 18.0;
const GLOW_RADIUS: f32 = 260.0;
const GLOW_SEGMENTS: u32 = 64;
// A node's disc, the text of a title, the chip behind an edge's field name.
fn NODE_FILL() -> Color32 {
    theme::RAISED()
}
fn TITLE() -> Color32 {
    theme::TEXT()
}
fn CHIP() -> Color32 {
    theme::PANEL()
}
fn CHIP_TEXT() -> Color32 {
    theme::TEXT_2()
}

/// The colour of a record kind, shared with the legend; `theme::kind_color` is the mapping.
pub fn kind_color(kind: &str) -> Color32 {
    crate::theme::kind_color(kind)
}

/// The count line after "Relations of ..": present records (not absent ids), links, hops, and the
/// limit the view used when it left nodes out.
pub fn header_counts(g: &GraphView) -> String {
    format!(
        "\u{b7} {} records, {} links, {} hop{}{}",
        g.records,
        g.edges.len(),
        g.hops,
        if g.hops == 1 { "" } else { "s" },
        if g.truncated {
            format!(", the nearest {} shown", g.limit)
        } else {
            String::new()
        }
    )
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
pub fn relations(
    ui: &mut egui::Ui,
    m: &Model,
    out: &mut Vec<Command>,
    acts: &mut Vec<crate::PanelAction>,
) {
    if let Some(id) = &m.graph_return {
        ui.horizontal(|ui| {
            if ui.button("Back to document").clicked() {
                acts.push(crate::PanelAction::FocusRecord(id.clone()));
            }
            ui.label(id.as_str());
        });
    }
    let Some(id) = m.graph_id().map(str::to_owned) else {
        ui.label(
            egui::RichText::new("Select a record to see what it rests on and what rests on it.")
                .color(TEXT_3()),
        );
        return;
    };
    // Only an answer for this record at this revision: never another revision's links.
    let here = |k: &(pulse::view::RevSpec, String)| k.1 == id && k.0 == m.ui.revision;
    let g = match m.graph.as_ref() {
        Some((k, Ok(g))) if here(k) => g,
        Some((k, Err(e))) if here(k) => {
            ui.label(egui::RichText::new(format!("Error: {e}")).color(ROSE()));
            return;
        }
        _ => {
            // The graph is asked only once the Inspector found the record (REVIEW-SHELL3 SH3-2):
            // say why there is nothing, rather than "loading" for ever.
            let why = match m.graph_inspector() {
                _ if !m.worker_running() => {
                    "the view worker stopped; restart the window".to_string()
                }
                Some(Ok(i)) if i.presence != pulse::view::Presence::Present => {
                    format!(
                        "{id} is not a record at {}: nothing to draw",
                        m.revision_label()
                    )
                }
                Some(Err(e)) => format!("Error: {e}"),
                _ => format!("loading relations of {id}\u{2026}"),
            };
            ui.label(egui::RichText::new(why).color(TEXT_3()));
            return;
        }
    };
    ui.horizontal(|ui| {
        for h in [1usize, 2] {
            let on = m.graph_hops == h;
            let t = if h == 1 { "1 hop" } else { "2 hops" };
            if crate::widgets::toggle_button(ui, t, on).clicked() {
                acts.push(crate::PanelAction::SetHops(h));
            }
        }
        ui.add_space(8.0);
        ui.label(egui::RichText::new(format!("Relations of {}", g.center)).strong());
        ui.label(egui::RichText::new(header_counts(g)).color(TEXT_3()));
        ui.small_button("?").on_hover_text(HELP);
    });
    // Another record starts fitted again.
    let mut zoom = m.graph_zoom;
    let shown = egui::Id::unique("pulse-graph-shown");
    let before = ui.data(|d| d.get_temp::<String>(shown));
    if before.as_ref() != Some(&g.center) {
        if before.is_some() {
            zoom = None;
            acts.push(crate::PanelAction::SetZoom(None));
        }
        ui.data_mut(|d| d.insert_temp(shown, g.center.clone()));
    }
    let at = layout(g);
    let (min, max) = at.values().fold(
        (pos2(f32::MAX, f32::MAX), pos2(f32::MIN, f32::MIN)),
        |(a, b), p| (a.min(*p), b.max(*p)),
    );
    let size = vec2(max.x - min.x + COL, max.y - min.y + ROW + 20.0);
    // The legend's strip touches the canvas.
    ui.spacing_mut().item_spacing.y = 0.0;
    let height = (ui.available_height() - LEGEND).max(0.0);
    let fit = (ui.available_width() / size.x)
        .min(height / size.y)
        .clamp(FIT_MIN, FIT_MAX);
    let z = zoom.unwrap_or(fit);
    let canvas = egui::ScrollArea::both()
        .auto_shrink([false, false])
        .max_height(height)
        .show(ui, |ui| {
            let avail = ui.available_size();
            let (rect, _) = ui.allocate_exact_size((size * z).max(avail), Sense::hover());
            let origin = rect.center() - vec2((min.x + max.x) / 2.0, (min.y + max.y) / 2.0) * z;
            let p = ui.painter_at(rect);
            let pos = |id: &str| at.get(id).map(|q| origin + q.to_vec2() * z);
            let radius = |id: &str| z * if id == g.center { R_CENTER } else { R };
            // The canvas: a flat fill, a dot grid anchored to the canvas (only the visible dots are
            // drawn), and a violet glow behind the centre as a fan from the centre to a clear rim.
            p.rect_filled(rect, CornerRadius::ZERO, CANVAS());
            let vis = rect.intersect(ui.clip_rect());
            let mut x = rect.left() + ((vis.left() - rect.left()) / GRID).floor().max(0.0) * GRID;
            while x <= vis.right() {
                let mut y = rect.top() + ((vis.top() - rect.top()) / GRID).floor().max(0.0) * GRID;
                while y <= vis.bottom() {
                    p.circle_filled(pos2(x, y), 0.9, DOT());
                    y += GRID;
                }
                x += GRID;
            }
            let glow_at = pos(&g.center).unwrap_or(rect.center());
            let mut glow = egui::epaint::Mesh::default();
            glow.colored_vertex(glow_at, theme::ACCENT_SOFT().gamma_multiply(0.33));
            for i in 0..GLOW_SEGMENTS {
                let t = i as f32 / GLOW_SEGMENTS as f32 * std::f32::consts::TAU;
                let rim = glow_at + vec2(t.cos(), t.sin()) * GLOW_RADIUS * z;
                glow.colored_vertex(rim, Color32::TRANSPARENT);
            }
            for i in 0..GLOW_SEGMENTS {
                glow.add_triangle(0, 1 + i, 1 + (i + 1) % GLOW_SEGMENTS);
            }
            p.add(egui::Shape::mesh(glow));
            // Edges first, under the nodes, with the field name on a chip at the middle.
            for e in &g.edges {
                let (Some(a), Some(b)) = (pos(&e.from), pos(&e.to)) else {
                    continue;
                };
                // A record that names itself has no line to draw.
                if e.from == e.to {
                    continue;
                }
                let d = (b - a).normalized();
                let (a2, b2) = (a + d * radius(&e.from), b - d * (radius(&e.to) + 2.0));
                let centre_link = e.from == g.center || e.to == g.center;
                let color = if centre_link {
                    theme::TEXT_3().gamma_multiply(0.7)
                } else {
                    theme::LINE_STRONG()
                };
                p.line_segment([a2, b2], Stroke::new(1.55, color));
                let n = vec2(-d.y, d.x) * 4.0 * z;
                p.add(egui::Shape::convex_polygon(
                    vec![b2, b2 - d * 8.0 * z + n, b2 - d * 8.0 * z - n],
                    color,
                    Stroke::NONE,
                ));
                // Labels only on the centre's links: the outer ones converge on shared targets and
                // their labels would overlap. Their field is in the node's hover text.
                if !centre_link {
                    continue;
                }
                let mid = a2 + (b2 - a2) * 0.5;
                let text = p.layout_no_wrap(
                    e.field.clone(),
                    crate::fonts::sized(crate::fonts::Role::Small, crate::theme::size::SMALL() * z),
                    CHIP_TEXT(),
                );
                let chip = Rect::from_center_size(mid, text.size() + vec2(8.0, 2.0) * z);
                p.rect_filled(
                    chip,
                    CornerRadius::same(crate::theme::radius::WIDGET()),
                    CHIP(),
                );
                p.galley(chip.center() - text.size() / 2.0, text, CHIP_TEXT());
            }
            for n in &g.nodes {
                let Some(c) = pos(&n.id) else { continue };
                let color = kind_color(&n.kind);
                let hit = Rect::from_center_size(
                    c + vec2(0.0, 12.0) * z,
                    vec2(COL - 30.0, ROW - 8.0) * z,
                );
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
                let nr = radius(&n.id);
                // The selected record glows softly; every disc has a faint ring in its kind colour.
                if center {
                    for i in 1..=6 {
                        p.circle_filled(c, nr + i as f32 * 3.5 * z, color.gamma_multiply(0.035));
                    }
                }
                p.circle_stroke(
                    c,
                    nr + 5.0 * z,
                    Stroke::new(
                        3.0 * z,
                        color.gamma_multiply(if center { 0.18 } else { 0.08 }),
                    ),
                );
                p.circle_filled(c, nr, NODE_FILL());
                p.circle_filled(c, nr, color.gamma_multiply(0.14));
                p.circle_stroke(
                    c,
                    nr,
                    Stroke::new(if center || r.hovered() { 2.0 } else { 1.3 }, color),
                );
                let side = if center { 23.0 } else { 18.0 };
                let icon = Rect::from_center_size(c, vec2(side, side) * z);
                crate::widgets::paint_icon(ui, crate::widgets::kind_icon(&n.kind), icon, color);
                // The id in the one id style (`widgets::id_label`): medium, TEXT; the kind colour is on the icon.
                backed_text(
                    &p,
                    c + vec2(0.0, nr + 10.0 * z),
                    n.id.clone(),
                    crate::fonts::sized(crate::fonts::Role::Id, crate::theme::size::BODY() * z),
                    crate::theme::TEXT(),
                );
                if z >= TITLES_FROM {
                    let title = if n.present {
                        short(&n.title, 28)
                    } else {
                        "no record at this revision".into()
                    };
                    backed_text(
                        &p,
                        c + vec2(0.0, nr + 26.0 * z),
                        title,
                        crate::fonts::sized(
                            crate::fonts::Role::Small,
                            crate::theme::size::SMALL() * z,
                        ),
                        TITLE(),
                    );
                }
                if r.clicked() && !center && n.present {
                    out.push(Command::Select(n.id.clone()));
                }
            }
        })
        .inner_rect;
    zoom_buttons(ui, acts, canvas, z);
    legend(ui, g);
}

/// Text centred on `at`, on a canvas-coloured backing so that edges do not run through it.
fn backed_text(p: &egui::Painter, at: Pos2, text: String, font: FontId, color: Color32) {
    let galley = p.layout_no_wrap(text, font, color);
    let rect = Rect::from_center_size(at, galley.size());
    p.rect_filled(
        rect.expand2(vec2(3.0, 0.0)),
        CornerRadius::same(crate::theme::radius::WIDGET()),
        CANVAS(),
    );
    p.galley(rect.min, galley, color);
}

/// "\u{2212}", "Fit" and "+" over the bottom right of the canvas; they do not scroll with it.
fn zoom_buttons(ui: &mut egui::Ui, acts: &mut Vec<crate::PanelAction>, canvas: Rect, z: f32) {
    let size = vec2(104.0, 24.0);
    let at = Rect::from_min_size(canvas.max - size - vec2(14.0, 14.0), size);
    let mut ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(at)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    ui.spacing_mut().item_spacing.x = 4.0;
    let button = |ui: &mut egui::Ui, text: &str, name: &str, width: f32| {
        let r = ui.add_sized(vec2(width, 24.0), egui::Button::new(text));
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
        r.clicked()
    };
    let zoom = |by: f32| Some((z * by).clamp(ZOOM_MIN, ZOOM_MAX));
    if button(&mut ui, "\u{2212}", "Zoom out", 28.0) {
        acts.push(crate::PanelAction::SetZoom(zoom(0.8)));
    }
    if button(&mut ui, "Fit", "Fit", 40.0) {
        acts.push(crate::PanelAction::SetZoom(None));
    }
    if button(&mut ui, "+", "Zoom in", 28.0) {
        acts.push(crate::PanelAction::SetZoom(zoom(1.25)));
    }
}

/// The kinds in view, in a strip under the canvas.
fn legend(ui: &mut egui::Ui, g: &GraphView) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), LEGEND), Sense::hover());
    let p = ui.painter_at(rect);
    let mut kinds: Vec<&str> = g.nodes.iter().map(|n| n.kind.as_str()).collect();
    kinds.sort();
    kinds.dedup();
    let mut x = rect.left() + 10.0;
    let y = rect.center().y;
    for k in kinds {
        p.circle_filled(pos2(x + 4.0, y), 4.0, kind_color(k));
        // The caption style of the panels: tracked capitals in the caption colour.
        let galley = crate::theme::caption(&k.to_uppercase()).into_galley(
            ui,
            Some(egui::TextWrapMode::Extend),
            f32::INFINITY,
            egui::TextStyle::Small,
        );
        let size = galley.size();
        let at = pos2(x + 12.0, y - size.y / 2.0);
        let right = at.x + size.x;
        p.galley(at, galley, crate::theme::TEXT_3());
        x = right + 14.0;
    }
}

#[cfg(test)]
mod header_tests {
    use super::*;
    use pulse::view::{GraphEdge, GraphView};

    fn view(records: usize, links: usize, hops: usize, truncated: bool, limit: usize) -> GraphView {
        GraphView {
            commit: "abc1234".into(),
            center: "C-0001".into(),
            hops,
            nodes: vec![],
            edges: (0..links)
                .map(|i| GraphEdge {
                    from: format!("A-{i}"),
                    field: "needs".into(),
                    to: "C-0001".into(),
                })
                .collect(),
            truncated,
            limit,
            records,
        }
    }

    #[test]
    fn the_header_takes_the_record_count_and_the_limit_from_the_view() {
        assert_eq!(
            header_counts(&view(7, 5, 2, false, 60)),
            "\u{b7} 7 records, 5 links, 2 hops"
        );
        assert_eq!(
            header_counts(&view(25, 24, 1, true, 25)),
            "\u{b7} 25 records, 24 links, 1 hop, the nearest 25 shown"
        );
    }
}
