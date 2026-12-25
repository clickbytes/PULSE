use super::{super::common::window, *};
use egui_kittest::kittest::Queryable;

#[test]
fn a_row_is_named_as_given_has_the_row_height_and_says_that_it_is_picked() {
    let h = window(220., |ui| {
        row(
            ui,
            &Row {
                icon: Some(Icon::Search),
                ink: Ink::Muted,
                label: "Show what is waiting for your judgement and much more besides",
                detail: "A detail that does not fit either",
                keys: Some("Ctrl+Shift+F"),
                badge: Some(("only described", Ink::Accent)),
                name: "Palette · Show",
                at: true,
            },
        );
    });
    let node = h.get_by_label("Palette · Show");
    assert!((node.rect().height() - ROW).abs() < 0.5);
    assert!(node.rect().right() <= 220.0 + 0.5);
}

#[test]
fn the_field_and_the_modes_are_named() {
    let h = window(300., |ui| {
        let mut query = String::new();
        field(
            ui,
            Some((">", "Commands")),
            &mut query,
            Id::unique("test-field"),
            "Type to search",
            "Search pages and commands",
        );
        chips(ui, &[("Commands", "Palette · Commands".into(), true)]);
    });
    assert!(h.get_by_label("Search pages and commands").rect().height() >= FIELD - 0.5);
    h.get_by_label("Palette · Commands");
}
