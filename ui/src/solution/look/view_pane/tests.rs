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

#[test]
fn a_title_that_does_not_fit_wraps_and_its_number_goes_under_it() {
    let title = "Can I rely on this answer of the measurement?";
    for theme in [theme::Theme::default(), theme::readable()] {
        theme::with_local(theme, || {
            let h = window(200.0, |ui| {
                head(ui, title, Some("7 of 10 answered"), true, false);
                head(ui, "Next", None, false, false);
            });
            let long = h.get_by_label(title).rect();
            assert!(long.height() > height() + BADGE, "{long:?}");
            assert!(long.bottom() <= h.get_by_label("Next").rect().top());
            let mut said = Vec::new();
            for clipped in &h.output().shapes {
                if let egui::Shape::Text(text) = &clipped.shape {
                    assert!(!text.galley.elided, "{}", text.galley.text());
                    assert!(
                        long.expand(0.5).contains_rect(text.visual_bounding_rect())
                            || text.pos.y > long.bottom()
                    );
                    said.push(text.galley.text().to_owned());
                }
            }
            assert!(said.contains(&title.to_uppercase()), "{said:?}");
            assert!(said.contains(&"7 of 10 answered".to_owned()), "{said:?}");
        });
    }
}
