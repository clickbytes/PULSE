use super::super::common::window;
use super::*;
use egui_kittest::kittest::{NodeT, Queryable};

#[test]
fn the_bar_keeps_its_height_and_its_buttons_their_names() {
    for width in [200.0, 1440.0] {
        let h = window(width, |ui| {
            show(ui, |ui| {
                tool(ui, Icon::Search, "Palette", false);
                button(ui, Icon::Labs, "Help", "Help", false);
                trailing(ui, |ui| tool(ui, Icon::Queue, "Inbox", true));
            });
        });
        let palette = h.get_by_label("Palette").rect();
        assert_eq!(palette.size(), vec2(TOOL, TOOL));
        assert!(palette.center().y < HEIGHT);
        assert_eq!(h.get_by_label("Help").rect().height(), TOOL);
        let inbox = h.get_by_label("Inbox");
        assert_eq!(
            inbox.accesskit_node().toggled(),
            Some(egui::accesskit::Toggled::True)
        );
        assert!(inbox.rect().right() <= width - PAD_RIGHT + 0.5);
    }
}
