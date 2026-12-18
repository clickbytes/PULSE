use super::*;
use crate::PulseApp;
use egui_kittest::{kittest::Queryable, Harness};
use serde_json::json;

fn demo() -> Box<SolutionView> {
    let mut m: Mapping = serde_json::from_str(include_str!(
        "../../../../docs/examples/solution/local.json"
    ))
    .unwrap();
    for local in m.values_mut() {
        local.path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join(&local.path);
    }
    Box::new(
        Workspace::load(
            include_str!("../../../../docs/examples/solution/research.solution.json").into(),
            &m,
        )
        .unwrap(),
    )
}

#[test]
fn journal_graph_uses_explicit_cut_and_discards_overlay_on_refresh() {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("journal.json");
    let w = demo();
    let find = |suffix: &str| {
        w.relationships
            .nodes()
            .find(|e| e.key.ends_with(suffix))
            .unwrap()
            .clone()
    };
    let claim = find("/claims/C-0013.md");
    let input = find("/questions/Q-0001.md");
    let mut first = json!({"id":"first","sequence":1,"occurred_at":500,"author":"team","reviewer":"reader","claim":claim,
        "change":{"kind":"record","role":"supports","basis":[input],"reason":"Original comparison"}});
    let mut later = first.clone();
    later["id"] = json!("correction");
    later["sequence"] = json!(2);
    later["occurred_at"] = json!(200);
    later["change"] = json!({"kind":"correct","supersedes":"first","role":"challenges","basis":[input],"reason":"Revised comparison"});
    let write = |first: &serde_json::Value| {
        std::fs::write(
            &file,
            serde_json::to_vec(
                &json!({"lab_id":"lab-01","solution_id":"sol-01","events":[first,later]}),
            )
            .unwrap(),
        )
        .unwrap();
    };
    write(&first);
    let mut app = PulseApp::new(None);
    let s = &mut app.model.solution;
    s.active = true;
    s.install(w, false);
    s.nav
        .apply(s.workspace.as_ref().unwrap(), Navigate::Document(claim.key))
        .unwrap();
    s.reviews.path = file.display().to_string();
    s.reviews.cut = "1".into();
    let mut h = Harness::builder()
        .with_size(egui::vec2(1366., 1500.))
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    h.run();
    for latest in [false, true] {
        h.get_by_label("Setup").click();
        h.run();
        if latest {
            h.get_by_label("Use latest recorded assessments in graph")
                .click();
            h.run();
        }
        h.get_by_label("Show later corrections").click();
        h.step();
        for _ in 0..400 {
            h.step();
            if h.state().model.solution.pending.is_none() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        h.run();
        if !latest {
            h.get_by_label("Graph through entry #1 · 1 / 1");
            h.get_by_label("Relationships · 5").click();
            h.run();
            h.get_by_label("From · Supports · 1");
            assert!(h.query_by_label("From · Challenges · 1").is_none());
        } else {
            h.get_by_label("Graph through entry #2 · 1 / 1");
            h.get_by_label("From · Challenges · 1");
            assert!(h.query_by_label("From · Supports · 1").is_none());
        }
    }
    let s = &mut h.state_mut().model.solution;
    s.install(demo(), false);
    assert!(s.reviews.loaded.is_none());
    first["change"]["basis"][0]["revision"] = json!("missing");
    write(&first);
    let page = ReviewPage::read(&file, &demo(), 1, false).unwrap();
    assert_eq!(page.graph.unavailable.len(), 1);
    s.reviewed(Box::new(page));
    h.run();
    h.get_by_label("Assessments missing exact inputs · 1");
    h.get_by_label("Relationships · 4");
    h.get_by_label("Setup").click();
    h.run();
    h.get_by_label("Detach journal").click();
    h.run();
    assert!(h.state().model.solution.reviews.loaded.is_none());
}
