//! The tools in the head of Details (open, quick look, where used), and the buttons under
//! Details where a folder or a window without that head keeps them.
use eframe::egui::{self, accesskit::Role, Key, Modifiers};
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness, Node,
};
use pulse_ui::PulseApp;
use std::{fs, path::Path, time::Duration};

#[allow(dead_code)]
#[path = "workbench_narrow/window.rs"]
mod narrow;

type Window = Harness<'static, PulseApp>;

const CLAIM: &str = "C-017@2";
const CLAIM_TAB: &str = "Claim tab · C-017@2";
const TOOLS: [&str; 3] = ["Open selected item", "Peek selected item", "Find uses"];

/// The demo lab in a 1440 by 900 window.
fn wide() -> (tempfile::TempDir, Window) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let examples = root.join("docs/examples/experiments");
    let temp = tempfile::tempdir().unwrap();
    let map = temp.path().join("local.json");
    let mut mapping: pulse::solution::Mapping =
        serde_json::from_slice(&fs::read(examples.join("local.json")).unwrap()).unwrap();
    for entry in mapping.values_mut() {
        entry.path = root.join(&entry.path);
    }
    fs::write(&map, serde_json::to_vec(&mapping).unwrap()).unwrap();
    let mut app = PulseApp::new(None);
    app.open_solution(&examples.join("history.solution.json"), &map);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1440., 900.))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(30)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    for _ in 0..400 {
        h.step();
        if h.query_by_label("Local copies").is_some() && h.query_by_label("Palette").is_none() {
            h.get_by_label("Research").click();
            h.run();
        }
        if h.query_by_label("Palette").is_some() {
            h.run();
            return (temp, h);
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("Workbench did not mount the solution");
}

fn count(h: &Window, label: &str) -> usize {
    h.query_all_by_label(label).count()
}

fn button<'a>(h: &'a Window, label: &'a str) -> Node<'a> {
    h.query_all_by_label(label)
        .filter(|node| node.accesskit_node().role() == Role::Button)
        .min_by(|a, b| a.rect().left().total_cmp(&b.rect().left()))
        .unwrap_or_else(|| panic!("No button named {label}"))
}

fn click(h: &mut Window, label: &str) {
    button(h, label).scroll_to_me();
    h.run();
    button(h, label).click();
    h.run();
}

/// The tree filter is typed in Find; the Lab tree then shows the matching rows.
fn filter(h: &mut Window, value: &str) {
    click(h, "Find panel");
    h.get_by_label("Filter tree").focus();
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    h.event(egui::Event::Text(value.into()));
    h.run();
    click(h, "Lab panel");
}

/// The claim selected in the tree and not opened, with its three tools once each.
fn claim_selected() -> (tempfile::TempDir, Window) {
    let (temp, mut h) = wide();
    // The window opens with the claim in a tab; these tests start with it closed.
    assert_eq!(count(&h, CLAIM_TAB), 1);
    h.key_press_modifiers(Modifiers::COMMAND, Key::W);
    h.run();
    filter(&mut h, "entire restricted interval");
    click(&mut h, CLAIM);
    assert_eq!(count(&h, CLAIM_TAB), 0);
    for name in TOOLS {
        assert_eq!(count(&h, name), 1, "{name}");
    }
    (temp, h)
}

#[test]
fn the_open_tool_opens_the_page_of_the_selected_claim() {
    let (_temp, mut h) = claim_selected();
    click(&mut h, "Open selected item");
    h.get_by_label(CLAIM_TAB);
}

#[test]
fn the_peek_tool_shows_the_quick_look_without_opening_a_tab() {
    let (_temp, mut h) = claim_selected();
    click(&mut h, "Peek selected item");
    h.get_by_label("Quick look");
    assert_eq!(count(&h, CLAIM_TAB), 0);
}

#[test]
fn the_uses_tool_shows_the_map_of_the_claim() {
    let (_temp, mut h) = claim_selected();
    assert_eq!(count(&h, "Map of connections"), 0);
    click(&mut h, "Find uses");
    h.get_by_label("Map of connections");
}

#[test]
fn a_folder_keeps_its_buttons_and_the_tool_alone_has_the_shared_name() {
    let (_temp, mut h) = wide();
    click(&mut h, "Files");
    filter(&mut h, "seed-data");
    button(&h, "seed-data").focus();
    h.run();
    h.key_press(Key::ArrowRight);
    h.run();
    h.get_by_label("Folder in SEED");
    for name in TOOLS {
        assert_eq!(count(&h, name), 1, "{name}");
    }
    // "Choose another folder" is written on the button that opens the setup of the source.
    assert_eq!(count(&h, "Show its files"), 1);
    assert_eq!(count(&h, "Open source setup"), 1);
}

#[test]
fn a_narrow_window_has_no_head_and_keeps_the_buttons_under_details() {
    let files = narrow::files(false);
    let mut h = narrow::window(&files);
    if !narrow::has(&h, "Collapse all") {
        narrow::click(&mut h, "Lab panel");
    }
    h.query_all_by_label("SEED")
        .find(narrow::is_control)
        .expect("the project row")
        .click();
    narrow::settle(&mut h);
    assert!(!narrow::has(&h, "Hide panel · Details"));
    for name in TOOLS {
        let buttons = h
            .query_all_by_label(name)
            .filter(|node| node.accesskit_node().role() == Role::Button)
            .count();
        assert_eq!(buttons, 1, "{name}");
    }
}

fn disabled(h: &Window, label: &str) -> bool {
    button(h, label).accesskit_node().is_disabled()
}

/// The head reads what the pane said in the pass before.
fn settle(h: &mut Window) {
    h.run();
    h.run();
}

/// A result has a page and a quick look, and no map of its uses. Selected, not opened.
fn result_selected() -> (tempfile::TempDir, Window) {
    let (temp, mut h) = wide();
    filter(&mut h, "F-057");
    click(&mut h, "F-057");
    settle(&mut h);
    for name in TOOLS {
        assert_eq!(count(&h, name), 1, "{name}");
    }
    (temp, h)
}

#[test]
fn every_tool_can_be_pressed_for_a_claim() {
    let (_temp, mut h) = claim_selected();
    settle(&mut h);
    for name in TOOLS {
        assert!(!disabled(&h, name), "{name}");
    }
}

#[test]
fn a_result_has_no_uses_to_find() {
    let (_temp, h) = result_selected();
    assert!(!disabled(&h, "Open selected item"));
    assert!(!disabled(&h, "Peek selected item"));
    assert!(disabled(&h, "Find uses"));
}

#[test]
fn a_tool_that_cannot_be_pressed_opens_nothing() {
    let (_temp, mut h) = result_selected();
    let tabs = |h: &Window| h.query_all_by_label_contains(" tab · ").count();
    let before = tabs(&h);
    assert_eq!(count(&h, "Map of connections"), 0);
    click(&mut h, "Find uses");
    settle(&mut h);
    assert_eq!(tabs(&h), before);
    assert_eq!(count(&h, "Map of connections"), 0);
}
