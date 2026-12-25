//! `Button.css`: a button in one of the named looks.
use super::row::room;
use super::*;
use crate::icons::{self, Icon};
use eframe::egui::{pos2, vec2, Rect, StrokeKind};

const SIZE: f32 = 12.0;
const LINE: f32 = 17.0;
const RADIUS: u8 = 4;
const GAP: f32 = 7.0;
const ICON: f32 = 17.0;
/// The small button of a head: a square with a smaller drawing.
const SQUARE: f32 = 22.0;
const SMALL_ICON: f32 = 15.0;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::solution) enum ButtonStyle {
    Primary,
    Outline,
    Soft,
    Plain,
    Link,
}

impl ButtonStyle {
    fn padding(self) -> egui::Vec2 {
        match self {
            Self::Primary => vec2(13.0, 7.0),
            Self::Outline => vec2(11.0, 7.0),
            Self::Soft | Self::Plain => vec2(10.0, 7.0),
            Self::Link => vec2(0.0, 5.0),
        }
    }

    /// Ground and ink, at rest and under the pointer.
    fn colors(self, hot: bool) -> (Color32, Color32) {
        let soft = theme::ACCENT_SOFT();
        match (self, hot) {
            (Self::Primary, false) => (theme::ACCENT(), theme::TEXT()),
            (Self::Primary, true) => (mix(theme::TEXT(), theme::ACCENT(), 0.16), theme::TEXT()),
            (Self::Outline, false) => (theme::OVERLAY(), theme::TEXT()),
            (Self::Soft, false) => (soft, theme::ACCENT_TEXT()),
            (Self::Soft, true) => (mix(theme::TEXT(), soft, 0.12), theme::TEXT()),
            (Self::Plain, false) => (Color32::TRANSPARENT, theme::TEXT()),
            (Self::Link, false) => (Color32::TRANSPARENT, theme::ACCENT_TEXT()),
            (_, true) => (theme::HOVER(), theme::TEXT()),
        }
    }
}

pub(in crate::solution) fn button(ui: &mut Ui, words: &str, style: ButtonStyle) -> Response {
    draw(ui, None, words, style, None)
}

pub(in crate::solution) fn button_with_icon(
    ui: &mut Ui,
    icon: Icon,
    words: &str,
    style: ButtonStyle,
) -> Response {
    draw(ui, Some(icon), words, style, None)
}

/// A button that stays chosen: soft when on, plain when off.
pub(in crate::solution) fn toggle_button(ui: &mut Ui, words: &str, on: bool) -> Response {
    let style = if on {
        ButtonStyle::Soft
    } else {
        ButtonStyle::Plain
    };
    draw(ui, None, words, style, Some(on))
}

fn draw(
    ui: &mut Ui,
    icon: Option<Icon>,
    words: &str,
    style: ButtonStyle,
    selected: Option<bool>,
) -> Response {
    let pad = style.padding();
    let drawing = icon.map_or(0.0, |_| ICON + GAP);
    let wrap = (room(ui) - 2.0 * pad.x - drawing).max(0.0);
    let galley = ui.painter().layout(
        words.to_owned(),
        font(SIZE, false),
        Color32::PLACEHOLDER,
        wrap,
    );
    let content = galley.size().x + drawing;
    let size = vec2(content, galley.size().y.max(LINE)) + 2.0 * pad;
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let hot = ui.is_enabled() && response.hovered();
    let (ground, ink) = style.colors(hot);
    let radius = CornerRadius::same(RADIUS);
    ui.painter().rect_filled(rect, radius, ground);
    if style == ButtonStyle::Outline {
        let edge = Stroke::new(1.0, theme::LINE_STRONG());
        ui.painter()
            .rect_stroke(rect, radius, edge, StrokeKind::Inside);
    }
    let mut x = if style == ButtonStyle::Link {
        rect.left()
    } else {
        rect.center().x - content * 0.5
    };
    if let Some(icon) = icon {
        let at = Rect::from_min_size(pos2(x, rect.center().y - ICON * 0.5), vec2(ICON, ICON));
        icons::paint(ui, icon, at, ink);
        x += ICON + GAP;
    }
    let y = rect.center().y - galley.size().y * 0.5;
    ui.painter().galley(pos2(x, y), galley, ink);
    let role = if style == ButtonStyle::Link {
        egui::Role::Link
    } else {
        egui::Role::Button
    };
    response.widget_info(|| match selected {
        Some(on) => WidgetInfo::selected(role, ui.is_enabled(), on, words),
        None => WidgetInfo::labeled(role, ui.is_enabled(), words),
    });
    ring(ui, &response, RADIUS);
    crate::widgets::reveal_focus(response).on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// `.button.icon` of a head. `name` says what it does.
pub(in crate::solution) fn icon_button(ui: &mut Ui, icon: Icon, name: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(SQUARE, SQUARE), Sense::click());
    let hot = ui.is_enabled() && response.hovered();
    if hot {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(RADIUS), theme::HOVER());
    }
    let at = Rect::from_center_size(rect.center(), vec2(SMALL_ICON, SMALL_ICON));
    let ink = if hot { theme::TEXT() } else { theme::TEXT_2() };
    icons::paint(ui, icon, at, ink);
    response.widget_info(|| WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), name));
    ring(ui, &response, RADIUS);
    crate::widgets::reveal_focus(response).on_hover_text(name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{
        kittest::{NodeT, Queryable},
        Harness,
    };

    #[test]
    fn every_look_is_named_sized_and_stays_inside() {
        let long = "What changes if I narrow the claim? ".repeat(6);
        let words = long.clone();
        let mut h = Harness::builder()
            .with_size(egui::vec2(240.0, 600.0))
            .with_context_setup(theme::apply)
            .build_ui(move |ui| {
                button(ui, "Open", ButtonStyle::Soft);
                button(ui, "History", ButtonStyle::Link);
                toggle_button(ui, "Chosen", true);
                icon_button(ui, Icon::Search, "Find");
                button(ui, &words, ButtonStyle::Outline);
            });
        h.run();
        assert_eq!(h.get_by_label("Open").rect().height(), LINE + 14.0);
        h.get_by_role_and_label(egui::accesskit::Role::Link, "History");
        let chosen = h.get_by_label("Chosen").accesskit_node().toggled();
        assert_eq!(chosen, Some(egui::accesskit::Toggled::True));
        assert_eq!(h.get_by_label("Find").rect().size(), vec2(SQUARE, SQUARE));
        assert!(h.get_by_label(&long).rect().right() <= 240.0);
    }
}
