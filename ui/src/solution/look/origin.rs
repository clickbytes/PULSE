//! `parts/origin.css`: where a value comes from. A missing value is dotted and never alarms.
use super::common::{one_line, put};
use super::row::room;
use super::*;
use eframe::egui::{vec2, Shape, StrokeKind};

const HEIGHT: f32 = 16.0;
const PAD: f32 = 6.0;
const RADIUS: u8 = 3;
const SIZE: f32 = 10.0;
const TRACKING: f32 = 0.2;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::solution) enum Origin {
    Static,
    Simulated,
    Recorded,
    Computed,
    Declared,
    Absent,
}

impl Origin {
    fn ink(self) -> Ink {
        match self {
            Self::Static | Self::Absent => Ink::Muted,
            Self::Simulated => Ink::Amber,
            Self::Recorded => Ink::Green,
            Self::Computed => Ink::Blue,
            Self::Declared => Ink::Accent,
        }
    }
}

pub(in crate::solution) fn origin(ui: &mut Ui, kind: Origin, words: &str) -> Response {
    let ink = kind.ink();
    let width = room(ui) - 2.0 * PAD;
    let galley = one_line(ui, words, font(SIZE, true), ink.color(), TRACKING, width);
    let size = vec2(galley.size().x + 2.0 * PAD, HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    let radius = CornerRadius::same(RADIUS);
    if kind == Origin::Absent {
        let edge = rect.shrink(0.5);
        let around = [
            edge.left_top(),
            edge.right_top(),
            edge.right_bottom(),
            edge.left_bottom(),
            edge.left_top(),
        ];
        ui.painter()
            .extend(Shape::dashed_line(&around, ink.edge(), 1.5, 2.0));
    } else {
        ui.painter()
            .rect(rect, radius, ink.ground(), ink.edge(), StrokeKind::Inside);
    }
    let elided = galley.elided;
    put(ui, rect.left() + PAD, rect.center().y, galley);
    response.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, words));
    if elided {
        response.on_hover_text(words)
    } else {
        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{kittest::Queryable, Harness};

    #[test]
    fn badges_keep_their_height_and_their_words() {
        let long = "only described ".repeat(20);
        let words = long.clone();
        let mut h = Harness::builder()
            .with_size(vec2(240.0, 200.0))
            .with_context_setup(theme::apply)
            .build_ui(move |ui| {
                origin(ui, Origin::Declared, "only described");
                origin(ui, Origin::Absent, &words);
            });
        h.run();
        assert_eq!(h.get_by_label("only described").rect().height(), HEIGHT);
        assert!(h.get_by_label(&long).rect().right() <= 240.0);
    }
}
