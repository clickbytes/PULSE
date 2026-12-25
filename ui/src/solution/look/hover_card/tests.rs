use super::{super::common::window, *};
use egui_kittest::kittest::Queryable;

#[test]
fn the_card_names_its_thing_in_full_and_stays_as_wide_as_its_room() {
    let title = "Point S013 of the fine view is over the limit by 0.14 percentage points";
    let h = window(220., move |ui| {
        let head = Head {
            kind: "Result F-057",
            title,
            ink: Ink::Conflict,
        };
        show(ui, &head, |ui| {
            pair(ui, "Version", "no version", Ink::Text);
            badge(ui, "only described", Ink::Accent);
        });
    });
    h.get_by_label("Result F-057");
    assert!(h.get_by_label(title).rect().right() <= 220.0);
    h.get_by_label("Version");
    assert!((h.get_by_label("only described").rect().height() - BADGE).abs() < 0.5);
}
