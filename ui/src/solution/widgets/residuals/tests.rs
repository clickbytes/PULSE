use super::*;
use egui_kittest::{kittest::Queryable, Harness};

#[test]
fn signed_chart_labels_small_limits_and_selects_the_hovered_point() {
    let mut h = Harness::builder()
        .with_size(egui::vec2(240., 360.))
        .with_context_setup(crate::theme::apply)
        .build_ui_state(
            |ui, selected: &mut Option<usize>| {
                let points = [
                    Point {
                        id: "low",
                        value: -0.02,
                        exceeds: true,
                        signed_value: "-0.02 %".into(),
                    },
                    Point {
                        id: "center",
                        value: 0.,
                        exceeds: false,
                        signed_value: "0 %".into(),
                    },
                    Point {
                        id: "high",
                        value: 0.02,
                        exceeds: true,
                        signed_value: "+0.02 %".into(),
                    },
                ];
                let active = selected.map(|i| points[i].id);
                if let Some(selected_point) = residuals(
                    ui,
                    Lang(true),
                    &points,
                    active,
                    &[-0.00001, 0.00001],
                    0.02,
                    "%",
                ) {
                    *selected = Some(selected_point);
                }
            },
            None,
        );
    h.get_by_label("Wartości ze znakiem (%) · Skala -0.02 % … +0.02 %");
    h.get_by_label("Linia przerywana progu · -1.000e-5 % / +1.000e-5 %     ■ Przekroczenie");
    let plot = h.get_by_label("Wartości ze znakiem (%)").rect();
    let point = egui::pos2(plot.left() + plot.width() / 6., plot.center().y);
    h.event(egui::Event::PointerMoved(point));
    h.run_steps(6);
    h.get_by_label("low");
    h.get_by_label("-0.02 %");
    assert!(h.state().is_none());
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: point,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
        h.step();
    }
    assert_eq!(*h.state(), Some(0));
}
