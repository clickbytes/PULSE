//! Where the panels of the two places start: heads and rows at the edges, sentences and buttons
//! 12 px in (`design/mockup/workbench/viewer/style/places.css`).
use eframe::egui::{self, Key, Modifiers};
use egui_kittest::{kittest::Queryable, Harness};
use pulse_ui::PulseApp;
use std::{path::Path, time::Duration};

type Window = Harness<'static, PulseApp>;

/// At 1440×900: the rail ends at 64 and the left panel is 300 wide with its 1 px line
/// (`look::workbench::frame`); the bottom panel starts behind that line.
const LEFT: f32 = 64.0;
const LEFT_END: f32 = 363.0;
const BOTTOM_LEFT: f32 = 364.0;
/// Under this line stands the bottom panel and no head of the window.
const BOTTOM_TOP: f32 = 600.0;
const INSET: f32 = 12.0;
const CLAIM_TAB: &str = "Claim tab · C-017@2";

/// The window as the program draws it: the test harness alone puts 8 px around a ui.
fn whole(ui: &mut egui::Ui, app: &mut PulseApp) {
    let rect = ui.ctx().content_rect();
    let mut window = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    window.set_clip_rect(rect);
    app.draw(&mut window);
}

fn demo() -> Window {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let examples = root.join("docs/examples/experiments");
    let mut mapping: pulse::solution::Mapping =
        serde_json::from_slice(&std::fs::read(examples.join("local.json")).unwrap()).unwrap();
    for entry in mapping.values_mut() {
        entry.path = root.join(&entry.path);
    }
    let map = tempfile::NamedTempFile::new().unwrap();
    serde_json::to_writer(map.as_file(), &mapping).unwrap();
    let mut app = PulseApp::new(None);
    app.open_solution(&examples.join("history.solution.json"), map.path());
    let mut h = Harness::builder()
        .with_size(egui::vec2(1440., 900.))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(30)
        .with_accessibility_check(false)
        .build_ui_state(whole, app);
    expect(&mut h, "Palette");
    h
}

fn expect(h: &mut Window, text: &str) {
    for _ in 0..2000 {
        h.step();
        if h.query_all_by_label_contains(text).next().is_some() {
            h.run();
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("\"{text}\" did not appear");
}

fn press(h: &mut Window, modifiers: Modifiers, key: Key) {
    h.key_press_modifiers(modifiers, key);
    // A spinner over a background read does not fail the test.
    for _ in 0..100 {
        if h.try_run().is_ok() {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("The window did not settle");
}

/// The demo window with this panel shown in its place.
fn shown(panel: &str, marker: &str) -> Window {
    show(demo(), panel, marker)
}

/// Takes away the claim page of the first view, for words that it says too. Start is left.
fn close_first_claim(h: &mut Window) {
    expect(h, CLAIM_TAB);
    h.get_by_label(CLAIM_TAB);
    press(h, Modifiers::COMMAND, Key::W);
    assert!(h.query_by_label(CLAIM_TAB).is_none());
    h.get_by_label("Tab · Start");
}

fn show(mut h: Window, panel: &str, marker: &str) -> Window {
    press(&mut h, Modifiers::COMMAND, Key::P);
    h.event(egui::Event::Text(format!("Show panel · {panel}")));
    h.run();
    press(&mut h, Modifiers::NONE, Key::Enter);
    expect(&mut h, marker);
    h
}

/// The thing with this text in the left panel: a page may say the same words.
fn in_left(h: &Window, text: &str) -> egui::Rect {
    h.query_all_by_label_contains(text)
        .map(|node| node.rect())
        .find(|rect| rect.center().x < LEFT_END && rect.left() >= LEFT - 1.0)
        .unwrap_or_else(|| panic!("\"{text}\" is not in the left panel"))
}

fn in_bottom(h: &Window, text: &str) -> egui::Rect {
    h.query_all_by_label_contains(text)
        .map(|node| node.rect())
        .find(|rect| rect.left() >= BOTTOM_LEFT - 1.0 && rect.top() > BOTTOM_TOP)
        .unwrap_or_else(|| panic!("\"{text}\" is not in the bottom panel"))
}

fn stands_in(rect: egui::Rect, edge: f32) {
    assert!(
        (rect.left() - edge - INSET).abs() <= 1.0,
        "{rect:?} from the edge {edge}"
    );
}

fn spans_the_left_panel(rect: egui::Rect) {
    assert!((rect.left() - LEFT).abs() <= 1.0, "{rect:?}");
    assert!((rect.width() - (LEFT_END - LEFT)).abs() <= 1.0, "{rect:?}");
    assert!((rect.height() - 22.0).abs() <= 0.5, "{rect:?}");
}

#[test]
fn what_changed_has_a_head_from_edge_to_edge_and_its_body_stands_in() {
    let h = shown("What changed", "Since you last looked");
    spans_the_left_panel(in_left(&h, "Since you last looked"));
    stands_in(in_left(&h, "I have seen these"), LEFT);
}

#[test]
fn checks_has_one_head_from_edge_to_edge_and_its_body_stands_in() {
    let h = shown("Checks", "All checks");
    spans_the_left_panel(in_left(&h, "All checks"));
    stands_in(in_left(&h, "Open local checks"), LEFT);
    // A line of the tree runs from edge to edge; its level is inside it (`.check-item`).
    let line = in_left(&h, "View fine · each point against the limit");
    assert!((line.left() - LEFT).abs() <= 1.0, "{line:?}");
    assert!((line.width() - (LEFT_END - LEFT)).abs() <= 1.0, "{line:?}");
}

#[test]
fn find_stands_in_from_the_edge() {
    let h = shown("Find", "Whole solution");
    stands_in(in_left(&h, "Whole solution"), LEFT);
}

#[test]
fn records_stand_in_from_the_edge() {
    // The demo lab writes no records, so there is no folding head to measure: the panel is its
    // label and the centred sentence, which keeps the inset of `look::empty`.
    let h = shown("Records", "No records are written here");
    stands_in(in_left(&h, "Records · "), LEFT);
}

#[test]
fn to_review_stands_in_from_the_edge() {
    let h = shown("To review", "Open review page");
    stands_in(in_left(&h, "Open review page"), LEFT);
}

#[test]
fn decisions_stand_in_from_the_edge() {
    let words = "so assessments of checks are not listed";
    let h = shown("Decisions", words);
    stands_in(in_bottom(&h, words), BOTTOM_LEFT);
}

#[test]
fn to_do_stands_in_from_the_edge() {
    let words = "so queued checks are not listed";
    let h = shown("To do", words);
    stands_in(in_bottom(&h, words), BOTTOM_LEFT);
}

#[test]
fn the_work_log_stands_in_from_the_edge() {
    let words = "so its actions are not listed";
    let h = shown("Log", words);
    stands_in(in_bottom(&h, words), BOTTOM_LEFT);
}

#[test]
fn ai_at_work_stands_in_from_the_edge() {
    let words = "Compare the experiments";
    let h = shown("AI at work", words);
    stands_in(in_bottom(&h, words), BOTTOM_LEFT);
}

#[test]
fn check_results_stand_in_from_the_edge() {
    let words = "does not prove it holds everywhere";
    let mut h = demo();
    close_first_claim(&mut h);
    let h = show(h, "Check results", words);
    stands_in(in_bottom(&h, words), BOTTOM_LEFT);
}
