use super::super::common::window;
use super::*;
use egui_kittest::kittest::Queryable;

#[test]
fn a_group_is_named_in_full_and_as_high_as_the_sheet_says() {
    let long = "Missing or broken information that goes on and on past the panel";
    let h = window(200.0, move |ui| {
        for (label, first) in [("Needs your decision", true), (long, false)] {
            show(
                ui,
                &Section {
                    label,
                    hint: "",
                    count: Some("4"),
                    ink: Ink::Amber,
                    first,
                },
            );
        }
    });
    assert_eq!(
        h.get_by_label("Needs your decision").rect().height(),
        HEIGHT
    );
    let second = h.get_by_label(long).rect();
    assert!(second.right() <= 200.0);
    assert_eq!(second.height(), HEIGHT);
}
