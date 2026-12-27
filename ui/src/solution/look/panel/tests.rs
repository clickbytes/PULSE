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
    let (clicked, ()) = head(
        ui,
        &tabs,
        |_| {},
        |ui| {
            ui.label("tools");
        },
    );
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
        head(ui, &[tab], |_| {}, |_| {});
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

const FIVE: [&str; 5] = [
    "Wymaga uwagi",
    "Sprawdzenia",
    "Decyzje",
    "Do zrobienia",
    "Praca AI",
];

/// The head with the five tabs, a switch and a tool; the last tab is chosen.
fn switched(width: f32, frames: usize) -> Harness<'static> {
    let mut h = Harness::builder()
        .with_size(vec2(width, 300.))
        .with_context_setup(theme::apply)
        .build_ui(|ui| {
            let tabs: Vec<Tab<'_>> = FIVE
                .iter()
                .map(|name| Tab {
                    label: name,
                    name,
                    hint: "",
                    count: Some("11"),
                    ink: Ink::Muted,
                    active: *name == "Praca AI",
                })
                .collect();
            head(
                ui,
                &tabs,
                |ui| {
                    let _ = ui.button("Cały lab · Ten projekt");
                },
                |ui| {
                    let _ = ui.button("x");
                },
            );
        });
    for _ in 0..frames {
        h.step();
    }
    h
}

/// The names that are drawn cut.
fn cut(h: &Harness<'_>) -> Vec<String> {
    h.output()
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if text.galley.elided => Some(text.galley.text().to_owned()),
            _ => None,
        })
        .collect()
}

#[test]
fn the_names_give_up_room_then_the_switch_leaves_the_row_and_the_tabs_wrap() {
    for theme in [theme::Theme::default(), theme::readable()] {
        theme::with_local(theme, || {
            let mut below = Vec::new();
            for width in [1200.0, 760.0, 640.0, 520.0, 460.0, 300.0, 240.0] {
                let h = switched(width, 2);
                let switch = h.get_by_label("Cały lab · Ten projekt").rect();
                let first = h.get_by_label(FIVE[0]).rect();
                let last = h.get_by_label(FIVE[4]).rect();
                let moved = switch.top() >= first.bottom() - 0.5;
                below.push(moved);
                assert_eq!(cut(&h), Vec::<String>::new(), "{width}");
                for name in FIVE {
                    let tab = h.get_by_label(name).rect();
                    assert!(tab.right() <= width, "{width} {name}");
                    assert!(!tab.intersects(switch.shrink(1.0)), "{width} {name}");
                }
                if moved {
                    assert!(switch.right() > width - 30.0, "{width}: {switch:?}");
                }
                // Under wrapped tabs it shares their last row where it fits.
                let fits = last.right() + switch.width() < width - 30.0;
                if moved && last.top() > first.top() && fits {
                    assert!(switch.center().y < last.bottom(), "{width}: {switch:?}");
                }
            }
            assert_eq!(below.first(), Some(&false));
            assert_eq!(below.last(), Some(&true));
        });
    }
}

#[test]
fn the_keyboard_takes_the_tabs_and_then_the_switch() {
    for width in [1200.0, 520.0, 300.0] {
        let mut h = switched(width, 2);
        for name in FIVE.into_iter().chain(["Cały lab · Ten projekt", "x"]) {
            h.key_press(egui::Key::Tab);
            h.run();
            assert!(
                h.get_by_label(name).accesskit_node().is_focused(),
                "{width} {name}"
            );
        }
    }
}

#[test]
fn the_head_is_right_in_its_first_frame() {
    for width in [1200.0, 640.0] {
        let places = |h: &Harness<'_>| {
            ["Wymaga uwagi", "Praca AI", "Cały lab · Ten projekt", "x"]
                .map(|name| h.get_by_label(name).rect())
        };
        // `build_ui` draws one frame.
        let first = places(&switched(width, 0));
        assert_eq!(first, places(&switched(width, 3)), "{width}");
    }
}
