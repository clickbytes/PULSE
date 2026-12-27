use super::super::common::window;
use super::*;
use egui_kittest::kittest::{NodeT, Queryable};

fn entry<'a>(label: &'a str, name: &'a str, active: bool) -> Item<'a> {
    Item {
        icon: Icon::Search,
        label,
        short: None,
        name,
        hint: "",
        active,
        badge: Some("12"),
    }
}

#[test]
fn an_item_is_named_marked_and_never_wider_than_the_column() {
    let h = window(200.0, |ui| {
        show(
            ui,
            |ui| {
                item(ui, &entry("Lab", "Lab panel", true));
                let long = "An extraordinarily long name of a panel that cannot fit";
                item(ui, &entry(long, long, false));
            },
            |ui| {
                item(ui, &entry("Settings", "Setup", false));
            },
        );
    });
    let lab = h.get_by_label("Lab panel");
    assert_eq!(lab.rect().size(), vec2(width(), ITEM));
    assert_eq!(
        lab.accesskit_node().toggled(),
        Some(egui::accesskit::Toggled::True)
    );
    let long = h
        .get_by_label("An extraordinarily long name of a panel that cannot fit")
        .rect();
    assert_eq!(long.width(), width());
    assert!(long.height() < 2.0 * ITEM);
    assert!(h.get_by_label("Setup").rect().top() > long.bottom());
}

/// No row of any text of the last frame ends or begins inside a word.
fn whole_words(h: &egui_kittest::Harness<'_>) -> Vec<String> {
    let mut broken = Vec::new();
    for clipped in &h.output().shapes {
        let egui::Shape::Text(text) = &clipped.shape else {
            continue;
        };
        let rows: Vec<String> = text.galley.rows.iter().map(|row| row.text()).collect();
        let inside = rows.windows(2).any(|pair| {
            let end = pair[0].chars().last();
            let start = pair[1].chars().next();
            end.is_some_and(|c| !c.is_whitespace()) && start.is_some_and(|c| !c.is_whitespace())
        });
        if inside || text.galley.elided {
            broken.push(rows.join("|"));
        }
    }
    broken
}

#[test]
fn a_word_that_does_not_fit_takes_the_shorter_label_and_is_said_whole() {
    let mut h = window(200.0, |ui| {
        let long = Item {
            short: Some("Opt"),
            badge: None,
            ..entry("Extraordinarily", "Setup", false)
        };
        item(ui, &long);
    });
    assert!(whole_words(&h).is_empty());
    let node = h.get_by_label("Setup");
    assert_eq!(
        node.accesskit_node().description().as_deref(),
        Some("Extraordinarily")
    );
    node.hover();
    for _ in 0..12 {
        h.step();
    }
    h.get_by_label("Extraordinarily");
}

#[test]
fn no_label_of_the_bar_breaks_inside_a_word_in_either_language_or_theme() {
    for theme in [theme::Theme::default(), theme::readable()] {
        let readable = theme.controls.activity > 64.0;
        theme::with_local(theme, || {
            for polish in [false, true] {
                let h = window(200.0, |ui| {
                    crate::solution::workbench_layout::rail_of_every_panel(ui, polish);
                });
                assert_eq!(whole_words(&h), Vec::<String>::new(), "{polish} {readable}");
                // The readable column is wide enough for every word as it is.
                if readable && polish {
                    let shown: String = h
                        .output()
                        .shapes
                        .iter()
                        .filter_map(|clipped| match &clipped.shape {
                            egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                            _ => None,
                        })
                        .collect::<Vec<_>>()
                        .join(" ");
                    for word in ["Laboratorium", "Sprawdzenia", "Ustawienia"] {
                        assert!(shown.contains(word), "{shown}");
                    }
                }
            }
        });
    }
}
