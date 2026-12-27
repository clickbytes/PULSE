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
    assert!((row.rect().height() - 24.0).abs() < 0.5);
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

#[test]
fn rows_take_their_height_from_the_theme_and_the_arrows_keep_apart() {
    for (theme, high) in [
        (crate::theme::Theme::default(), 24.0),
        (crate::theme::readable(), 28.0),
    ] {
        crate::theme::with_local(theme, || {
            let h = super::super::common::window(260.0, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for (name, words) in [("first", "Turn first"), ("second", "Turn second")] {
                    let mut row = item(name, &[]);
                    row.level = 0;
                    row.fold = Some((true, words));
                    tree_item(ui, &row);
                }
            });
            let rect = |words| h.get_by_label(words).rect();
            assert_eq!(rect("first").height(), high);
            let arrow = rect("Turn first");
            assert_eq!(arrow.size(), egui::vec2(24.0, high));
            assert!(rect("first").contains_rect(arrow), "{arrow:?}");
            assert!(arrow.bottom() <= rect("Turn second").top());
        });
    }
}
