use super::super::table::{Cell, Column};
use super::*;
use eframe::egui::{accesskit::Role, Key};
use egui_kittest::{kittest::NodeT, kittest::Queryable, Harness};

fn harness(width: f32, height: f32) -> Harness<'static> {
    harness_with(width, height, Style::default())
}

fn harness_with(width: f32, height: f32, style: Style) -> Harness<'static> {
    let mut h = Harness::builder()
        .with_size(vec2(width, height))
        .with_context_setup(theme::apply)
        .build_ui(move |ui| {
            let screen = ui.ctx().content_rect();
            ui.painter().rect_filled(screen, 0.0, theme::PANEL());
            page::claim(ui, style);
        });
    h.run();
    h
}

const CAPTION: &str = "Claim C-017 · version 2 · current since step R-023";
const TABLE_CAPTION: &str = "Table 1. Results that bear on version 2 of the claim. [b]";
const NOTE_B: &str = "Only described in the history file. PULSE has not run it.";

#[test]
fn title_text_table_and_notes_share_one_left_edge_in_a_column_in_the_middle() {
    for width in [300.0, 600.0, 1000.0] {
        let h = harness(width, 3200.0);
        let left = h.get_by_label(CAPTION).rect().left();
        let edges = [
            h.get_by_label("Follows exp(s) within 0.2%").rect().left(),
            h.get_by_label_contains("Summary.").rect().left(),
            h.get_by_label("1").rect().left(),
            h.get_by_label(TABLE_CAPTION).rect().left(),
            h.get_by_label("Result").rect().left(),
            h.get_all_by_label("a").next().unwrap().rect().left(),
            h.get_all_by_label("b").next().unwrap().rect().left(),
        ];
        for (which, edge) in edges.into_iter().enumerate() {
            assert!(
                (edge - left).abs() < 1.0,
                "at width {width} part {which} is at {edge}, the caption at {left}"
            );
        }
        // The harness keeps 8 around the page.
        let column = (width - 16.0 - 64.0).min(600.0);
        assert!(
            (left - (width - column) / 2.0).abs() < 1.5,
            "{width}: {left}"
        );
    }
}

#[test]
fn nothing_leaves_the_column() {
    for width in [300.0, 600.0, 1000.0] {
        let h = harness(width, 3200.0);
        let column = (width - 16.0 - 64.0_f32).min(600.0);
        let right = (width + column) / 2.0 + 1.0;
        let mut seen = 0;
        for node in h.root().children_recursive() {
            let node = node.accesskit_node();
            let Some(bounds) = node.raw_bounds() else {
                continue;
            };
            if matches!(node.role(), Role::Label | Role::Link | Role::Heading) {
                // The keyboard ring of a reference is inside the node; the drawing is its own.
                assert!(
                    bounds.x1 as f32 <= right,
                    "{width}: {:?} {:?} {bounds:?}",
                    node.label(),
                    node.value()
                );
                seen += 1;
            }
        }
        assert!(seen > 40, "{seen}");
    }
}

/// Two short pages that differ only in having an end part.
fn small(width: f32, with_end: bool) -> Harness<'static> {
    let mut h = Harness::builder()
        .with_size(vec2(width, 900.0))
        .with_context_setup(theme::apply)
        .build_ui(move |ui| {
            let style = Style::default();
            let text = style.text();
            let body = |ui: &mut Ui| {
                paragraph(ui, &[Piece::Text("Above the summary.")], &text);
                beside_level(ui);
                paragraph(ui, &[Piece::Text("Summary of the page.")], &text);
            };
            if with_end {
                document_with_end(ui, &style, body, |ui, end| {
                    section(ui, end, "", "References", |ui| {
                        paragraph(ui, &[Piece::Text("One reference.")], &end.small_text(false));
                    });
                });
            } else {
                document(ui, &style, body);
            }
        });
    h.run();
    h
}

/// The harness keeps 8 around the page.
const AROUND: f32 = 16.0;

#[test]
fn a_page_keeps_one_left_edge_with_and_without_an_end_part() {
    for room in [300.0, 712.0, 1100.0, 1199.0, 1200.0, 1700.0] {
        let edge = |with_end| {
            let h = small(room + AROUND, with_end);
            h.get_by_label("Summary of the page.").rect().left()
        };
        assert!((edge(true) - edge(false)).abs() < 0.5, "{room}");
    }
}

#[test]
fn the_end_part_is_beside_the_text_from_beside_from_and_under_it_below() {
    for (room, beside) in [
        (1100.0, false),
        (1199.0, false),
        (1200.0, true),
        (1700.0, true),
    ] {
        let h = small(room + AROUND, true);
        let summary = h.get_by_label("Summary of the page.").rect();
        let head = h.get_by_role_and_label(Role::Heading, "References").rect();
        if beside {
            // The column, the gap, the line and the room inside it; level with the summary.
            let left = summary.left() + 600.0 + 48.0 + 25.0;
            assert!((head.left() - left).abs() < 1.0, "{room}: {head:?}");
            assert!((head.top() - summary.top()).abs() < 1.0, "{room}: {head:?}");
            // Both together stand in the middle.
            let edge = 8.0 + (room - 928.0) / 2.0;
            assert!((summary.left() - edge).abs() < 1.0, "{room}: {summary:?}");
        } else {
            assert!(
                (head.left() - summary.left()).abs() < 1.0,
                "{room}: {head:?}"
            );
            assert!(head.top() > summary.bottom(), "{room}: {head:?}");
        }
    }
}

#[test]
fn nothing_leaves_the_page() {
    for room in [300.0, 712.0, 1100.0, 1700.0] {
        let h = harness(room + AROUND, 3200.0);
        let mut seen = 0;
        for node in h.root().children_recursive() {
            let node = node.accesskit_node();
            let Some(bounds) = node.raw_bounds() else {
                continue;
            };
            if matches!(node.role(), Role::Label | Role::Link | Role::Heading) {
                assert!(
                    bounds.x0 as f32 >= 7.0 && bounds.x1 as f32 <= room + 9.0,
                    "{room}: {:?} {:?} {bounds:?}",
                    node.label(),
                    node.value()
                );
                seen += 1;
            }
        }
        assert!(seen > 40, "{seen}");
    }
}

#[test]
fn the_keyboard_goes_down_the_page_in_reading_order() {
    // Under the text (1000) and beside it (1700) the end part comes last.
    for width in [1000.0, 1700.0] {
        keyboard(width);
    }
}

fn keyboard(width: f32) {
    let mut h = harness(width, 3200.0);
    let row = "F-042 Coarse grid · 9 of 17 · 0.16% · 0.2% · supports";
    let want = ["Judge", "More", "F-057", "F-042", row];
    let mut got = Vec::new();
    for _ in 0..13 {
        h.key_press(Key::Tab);
        h.run();
        let focused = h
            .root()
            .children_recursive()
            .find(|node| node.accesskit_node().is_focused())
            .and_then(|node| {
                node.accesskit_node()
                    .label()
                    .or(node.accesskit_node().value())
            });
        got.push(focused.unwrap_or_default());
    }
    assert_eq!(got[..5], want, "{got:?}");
    assert_eq!(got[6], "Difference from exp(s) at each point", "{got:?}");
    assert_eq!(
        got[7..],
        ["D-031", "F-057", "F-042", "F-057", "D-031", "H-03"],
        "{got:?}"
    );
}

#[test]
fn every_part_has_its_name() {
    let h = harness(1000.0, 3200.0);
    for heading in [
        "Follows exp(s) within 0.2%",
        "What it says",
        "How it is tested",
        "For and against",
        "Limits",
        "References",
    ] {
        h.get_by_role_and_label(Role::Heading, heading);
    }
    h.get_by_label("Challenged: a result disagrees");
    h.get_by_label("100 × (measured / exp(s) − 1)");
    h.get_by_label("(1)");
    h.get_by_label(TABLE_CAPTION);
    h.get_by_label("Largest difference");
    h.get_by_role_and_label(Role::Link, "H-03");
    h.get_by_label(NOTE_B);
}

/// The claim page in the readable theme, with a page area as wide as the mockup's at windows of
/// 1440 and 1920, and in a narrow one.
#[cfg(feature = "snapshots")]
#[test]
fn snapshots_of_the_claim_page_readable() {
    theme::with_local(theme::readable(), || {
        let mut results = egui_kittest::SnapshotResults::new();
        for (name, width, height) in [
            ("claim_page_readable_1440", 1074.0, 1900.0),
            ("claim_page_readable_1920", 1554.0, 1700.0),
            ("claim_page_readable_narrow", 556.0, 2300.0),
        ] {
            let mut h = harness(width, height);
            results.add(h.try_snapshot(name));
        }
    });
}

/// Pictures of the trial page, for a person to look at. It sets the theme of the whole process, so
/// it runs alone: `PULSE_PICTURES=<folder> cargo test -p pulse-ui --features snapshots --lib
/// pictures_of_the_claim_page -- --ignored`.
#[cfg(feature = "snapshots")]
#[test]
#[ignore = "writes pictures and sets the theme of the process"]
fn pictures_of_the_claim_page() {
    let Ok(folder) = std::env::var("PULSE_PICTURES") else {
        return;
    };
    let neutral = theme::Theme::from_json(
        r##"{"colors":{"chrome":"#121212","panel":"#1e1e1e","raised":"#282828",
        "overlay":"#323232","hover":"#363636","selected":"#3a3558","line":"#3a3a3a",
        "line_strong":"#5a5a5a","text":"#ececec","text_2":"#cfcfcf","text_3":"#a8a8a8",
        "text_disabled":"#929292"}}"##,
    )
    .unwrap();
    for (name, theme) in [("present", theme::Theme::default()), ("neutral", neutral)] {
        theme::set(theme);
        for (width, height) in [(1076.0, 1500.0), (756.0, 900.0), (1076.0, 2100.0)] {
            let mut h = harness(width, height);
            h.render()
                .unwrap()
                .save(format!("{folder}/claim-{name}-{width}x{height}.png"))
                .unwrap();
        }
    }
    theme::set(theme::Theme::default());
}

/// The claim page in the typefaces and on the grounds there are to choose from. It runs alone, as
/// the picture test above does. `PULSE_SERIF` is a folder with `Literata-17-400.ttf` and
/// `Literata-17-500.ttf`, instances of the variable font (OFL), which is not in the repository.
#[cfg(feature = "snapshots")]
#[test]
#[ignore = "writes pictures and sets the theme of the process"]
fn pictures_of_the_typefaces_and_grounds() {
    let (Ok(folder), Ok(serif)) = (
        std::env::var("PULSE_PICTURES"),
        std::env::var("PULSE_SERIF"),
    ) else {
        return;
    };
    const GREY: &str = r##""chrome":"#121212","panel":"#1e1e1e","raised":"#282828",
        "overlay":"#323232","line":"#3a3a3a","line_strong":"#5a5a5a""##;
    const VIOLET: &str = r##""chrome":"#121116","panel":"#1f1d26","raised":"#292732",
        "overlay":"#33303f","line":"#3c3949","line_strong":"#5c586c""##;
    const REST: &str = r##""hover":"#363636","selected":"#3a3558","text":"#ececec",
        "text_2":"#cfcfcf","text_3":"#a8a8a8","text_disabled":"#929292""##;
    let small = Style {
        column: 560.0,
        reading: Type {
            size: 16.0,
            line: 24.0,
        },
        ..Style::default()
    };
    let variants = [
        ("inter17-grey", GREY, false, Style::default()),
        ("inter17-violet", VIOLET, false, Style::default()),
        ("inter16-grey", GREY, false, small),
        ("literata17-grey", GREY, true, Style::default()),
        ("literata17-violet", VIOLET, true, Style::default()),
    ];
    for (name, ground, literata, style) in variants {
        let mut theme =
            theme::Theme::from_json(&format!("{{\"colors\":{{{ground},{REST}}}}}")).unwrap();
        if literata {
            theme.fonts.body.face = format!("{serif}/Literata-17-400.ttf");
            theme.fonts.title.face = format!("{serif}/Literata-17-500.ttf");
        }
        theme::set(theme);
        let start = std::time::Instant::now();
        let mut h = harness_with(1076.0, 900.0, style);
        println!("{name}: first frames {:?}", start.elapsed());
        let errors = crate::fonts::last_installed().errors;
        assert!(errors.is_empty(), "{errors:?}");
        h.render()
            .unwrap()
            .save(format!("{folder}/{name}-1076x900.png"))
            .unwrap();
    }
    theme::set(theme::Theme::default());
}

#[test]
fn a_row_that_opens_nothing_is_read_and_not_pressed() {
    use eframe::egui::accesskit::Role;
    let mut frames = 0;
    let mut h = Harness::builder()
        .with_size(egui::vec2(600.0, 300.0))
        .build_ui_state(
            move |ui, opened: &mut Vec<usize>| {
                theme::apply(ui.ctx());
                frames += 1;
                if frames < 2 {
                    ui.ctx().request_repaint();
                    return;
                }
                let columns = ["Result", "It says"].map(|title| Column {
                    title,
                    right: false,
                });
                let cell = |words| Cell {
                    words,
                    ink: None,
                    sign: None,
                };
                let rows = [
                    vec![cell("View coarse"), cell("No result")],
                    vec![cell("F-057"), cell("Disagrees")],
                ];
                let style = Style::default();
                opened.extend(table_opening(ui, &style, &columns, &rows, |row| row == 1));
            },
            Vec::new(),
        );
    h.run();
    assert_eq!(h.query_all_by_role(Role::Link).count(), 1);
    h.get_by_role_and_label(Role::Link, "F-057 · Disagrees");
    let read = h.get_by_role_and_label(Role::Label, "View coarse").rect();
    h.get_by_role_and_label(Role::Label, "No result");

    h.hover_at(read.center());
    h.run();
    let hover = theme::HOVER();
    let ground = h
        .output()
        .shapes
        .iter()
        .any(|clipped| matches!(&clipped.shape, egui::Shape::Rect(rect) if rect.fill == hover));
    assert!(!ground, "no ground under the pointer");
    h.get_by_role_and_label(Role::Label, "View coarse").click();
    h.run();
    // The only Tab stop is the row that opens something.
    for _ in 0..3 {
        h.key_press(egui::Key::Tab);
        h.run();
        h.key_press(egui::Key::Enter);
        h.run();
    }
    assert!(h.state().iter().all(|row| *row == 1), "{:?}", h.state());
    assert!(!h.state().is_empty());
}
