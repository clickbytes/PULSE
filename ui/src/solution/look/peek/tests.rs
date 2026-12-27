use super::{super::common::window, *};
use egui_kittest::kittest::Queryable;

#[test]
fn the_box_is_named_once_and_its_long_title_leaves_room_for_the_close_button() {
    let title = "Quick look: a claim with a very long name that does not fit on one line at all";
    let h = window(220., move |ui| {
        let head = Head {
            title,
            name: "Quick look",
            close: "Close quick look",
            ink: Ink::Claim,
        };
        show(ui, &head, |ui| ui.label("Body"));
    });
    let head = h.get_by_label("Quick look").rect();
    let close = h.get_by_label("Close quick look").rect();
    assert!((head.height() - HEAD).abs() < 0.5);
    assert!(close.right() <= 220.0 - 14.0 && head.contains_rect(close));
    h.get_by_label("Body");
}

#[test]
fn a_button_in_a_quick_look_is_dense() {
    for (theme, high) in [(theme::Theme::default(), 31.0), (theme::readable(), 28.0)] {
        theme::with_local(theme, || {
            let h = window(300., |ui| {
                let head = Head {
                    title: "Quick look",
                    name: "Quick look",
                    close: "Close quick look",
                    ink: Ink::Claim,
                };
                show(ui, &head, |ui| {
                    super::super::button(ui, "Open it", super::super::ButtonStyle::Primary);
                });
            });
            assert_eq!(h.get_by_label("Open it").rect().height(), high);
        });
    }
}
