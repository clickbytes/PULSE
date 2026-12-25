//! The steps a thing went through before it got here, newest first (ProvenanceStack.css).
use super::row_parts::{badge, badge_width, cut, ground, put, say, Badge};
use super::*;
use eframe::egui::{self, pos2, vec2, Rect, Response, Sense, Stroke, Ui, WidgetInfo};

pub(in crate::solution) const STEP_HEIGHT: f32 = 26.0;
const MARGIN_X: f32 = 8.0;
const PAD: f32 = 8.0;
const GAP: f32 = 7.0;
const AT: f32 = 14.0;
const AT_TEXT: f32 = 11.0;
const KIND: f32 = 10.0;
const CODE: f32 = 11.5;
const NAME: f32 = 12.0;

pub(in crate::solution) struct Step<'a> {
    pub kind: &'a str,
    pub ink: Ink,
    pub code: &'a str,
    pub name: &'a str,
    pub badge: Option<Badge<'a>>,
}

/// One response for each step; the picked one is marked. With no steps, `none` says so.
pub(in crate::solution) fn provenance_stack(
    ui: &mut Ui,
    steps: &[Step<'_>],
    selected: Option<usize>,
    none: &str,
) -> Vec<Response> {
    let outer = egui::Frame::new()
        .outer_margin(egui::Margin::symmetric(MARGIN_X as i8, 2))
        .fill(theme::PANEL())
        .stroke(Stroke::new(1.0, theme::LINE()))
        .corner_radius(CornerRadius::same(4));
    outer
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            if steps.is_empty() {
                ui.label(text(none, NAME, false).color(theme::TEXT_DISABLED()));
            }
            steps
                .iter()
                .enumerate()
                .map(|(index, step)| {
                    let on = selected == Some(index);
                    let line = index + 1 < steps.len();
                    one(ui, index, step, on, line)
                })
                .collect()
        })
        .inner
}

fn one(ui: &mut Ui, index: usize, step: &Step<'_>, on: bool, line: bool) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), STEP_HEIGHT), Sense::click());
    ground(ui, &response, rect, on);
    if on {
        let edge = Rect::from_min_size(rect.min, vec2(2.0, rect.height()));
        ui.painter().rect_filled(edge, 0.0, theme::ACCENT_TEXT());
    }
    if line {
        line_below(ui, rect);
    }
    let y = rect.center().y;
    let mut x = rect.left() + PAD;
    let mark = if on {
        "▸".to_owned()
    } else {
        index.to_string()
    };
    let ink = if on {
        theme::ACCENT_TEXT()
    } else {
        theme::TEXT_DISABLED()
    };
    put(ui, x, y, cut(ui, &mark, mono(AT_TEXT), ink, AT));
    x += AT + GAP;
    let mut right = rect.right() - PAD;
    if let Some(origin) = &step.badge {
        badge(ui, response.id.with("origin"), right, y, origin);
        right -= badge_width(ui, origin.words) + GAP;
    }
    let kind = cut(
        ui,
        &step.kind.to_uppercase(),
        font(KIND, true),
        step.ink.color(),
        (right - x) / 3.0,
    );
    let at = put(ui, x, y, kind);
    say(ui, response.id.with("kind"), at, step.kind);
    x = at.right() + GAP;
    let code = cut(ui, step.code, mono(CODE), theme::TEXT(), right - x);
    x = put(ui, x, y, code).right() + GAP;
    let name = cut(ui, step.name, font(NAME, false), theme::TEXT_3(), right - x);
    let whole = !name.elided;
    if right - x > 8.0 {
        let at = put(ui, x, y, name);
        say(ui, response.id.with("name"), at, step.name);
    }
    let label = format!("{} {}", step.code, step.name);
    response.widget_info(|| WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), on, &label));
    ring(ui, &response, 0);
    let response = crate::widgets::reveal_focus(response);
    if whole {
        response
    } else {
        response.on_hover_text(label)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{
        kittest::{NodeT, Queryable},
        Harness,
    };

    #[test]
    fn every_step_is_26_high_and_the_picked_one_says_so() {
        let mut h = Harness::builder()
            .with_context_setup(crate::theme::apply)
            .with_size(egui::vec2(240.0, 120.0))
            .build_ui(|ui| {
                let step = |code, name| Step {
                    kind: "Run",
                    ink: Ink::Run,
                    code,
                    name,
                    badge: None,
                };
                provenance_stack(
                    ui,
                    &[
                        step("RUN-041", "Fine run over the whole range of the data set"),
                        step("D-031", "seed.csv"),
                    ],
                    Some(1),
                    "Nothing before it",
                );
            });
        h.run();
        let picked = h.get_by_label("D-031 seed.csv");
        assert_eq!(
            picked.accesskit_node().toggled(),
            Some(egui::accesskit::Toggled::True)
        );
        assert!((picked.rect().height() - STEP_HEIGHT).abs() < 0.5);
        assert!(picked.rect().right() <= 240.0);
    }
}
