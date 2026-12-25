use super::*;
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness,
};

fn item<'a>(name: &'a str, marks: &'a [Mark]) -> TreeItem<'a> {
    TreeItem {
        level: 2,
        fold: Some((true, "Collapse row")),
        icon: Icon::Claims,
        ink: Ink::Claim,
        name,
        code: Some("C-017 v2"),
        marks,
        selected: true,
        quiet: false,
        strong: false,
    }
}

#[test]
fn a_row_is_named_in_full_picked_24_high_and_no_wider_than_its_place() {
    let long = "A very long name of a claim that cannot fit into a narrow side pane at all";
    let mut h = Harness::builder()
        .with_context_setup(crate::theme::apply)
        .with_size(egui::vec2(220.0, 120.0))
        .build_ui(move |ui| {
            let marks = [Mark {
                sign: Sign::Above,
                ink: Ink::Rose,
                count: Some(1),
            }];
            tree_item(ui, &item(long, &marks));
        });
    h.run();
    let row = h.get_by_label(long);
    assert_eq!(
        row.accesskit_node().toggled(),
        Some(egui::accesskit::Toggled::True)
    );
    assert!((row.rect().height() - HEIGHT).abs() < 0.5);
    assert!(row.rect().width() <= 220.0);
    h.get_by_label("Collapse row");
}

#[test]
fn the_fold_control_turns_without_picking_the_row() {
    let mut h = Harness::builder()
        .with_context_setup(crate::theme::apply)
        .with_size(egui::vec2(260.0, 120.0))
        .build_ui_state(
            |ui, seen: &mut (bool, bool)| {
                let (row, turned) = tree_item(ui, &item("row", &[]));
                seen.0 |= turned;
                seen.1 |= row.clicked();
            },
            (false, false),
        );
    h.run();
    h.get_by_label("Collapse row").click();
    h.run();
    assert_eq!(*h.state(), (true, false));
}
