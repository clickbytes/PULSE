use super::{super::common::window, *};
use egui_kittest::kittest::{NodeT, Queryable};

#[test]
fn an_entry_is_named_by_its_title_and_its_explanation_stays_a_text_of_its_own() {
    let effect = "Creates a to-do for a new check on separate data. Nobody runs it for you.";
    let h = window(220., move |ui| {
        frame(ui, "What you can do", |ui| {
            item(ui, "Ask for a check on separate data", effect, true, false);
            separator(ui);
            item(ui, "Queue it", "Needs your name", false, false);
        });
    });
    h.get_by_label("What you can do");
    let button = h.get_by_label("Ask for a check on separate data");
    assert!(button.rect().right() <= 220.0 + 0.5);
    assert!(h.get_by_label(effect).rect().top() >= button.rect().bottom() - 0.5);
    assert!(h.get_by_label("Queue it").accesskit_node().is_disabled());
}

#[test]
fn entries_take_their_height_from_the_theme_and_keep_apart() {
    for theme in [theme::Theme::default(), theme::readable()] {
        let least = theme.controls.item;
        theme::with_local(theme, || {
            let h = window(400., |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                item(
                    ui,
                    "Ask for a check",
                    "Nobody runs it for you.",
                    true,
                    false,
                );
                item(ui, "Queue it", "Needs your name", true, false);
            });
            let first = h.get_by_label("Ask for a check").rect();
            let second = h.get_by_label("Queue it").rect();
            assert!(first.height() >= 24.0, "{first:?}");
            assert!(second.top() - first.top() >= least);
            assert!(first.bottom() <= second.top());
        });
    }
}
