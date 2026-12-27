use super::*;
use crate::PulseApp;
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness,
};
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

#[test]
fn circular_assessment_and_late_dependency_are_disclosed_at_separate_cuts() {
    let tmp = tempfile::tempdir().unwrap();
    let w = demo();
    let find = |suffix: &str| {
        w.relationships
            .nodes()
            .find(|e| e.key.ends_with(suffix))
            .unwrap()
            .clone()
    };
    let a = find("papers/claims/C-0013.md");
    let b = find("model/study/claims/C-0013.md");
    let record = |id: &str, sequence: u64, claim: &Endpoint, basis: &Endpoint| json!({"id":id,"sequence":sequence,"occurred_at":sequence,"author":"team","reviewer":"reader","claim":claim,"change":{"kind":"record","role":"supports","basis":[basis],"reason":"Joint review"}});
    let journal = json!({"lab_id":"lab-01","solution_id":"sol-01","events":[
        record("self",1,&a,&a),record("second",2,&b,&a),
        {"id":"withdraw","sequence":3,"occurred_at":0,"author":"team","reviewer":"reader","claim":a,
        "change":{"kind":"withdraw","supersedes":"self","reason":"Circular dependency"}}]});
    let file = tmp.path().join("time.json");
    std::fs::write(&file, serde_json::to_vec(&journal).unwrap()).unwrap();
    let page = ReviewPage::read(&file, &w, 1, false).unwrap();
    let mut app = PulseApp::new(None);
    let s = &mut app.model.solution;
    s.active = true;
    s.install(w, false);
    s.reviewed(Box::new(page));
    s.nav
        .apply(s.workspace.as_ref().unwrap(), Navigate::Document(a.key))
        .unwrap();
    let mut h = Harness::builder()
        .with_size(egui::vec2(1366., 1800.))
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    h.run();
    h.get_by_label("Circular evidence · 1");
    h.get_by_label("Relationships · 6").click();
    h.run();
    h.get_by_label("From · Circular · Supports · 1");
    h.get_by_label("To · Circular · Supports · 1");
    assert!(h.query_by_label("From · Supports · 1").is_none());
    h.get_by_label("History and corrections").click();
    h.run();
    h.get_by_label("Review dependencies · withdraw").click();
    h.run();
    h.get_by_label("At selected cut #1 · 0");
    h.get_by_label("Immediately before change #2 · 1");
    h.get_by_label("At journal end #3 · 1");
}

#[test]
fn shared_measurement_route_respects_direction_and_expires_on_refresh() {
    const A: &str = "lab-01/latency/papers/claims/C-0013.md";
    const B: &str = "lab-01/replication/model/study/claims/C-0013.md";
    let w = demo();
    let label = |key: &str| {
        let e = w
            .relationships
            .endpoints(EntityKind::Document, key)
            .next()
            .unwrap();
        format!(
            "Relationships · {}",
            w.relationships.neighbors(e, None, 0, 0).unwrap().total
        )
    };
    let (a, b) = (label(A), label(B));
    let mut app = PulseApp::new(None);
    let s = &mut app.model.solution;
    s.active = true;
    s.install(w, false);
    s.nav
        .apply(s.workspace.as_ref().unwrap(), Navigate::Document(A.into()))
        .unwrap();
    let mut h = Harness::builder()
        .with_size(egui::vec2(850., 1050.))
        .with_max_steps(45)
        .with_accessibility_check(true)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    h.run();
    let press = |h: &mut Harness<'_, PulseApp>, key: &str| {
        h.get_by_label(key).focus();
        h.run();
        h.key_press(egui::Key::Enter);
        h.run();
    };
    press(&mut h, &a);
    press(&mut h, "Start path here");
    let s = &mut h.state_mut().model.solution;
    s.nav
        .apply(s.workspace.as_ref().unwrap(), Navigate::Document(B.into()))
        .unwrap();
    h.run();
    press(&mut h, &b);
    let search = |h: &mut Harness<'_, PulseApp>| {
        press(h, "Find path here");
        for _ in 0..200 {
            h.step();
            if h.state().model.solution.routes.result.is_some() {
                h.run();
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        panic!("no search response")
    };
    search(&mut h);
    h.get_by_label("No path in the filtered index");
    press(&mut h, "Both directions");
    assert!(h.state().model.solution.routes.result.is_none());
    search(&mut h);
    h.get_by_label("Path found · 2");
    h.get_by_label("1. To · Measurement");
    h.get_by_label("2. From · Measurement");
    let s = &mut h.state_mut().model.solution;
    s.install(demo(), false);
    assert!(s.routes.from.is_none() && s.routes.result.is_none());
}

/// A window on the demo lab with a claim in front and a journal of one entry named in Setup.
fn with_journal(dir: &Path) -> PulseApp {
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
    let journal = json!({"lab_id":"lab-01","solution_id":"sol-01","events":[
        {"id":"first","sequence":1,"occurred_at":1,"author":"team","reviewer":"reader","claim":claim,
        "change":{"kind":"record","role":"supports","basis":[input],"reason":"Original comparison"}}]});
    let file = dir.join("journal.json");
    std::fs::write(&file, serde_json::to_vec(&journal).unwrap()).unwrap();
    let mut app = PulseApp::new(None);
    let s = &mut app.model.solution;
    s.active = true;
    s.install(w, false);
    s.nav
        .apply(s.workspace.as_ref().unwrap(), Navigate::Document(claim.key))
        .unwrap();
    s.reviews.path = file.display().to_string();
    s.reviews.cut = "1".into();
    app
}

fn window(app: PulseApp) -> Harness<'static, PulseApp> {
    let mut h = Harness::builder()
        .with_size(egui::vec2(1366., 1500.))
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    h.run();
    h
}

fn click(h: &mut Harness<'_, PulseApp>, label: &str) {
    h.get_by_label(label).click();
    h.run();
}

/// Setup, then "Show later corrections", until the journal has been read.
fn show_later_corrections(h: &mut Harness<'_, PulseApp>) {
    click(h, "Setup");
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
}

const LOADED: &str = "Graph through entry #1 · 1 / 1";

#[test]
fn show_later_corrections_opens_the_journal_over_the_tab_in_front() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = window(with_journal(tmp.path()));
    click(&mut h, "Open in Records");
    assert!(h.query_by_label("Open in Records").is_none());
    show_later_corrections(&mut h);
    h.get_by_label(LOADED);
    h.get_by_label("Tab · To review");
    click(&mut h, "Back");
    assert!(h.query_by_label(LOADED).is_none());
    // The record tab is in front again, not the document view that offers to open it.
    assert!(h.query_by_label("Open in Records").is_none());
}

#[test]
fn the_journal_opens_over_the_review_of_one_point() {
    use pulse::verification::{Action, FrozenSample, Outcome as CheckOutcome, VerificationStore};
    let tmp = tempfile::tempdir().unwrap();
    let database = tmp.path().join("checks.sqlite");
    let mut app = with_journal(tmp.path());
    let s = &mut app.model.solution;
    let w = s.workspace.clone().unwrap();
    // A proposal nobody has judged yet, so "To review" lists it.
    let mut store = VerificationStore::open(&database).unwrap();
    let target =
        FrozenSample::from_workspace(&w, "lab-01/latency/papers/claims/C-0013.md", "A-02").unwrap();
    let queue = Action::Queue {
        target: Box::new(target),
        requested_by: "Analyst".into(),
    };
    let CheckOutcome::Queued { task, attempt } = store.execute("q", &queue).unwrap() else {
        panic!("not queued");
    };
    let run = Action::Run {
        task: task.clone(),
        attempt: attempt.clone(),
    };
    store.execute("r", &run).unwrap();
    let propose = Action::Propose {
        task,
        attempt,
        author: "Analyst".into(),
    };
    store.execute("p", &propose).unwrap();
    s.checks.path = database.display().to_string();
    s.loaded_tasks(database.display().to_string(), store.tasks().unwrap());
    let mut h = window(app);
    click(&mut h, "To review panel");
    // The same words stand in more than one place; the link is what a person clicks.
    h.query_all_by_label("A local check of point A-02 waits for your judgement")
        .find(|node| node.accesskit_node().role() == egui::accesskit::Role::Link)
        .expect("the row of the point in To review")
        .click();
    h.run();
    h.get_by_label("Tab · To review · point A-02");
    // The left panel would draw the journal a second time.
    click(&mut h, "To review panel");
    show_later_corrections(&mut h);
    h.get_by_label(LOADED);
    h.get_by_label("Tab · To review");
    click(&mut h, "Back");
    assert!(h.query_by_label(LOADED).is_none());
    h.get_by_label("Tab · To review · point A-02");
}

#[test]
fn loading_the_journal_with_nothing_in_front_opens_no_tab() {
    let tmp = tempfile::tempdir().unwrap();
    let mut h = window(with_journal(tmp.path()));
    show_later_corrections(&mut h);
    h.get_by_label(LOADED);
    // Still beside the document, as before.
    h.get_by_label("Open in Records");
    assert!(h.query_by_label("Tab · To review").is_none());
}
