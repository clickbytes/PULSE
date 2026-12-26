//! The relations graph, a page in the middle: the canvas of the old Relations tab, with the head,
//! the controls, the states and the legend in the look of this window.
use super::{records::kind_ink, Cx};
use crate::{
    graph::{self, Words},
    icons::Icon,
    solution::{
        look::{self, ButtonStyle, Ink},
        widgets::Lang,
    },
    Model, PanelAction,
};
use eframe::egui::{self, Color32, Response, Ui};
use pulse::view::{GraphView, Presence, RevSpec};

/// The room kept for the legend until it was measured: one line of it.
const LEGEND: f32 = 36.0;

#[derive(Default)]
pub(super) struct State {
    /// The zoom of the last drawing, from which the buttons in the head step.
    zoom: f32,
    /// The height of the legend as last drawn: it wraps on a narrow page.
    legend: f32,
}

pub(super) fn show(ui: &mut Ui, state: &mut State, cx: &mut Cx<'_>) {
    ui.spacing_mut().item_spacing = ui.ctx().global_style().spacing.item_spacing;
    let l = cx.l;
    let m: &Model = cx.m;
    back(ui, l, m, cx.acts);
    let Some(id) = m.graph_id() else {
        look::empty(
            ui,
            l.t(
                "Select a record to see what it rests on and what rests on it.",
                "Zaznacz rekord, aby zobaczyć, na czym się opiera i co opiera się na nim.",
            ),
        );
        return;
    };
    // Only an answer for this record at this revision: never another revision's links.
    let here = |k: &(RevSpec, String)| k.1 == id && k.0 == m.ui.revision;
    let g = match m.graph.as_ref() {
        Some((k, Ok(g))) if here(k) => g,
        Some((k, Err(e))) if here(k) => {
            look::notice(
                ui,
                Ink::Rose,
                "",
                &format!("{} {e}", l.t("Error:", "Błąd:")),
            );
            return;
        }
        _ => {
            why(ui, l, m, id);
            return;
        }
    };
    head(ui, l, m, g, state.zoom, cx.acts);
    let words = Words {
        names: l.t("names:", "wskazuje:"),
        absent: l.t("no record at this revision", "brak rekordu w tej wersji"),
        color: node_color,
        kind: &|kind| super::tabs::kind_name(l, kind),
    };
    let (_, zoom) = graph::canvas(ui, m, g, &words, state.legend.max(LEGEND), cx.out, cx.acts);
    state.zoom = zoom;
    let height = legend(ui, l, g);
    if height != state.legend {
        state.legend = height;
        ui.ctx().request_repaint();
    }
}

fn node_color(kind: &str) -> Color32 {
    kind_ink(kind).color()
}

/// The way back to the document the graph was opened from.
fn back(ui: &mut Ui, l: Lang, m: &Model, acts: &mut Vec<PanelAction>) {
    let Some(id) = &m.graph_return else {
        return;
    };
    ui.horizontal(|ui| {
        let words = l.t("Back to document", "Wróć do dokumentu");
        if look::button_with_icon(ui, Icon::Back, words, ButtonStyle::Soft).clicked() {
            acts.push(PanelAction::FocusRecord(id.clone()));
        }
        ui.weak(id.as_str());
    });
}

/// The graph is asked only once the record was found: say why there is nothing, rather than
/// "loading" for ever.
fn why(ui: &mut Ui, l: Lang, m: &Model, id: &str) {
    match m.graph_inspector() {
        _ if !m.worker_running() => {
            let words = l.t(
                "the view worker stopped; restart the window",
                "proces widoku się zatrzymał; uruchom okno ponownie",
            );
            look::notice(ui, Ink::Rose, "", words);
        }
        Some(Ok(i)) if i.presence != Presence::Present => {
            let rev = m.revision_label();
            let words = if l.0 {
                format!("{id} nie jest rekordem w wersji {rev}: nie ma czego rysować")
            } else {
                format!("{id} is not a record at {rev}: nothing to draw")
            };
            look::notice(ui, Ink::Amber, "", &words);
        }
        Some(Err(e)) => {
            look::notice(
                ui,
                Ink::Rose,
                "",
                &format!("{} {e}", l.t("Error:", "Błąd:")),
            );
        }
        _ => {
            let words = l.t("loading relations of", "wczytywanie powiązań rekordu");
            look::empty(ui, &format!("{words} {id}\u{2026}"));
        }
    }
}

/// The title, the depth, the counts and the zoom.
fn head(ui: &mut Ui, l: Lang, m: &Model, g: &GraphView, zoom: f32, acts: &mut Vec<PanelAction>) {
    let title = format!("{} {}", l.t("Relations of", "Powiązania rekordu"), g.center);
    look::page_title(ui, "", &title, |_| {});
    let mut depth = None;
    let mut step = None;
    look::row::strip_with_end(
        ui,
        |ui| {
            let hops = [l.t("1 hop", "1 poziom"), l.t("2 hops", "2 poziomy")];
            depth = look::segmented(ui, &hops, m.graph_hops.saturating_sub(1));
            ui.weak(counts(l, g));
            look::button(ui, "?", ButtonStyle::Plain).on_hover_text(l.t(
                "left: what it names, and onward · right: what names it, and onward · click a record to select it",
                "po lewej: to, co wskazuje, i dalej · po prawej: to, co wskazuje na niego, i dalej · kliknięcie rekordu go zaznacza",
            ));
        },
        // Laid from the right edge: the last one stands leftmost.
        |ui| {
            let near = |by: f32| Some((zoom * by).clamp(graph::ZOOM_MIN, graph::ZOOM_MAX));
            if tool(ui, "+", l.t("Zoom in", "Przybliż")).clicked() {
                step = Some(near(1.25));
            }
            let fit = l.t("Fit", "Dopasuj");
            if tool(ui, fit, fit).clicked() {
                step = Some(None);
            }
            if tool(ui, "\u{2212}", l.t("Zoom out", "Oddal")).clicked() {
                step = Some(near(0.8));
            }
        },
    );
    if let Some(picked) = depth {
        acts.push(PanelAction::SetHops(picked + 1));
    }
    if let Some(zoom) = step {
        acts.push(PanelAction::SetZoom(zoom));
    }
    ui.add_space(6.0);
}

/// A zoom button, called by what it does rather than by its sign.
fn tool(ui: &mut Ui, sign: &str, name: &str) -> Response {
    let response = look::button(ui, sign, ButtonStyle::Outline);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
    response
}

fn counts(l: Lang, g: &GraphView) -> String {
    if !l.0 {
        return graph::header_counts(g);
    }
    let mut words = format!(
        "· rekordy: {} · powiązania: {} · poziomy: {}",
        g.records,
        g.edges.len(),
        g.hops
    );
    if g.truncated {
        words.push_str(&format!(", pokazano najbliższe: {}", g.limit));
    }
    words
}

/// The kinds in view; returns the height taken.
fn legend(ui: &mut Ui, l: Lang, g: &GraphView) -> f32 {
    let mut kinds: Vec<&str> = g.nodes.iter().map(|n| n.kind.as_str()).collect();
    kinds.sort_unstable();
    kinds.dedup();
    let names: Vec<(Ink, String)> = kinds
        .iter()
        .map(|kind| (kind_ink(kind), super::tabs::kind_name(l, kind)))
        .collect();
    let items: Vec<(Ink, &str)> = names
        .iter()
        .map(|(ink, name)| (*ink, name.as_str()))
        .collect();
    look::legend::dots(ui, &items).rect.height()
}
