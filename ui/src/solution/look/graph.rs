//! Things and the links between them; one can be picked, the drawing moved and made larger
//! (`Graph.css`, `Graph.js`). Places are given in a space of 800 × 455.
use super::*;
use crate::icons::{self, Icon};
use eframe::egui::{Align2, Pos2, Rect, Shape, Vec2};

mod place;
#[cfg(test)]
mod tests;
use place::{patched, Camera, Place};

const ZOOM_BUTTON: f32 = 30.0;
const DOTS: f32 = 18.0;
const LOW: f32 = 355.0;
const HIGH: f32 = 640.0;
const HALO: f32 = 27.0;
const ASIDE: Vec2 = Vec2::new(43.0, 12.0);
/// The letters of a caption drawn under a thing; the pointer shows a longer one.
const CAPTION: usize = 29;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::solution) enum Side {
    Plain,
    For,
    Against,
}

pub(in crate::solution) struct Node<'a> {
    pub id: &'a str,
    pub caption: &'a str,
    pub ink: Ink,
    pub icon: Icon,
    pub at: Pos2,
    /// Why a click opens nothing. A thing that opens a page has none.
    pub closed: Option<&'a str>,
}

pub(in crate::solution) struct Edge<'a> {
    pub from: usize,
    pub to: usize,
    pub label: &'a str,
    pub side: Side,
    /// Whether a click on the line opens something.
    pub opens: bool,
    /// The reason of the quiet thing a line that opens nothing leads to; its words are quiet too.
    pub closed: Option<&'a str>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::solution) enum Picked {
    Node(usize),
    Edge(usize),
}

pub(in crate::solution) struct Graph<'a> {
    pub nodes: &'a [Node<'a>],
    pub edges: &'a [Edge<'a>],
    pub chosen: Option<Picked>,
    /// The words of the button that puts the drawing back.
    pub fit: &'a str,
}

fn link(
    ui: &mut Ui,
    place: &Place,
    graph: &Graph<'_>,
    index: usize,
    hint: Option<&str>,
    base: egui::Id,
) -> Option<egui::Id> {
    let edge = &graph.edges[index];
    let (from, to) = (graph.nodes.get(edge.from)?, graph.nodes.get(edge.to)?);
    let chosen = graph.chosen == Some(Picked::Edge(index));
    let way = (to.at - from.at).normalized();
    let ink = match (chosen, edge.side) {
        (true, _) => theme::TEXT(),
        (false, Side::For) => theme::GREEN(),
        (false, Side::Against) => theme::ROSE(),
        (false, Side::Plain) => theme::TEXT_DISABLED(),
    };
    let width = if chosen { 2.8 } else { 1.55 };
    let start = place.at(from.at + way * 31.0);
    let end = place.at(to.at - way * 34.0);
    let stroke = Stroke::new(width * place.scale(), ink);
    match edge.side {
        Side::Against => ui.painter().extend(Shape::dashed_line(
            &[start, end],
            stroke,
            6.0 * place.scale(),
            4.0 * place.scale(),
        )),
        _ => {
            ui.painter().line_segment([start, end], stroke);
        }
    }
    let head = width * place.scale();
    let back = end - way * 6.0 * head;
    let aside = way.rot90() * 3.0 * head;
    ui.painter().add(Shape::convex_polygon(
        vec![end, back + aside, back - aside],
        theme::TEXT_3(),
        Stroke::NONE,
    ));
    // A link without words is only a line.
    if edge.label.is_empty() {
        return None;
    }
    let middle = from.at + (to.at - from.at) / 2.0;
    let middle = match way.x.abs() < 0.15 {
        true => middle + ASIDE,
        false => middle,
    };
    let color = if edge.closed.is_some() {
        theme::TEXT_DISABLED()
    } else if edge.side == Side::Plain && !chosen {
        theme::TEXT_3()
    } else {
        ink
    };
    let rect = patched(
        ui,
        place.at(middle),
        edge.label,
        place.words(12.0, false),
        color,
    );
    let name = format!("{} → {} · {}", from.id, to.id, edge.label);
    let id = base.with(("link", index));
    if !edge.opens {
        let mut response = ui.interact(rect, id, Sense::hover());
        if let Some(why) = edge.closed {
            response = response.on_hover_text(why);
        }
        response.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, &name));
        return None;
    }
    let response = ui.interact(rect, id, Sense::click());
    response.widget_info(|| WidgetInfo::selected(egui::Role::Button, true, chosen, &name));
    let response = crate::widgets::reveal_focus(response);
    ring(ui, &response, 5);
    let response = match hint {
        Some(words) => response.on_hover_text(words),
        None => response,
    };
    response.clicked().then_some(response.id)
}

fn thing(
    ui: &mut Ui,
    place: &Place,
    node: &Node<'_>,
    chosen: bool,
    base: egui::Id,
) -> Option<egui::Id> {
    let at = place.at(node.at);
    let scale = place.scale();
    // A thing that opens nothing is quiet, cannot be reached and says why.
    let opens = node.closed.is_none();
    let color = if opens {
        node.ink.color()
    } else {
        theme::TEXT_DISABLED()
    };
    let (outer, share) = if chosen { (43.0, 0.12) } else { (32.0, 0.045) };
    let halo = if chosen { HALO + 7.0 } else { HALO };
    let painter = ui.painter();
    painter.circle_filled(at, outer * scale, color.gamma_multiply(share));
    painter.circle(
        at,
        halo * scale,
        theme::RAISED(),
        Stroke::new(if chosen { 2.0 } else { 1.3 } * scale, color),
    );
    painter.circle_filled(at, 24.0 * scale, color.gamma_multiply(0.13));
    let sign = Rect::from_center_size(at, Vec2::splat(26.0 * scale));
    icons::paint(ui, node.icon, sign, color);
    patched(
        ui,
        at + egui::vec2(0.0, 49.0 * scale),
        node.id,
        place.words(15.0, true),
        // The words stay readable on a quiet thing.
        if opens { color } else { theme::TEXT_3() },
    );
    if !node.caption.is_empty() {
        let mut caption: String = node.caption.chars().take(CAPTION).collect();
        if caption != node.caption {
            caption.push('…');
        }
        patched(
            ui,
            at + egui::vec2(0.0, 68.0 * scale),
            &caption,
            place.words(13.0, false),
            if opens {
                theme::TEXT_2()
            } else {
                theme::TEXT_3()
            },
        );
    }
    let area = Rect::from_center_size(at, Vec2::splat(2.0 * 32.0 * scale));
    let sense = if opens {
        Sense::click()
    } else {
        Sense::hover()
    };
    let response = ui.interact(area, base.with(("thing", node.id)), sense);
    let cut = (node.caption.chars().count() > CAPTION).then_some(node.caption);
    let hint: Vec<_> = [cut, node.closed].into_iter().flatten().collect();
    let response = if hint.is_empty() {
        response
    } else {
        response.on_hover_text(hint.join("\n"))
    };
    let name = format!("{} {}", node.id, node.caption);
    let name = name.trim_end();
    if !opens {
        response.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, name));
        return None;
    }
    response.widget_info(|| WidgetInfo::selected(egui::Role::Button, true, chosen, name));
    let response =
        crate::widgets::reveal_focus(response).on_hover_cursor(egui::CursorIcon::PointingHand);
    if response.has_focus() || response.hovered() {
        ui.painter()
            .circle_stroke(at, halo * scale, Stroke::new(3.0 * scale, color));
    }
    response.clicked().then_some(response.id)
}

/// The three buttons in the corner; what they make of the camera.
fn tools(ui: &mut Ui, area: Rect, fit: &str, camera: &mut Camera) {
    let middle = ui
        .painter()
        .layout_no_wrap(fit.to_owned(), font(12.0, true), theme::TEXT())
        .size()
        .x
        + 24.0;
    let size = egui::vec2(2.0 * ZOOM_BUTTON + middle, 28.0);
    let corner = Rect::from_min_size(area.max - size - Vec2::splat(9.0), size);
    let mut bar = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(corner)
            .layout(egui::Layout::right_to_left(egui::Align::Center)),
    );
    bar.painter().rect(
        corner,
        CornerRadius::same(5),
        theme::RAISED(),
        Stroke::new(1.0, theme::LINE_STRONG()),
        egui::StrokeKind::Inside,
    );
    bar.spacing_mut().item_spacing.x = 0.0;
    let mut button = |words: &str, width: f32| {
        let button = egui::Button::new(text(words, 12.0, true))
            .frame_when_inactive(false)
            .min_size(egui::vec2(width, 26.0));
        crate::widgets::reveal_focus(bar.add(button)).clicked()
    };
    if button("+", ZOOM_BUTTON) {
        *camera = camera.zoomed(1.25);
    }
    if button(fit, middle) {
        *camera = Camera::default();
    }
    if button("−", ZOOM_BUTTON) {
        *camera = camera.zoomed(0.8);
    }
}

/// What was picked, with the id that gets the focus back.
#[cfg(test)]
pub(in crate::solution) fn graph(
    ui: &mut Ui,
    salt: &str,
    graph: &Graph<'_>,
) -> Option<(Picked, egui::Id)> {
    graph_with_hints(ui, salt, graph, &[])
}

/// The same, with what some lines that open something say on hover; `hints` follows the edges.
pub(in crate::solution) fn graph_with_hints(
    ui: &mut Ui,
    salt: &str,
    graph: &Graph<'_>,
    hints: &[Option<&str>],
) -> Option<(Picked, egui::Id)> {
    let screen = ui.ctx().content_rect();
    let share = if screen.width() >= 1450.0 { 0.52 } else { 0.44 };
    let height = (share * screen.height()).clamp(LOW, HIGH);
    let size = egui::vec2(ui.available_width().max(1.0), height);
    let (area, _) = ui.allocate_exact_size(size, Sense::hover());
    let base = ui.make_persistent_id(("graph", salt));
    let mut camera: Camera = ui.data(|data| data.get_temp(base)).unwrap_or_default();
    // Only dragged: a ground that can be clicked would be a stop of the keyboard with no name.
    let ground = ui.interact(area, base, Sense::DRAG);
    let mut canvas = ui.new_child(egui::UiBuilder::new().max_rect(area));
    canvas.set_clip_rect(area.intersect(ui.clip_rect()));
    canvas.painter().rect_filled(area, 0.0, theme::CHROME());
    let mut y = area.top() + DOTS / 2.0;
    while y < area.bottom() {
        let mut x = area.left() + DOTS / 2.0;
        while x < area.right() {
            canvas
                .painter()
                .circle_filled(egui::pos2(x, y), 0.8, theme::LINE());
            x += DOTS;
        }
        y += DOTS;
    }
    if ground.dragged() {
        camera.pan += ground.drag_delta() / Place::new(area, camera).unit;
    }
    // The wheel alone scrolls the page; with Ctrl (or a pinch) it makes the drawing larger.
    if ground.contains_pointer() {
        let zoom = ui.input(|input| input.zoom_delta());
        if zoom != 1.0 {
            camera = camera.zoomed(zoom);
        }
    }
    let place = Place::new(area, camera);
    let mut picked = None;
    for index in 0..graph.edges.len() {
        let hint = hints.get(index).copied().flatten();
        if let Some(id) = link(&mut canvas, &place, graph, index, hint, base) {
            picked = Some((Picked::Edge(index), id));
        }
    }
    for (index, node) in graph.nodes.iter().enumerate() {
        let chosen = graph.chosen == Some(Picked::Node(index));
        if let Some(id) = thing(&mut canvas, &place, node, chosen, base) {
            picked = Some((Picked::Node(index), id));
        }
    }
    tools(&mut canvas, area, graph.fit, &mut camera);
    ui.data_mut(|data| data.insert_temp(base, camera));
    picked
}
