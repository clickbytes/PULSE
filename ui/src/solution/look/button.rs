//! `Button.css`: a button in one of the named looks.
use super::row::room;
use super::*;
use crate::icons::{self, Icon};
use eframe::egui::{pos2, vec2, Rect, StrokeKind};

const SIZE: f32 = 12.0;
const RADIUS: u8 = 4;
const GAP: f32 = 7.0;
const ICON: f32 = 17.0;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::solution) enum ButtonStyle {
    Primary,
    Outline,
    Soft,
    Plain,
    Link,
}

/// The click area of something drawn at `rect`: at least `controls.target` wide and high, grown
/// equally on both sides, but on each side by no more than `room`, so that it reaches no neighbour.
pub(super) fn click_area(rect: Rect, room: egui::Vec2) -> Rect {
    let target = theme::with(|t| t.controls.target);
    let grow = (vec2(target, target) - rect.size()) / 2.0;
    rect.expand2(grow.max(egui::Vec2::ZERO).min(room))
}

/// The keyboard ring around the drawing at `rect`, which may be smaller than the click area.
pub(super) fn ring_on(ui: &Ui, response: &Response, rect: Rect, radius: u8) {
    let mut drawn = response.clone();
    drawn.rect = rect;
    ring(ui, &drawn, radius);
}

/// The line under a chosen word, when the theme draws choices in grey (`controls.choice_line`).
pub(super) fn choice_line(ui: &Ui, rect: Rect, radius: u8) {
    let line = theme::with(|t| t.controls.choice_line);
    if line > 0.0 {
        let strip = Rect::from_min_max(pos2(rect.left(), rect.bottom() - line), rect.max);
        ui.painter()
            .with_clip_rect(strip.intersect(ui.clip_rect()))
            .rect_filled(rect, CornerRadius::same(radius), theme::TEXT());
    }
}

/// Whether choices and second buttons are grey.
pub(super) fn grey_choices() -> bool {
    theme::with(|t| t.controls.choice_line > 0.0)
}

impl ButtonStyle {
    fn padding(self) -> egui::Vec2 {
        let (words, link) = theme::with(|t| (t.controls.button_pad, t.controls.link_pad));
        match self {
            Self::Primary => vec2(13.0, words),
            Self::Outline => vec2(11.0, words),
            Self::Soft | Self::Plain => vec2(10.0, words),
            Self::Link => vec2(0.0, link),
        }
    }

    fn least_height(self) -> f32 {
        theme::with(|t| match self {
            Self::Link => t.controls.link,
            _ => t.controls.button,
        })
    }

    /// Ground and ink, at rest and under the pointer.
    fn colors(self, hot: bool) -> (Color32, Color32) {
        let soft = theme::ACCENT_SOFT();
        if self == Self::Soft && grey_choices() {
            let share = if hot { 0.70 } else { 0.45 };
            let ground = mix(theme::LINE_STRONG(), theme::OVERLAY(), share);
            return (ground, theme::TEXT());
        }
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
    let height = (galley.size().y + 2.0 * pad.y).max(style.least_height());
    let (id, rect) = ui.allocate_space(vec2(content + 2.0 * pad.x, height));
    let area = click_area(rect, ui.spacing().item_spacing / 2.0);
    let response = ui.interact(area, id, Sense::click());
    let hot = ui.is_enabled() && response.hovered();
    let chosen = selected == Some(true) && grey_choices();
    let (ground, ink) = if chosen {
        let share = if hot { 0.12 } else { 0.0 };
        let ground = mix(theme::TEXT(), theme::LINE_STRONG(), share);
        (ground, theme::TEXT())
    } else {
        style.colors(hot)
    };
    let radius = CornerRadius::same(RADIUS);
    ui.painter().rect_filled(rect, radius, ground);
    if style == ButtonStyle::Outline {
        let edge = Stroke::new(1.0, theme::LINE_STRONG());
        ui.painter()
            .rect_stroke(rect, radius, edge, StrokeKind::Inside);
    }
    if chosen {
        choice_line(ui, rect, RADIUS);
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
    ring_on(ui, &response, rect, RADIUS);
    crate::widgets::reveal_focus(response).on_hover_cursor(egui::CursorIcon::PointingHand)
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
                button(ui, &words, ButtonStyle::Outline);
            });
        h.run();
        assert_eq!(h.get_by_label("Open").rect().height(), 31.0);
        h.get_by_role_and_label(egui::accesskit::Role::Link, "History");
        let chosen = h.get_by_label("Chosen").accesskit_node().toggled();
        assert_eq!(chosen, Some(egui::accesskit::Toggled::True));
        assert!(h.get_by_label(&long).rect().right() <= 240.0);
    }

    #[test]
    fn buttons_take_their_heights_from_the_theme_and_click_areas_keep_apart() {
        for (theme, button_high, link_high) in [
            (theme::Theme::default(), 31.0, 27.0),
            (theme::readable(), 36.0, 28.0),
        ] {
            theme::with_local(theme, || {
                let h = super::super::common::window(400.0, |ui| {
                    ui.horizontal(|ui| {
                        button(ui, "Open", ButtonStyle::Primary);
                        toggle_button(ui, "Chosen", true);
                        button(ui, "a", ButtonStyle::Link);
                        button(ui, "b", ButtonStyle::Link);
                    });
                });
                let rect = |words| h.get_by_label(words).rect();
                assert_eq!(rect("Open").height(), button_high);
                assert_eq!(rect("Chosen").height(), button_high);
                assert_eq!(rect("a").height(), link_high);
                // A letter is narrower than the least target: its click area grows.
                assert!(rect("a").width() > 12.0, "{:?}", rect("a"));
                assert!(rect("a").right() <= rect("b").left() + 0.01);
                assert!(rect("Open").right() <= rect("Chosen").left());
            });
        }
    }

    #[test]
    fn a_second_button_is_violet_until_the_theme_draws_choices_grey() {
        let soft = || ButtonStyle::Soft.colors(false).0;
        theme::with_local(theme::Theme::default(), || {
            assert_eq!(soft(), theme::ACCENT_SOFT());
        });
        theme::with_local(theme::readable(), || {
            assert_ne!(soft(), theme::ACCENT_SOFT());
            assert_eq!(ButtonStyle::Primary.colors(false).0, theme::ACCENT());
        });
    }
}
