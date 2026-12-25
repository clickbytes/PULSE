//! The filled and lined signs of the mockup (theme/icons.json, "signs"), on their 24 grid.
use super::*;
use eframe::egui::{vec2, Color32, Pos2, Rect, Shape, Stroke, Ui};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::solution) enum Sign {
    Above,
    Tension,
    Affected,
    Changed,
    Missing,
    Within,
    NotRun,
    NotApplicable,
    Declared,
    Stale,
    Error,
    Warning,
    Info,
}

impl Sign {
    pub const ALL: [Sign; 13] = [
        Self::Above,
        Self::Tension,
        Self::Affected,
        Self::Changed,
        Self::Missing,
        Self::Within,
        Self::NotRun,
        Self::NotApplicable,
        Self::Declared,
        Self::Stale,
        Self::Error,
        Self::Warning,
        Self::Info,
    ];
}

const DIAMOND: [(f32, f32); 4] = [(12.0, 3.0), (21.0, 12.0), (12.0, 21.0), (3.0, 12.0)];

/// Points of the circle of radius 8 around the middle, between two angles in degrees.
fn arc(from: f32, to: f32) -> impl Iterator<Item = (f32, f32)> {
    (0..=24).map(move |step| {
        let angle = (from + (to - from) * step as f32 / 24.0).to_radians();
        (12.0 + 8.0 * angle.cos(), 12.0 + 8.0 * angle.sin())
    })
}

pub(in crate::solution) fn sign(ui: &Ui, rect: Rect, sign: Sign, color: Color32) {
    let scale = rect.width() / 24.0;
    let at = |(x, y): (f32, f32)| -> Pos2 { rect.min + vec2(x, y) * scale };
    let points = |list: &[(f32, f32)]| list.iter().map(|&p| at(p)).collect::<Vec<_>>();
    let stroke = Stroke::new(2.0 * scale, color);
    let painter = ui.painter();
    let line = |from, to| {
        painter.line_segment([at(from), at(to)], stroke);
    };
    let circle = |radius: f32| {
        painter.circle_stroke(at((12.0, 12.0)), radius * scale, stroke);
    };
    let dot = |centre, radius: f32| {
        painter.circle_filled(at(centre), radius * scale, color);
    };
    let filled = |list: &[(f32, f32)]| {
        painter.add(Shape::convex_polygon(points(list), color, Stroke::NONE));
    };
    let outline = |list: &[(f32, f32)]| {
        painter.add(Shape::closed_line(points(list), stroke));
    };
    match sign {
        Sign::Above => filled(&[(12.0, 4.5), (20.5, 19.5), (3.5, 19.5)]),
        Sign::Tension => filled(&DIAMOND),
        Sign::Affected => outline(&DIAMOND),
        Sign::Changed => dot((12.0, 12.0), 5.5),
        Sign::Missing => {
            dot((12.0, 12.0), 11.0);
            let ink = Stroke::new(3.0 * scale, theme::CHROME());
            painter.line_segment([at((12.0, 5.5)), at((12.0, 13.5))], ink);
            painter.circle_filled(at((12.0, 17.75)), 1.75 * scale, theme::CHROME());
        }
        Sign::Within => {
            line((4.0, 13.0), (9.0, 18.0));
            line((9.0, 18.0), (20.0, 6.0));
        }
        Sign::NotRun => circle(8.0),
        Sign::NotApplicable => line((6.0, 12.0), (18.0, 12.0)),
        Sign::Declared => {
            let ring: Vec<_> = arc(0.0, 360.0).map(at).collect();
            painter.extend(Shape::dashed_line(&ring, stroke, 3.2 * scale, 3.0 * scale));
        }
        Sign::Stale => {
            circle(8.0);
            let half: Vec<_> = arc(90.0, 270.0).collect();
            filled(&half);
        }
        Sign::Error => {
            circle(9.0);
            line((9.0, 9.0), (15.0, 15.0));
            line((15.0, 9.0), (9.0, 15.0));
        }
        Sign::Warning => {
            outline(&[(12.0, 3.0), (22.0, 21.0), (2.0, 21.0)]);
            line((12.0, 9.0), (12.0, 14.0));
            dot((12.0, 17.0), 1.2);
        }
        Sign::Info => {
            circle(9.0);
            line((12.0, 11.0), (12.0, 17.0));
            dot((12.0, 7.5), 1.2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::Sense;
    use egui_kittest::Harness;

    #[test]
    fn every_sign_is_painted_at_the_small_and_the_large_size() {
        let mut h = Harness::builder()
            .with_context_setup(crate::theme::apply)
            .with_pixels_per_point(2.0)
            .build_ui(|ui| {
                for each in Sign::ALL {
                    for side in [12.0, 24.0] {
                        let (rect, _) = ui.allocate_exact_size(vec2(side, side), Sense::hover());
                        sign(ui, rect, each, theme::ROSE());
                    }
                }
            });
        h.run();
    }
}
