//! The head of the bottom panel and its tabs (`Panel.css`, `PanelTab.css`).
use super::{
    common::{badge, badge_width, counted, fit, one_line, put, BADGE},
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
/// The least room at the sides of a name, where the names would not fit otherwise.
const TAB_PAD_LEAST: f32 = 3.0;
const TAB_GAP: f32 = 6.0;
const TAB_MAX: f32 = 240.0;
/// Below this a tab is no longer cut: the tabs take another row instead.
const TAB_LEAST: f32 = 64.0;
const NAME: f32 = 11.0;
const TRACKING: f32 = 0.5;
const COUNT: f32 = 10.5;
const COUNT_PAD: f32 = 5.0;
const LINE_ON: f32 = 2.0;
/// Over and under a switch that stands on a line of its own.
const SWITCH_PAD: f32 = 4.0;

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

/// Where the tabs stand and what stays beside them.
struct Plan {
    /// The room of the tabs on their row.
    room: f32,
    widths: Vec<f32>,
    /// The room at the sides of each name.
    pad: f32,
    /// The switch leaves the first row for a line of its own under the tabs.
    switch_below: bool,
}

/// `whole` is the width of each tab with no room at its sides; `beside` the room of the tabs
/// with the switch on their row, `alone` without it. In this order: the names get less room at
/// their sides, then the switch goes under the tabs, and only then names are cut, the chosen one
/// last.
fn plan(whole: &[f32], active: Option<usize>, beside: f32, alone: f32, switch: bool) -> Plan {
    let count = whole.len() as f32;
    let gaps = GAP * (count - 1.0).max(0.0);
    let all: f32 = whole.iter().sum();
    let padded = |pad: f32| -> Vec<f32> {
        let tabs = whole.iter();
        tabs.map(|tab| (tab + 2.0 * pad).min(TAB_MAX)).collect()
    };
    let fitting = |room: f32| -> Option<f32> {
        let pad = ((room - gaps - all) / (2.0 * count.max(1.0))).floor();
        let pad = pad.min(TAB_PAD);
        (pad >= TAB_PAD_LEAST).then_some(pad)
    };
    let rooms = [(beside, false), (alone, true)];
    for (room, switch_below) in rooms.into_iter().take(if switch { 2 } else { 1 }) {
        if let Some(pad) = fitting(room) {
            return Plan {
                room,
                widths: padded(pad),
                pad,
                switch_below,
            };
        }
    }
    let room = if switch { alone } else { beside };
    let pad = TAB_PAD_LEAST;
    let naturals: Vec<f32> = padded(pad).iter().map(|tab| tab.min(room)).collect();
    // The chosen tab keeps its width while the others can still give way.
    let kept = active.filter(|at| {
        let tabs = naturals.iter().enumerate();
        let others: f32 = tabs
            .filter(|(other, _)| other != at)
            .map(|(_, tab)| tab.min(TAB_LEAST))
            .sum();
        naturals[*at] + gaps + others <= room
    });
    let cut: Vec<f32> = (naturals.iter().enumerate())
        .filter(|(at, _)| Some(*at) != kept)
        .map(|(_, tab)| *tab)
        .collect();
    let left = room - kept.map_or(0.0, |at| naturals[at] + GAP);
    let mut widths = fit(&cut, GAP, left, TAB_LEAST);
    if let Some(at) = kept {
        widths.insert(at, naturals[at]);
    }
    // What cannot be cut enough stands whole on further rows.
    let one_row = widths.iter().sum::<f32>() + gaps <= room + 0.5;
    Plan {
        room,
        widths: if one_row { widths } else { naturals },
        pad,
        switch_below: switch,
    }
}

/// The size `add` takes in the head, found without showing it, so that the first frame is
/// already right.
fn measured(ui: &mut Ui, key: &str, add: impl FnOnce(&mut Ui)) -> egui::Vec2 {
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(("panel-measure", key))
            .max_rect(Rect::from_min_size(
                ui.cursor().min,
                vec2(ui.available_width(), row()),
            ))
            .layout(egui::Layout::left_to_right(egui::Align::Center))
            .sizing_pass()
            .invisible(),
    );
    child.spacing_mut().item_spacing.x = GAP;
    dense(&mut child, add);
    child.min_size()
}

/// A part of the head from `left`, its height the height of `rect`.
fn part<R>(ui: &mut Ui, rect: Rect, key: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            // the ids must not move when the parts before these come and go
            .scope_id(ui.scope_id().with(key))
            .max_rect(rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    child.spacing_mut().item_spacing.x = GAP;
    dense(&mut child, add)
}

/// The tabs, then `switch` and `tools` at the right end of the first row; where the tabs do not
/// fit beside the switch, it may stand under them. Returns the tab that was clicked.
pub(in crate::solution) fn head<R>(
    ui: &mut Ui,
    tabs: &[Tab<'_>],
    mut switch: impl FnMut(&mut Ui),
    mut tools: impl FnMut(&mut Ui) -> R,
) -> (Option<usize>, R) {
    let width = ui.available_width();
    let tools_width = measured(ui, "tools", |ui| {
        tools(ui);
    })
    .x;
    let with_switch = measured(ui, "both", |ui| {
        switch(ui);
        tools(ui);
    })
    .x;
    let switch_size = measured(ui, "switch", &mut switch);
    let room = |end: f32| (width - PAD_LEFT - PAD_RIGHT - end - GAP).max(TAB_LEAST);
    let whole: Vec<f32> = tabs.iter().map(|tab| natural(ui, tab)).collect();
    let active = tabs.iter().position(|tab| tab.active);
    let plan = plan(
        &whole,
        active,
        room(with_switch),
        room(tools_width),
        switch_size.x > 0.0,
    );
    let row_height = row();
    let mut places = Vec::with_capacity(plan.widths.len());
    let (mut x, mut row) = (0.0, 0);
    for tab_width in &plan.widths {
        if x > 0.0 && x + tab_width > plan.room + 0.5 {
            (x, row) = (0.0, row + 1);
        }
        places.push((x, row as f32 * row_height));
        x += tab_width + GAP;
    }
    let tabs_height = row_height * (row + 1) as f32;
    let under = match plan.switch_below {
        true => switch_size.y + 2.0 * SWITCH_PAD,
        false => 0.0,
    };
    let (rect, _) = ui.allocate_exact_size(vec2(width, tabs_height + under), Sense::hover());
    line_below(ui, rect);
    let mut clicked = None;
    let drawn = tabs.iter().zip(places).zip(&plan.widths);
    for (index, ((tab, (x, y)), tab_width)) in drawn.enumerate() {
        let at = Rect::from_min_size(
            pos2(rect.left() + PAD_LEFT + x, rect.top() + y),
            vec2(*tab_width, row_height),
        );
        if show_tab(ui, at, index, tab, plan.pad).clicked() {
            clicked = Some(index);
        }
    }
    if plan.switch_below {
        let line = Rect::from_min_size(
            pos2(
                rect.left() + PAD_LEFT,
                rect.top() + tabs_height + SWITCH_PAD,
            ),
            vec2(width - PAD_LEFT - PAD_RIGHT, switch_size.y),
        );
        part(ui, line, "panel-switch", &mut switch);
    }
    let end = match plan.switch_below {
        true => tools_width,
        false => with_switch,
    };
    let right = rect.right() - PAD_RIGHT;
    let first = Rect::from_min_max(
        pos2((right - end).max(rect.left() + PAD_LEFT), rect.top()),
        pos2(right, rect.top() + row_height),
    );
    let out = part(ui, first, "panel-tools", |ui| {
        if !plan.switch_below {
            switch(ui);
        }
        tools(ui)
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
    name.size().x.ceil() + count
}

fn show_tab(ui: &mut Ui, rect: Rect, index: usize, tab: &Tab<'_>, pad: f32) -> Response {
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
        rect.width() - 2.0 * pad - after,
    );
    let cut = name.elided;
    let end = rect.left() + pad + name.size().x;
    put(ui, rect.left() + pad, rect.center().y, name);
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
