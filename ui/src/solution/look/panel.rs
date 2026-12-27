//! The head of the bottom panel and its tabs (`Panel.css`, `PanelTab.css`).
use super::{
    common::{at_end, badge, badge_width, counted, fit, one_line, put, BADGE},
    *,
};
use eframe::egui::{pos2, vec2, Rect};

#[cfg(test)]
mod tests;

/// The height of a row of tabs.
fn row() -> f32 {
    theme::with(|t| t.controls.panel_tab)
}
const PAD_LEFT: f32 = 14.0;
const PAD_RIGHT: f32 = 8.0;
const GAP: f32 = 2.0;
const TAB_PAD: f32 = 9.0;
const TAB_GAP: f32 = 6.0;
const TAB_MAX: f32 = 240.0;
/// Below this a tab is no longer cut: the tabs take another row instead.
const TAB_LEAST: f32 = 64.0;
const NAME: f32 = 11.0;
const TRACKING: f32 = 0.5;
const COUNT: f32 = 10.5;
const COUNT_PAD: f32 = 5.0;
const LINE_ON: f32 = 2.0;
/// The room kept for the tools before they were measured once.
const TOOLS: f32 = 60.0;

#[derive(Clone, Copy)]
pub(in crate::solution) struct Tab<'a> {
    pub label: &'a str,
    /// What the tab is called.
    pub name: &'a str,
    pub hint: &'a str,
    pub count: Option<&'a str>,
    /// Tints the number; `Ink::Muted` leaves it plain.
    pub ink: Ink,
    pub active: bool,
}

/// The tabs, then the tools at the right end of the first row. Returns the tab that was clicked.
pub(in crate::solution) fn head<R>(
    ui: &mut Ui,
    tabs: &[Tab<'_>],
    tools: impl FnOnce(&mut Ui) -> R,
) -> (Option<usize>, R) {
    let width = ui.available_width();
    let known = ui.data(|data| data.get_temp::<f32>(ui.scope_id().with("panel-tools")));
    let room = (width - PAD_LEFT - PAD_RIGHT - known.unwrap_or(TOOLS) - GAP).max(TAB_LEAST);
    let naturals: Vec<f32> = tabs.iter().map(|tab| natural(ui, tab).min(room)).collect();
    let widths = fit(&naturals, GAP, room, TAB_LEAST);
    let one_row = widths.iter().sum::<f32>() + GAP * tabs.len().saturating_sub(1) as f32;
    let widths = if one_row > room + 0.5 {
        naturals
    } else {
        widths
    };
    let row_height = row();
    let mut places = Vec::with_capacity(widths.len());
    let (mut x, mut row) = (0.0, 0);
    for tab_width in &widths {
        if x > 0.0 && x + tab_width > room + 0.5 {
            (x, row) = (0.0, row + 1);
        }
        places.push((x, row as f32 * row_height));
        x += tab_width + GAP;
    }
    let height = row_height * (row + 1) as f32;
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    line_below(ui, rect);
    let mut clicked = None;
    for (index, ((tab, (x, y)), tab_width)) in tabs.iter().zip(places).zip(widths).enumerate() {
        let at = Rect::from_min_size(
            pos2(rect.left() + PAD_LEFT + x, rect.top() + y),
            vec2(tab_width, row_height),
        );
        if show_tab(ui, at, index, tab).clicked() {
            clicked = Some(index);
        }
    }
    let first = Rect::from_min_max(
        pos2(rect.left() + PAD_LEFT, rect.top()),
        pos2(rect.right() - PAD_RIGHT, rect.top() + row_height),
    );
    let (_, out) = at_end(ui, first, "panel-tools", |ui| {
        ui.spacing_mut().item_spacing.x = GAP;
        dense(ui, tools)
    });
    (clicked, out)
}

fn count_width(ui: &Ui, tab: &Tab<'_>) -> f32 {
    counted(tab.count).map_or(0.0, |count| badge_width(ui, count, COUNT, COUNT_PAD))
}

fn natural(ui: &Ui, tab: &Tab<'_>) -> f32 {
    let name = one_line(
        ui,
        &tab.label.to_uppercase(),
        font(NAME, true),
        theme::TEXT(),
        TRACKING,
        f32::INFINITY,
    );
    let count = count_width(ui, tab);
    let count = if count > 0.0 { TAB_GAP + count } else { 0.0 };
    (2.0 * TAB_PAD + name.size().x.ceil() + count).min(TAB_MAX)
}

fn show_tab(ui: &mut Ui, rect: Rect, index: usize, tab: &Tab<'_>) -> Response {
    let id = ui.scope_id().with(("panel-tab", index, tab.name));
    let response = crate::widgets::reveal_focus(ui.interact(rect, id, Sense::click()));
    let ink = if tab.active || response.hovered() {
        theme::TEXT()
    } else {
        theme::TEXT_3()
    };
    if tab.active {
        let line = Rect::from_min_max(pos2(rect.left(), rect.bottom() - LINE_ON), rect.max);
        ui.painter().rect_filled(line, 0.0, theme::ACCENT_TEXT());
    }
    let count_width = count_width(ui, tab);
    let after = if count_width > 0.0 {
        TAB_GAP + count_width
    } else {
        0.0
    };
    let name = one_line(
        ui,
        &tab.label.to_uppercase(),
        font(NAME, true),
        ink,
        TRACKING,
        rect.width() - 2.0 * TAB_PAD - after,
    );
    let cut = name.elided;
    let end = rect.left() + TAB_PAD + name.size().x;
    put(ui, rect.left() + TAB_PAD, rect.center().y, name);
    if let Some(count) = counted(tab.count) {
        let at = Rect::from_min_size(
            pos2(end + TAB_GAP, rect.center().y - BADGE / 2.0),
            vec2(count_width, BADGE),
        );
        let (ground, ink) = match tab.ink {
            Ink::Muted => (theme::LINE_STRONG(), theme::TEXT()),
            tone => (mix(tone.color(), theme::PANEL(), 0.22), tone.color()),
        };
        badge(ui, at, count, COUNT, ground, ink);
    }
    ring(ui, &response, 0);
    let enabled = ui.is_enabled();
    response
        .widget_info(|| WidgetInfo::selected(egui::Role::Button, enabled, tab.active, tab.name));
    if !tab.hint.is_empty() {
        ui.ctx()
            .accesskit_node_builder(response.id, |node| node.set_description(tab.hint));
        match cut {
            true => response.on_hover_text(format!("{} · {}", tab.label, tab.hint)),
            false => response.on_hover_text(tab.hint),
        }
    } else if cut {
        response.on_hover_text(tab.label)
    } else {
        response
    }
}
