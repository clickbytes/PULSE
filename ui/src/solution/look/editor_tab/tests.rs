use super::{super::common::window, *};
use egui_kittest::kittest::Queryable;

fn tab<'a>(label: &'a str, name: &'a str, on: bool) -> Tab<'a> {
    Tab {
        icon: Icon::Target,
        ink: Ink::Claim,
        label,
        name,
        on,
        focused_group: true,
        choose: true,
        close: Some("Close page"),
    }
}

#[test]
fn a_tab_is_named_in_full_has_the_height_of_the_strip_and_a_close_button() {
    let long = "A title that is much longer than any tab can ever show on one line ".repeat(3);
    let name = long.clone();
    let h = window(200., move |ui| {
        show(ui, Id::unique("long"), &tab(&long, &long, true));
    });
    let node = h.get_by_label(&name);
    assert!((node.rect().height() - 35.0).abs() < 0.5);
    assert!(node.rect().width() < WIDEST + 100.0);
    assert!(h.get_by_label("Close page").rect().is_positive());
}

#[test]
fn a_tab_that_cannot_be_chosen_has_no_close_button() {
    let h = window(400., |ui| {
        let mut only = tab("S013", "S013", true);
        only.choose = false;
        only.close = None;
        show(ui, Id::unique("only"), &only);
    });
    h.get_by_label("S013");
    assert!(h.query_by_label("Close page").is_none());
}

#[test]
fn the_tab_and_its_cross_take_their_sizes_from_the_theme() {
    for (theme, high) in [(theme::Theme::default(), 35.0), (theme::readable(), 36.0)] {
        theme::with_local(theme, || {
            let h = window(500., |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    let mut first = tab("F-042", "F-042", true);
                    first.close = Some("Close first");
                    show(ui, Id::unique("first"), &first);
                    show(ui, Id::unique("next"), &tab("F-057", "F-057", false));
                });
            });
            let first = h.get_by_label("F-042").rect();
            let next = h.get_by_label("F-057").rect();
            let cross = h.get_by_label("Close first").rect();
            assert_eq!(first.height(), high);
            assert_eq!(cross.size(), vec2(24.0, 24.0));
            assert!(first.contains_rect(cross), "{cross:?} in {first:?}");
            assert!(first.right() <= next.left() + 0.01);
        });
    }
}
