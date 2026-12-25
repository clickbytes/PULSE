use super::super::common::window;
use super::*;
use egui_kittest::kittest::{NodeT, Queryable};

fn entry<'a>(label: &'a str, name: &'a str, active: bool) -> Item<'a> {
    Item {
        icon: Icon::Search,
        label,
        name,
        hint: "",
        active,
        badge: Some("12"),
    }
}

#[test]
fn an_item_is_named_marked_and_never_wider_than_the_column() {
    let h = window(200.0, |ui| {
        show(
            ui,
            |ui| {
                item(ui, &entry("Lab", "Lab panel", true));
                let long = "An extraordinarily long name of a panel that cannot fit";
                item(ui, &entry(long, long, false));
            },
            |ui| {
                item(ui, &entry("Settings", "Setup", false));
            },
        );
    });
    let lab = h.get_by_label("Lab panel");
    assert_eq!(lab.rect().size(), vec2(WIDTH, ITEM));
    assert_eq!(
        lab.accesskit_node().toggled(),
        Some(egui::accesskit::Toggled::True)
    );
    let long = h
        .get_by_label("An extraordinarily long name of a panel that cannot fit")
        .rect();
    assert_eq!(long.width(), WIDTH);
    assert!(long.height() < 2.0 * ITEM);
    assert!(h.get_by_label("Setup").rect().top() > long.bottom());
}
