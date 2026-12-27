use super::super::common::window;
use super::*;
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness,
};

const NAMES: [&str; 6] = [
    "Panel tab · Needs attention",
    "Panel tab · Check results",
    "Panel tab · Decisions",
    "Panel tab · To do",
    "Panel tab · Log",
    "Panel tab · AI at work",
];

fn drawn(ui: &mut Ui, on: &mut usize) {
    let tabs: Vec<Tab<'_>> = NAMES
        .iter()
        .enumerate()
        .map(|(index, name)| Tab {
            label: name.trim_start_matches("Panel tab · "),
            name,
            hint: "",
            count: Some("9"),
            ink: Ink::Muted,
            active: index == *on,
        })
        .collect();
    let (clicked, ()) = head(ui, &tabs, |ui| {
        ui.label("tools");
    });
    if let Some(index) = clicked {
        *on = index;
    }
}

#[test]
fn every_tab_stays_reachable_at_any_width() {
    for width in [200.0, 420.0, 1440.0] {
        let mut h: Harness<'_, usize> = Harness::builder()
            .with_size(vec2(width, 400.))
            .with_context_setup(theme::apply)
            .build_ui_state(drawn, 0);
        h.run();
        for name in NAMES {
            let rect = h.get_by_label(name).rect();
            assert_eq!(rect.height(), row());
            assert!(rect.right() <= width, "{name} at {width}: {rect:?}");
        }
        h.get_by_label(NAMES[4]).click();
        h.run();
        assert_eq!(*h.state(), 4);
        assert_eq!(
            h.get_by_label(NAMES[4]).accesskit_node().toggled(),
            Some(egui::accesskit::Toggled::True)
        );
    }
}

#[test]
fn one_tab_is_one_row() {
    let h = window(600.0, |ui| {
        let tab = Tab {
            label: "Log",
            name: "Log",
            hint: "",
            count: None,
            ink: Ink::Muted,
            active: true,
        };
        head(ui, &[tab], |_| {});
        ui.label("after");
    });
    assert!(h.get_by_label("after").rect().top() < 2.0 * row());
}

#[test]
fn a_tab_takes_its_height_from_the_theme() {
    for (theme, high) in [(theme::Theme::default(), 35.0), (theme::readable(), 36.0)] {
        theme::with_local(theme, || assert_eq!(row(), high));
    }
}
