use super::*;
use egui_kittest::{kittest::Queryable, Harness};

fn drawn(ui: &mut Ui, picked: &mut Option<usize>) {
    let xs = [0.0, 1.0, 2.0];
    let values = [0.1, 0.3, f64::NAN];
    let series = [Series {
        name: "a very long name of a series that does not fit",
        values: &values,
    }];
    let limits = [(0.2, "0.2%".to_owned())];
    let found = plot(
        ui,
        &Plot {
            name: "Signed values",
            xs: &xs,
            ticks: &[],
            bounds: None,
            series: &series,
            limits: &limits,
            over: &[false, true, false],
            chosen: Some(1),
        },
    );
    *picked = found.picked.or(*picked);
}

#[test]
fn a_click_picks_the_nearest_x_and_the_drawing_keeps_its_shape() {
    let mut h = Harness::builder()
        .with_context_setup(theme::apply)
        .with_size(egui::vec2(400., 400.))
        .build_ui_state(drawn, None);
    h.run();
    let rect = h.get_by_label("Signed values").rect();
    assert!((rect.width() / rect.height() - VIEW.x / VIEW.y).abs() < 0.01);
    let at = egui::pos2(rect.left() + rect.width() * 0.52, rect.center().y);
    h.event(egui::Event::PointerMoved(at));
    h.step();
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
        h.step();
    }
    assert_eq!(*h.state(), Some(1));
}

#[test]
fn an_empty_drawing_does_not_panic() {
    let mut h = Harness::builder()
        .with_context_setup(theme::apply)
        .with_size(egui::vec2(200., 200.))
        .build_ui(|ui| {
            plot(
                ui,
                &Plot {
                    name: "Empty",
                    xs: &[],
                    ticks: &[],
                    bounds: None,
                    series: &[],
                    limits: &[],
                    over: &[],
                    chosen: None,
                },
            );
        });
    h.run();
    h.get_by_label("Empty");
}
