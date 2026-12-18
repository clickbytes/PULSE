use eframe::egui;
use egui_kittest::{kittest::Queryable, Harness};
use pulse_ui::PulseApp;
use std::path::Path;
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
        if h.query_all_by_label_contains("1 / 1 sources")
            .next()
            .is_some()
        {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    h.run();
    h.get_by_label("1 / 1 sources");
    h.query_all_by_label_contains("C-0001 · Obserwacje")
        .next()
        .unwrap()
        .click();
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
        if h.query_all_by_label_contains("3 / 3 sources")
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
#[test]
fn equal_file_counts_have_separate_disclosures() {
    let mut h = demo(1420.);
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
    h.get_by_label_contains("A-02").click();
    h.run();
    h.get_by_label_contains("Selected sample");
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
    h.get_by_label("Setup").click();
    h.run();
    h.get_by_label("Local copies");
    h.get_by_label("Apply mappings");
    h.get_by_label("Research").click();
    h.run();
    h.get_by_label("Research overview");
    h.get_by_label("Projects").click();
    h.run();
    h.get_by_label("Research solution…").click();
    h.run();
    h.get_by_label("Research overview");
}
#[test]
fn narrow_drawer() {
    let mut h = demo(560.);
    h.get_by_label("Browse").click();
    h.run();
    h.get_by_label_contains("C-0013 · Replikacja").click();
    h.run();
    h.get_by_label("18.4 ms");
    h.get_by_label("Back").click();
    h.run();
    h.get_by_label("Research overview");
}
