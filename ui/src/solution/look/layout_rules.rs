//! The layout rules of decision D55, checked on drawn parts. Only for tests.
//!
//! The counterpart of `tools/mockup_measure.py` for a drawn `egui_kittest::Harness`. The facts
//! come from the accessibility tree (roles, names, rectangles); the filled button and the signs
//! before a row are read from the painted shapes. Every measure is taken from the current theme. `check` looks at one drawn frame,
//! `keyboard` presses Tab.
//!
//! What is checked:
//! - target: everything that takes a click is `controls.target` wide and high, except a link that
//!   stands inside a sentence (inside the box of a longer text that holds its words);
//! - height: a button or a drop-down is as high as `controls.compact`, `control` or `item`. It may
//!   be higher than `item` only as one row of a column of rows (another button of the same left and
//!   right edge above or below): the tree has no list role, so this is told by position. An item of
//!   the status line (in the lowest `controls.status` of the page, or `target` if that is more) is excepted; it still has to be
//!   `controls.target` high, which the target rule asks of it;
//! - primary: at most one button filled with the accent colour;
//! - edge: in a document (the smallest box that holds all its headings) whatever starts a row
//!   starts at the left edge of its title. A row may also start centred (a formula) or with a
//!   control that ends at the right edge of the column (tools). A painted sign at the edge starts
//!   the row too, though it is not in the tree. On a page from `page.beside_from` on, the end part
//!   beside the text is a column of its own, with its own edge and width;
//! - outside: nothing leaves the page sideways, and nothing in a document leaves its column;
//! - overlap: two named or clickable parts do not cover each other where they are shown, except a
//!   link in its sentence, a clickable row over its own words, and the arrow that folds a row
//!   inside that row (told by its id, the row's with "fold", as `tree.rs` makes it). What a scroll
//!   area or another clip cuts off covers nothing: egui tells what is left of each part;
//! - name: what takes a click has a name;
//! - order: Tab never goes back up, or back left in the same row.
//!
//! Not checked, because the tree cannot tell it:
//! - type sizes, a word broken over two lines and the colours;
//! - a selectable text of egui takes clicks too, so anything with the role of a text is never
//!   counted as a target, also when a part gave that role to something that is meant to be clicked;
//! - whether everything clickable can be reached with the keyboard: egui lets the further rows of a
//!   wrapped link take only the pointer.
use super::*;
use eframe::egui::{
    accesskit::{Action, Role},
    pos2, Color32, Id, Key, Rect, Shape,
};
use egui_kittest::{kittest::NodeT, Harness};
use std::fmt;

#[cfg(test)]
mod tests;

/// How far a box may be off a named height, and two edges off each other, in points.
const ROUNDING: f32 = 0.5;
const EDGE: f32 = 1.0;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub(in crate::solution) enum Rule {
    Target,
    Height,
    Primary,
    Edge,
    Outside,
    Overlap,
    Name,
    Order,
}

impl Rule {
    pub fn words(self) -> &'static str {
        match self {
            Self::Target => "smaller than the least target",
            Self::Height => "not one of the heights of a control",
            Self::Primary => "more than one filled button",
            Self::Edge => "not on the left edge of the document",
            Self::Outside => "leaves the page or its column",
            Self::Overlap => "two parts cover each other",
            Self::Name => "takes a click and has no name",
            Self::Order => "the keyboard goes against the reading order",
        }
    }
}

#[derive(Clone, Debug)]
pub(in crate::solution) struct Violation {
    pub rule: Rule,
    /// The role and the name of the part.
    pub part: String,
    pub detail: String,
    pub rect: Rect,
    /// False when a clip cuts the whole part off: it is scrolled out of sight.
    pub shown: bool,
}

impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:?} ({}): {} {} at {:.0},{:.0}",
            self.rule,
            self.rule.words(),
            self.part,
            self.detail,
            self.rect.left(),
            self.rect.top()
        )
    }
}

/// One node of the accessibility tree.
#[derive(Clone, Debug)]
struct Part {
    id: String,
    /// The egui id of the widget.
    widget: Option<Id>,
    parent: Option<usize>,
    leaf: bool,
    role: Role,
    name: String,
    rect: Rect,
    /// What is left of `rect` after the clip it is drawn in.
    seen: Rect,
    clicks: bool,
}

impl Part {
    fn said(&self) -> String {
        let name: String = self.name.chars().take(60).collect();
        format!("{:?} {name:?}", self.role)
    }

    fn violation(&self, rule: Rule, detail: impl Into<String>) -> Violation {
        Violation {
            rule,
            part: self.said(),
            detail: detail.into(),
            rect: self.rect,
            shown: self.seen.is_positive(),
        }
    }

    /// Takes a click. A text takes one only so that it can be selected, and a window or a scroll
    /// area only to be moved.
    fn clickable(&self) -> bool {
        self.clicks
            && !matches!(
                self.role,
                Role::Label | Role::Window | Role::ScrollView | Role::ScrollBar
            )
    }

    /// Something a person sees or clicks, not a box around other things.
    fn content(&self) -> bool {
        self.leaf && self.rect.is_finite() && (self.clickable() || !self.name.is_empty())
    }
}

fn parts<S>(harness: &Harness<'_, S>) -> Vec<Part> {
    fn walk(
        node: egui_kittest::kittest::AccessKitNode<'_>,
        parent: Option<usize>,
        ctx: &eframe::egui::Context,
        out: &mut Vec<Part>,
    ) {
        if node.is_hidden() || node.role() == Role::TextRun {
            return;
        }
        let scale = ctx.pixels_per_point();
        let at = |x: f64, y: f64| pos2(x as f32 / scale, y as f32 / scale);
        let rect = node.bounding_box().map_or(Rect::NOTHING, |b| {
            Rect::from_min_max(at(b.x0, b.y0), at(b.x1, b.y1))
        });
        // The number of a node is the egui id of its widget.
        let id: Option<Id> = serde_json::from_value(node.locate().0 .0.into()).ok();
        let shown = id.and_then(|id| ctx.read_response(id));
        let mine = out.len();
        out.push(Part {
            id: format!("{:?}", node.id()),
            widget: id,
            parent,
            leaf: true,
            role: node.role(),
            name: node.label().or_else(|| node.value()).unwrap_or_default(),
            rect,
            seen: shown.map_or(rect, |response| response.interact_rect),
            clicks: node.data().supports_action(Action::Click),
        });
        if let Some(up) = parent {
            out[up].leaf = false;
        }
        for child in node.children() {
            walk(child, Some(mine), ctx, out);
        }
    }
    let mut out = Vec::new();
    walk(
        harness.root().accesskit_node(),
        None,
        &harness.ctx,
        &mut out,
    );
    out
}

/// The link stands in running text: a longer text holds its box and its words.
fn in_a_sentence(link: &Part, all: &[Part]) -> bool {
    link.role == Role::Link
        && all.iter().any(|text| {
            text.role == Role::Label
                && text.name.len() > link.name.len()
                && text.name.contains(&link.name)
                && text.rect.expand(2.0).contains_rect(link.rect)
        })
}

fn targets(all: &[Part], found: &mut Vec<Violation>) {
    let least = theme::with(|theme| theme.controls.target);
    for part in all.iter().filter(|p| p.clickable() && p.rect.is_finite()) {
        let size = part.rect.size();
        if (size.x < least - ROUNDING || size.y < least - ROUNDING) && !in_a_sentence(part, all) {
            found.push(part.violation(
                Rule::Target,
                format!("{:.0}x{:.0}, least {least:.0}", size.x, size.y),
            ));
        }
    }
}

fn heights(all: &[Part], controls: theme::Controls, page: Rect, found: &mut Vec<Violation>) {
    // The line is as high as the theme says; where that is under the least target, its items are
    // still as high as the target.
    let status_line = page.bottom() - (controls.status * scale()).max(controls.target) - ROUNDING;
    let named: Vec<f32> = [controls.compact, controls.control, controls.item]
        .into_iter()
        .filter(|height| *height > 0.0)
        .collect();
    let button =
        |part: &&Part| matches!(part.role, Role::Button | Role::ComboBox) && part.rect.is_finite();
    for part in all.iter().filter(button) {
        let height = part.rect.height();
        if part.rect.top() >= status_line || named.iter().any(|h| (height - h).abs() <= ROUNDING) {
            continue;
        }
        let row = controls.item > 0.0
            && height > controls.item
            && all.iter().filter(button).any(|other| {
                other.id != part.id
                    && (other.rect.left() - part.rect.left()).abs() <= EDGE
                    && (other.rect.right() - part.rect.right()).abs() <= EDGE
                    && !overlap(other.rect, part.rect)
            });
        if !row {
            found.push(part.violation(
                Rule::Height,
                format!("{height:.0} high, the theme has {named:?}"),
            ));
        }
    }
}

/// The rectangles painted in the accent colour.
fn accent_fills<S>(harness: &Harness<'_, S>) -> Vec<Rect> {
    fn walk(shape: &Shape, accent: Color32, out: &mut Vec<Rect>) {
        match shape {
            Shape::Vec(shapes) => shapes.iter().for_each(|s| walk(s, accent, out)),
            Shape::Rect(rect) if rect.fill == accent => out.push(rect.rect),
            _ => {}
        }
    }
    let accent = theme::ACCENT();
    let mut out = Vec::new();
    for clipped in &harness.output().shapes {
        walk(&clipped.shape, accent, &mut out);
    }
    out
}

/// Small painted things that are not words: the signs before a state. They have no node in the
/// tree, and a row that starts with one still starts at the edge.
fn marks<S>(harness: &Harness<'_, S>) -> Vec<Rect> {
    let most = theme::with(|theme| theme.controls.target);
    harness
        .output()
        .shapes
        .iter()
        .filter(|clipped| !matches!(clipped.shape, Shape::Text(_)))
        .map(|clipped| clipped.shape.visual_bounding_rect())
        .filter(|rect| rect.is_positive() && rect.width() <= most && rect.height() <= most)
        .collect()
}

fn primaries(all: &[Part], fills: &[Rect], found: &mut Vec<Violation>) {
    let filled: Vec<&Part> = all
        .iter()
        .filter(|part| part.role == Role::Button)
        .filter(|part| {
            fills.iter().any(|fill| {
                (fill.min - part.rect.min).length() <= 2.0
                    && (fill.max - part.rect.max).length() <= 2.0
            })
        })
        .collect();
    if filled.len() > 1 {
        let names: Vec<_> = filled.iter().map(|part| part.name.as_str()).collect();
        found.push(filled[1].violation(Rule::Primary, format!("filled: {names:?}")));
    }
}

fn ancestors(all: &[Part], from: usize) -> Vec<usize> {
    std::iter::successors(Some(from), |at| all[*at].parent).collect()
}

/// The box that is the document: the smallest one that holds all the headings. None with fewer
/// than two, when nothing says which box is the document.
fn sheet(all: &[Part]) -> Option<usize> {
    let headings: Vec<usize> = (0..all.len())
        .filter(|at| all[*at].role == Role::Heading)
        .collect();
    let [first, rest @ ..] = headings.as_slice() else {
        return None;
    };
    if rest.is_empty() {
        return None;
    }
    let others: Vec<Vec<usize>> = rest.iter().map(|at| ancestors(all, *at)).collect();
    ancestors(all, *first)
        .into_iter()
        .skip(1)
        .find(|up| others.iter().all(|chain| chain.contains(up)))
}

/// The two share more than a hairline.
fn overlap(a: Rect, b: Rect) -> bool {
    let both = a.intersect(b);
    both.width() > EDGE && both.height() > EDGE
}

/// A column of the document: where its parts start and how far they may reach.
#[derive(Clone, Copy)]
struct Zone {
    left: f32,
    right: f32,
}

/// The column of the text and, on a page from `page.beside_from` on, the column of the end part
/// beside it, as `document.rs` places them. Boxes around parts have no rectangle in the tree, so
/// everything is measured from `left`, the edge of the title, with the theme's measures.
fn zones(left: f32, page: Rect) -> (Zone, Option<Zone>) {
    let of = theme::with(|theme| theme.page);
    let px = |points: f32| points * scale();
    let content = page.width() - 2.0 * px(of.margin);
    let room = content - px(of.beside_gap) - px(of.beside);
    let wide = page.width() >= px(of.beside_from) && room > 0.0;
    let text = px(of.column).min(if wide { room } else { content });
    let main = Zone {
        left,
        right: (left + text).min(page.right() - px(of.margin)),
    };
    let beside = wide.then(|| {
        let line = main.right + px(of.beside_gap);
        Zone {
            // A thin line, then the room of `Aside.css` before the words.
            left: line + px(theme::space::XL()) + 1.0,
            right: line + px(of.beside),
        }
    });
    (main, beside)
}

/// The left edge of the column is that of the topmost heading, the title.
fn column_edges(all: &[Part], marks: &[Rect], page: Rect, found: &mut Vec<Violation>) {
    let Some(sheet) = sheet(all) else {
        return;
    };
    let inside: Vec<&Part> = (0..all.len())
        .filter(|at| ancestors(all, *at).contains(&sheet))
        .map(|at| &all[at])
        .filter(|part| part.content())
        .collect();
    let title = inside
        .iter()
        .filter(|part| part.role == Role::Heading)
        .min_by(|a, b| a.rect.top().total_cmp(&b.rect.top()));
    let Some(left) = title.map(|title| title.rect.left()) else {
        return;
    };
    let (main, beside) = zones(left, page);
    let in_beside = |part: &&Part| {
        beside.is_some_and(|zone| part.rect.left() >= zone.left - theme::space::XL() * scale())
    };
    let (end, text): (Vec<&Part>, Vec<&Part>) = inside.into_iter().partition(in_beside);
    edges(&text, main, marks, found);
    if let Some(beside) = beside {
        edges(&end, beside, marks, found);
    }
}

fn edges(parts: &[&Part], zone: Zone, marks: &[Rect], found: &mut Vec<Violation>) {
    let Zone { left, right } = zone;
    let sign = theme::with(|theme| theme.page.sign) * scale();
    for part in parts {
        let over = part.rect.right() - right;
        if over > EDGE {
            found.push(part.violation(Rule::Outside, format!("{over:.0} past the column")));
        }
        let first = !parts.iter().any(|other| {
            other.rect.left() < part.rect.left() - ROUNDING
                && other.rect.top() < part.rect.bottom() - EDGE
                && part.rect.top() < other.rect.bottom() - EDGE
        });
        let off = part.rect.left() - left;
        let centred = (part.rect.center().x - (left + right) / 2.0).abs() <= EDGE + ROUNDING;
        let tools = part.clickable() && (part.rect.right() - right).abs() <= EDGE;
        let marked = marks.iter().any(|mark| {
            mark.left() >= left - EDGE
                && mark.left() <= left + sign
                && mark.right() <= part.rect.left() + EDGE
                && mark.top() < part.rect.bottom()
                && part.rect.top() < mark.bottom()
        });
        if first && off.abs() > EDGE && !centred && !tools && !marked {
            let detail = format!("starts a row {off:+.0} from the column");
            found.push(part.violation(Rule::Edge, detail));
        }
    }
}

fn outside(all: &[Part], page: Rect, found: &mut Vec<Violation>) {
    for part in all.iter().filter(|part| part.content()) {
        let left = page.left() - part.rect.left();
        let right = part.rect.right() - page.right();
        if left > EDGE || right > EDGE {
            found.push(part.violation(
                Rule::Outside,
                format!("{:.0} past the side of the page", left.max(right)),
            ));
        }
    }
}

fn overlaps(all: &[Part], found: &mut Vec<Violation>) {
    let content: Vec<&Part> = all.iter().filter(|part| part.content()).collect();
    for (at, a) in content.iter().enumerate() {
        for b in &content[at + 1..] {
            if !overlap(a.seen, b.seen) {
                continue;
            }
            let row_over_words = |row: &Part, words: &Part| {
                row.clickable()
                    && !words.clickable()
                    && row.rect.expand(EDGE).contains_rect(words.rect)
            };
            let folds = |arrow: &Part, row: &Part| {
                row.clickable()
                    && arrow.widget.is_some()
                    && arrow.widget == row.widget.map(|row| row.with("fold"))
                    && row.rect.expand(EDGE).contains_rect(arrow.rect)
            };
            if folds(a, b)
                || folds(b, a)
                || row_over_words(a, b)
                || row_over_words(b, a)
                || in_a_sentence(a, all)
                || in_a_sentence(b, all)
            {
                continue;
            }
            found.push(b.violation(Rule::Overlap, format!("covers {}", a.said())));
        }
    }
}

fn names(all: &[Part], found: &mut Vec<Violation>) {
    for part in all.iter().filter(|part| part.clickable()) {
        if part.name.trim().is_empty() {
            let size = part.rect.size();
            found.push(part.violation(Rule::Name, format!("{:.0}x{:.0}", size.x, size.y)));
        }
    }
}

/// What the drawn frame breaks. `page` is the room the parts may use.
pub(in crate::solution) fn check<S>(harness: &Harness<'_, S>, page: Rect) -> Vec<Violation> {
    let all = parts(harness);
    let mut found = Vec::new();
    targets(&all, &mut found);
    heights(&all, theme::with(|theme| theme.controls), page, &mut found);
    primaries(&all, &accent_fills(harness), &mut found);
    column_edges(&all, &marks(harness), page, &mut found);
    outside(&all, page, &mut found);
    overlaps(&all, &mut found);
    names(&all, &mut found);
    found.sort_by(|a, b| {
        (a.rule, a.rect.top(), a.rect.left())
            .partial_cmp(&(b.rule, b.rect.top(), b.rect.left()))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    found
}

/// Presses Tab through the window, from nothing focused until the first part comes again, and says
/// where the focus went against the reading order. The places are those before the first press, so
/// that scrolling to the focus does not count.
pub(in crate::solution) fn keyboard<S>(harness: &mut Harness<'_, S>) -> Vec<Violation> {
    let before = parts(harness);
    let mut seen: Vec<String> = Vec::new();
    let mut found = Vec::new();
    let mut last: Option<Part> = None;
    for _ in 0..before.len() + 1 {
        harness.key_press(Key::Tab);
        harness.run_steps(3);
        let focused = harness
            .root()
            .children_recursive()
            .find(|node| node.accesskit_node().is_focused())
            .map(|node| format!("{:?}", node.accesskit_node().id()));
        let Some(id) = focused else {
            continue;
        };
        if seen.contains(&id) {
            break;
        }
        seen.push(id.clone());
        let Some(part) = before.iter().find(|part| part.id == id) else {
            last = None;
            continue;
        };
        if let Some(last) = &last {
            let (a, b) = (last.rect, part.rect);
            let up = b.bottom() <= a.top() + ROUNDING
                && b.left() < a.right() - EDGE
                && a.left() < b.right() - EDGE;
            let back = b.right() <= a.left() + ROUNDING
                && b.top() < a.bottom() - EDGE
                && a.top() < b.bottom() - EDGE;
            if up || back {
                let way = if up { "up" } else { "left" };
                found.push(part.violation(Rule::Order, format!("{way} from {}", last.said())));
            }
        }
        last = Some(part.clone());
    }
    found
}
