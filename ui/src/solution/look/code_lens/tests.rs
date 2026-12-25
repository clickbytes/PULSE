use super::{super::common::window, *};
use egui_kittest::kittest::Queryable;

#[test]
fn facts_and_actions_are_named_and_wrap_inside_a_narrow_window() {
    let h = window(200., |ui| {
        show(
            ui,
            &[
                Lens::Fact("Checked at 9 of 17 points"),
                Lens::Action {
                    label: "Its history has 8 steps",
                    hover: "Opens the history",
                },
            ],
        );
    });
    h.get_by_label("Checked at 9 of 17 points");
    let action = h.get_by_label("Its history has 8 steps").rect();
    assert!(action.height() >= HEIGHT - 0.5 && action.right() <= 200.0 + 0.5);
}
