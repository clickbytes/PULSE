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
    assert!((node.rect().height() - HEIGHT).abs() < 0.5);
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
