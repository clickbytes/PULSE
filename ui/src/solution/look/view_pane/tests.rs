use super::super::common::window;
use super::*;
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness,
};

#[test]
fn a_head_folds_what_stands_under_it_and_remembers() {
    let mut h: Harness<'_> = window(200.0, |ui| {
        show(ui, "page", "On this page", Some("6"), true, |ui| {
            ui.label("inside");
        });
    });
    assert_eq!(h.get_by_label("On this page").rect().height(), 22.0);
    h.get_by_label("inside");
    h.get_by_label("On this page").click();
    h.run();
    assert!(h.query_by_label("inside").is_none());
    assert_eq!(
        h.get_by_label("On this page").accesskit_node().toggled(),
        Some(egui::accesskit::Toggled::False)
    );
}

#[test]
fn a_long_title_stays_inside_the_pane() {
    let title = "A heading much longer than the narrow pane it has to stand in";
    let h = window(200.0, move |ui| {
        head(ui, title, Some("123"), true, false);
    });
    assert!(h.get_by_label(title).rect().right() <= 200.0);
}

#[test]
fn a_head_is_as_high_as_the_theme_says_and_stands_clear_of_the_next() {
    for (theme, high) in [(theme::Theme::default(), 22.0), (theme::readable(), 28.0)] {
        theme::with_local(theme, || {
            let h = window(200.0, |ui| {
                head(ui, "First", None, false, true);
                head(ui, "Second", None, false, false);
            });
            let first = h.get_by_label("First").rect();
            let second = h.get_by_label("Second").rect();
            assert_eq!((first.height(), second.height()), (high, high));
            assert!(first.bottom() <= second.top());
        });
    }
}
