//! The hover card opened from a reference on the claim page.
use eframe::egui::{self, accesskit::Role, Key, Modifiers};
use egui_kittest::{kittest::Queryable, Harness, Node};
use pulse_ui::PulseApp;
use std::{path::Path, time::Duration};

type Window = Harness<'static, PulseApp>;

fn claim_page() -> Window {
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
        .with_size(egui::vec2(1440., 960.))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(30)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    expect(&mut h, "Palette");
    h.key_press_modifiers(Modifiers::COMMAND, Key::P);
    h.run();
    h.event(egui::Event::Text("C-017".into()));
    h.run();
    h.key_press(Key::Enter);
    h.run();
    expect(&mut h, "Claim tab · C-017@2");
    h
}

fn expect(h: &mut Window, text: &str) {
    for _ in 0..400 {
        h.step();
        if h.query_all_by_label_contains(text).next().is_some() {
            h.run();
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("\"{text}\" did not appear");
}

/// The link on the page, which stands to the right of any row of the tree.
fn result_link(h: &Window) -> Node<'_> {
    h.query_all_by_role_and_label(Role::Link, "F-057")
        .max_by(|a, b| a.rect().left().total_cmp(&b.rect().left()))
        .expect("a link to F-057")
}

#[test]
fn a_result_on_the_claim_page_shows_its_card_and_gets_the_focus_back() {
    let mut h = claim_page();
    assert!(h.query_by_label("Exact words").is_none());
    result_link(&h).focus();
    h.run_steps(90);
    h.get_by_label("Exact words");
    h.get_by_label("Disagrees with claim C-017, version 2");
    h.key_press(Key::Escape);
    h.run_steps(5);
    assert!(h.query_by_label("Exact words").is_none());
    assert!(result_link(&h).is_focused());
}
