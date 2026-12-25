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
