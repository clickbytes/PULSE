//! One open page in the strip of tabs (`EditorTab.css`).
use super::{
    button::{click_area, ring_on},
    common::one_line,
    *,
};
use crate::icons::{self, Icon};
use eframe::egui::{pos2, vec2, Id, Pos2, Rect};

#[cfg(test)]
mod tests;

/// The height of a tab, and so of the strip.
pub(in crate::solution) fn height() -> f32 {
    theme::with(|t| t.controls.editor_tab)
}

const PAD_LEFT: f32 = 12.0;
const PAD_RIGHT: f32 = 6.0;
const GAP: f32 = 6.0;
const ICON: f32 = 15.0;
const CLOSE: f32 = 20.0;
const CLOSE_HEIGHT: f32 = 18.0;
const CROSS: f32 = 13.0;
const TEXT: f32 = 13.0;
const MARK: f32 = 2.0;
/// A longer title is cut, so that one tab never takes the whole strip.
const WIDEST: f32 = 260.0;

#[derive(Clone, Copy)]
pub(in crate::solution) struct Tab<'a> {
    pub icon: Icon,
    pub ink: Ink,
    pub label: &'a str,
    /// What the tab is called for a reader of the screen.
    pub name: &'a str,
    pub on: bool,
    /// False in the group that does not have the keyboard.
    pub focused_group: bool,
    /// A tab that cannot be chosen only says what is shown under it.
    pub choose: bool,
    /// What the close button is called; None draws no button.
    pub close: Option<&'a str>,
}

pub(in crate::solution) struct Shown {
    pub response: Response,
    pub close: Option<Response>,
}

/// Whether the strip that scrolls shows `rect` only in part. What is shown in part is not drawn:
/// the mark at the edge says that there is more. Something wider than the strip is drawn anyway.
pub(in crate::solution) fn shown_in_part(ui: &Ui, rect: Rect) -> bool {
    let strip = ui.clip_rect();
    let cut = rect.left() < strip.left() - 0.5 || rect.right() > strip.right() + 0.5;
    cut && rect.width() <= strip.width()
}

pub(in crate::solution) fn show(ui: &mut Ui, id: Id, tab: &Tab<'_>) -> Shown {
    let words = one_line(
        ui,
        tab.label,
        font(TEXT, false),
        Color32::PLACEHOLDER,
        0.0,
        WIDEST,
    );
    let cut = words.elided;
    let tail = tab.close.map_or(0.0, |_| GAP + CLOSE);
    let width = PAD_LEFT + ICON + GAP + words.size().x + tail + PAD_RIGHT + 1.0;
    let (_, rect) = ui.allocate_space(vec2(width, height()));
    let sense = if tab.choose {
        Sense::click()
    } else {
        Sense::hover()
    };
    let response = crate::widgets::reveal_focus(ui.interact(rect, id, sense));
    // Out of the strip it still takes its room, its clicks and the keyboard.
    let whole = ui.painter().clone();
    let hidden = shown_in_part(ui, rect);
    if hidden {
        ui.set_clip_rect(Rect::NOTHING);
    }
    // The pointer over the close button still counts as over the tab.
    let over = ui.rect_contains_pointer(rect);
    let ground = if tab.on {
        Some(theme::PANEL())
    } else {
        (over && tab.choose).then(theme::HOVER)
    };
    if let Some(ground) = ground {
        ui.painter().rect_filled(rect, 0.0, ground);
    }
    let ink = match (tab.on, tab.focused_group) {
        (true, true) => theme::TEXT(),
        (true, false) => theme::TEXT_2(),
        (false, _) if over => theme::TEXT_2(),
        (false, _) => theme::TEXT_3(),
    };
    if tab.on {
        let mark = if tab.focused_group {
            theme::ACCENT_TEXT()
        } else {
            theme::TEXT_DISABLED()
        };
        ui.painter().rect_filled(
            Rect::from_min_size(rect.min, vec2(rect.width() - 1.0, MARK)),
            0.0,
            mark,
        );
    }
    ui.painter().vline(
        rect.right() - 0.5,
        rect.y_range(),
        Stroke::new(1.0, theme::LINE()),
    );
    let middle = rect.center().y;
    let icon = Rect::from_min_size(
        pos2(rect.left() + PAD_LEFT, middle - ICON / 2.0),
        vec2(ICON, ICON),
    );
    icons::paint(ui, tab.icon, icon, tab.ink.color());
    let at = pos2(icon.right() + GAP, middle - words.size().y / 2.0);
    ui.painter().galley(at, words, ink);
    ring(ui, &response, 0);
    let enabled = ui.is_enabled();
    response.widget_info(|| {
        if tab.choose {
            WidgetInfo::selected(egui::Role::Button, enabled, tab.on, tab.name)
        } else {
            WidgetInfo::labeled(egui::Role::Label, enabled, tab.name)
        }
    });
    let response = if cut {
        response.on_hover_text(tab.label)
    } else {
        response
    };
    let close = tab.close.map(|name| {
        let at = Rect::from_center_size(
            pos2(rect.right() - 1.0 - PAD_RIGHT - CLOSE / 2.0, middle),
            vec2(CLOSE, CLOSE_HEIGHT),
        );
        // The cross is drawn smaller than the least target; the click area stays in the tab.
        let room = vec2(GAP.min(PAD_RIGHT), (rect.height() - CLOSE_HEIGHT) / 2.0);
        let area = click_area(at, room);
        let button =
            crate::widgets::reveal_focus(ui.interact(area, id.with("close"), Sense::click()));
        let lit = button.hovered();
        if lit {
            ui.painter()
                .rect_filled(at, CornerRadius::same(4), theme::LINE());
        }
        if over || tab.on || button.has_focus() {
            let color = if lit { theme::TEXT() } else { theme::TEXT_2() };
            cross(ui, at.center(), CROSS, color);
        }
        ring_on(ui, &button, at, 4);
        button.widget_info(|| WidgetInfo::labeled(egui::Role::Button, enabled, name));
        button.on_hover_text(name)
    });
    if hidden {
        ui.set_clip_rect(whole.clip_rect());
    }
    Shown { response, close }
}

/// The close mark of the mockup (`icons.x`), drawn until the set has it.
pub(super) fn cross(ui: &Ui, center: Pos2, size: f32, color: Color32) {
    let reach = size * 7.0 / 24.0;
    let stroke = Stroke::new(1.5, color);
    for side in [1.0, -1.0] {
        ui.painter().line_segment(
            [
                center + vec2(-reach, -reach * side),
                center + vec2(reach, reach * side),
            ],
            stroke,
        );
    }
}
