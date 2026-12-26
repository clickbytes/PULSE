use eframe::egui;
use egui_kittest::{kittest::Queryable, Harness};
use pulse_ui::PulseApp;
use std::path::Path;
mod menu_line;
mod support;

#[test]
fn committed_record_opens_existing_inspector() {
    let (tmp, repo) = support::clone_bundle("half-life-3");
    let sha = pulse::git::Git::open(&repo)
        .unwrap()
        .commit("HEAD")
        .unwrap();
    let path = tmp.path().join("local.json");
    std::fs::write(
        &path,
        serde_json::json!({"notebook":{"provider":"git","path":repo}}).to_string(),
    )
    .unwrap();
    let mut app = PulseApp::new(None);
    app.open_solution(
        Path::new("../docs/examples/solution/single.solution.json"),
        &path,
    );
    let mut h = Harness::builder()
        .with_size(egui::vec2(1420., 950.))
        .with_accessibility_check(false)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    for _ in 0..400 {
        h.step();
        if h.query_all_by_label_contains("1 of 1 folders found")
            .next()
            .is_some()
        {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    h.run();
    h.get_by_label("1 of 1 folders found");
    // Search and its document list live in Find.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
    h.run();
    let record = "C-0001 · Obserwacje · notebook";
    h.get_by_label(record).scroll_to_me();
    h.run();
    h.get_by_label(record).click();
    h.run();
    h.get_by_label("Inspect Git record").click();
    h.step();
    h.step();
    assert_eq!(
        h.state().model.ui.revision,
        pulse::view::RevSpec::Commit(sha)
    );
    assert_eq!(h.state().model.ui.selected.as_deref(), Some("C-0001"));
}

#[test]
fn records_round_trip_uses_the_project_and_captured_commit_even_with_a_shared_alias() {
    let (first_temp, first) = support::clone_bundle_as("half-life-3", "first");
    let (_second_temp, second) = support::clone_bundle_as("half-life-3", "second");
    let git = pulse::git::Git::open(&second).unwrap();
    let latest = git.commit("HEAD").unwrap();
    let captured = git.commit("HEAD~1").unwrap();
    let checkout = |reference: &str| {
        let output = std::process::Command::new("git")
            .arg("-C")
            .arg(&second)
            .args(["checkout", "--quiet", reference])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    };
    checkout(&captured);

    let manifest = first_temp.path().join("research.solution.json");
    let mapping = first_temp.path().join("local.json");
    std::fs::write(
        &manifest,
        serde_json::json!({
            "formatVersion": 1, "framework": "research-boilerplate",
            "labId": "lab", "solutionId": "records-round-trip", "entry": "group",
            "repositories": [{"id": "first", "name": "First"}, {"id": "second", "name": "Second"}],
            "nodes": [
                {"id": "group", "kind": "group", "name": "Lab", "children": ["a", "b"]},
                {"id": "a", "kind": "research", "name": "First study",
                 "bindings": [{"repo": "first", "role": "main", "root": "."}]},
                {"id": "b", "kind": "research", "name": "Second study",
                 "bindings": [{"repo": "second", "role": "main", "root": "."}]}
            ]
        })
        .to_string(),
    )
    .unwrap();
    std::fs::write(
        &mapping,
        serde_json::json!({
            "first": {"provider": "git", "path": first},
            "second": {"provider": "git", "path": second}
        })
        .to_string(),
    )
    .unwrap();
    let mut app = PulseApp::new(None);
    app.open_solution(&manifest, &mapping);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1440., 960.))
        .with_max_steps(20)
        .with_accessibility_check(false)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);

    let open_alias = |h: &mut Harness<'_, PulseApp>, key: &str, caption: &str| {
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
        h.run();
        h.get_by_label("Search research").focus();
        h.run();
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
        h.event(egui::Event::Text(key.into()));
        for _ in 0..800 {
            h.step();
            if h.query_by_label(caption).is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        h.get_by_label(caption).click();
        h.run();
    };
    let assert_record = |h: &mut Harness<'_, PulseApp>, revision: &str| {
        let expected = pulse::view::RevSpec::Commit(revision.to_owned());
        for _ in 0..800 {
            h.step();
            if let Some((loaded, answer)) = h.state().model.records.get("C-0001") {
                assert_eq!(loaded, &expected);
                let record = answer.as_ref().unwrap();
                assert_eq!(record.commit, pulse::git::Git::short(revision));
                assert!(matches!(record.presence, pulse::view::Presence::Present));
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        panic!("Records did not load C-0001 at {revision}");
    };
    for _ in 0..800 {
        h.step();
        if h.query_by_label("2 of 2 folders found").is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    h.get_by_label("2 of 2 folders found");
    // Search and its document list live in Find.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
    h.run();
    h.get_by_label("Whole solution").click();
    h.run();
    open_alias(
        &mut h,
        "lab/b/second/claims/C-0001.md",
        "C-0001 · Second study · second",
    );
    h.get_by_label("second / claims/C-0001.md");
    checkout("main");
    assert_eq!(git.commit("HEAD").unwrap(), latest);
    assert_ne!(latest, captured);

    h.get_by_label("Inspect Git record").click();
    h.run_steps(2);
    assert_eq!(h.state().model.repo.as_deref(), Some(second.as_path()));
    assert_eq!(
        h.state().model.ui.revision,
        pulse::view::RevSpec::Commit(captured.clone())
    );
    assert_eq!(h.state().model.ui.selected.as_deref(), Some("C-0001"));
    assert_record(&mut h, &captured);
    h.get_by_label("Back to Research").click();
    h.run();
    h.get_by_label("second / claims/C-0001.md");
    assert!(h.get_by_label("Inspect Git record").is_focused());

    open_alias(
        &mut h,
        "lab/a/first/claims/C-0001.md",
        "C-0001 · First study · first",
    );
    h.get_by_label("first / claims/C-0001.md");
    h.get_by_label("Inspect Git record").click();
    h.run_steps(2);
    assert_eq!(h.state().model.repo.as_deref(), Some(first.as_path()));
    assert_eq!(
        h.state().model.ui.revision,
        pulse::view::RevSpec::Commit(latest.clone())
    );
    assert_eq!(h.state().model.ui.selected.as_deref(), Some("C-0001"));
    assert_record(&mut h, &latest);
    h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowLeft);
    h.run();
    h.get_by_label("first / claims/C-0001.md");
    assert!(h.get_by_label("Inspect Git record").is_focused());
}

fn demo(width: f32) -> Harness<'static, PulseApp> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/examples/solution");
    let tmp = tempfile::tempdir().unwrap();
    let mut map: pulse::solution::Mapping =
        serde_json::from_slice(&std::fs::read(root.join("local.json")).unwrap()).unwrap();
    for m in map.values_mut() {
        m.path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join(&m.path);
    }
    let local = tmp.path().join("map.json");
    std::fs::write(&local, serde_json::to_string(&map).unwrap()).unwrap();
    let mut app = PulseApp::new(None);
    app.open_solution(&root.join("research.solution.json"), &local);
    let mut h = Harness::builder()
        .with_size(egui::vec2(width, 860.))
        .with_accessibility_check(false)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    for _ in 0..200 {
        h.step();
        if h.query_all_by_label_contains("3 of 3 folders found")
            .next()
            .is_some()
        {
            h.run();
            return h;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    panic!("did not load demo")
}
/// A lab without experiments opens on its Start tab; closing it shows the overview.
fn close_start(h: &mut Harness<'static, PulseApp>) {
    h.get_by_label("Tab · Start");
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::W);
    h.run();
    assert!(h.query_by_label("Tab · Start").is_none());
}
#[test]
fn equal_file_counts_have_separate_disclosures() {
    let mut h = demo(1420.);
    h.get_by_label("Session, checksums and files").click();
    h.run();
    assert_eq!(h.query_all_by_label("Files · 1").count(), 2);
    h.query_all_by_label("Files · 1").next().unwrap().click();
    h.run();
    h.get_by_label("study/claims/C-0013.md");
    assert_eq!(
        h.query_all_by_label("series/a/latency.samples.json")
            .count(),
        0
    );
}
#[test]
fn filtering_keeps_inverse_relationship_counts() {
    let mut h = demo(1420.);
    close_start(&mut h);
    h.query_all_by_label_contains("C-0013 · Opóźnienia")
        .next()
        .unwrap()
        .click();
    h.run();
    h.get_by_label("Relationships · 4").click();
    h.run();
    h.get_by_label("To · Measurement · 1").click();
    h.run();
    h.get_by_label("From · Mention · 1");
    h.get_by_label("To · Mention · 1");
    h.get_by_label("From · Membership · 1");
    assert_eq!(h.query_all_by_label("Revision").count(), 1);
}
#[test]
fn wide_navigation() {
    let mut h = demo(1420.);
    close_start(&mut h);
    h.get_by_label("Research overview");
    h.query_all_by_label_contains("C-0013 · Opóźnienia")
        .next()
        .unwrap()
        .click();
    h.run();
    h.get_by_label("18.4 ms");
    h.get_by_label_contains("Shared measurement");
    h.get_by_label("Samples · absolute magnitude").click();
    h.run();
    // The row lies below the fold of the page, where a pointer would hit the bottom panel.
    h.get_by_label_contains("A-02").scroll_to_me();
    h.run();
    h.get_by_label_contains("A-02").click();
    h.run();
    h.get_by_label_contains("Selected sample");
    menu_line::reveal(&mut h, "PL / EN");
    h.get_by_label("PL / EN").click();
    h.run();
    h.get_by_label("Mediana");
    h.get_by_label("Wstecz").click();
    h.run();
    assert_eq!(h.query_all_by_label_contains("Wybrana próbka").count(), 0);
}

#[test]
fn temporary_setup_and_widgets_are_reversible() {
    let mut h = demo(1300.);
    close_start(&mut h);
    h.get_by_label("Setup").click();
    h.run();
    h.get_by_label("Local copies");
    h.get_by_label("Apply mappings");
    h.get_by_label("Research").click();
    h.run();
    h.get_by_label("Research overview");
    menu_line::reveal(&mut h, "Projects");
    // Details of the lab has a row of the same name; the menu line is the button.
    h.get_by_role_and_label(egui::accesskit::Role::Button, "Projects")
        .click();
    h.run();
    h.get_by_label("Research solution…").click();
    h.run();
    h.get_by_label("Research overview");
}
#[test]
fn narrow_drawer() {
    let mut h = demo(560.);
    close_start(&mut h);
    h.get_by_label("Browse").click();
    h.run();
    // Search and its document list live in Find.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
    h.run();
    h.get_by_label_contains("C-0013 · Replikacja")
        .scroll_to_me();
    h.run();
    h.get_by_label_contains("C-0013 · Replikacja").click();
    h.run();
    h.get_by_label("18.4 ms");
    h.get_by_label("Back").click();
    h.run();
    h.get_by_label("Research overview");
}
