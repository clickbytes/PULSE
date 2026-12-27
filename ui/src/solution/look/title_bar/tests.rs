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
        assert_eq!(palette.size(), vec2(26.0, 26.0));
        assert!(palette.center().y < HEIGHT);
        assert_eq!(h.get_by_label("Help").rect().height(), 26.0);
        let inbox = h.get_by_label("Inbox");
        assert_eq!(
            inbox.accesskit_node().toggled(),
            Some(egui::accesskit::Toggled::True)
        );
        assert!(inbox.rect().right() <= width - PAD_RIGHT + 0.5);
    }
}

#[test]
fn the_buttons_of_the_bar_take_their_height_from_the_theme() {
    for (theme, high) in [(theme::Theme::default(), 26.0), (theme::readable(), 28.0)] {
        theme::with_local(theme, || {
            let h = window(400., |ui| {
                show(ui, |ui| {
                    tool(ui, Icon::Back, "Back", false);
                    tool(ui, Icon::Forward, "Forward", false);
                    super::super::button(ui, "Dense", super::super::ButtonStyle::Soft);
                });
            });
            let [back, forward] = ["Back", "Forward"].map(|name| h.get_by_label(name).rect());
            assert_eq!(back.size(), vec2(high, high));
            assert!(back.right() <= forward.left());
            let dense = h.get_by_label("Dense").rect().height();
            assert_eq!(
                dense,
                theme::with(|t| t.controls.button.min(t.controls.dense))
            );
        });
    }
}
