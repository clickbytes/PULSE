use super::super::common::window;
use super::*;
use egui_kittest::kittest::Queryable;

#[test]
fn the_head_keeps_its_tools_in_view_beside_a_long_title() {
    let title = "A title far too long for a narrow side of the window";
    let h = window(200.0, move |ui| {
        head(ui, Side::Left, title, |ui| {
            tool(ui, Icon::Plus, "Enlarge panel · Lab", false);
        });
    });
    let enlarge = h.get_by_label("Enlarge panel · Lab").rect();
    assert_eq!(enlarge.size(), vec2(24.0, 24.0));
    assert!(enlarge.right() <= 200.0);
    let words = h.get_by_label(title).rect();
    assert!(words.right() <= enlarge.left() + 0.5);
}

#[test]
fn the_tools_of_a_head_are_clicked_on_the_least_target_and_keep_apart() {
    // Drawn 22 by default and clicked on 24; 28 in the readable theme.
    for (theme, side) in [(theme::Theme::default(), 24.0), (theme::readable(), 28.0)] {
        theme::with_local(theme, || {
            let h = window(300.0, |ui| {
                head(ui, Side::Right, "Details", |ui| {
                    tool(ui, Icon::Plus, "Open", false);
                    tool(ui, Icon::Close, "Hide", false);
                });
            });
            let [open, hide] = ["Open", "Hide"].map(|name| h.get_by_label(name).rect());
            assert_eq!(open.size(), vec2(side, side));
            assert_eq!(hide.size(), vec2(side, side));
            assert!(open.right() <= hide.left() + 0.01, "{open:?} {hide:?}");
        });
    }
}
