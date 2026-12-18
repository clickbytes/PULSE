use super::*;
use crate::PulseApp;
use egui_kittest::{kittest::Queryable, Harness};
use std::fs;

const CLAIM: &str = "lab-01/latency/papers/claims/C-0013.md";
const OTHER: &str = "lab-01/replication/model/study/claims/C-0013.md";

#[test]
fn comparing_snapshots_keeps_the_active_sample_and_never_appears_on_an_alias() {
    let dir = tempfile::tempdir().unwrap();
    let demo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/examples/solution");
    let mut map: Mapping =
        serde_json::from_slice(&fs::read(demo.join("local.json")).unwrap()).unwrap();
    for (name, local) in &mut map {
        local.path = dir.path().join(name)
    }
    for file in [
        "papers/claims/C-0013.md",
        "model/study/claims/C-0013.md",
        "measurements/series/a/latency.samples.json",
    ] {
        let path = dir.path().join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::copy(demo.join(file), path).unwrap();
    }
    let raw = fs::read_to_string(demo.join("research.solution.json")).unwrap();
    let snapshot = dir.path().join("previous.json");
    Workspace::load(raw.clone(), &map)
        .unwrap()
        .save(&snapshot, true)
        .unwrap();
    let series = dir
        .path()
        .join("measurements/series/a/latency.samples.json");
    fs::write(
        &series,
        fs::read_to_string(&series).unwrap().replace("18.4", "24.7"),
    )
    .unwrap();
    let text = dir.path().join("papers/claims/C-0013.md");
    fs::write(
        &text,
        fs::read_to_string(&text)
            .unwrap()
            .replace("status: proposed", "status: checked")
            .replace("20 ms.", "27 ms."),
    )
    .unwrap();
    let mut app = PulseApp::new(None);
    let s = &mut app.model.solution;
    s.active = true;
    s.install(Box::new(Workspace::load(raw, &map).unwrap()), false);
    s.save_path = snapshot.display().to_string();
    let w = s.workspace.clone().unwrap();
    s.nav
        .apply(
            &w,
            Navigate::DocumentSample {
                document: CLAIM.into(),
                sample: "A-02".into(),
            },
        )
        .unwrap();
    let mut h = Harness::builder()
        .with_size(egui::vec2(690., 950.))
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    h.run();
    h.get_by_label("Setup").click();
    h.run();
    h.get_by_label("Compare selected document").scroll_to_me();
    h.run();
    h.get_by_label("Compare selected document").click();
    h.run_steps(3);
    for _ in 0..800 {
        h.step();
        if h.state().model.solution.pending.is_none() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    h.run();
    h.get_by_label("Document comparison");
    h.get_by_label("Changed fields · 1");
    h.get_by_label("A-02 · Same measurement and unit");
    h.get_by_label("18.4 ms");
    h.get_by_label("24.7 ms");
    assert_eq!(
        h.state().model.solution.nav.current.sample.as_deref(),
        Some("A-02")
    );
    h.state_mut()
        .model
        .solution
        .nav
        .apply(&w, Navigate::Document(OTHER.into()))
        .unwrap();
    h.run();
    assert!(h.query_by_label("Document comparison").is_none());
    h.get_by_label("Back").click();
    h.run();
    h.get_by_label("Close comparison").click();
    h.run();
    assert!(h.query_by_label("Document comparison").is_none());
    assert_eq!(
        h.state().model.solution.nav.current.sample.as_deref(),
        Some("A-02")
    );
}
