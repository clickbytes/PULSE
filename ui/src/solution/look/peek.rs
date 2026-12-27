//! A quick look at another thing without leaving the page (`Peek.css`).
use super::{common::one_line, editor_tab::cross, row_parts::say, *};
use eframe::egui::{pos2, vec2, Margin, Rect};

#[cfg(test)]
mod tests;

const OUTER: Margin = Margin {
    left: 14,
    right: 14,
    top: 8,
    bottom: 8,
};
const BODY: Margin = Margin {
    left: 12,
    right: 12,
    top: 4,
    bottom: 10,
};
pub(in crate::solution) const HEAD: f32 = 29.0;
const HEAD_PAD_LEFT: f32 = 12.0;
const HEAD_PAD_RIGHT: f32 = 6.0;
const CLOSE: f32 = 18.0;
const CROSS: f32 = 12.0;
const TEXT: f32 = 12.0;
const TOP: f32 = 2.0;
const RADIUS: u8 = 3;

pub(in crate::solution) struct Head<'a> {
    /// The words on the head.
    pub title: &'a str,
    /// What the box is called.
    pub name: &'a str,
    /// What the close button is called.
    pub close: &'a str,
    pub ink: Ink,
}

/// Returns whether the close button was pressed, and what `body` returned.
pub(in crate::solution) fn show<R>(
    ui: &mut Ui,
    head: &Head<'_>,
    body: impl FnOnce(&mut Ui) -> R,
) -> (bool, R) {
    let shadow = ui.style().visuals.popup_shadow;
    let framed = egui::Frame::NONE
        .fill(theme::PANEL())
        .stroke(Stroke::new(1.0, theme::LINE_STRONG()))
        .corner_radius(RADIUS)
        .shadow(shadow)
        .outer_margin(OUTER)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.set_min_width(ui.available_width());
            let closed = top(ui, head);
            let inner = egui::Frame::NONE
                .inner_margin(BODY)
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    dense(ui, body)
                })
                .inner;
            (closed, inner)
        });
    // The frame's response holds the outer margin; the box starts inside it.
    let edge = framed.response.rect - OUTER;
    ui.painter().rect_filled(
        Rect::from_min_size(edge.min, vec2(edge.width(), TOP)),
        CornerRadius {
            nw: RADIUS,
            ne: RADIUS,
            sw: 0,
            se: 0,
        },
        head.ink.color(),
    );
    framed.inner
}

fn top(ui: &mut Ui, head: &Head<'_>) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), HEAD), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, theme::RAISED());
    line_below(ui, rect);
    let at = Rect::from_center_size(
        pos2(rect.right() - HEAD_PAD_RIGHT - CLOSE / 2.0, rect.center().y),
        vec2(CLOSE, CLOSE),
    );
    let room = at.left() - 8.0 - rect.left() - HEAD_PAD_LEFT;
    let words = one_line(
        ui,
        head.title,
        font(TEXT, true),
        Color32::PLACEHOLDER,
        0.0,
        room,
    );
    let cut = words.elided;
    let place = pos2(
        rect.left() + HEAD_PAD_LEFT,
        rect.center().y - words.size().y / 2.0,
    );
    ui.painter().galley(place, words, theme::TEXT_2());
    response.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, head.name));
    // The box keeps its short name; the painted title says what is shown.
    if head.title != head.name {
        let painted = Rect::from_min_size(place, vec2(room, HEAD - (place.y - rect.top())));
        say(ui, response.id.with("title"), painted, head.title);
    }
    if cut {
        response.on_hover_text(head.title);
    }
    let close = crate::widgets::reveal_focus(ui.interact(
        at,
        ui.scope_id().with("peek-close"),
        Sense::click(),
    ));
    let lit = close.hovered();
    if lit {
        ui.painter()
            .rect_filled(at, CornerRadius::same(4), theme::LINE());
    }
    cross(
        ui,
        at.center(),
        CROSS,
        if lit { theme::TEXT() } else { theme::TEXT_2() },
    );
    ring(ui, &close, 4);
    let enabled = ui.is_enabled();
    close.widget_info(|| WidgetInfo::labeled(egui::Role::Button, enabled, head.close));
    close.on_hover_text(head.close).clicked()
}
