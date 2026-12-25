use eframe::egui;
use egui_kittest::{kittest::Queryable, Harness};
use pulse_ui::PulseApp;
use serde_json::json;
use std::{fs, time::Duration};

type Window = Harness<'static, PulseApp>;

fn until(h: &mut Window, condition: impl Fn(&Window) -> bool) {
    for _ in 0..800 {
        h.step();
        if condition(h) {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("expected Browser result did not become visible");
}

fn query(h: &mut Window, value: &str) {
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.event(egui::Event::Text(value.into()));
    h.step();
}

#[test]
fn latest_large_query_replaces_visible_hits_without_stealing_keyboard_focus() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("papers");
    let claims = source.join("claims");
    fs::create_dir_all(&claims).unwrap();
    for (id, label, value) in [
        ("C-0001", "First observation", "Ślad poprzedni"),
        ("C-0002", "Current observation", "Ślad bieżący"),
    ] {
        let text = "Pomiary i wariancja w projekcie.\n".repeat(4_000);
        fs::write(
            claims.join(format!("{id}.md")),
            format!("---\nid: {id}\nkind: claim\ntitle: {label}\n---\n\n## Statement\n\n{text}\n{value}"),
        )
        .unwrap();
    }
    let manifest = dir.path().join("research.solution.json");
    let mapping = dir.path().join("local.json");
    fs::write(
        &manifest,
        json!({
            "formatVersion": 1, "framework": "research-boilerplate",
            "labId": "lab", "solutionId": "browser", "entry": "study",
            "repositories": [{"id": "claims", "name": "Claims"}],
            "nodes": [{"id": "study", "name": "Study", "kind": "research",
                       "bindings": [{"repo": "claims", "role": "main", "root": "."}]}],
            "widgets": ["overview"]
        })
        .to_string(),
    )
    .unwrap();
    fs::write(
        &mapping,
        json!({"claims": {"provider": "folder", "path": source}}).to_string(),
    )
    .unwrap();

    let mut app = PulseApp::new(None);
    app.open_solution(&manifest, &mapping);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1440., 960.))
        .with_accessibility_check(true)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    until(&mut h, |h| h.query_by_label("Find panel").is_some());
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
    h.step();
    until(&mut h, |h| h.query_by_label("Documents · 2").is_some());
    h.get_by_label("Search research").focus();
    h.step();
    query(&mut h, "ŚLAD POPRZEDNI");
    until(&mut h, |h| h.query_by_label("Documents · 1").is_some());
    h.get_by_label("C-0001 · Study · claims");

    query(&mut h, "Pomiary");
    query(&mut h, "ŚLAD BIEŻĄCY");
    assert!(h.query_by_label("C-0001 · Study · claims").is_none());
    until(&mut h, |h| {
        h.query_by_label("C-0002 · Study · claims").is_some()
    });
    h.get_by_label("Documents · 1");
    assert!(h.query_by_label("C-0001 · Study · claims").is_none());
    assert!(h.get_by_label("Search research").is_focused());
}
