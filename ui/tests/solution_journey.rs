//! A16 uses only public window actions to create state. The second process has no UI memory.
mod menu_line;
use eframe::egui;
use egui_kittest::{kittest::Queryable, Harness};
use pulse::{
    solution::{Mapping, Workspace},
    verification::{handoff::RecipientDecision, VerificationStore},
};
use pulse_ui::PulseApp;
use std::{path::Path, process::Command, time::Duration};

const CLAIM: &str = "lab-01/latency/papers/claims/C-0013.md";
const PURPOSE: &str = "Repeat using independent data";
const REASON: &str = "Compare the response-time series";
const DB: &str = "PULSE_A16_TEMP_DB";
type Window = Harness<'static, PulseApp>;

fn open(db: &Path) -> Window {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let demo = root.join("docs/examples/solution");
    let file = db.with_extension("json");
    let mut map: Mapping =
        serde_json::from_slice(&std::fs::read(demo.join("local.json")).unwrap()).unwrap();
    for local in map.values_mut() {
        local.path = root.join(&local.path)
    }
    std::fs::write(&file, serde_json::to_vec(&map).unwrap()).unwrap();
    let mut app = PulseApp::new(None);
    app.open_solution(&demo.join("research.solution.json"), &file);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1366., 768.))
        .with_max_steps(40)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    settle(&mut h);
    h.get_by_label("3 of 3 folders found");
    h
}
fn settle(h: &mut Window) {
    h.run_steps(3);
    for _ in 0..800 {
        h.step();
        if h.query_all_by_label("Reading…").next().is_none() {
            h.run_steps(3);
            if h.query_all_by_label("Reading…").next().is_none() {
                h.run();
                return;
            }
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("worker did not finish")
}
fn press(h: &mut Window, label: &str) {
    menu_line::reveal(h, label);
    h.get_by_label(label).scroll_to_me();
    h.run();
    h.get_by_label(label).click();
    settle(h);
}
fn input(h: &mut Window, n: usize, value: &str) {
    h.query_all_by_role(egui::accesskit::Role::TextInput)
        .nth(n)
        .unwrap()
        .focus();
    h.run();
    h.event(egui::Event::Text(value.into()));
    h.run();
}

fn history(db: &Path) -> String {
    let store = VerificationStore::open_read_only(db).unwrap();
    let tasks = store.tasks().unwrap();
    assert_eq!(tasks.len(), 1);
    let task = &tasks[0];
    assert_eq!(
        (task.target.document(), task.target.sample()),
        (CLAIM, "A-02")
    );
    let attempt = &task.attempts[0];
    let assessment = attempt.assessment.as_ref().unwrap();
    assert_eq!(assessment.finding, attempt.finding.as_ref().unwrap().id);
    let local: Mapping =
        serde_json::from_slice(&std::fs::read(db.with_extension("json")).unwrap()).unwrap();
    let w = Workspace::load(
        include_str!("../../docs/examples/solution/research.solution.json").into(),
        &local,
    )
    .unwrap();
    let exchange = store.exchange(&w).unwrap();
    assert_eq!(exchange.records.len(), 1);
    let record = &exchange.records[0];
    assert_eq!(record.task, task.id);
    assert_eq!(record.attempt, attempt.id);
    assert_eq!(record.payload.assessment, assessment.id);
    assert_eq!(record.payload.input_hash, task.target.hash());
    assert_eq!(record.payload.value, 18.4);
    assert_eq!(record.purpose, PURPOSE);
    assert_eq!(record.recipient.key, "lab-01/sol-01/replication");
    assert_eq!(record.recipient.revision, w.receipt.manifest_hash);
    assert!(record.approval.is_some() && record.delivery.is_some());
    let response = record.response.as_ref().unwrap();
    assert_eq!(response.decision, RecipientDecision::RequestVerification);
    assert_eq!(response.reason, REASON);
    serde_json::to_string(&(tasks, record)).unwrap()
}

#[test]
fn a16_claim_to_recipient_and_fresh_window() {
    let temp = tempfile::tempdir().unwrap();
    let db = temp.path().join("journey.sqlite");
    let mut h = open(&db);
    // The lab has no experiments, so it opens on the Start tab alone; the claim list is under it.
    h.get_by_label("Tab · Start");
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::W);
    settle(&mut h);
    assert!(h.query_by_label("Tab · Start").is_none());
    let claim = "C-0013 · Opóźnienia · papers";
    h.query_all_by_label(claim).next().unwrap().scroll_to_me();
    h.run();
    h.query_all_by_label(claim).next().unwrap().click();
    settle(&mut h);
    h.get_by_label("3 / 4");
    press(&mut h, "Samples · absolute magnitude");
    press(&mut h, "A-02  ·  18.4 ms");
    h.get_by_label("Selected sample  ·  A-02  ·  18.4 ms");
    press(&mut h, "Checks");
    input(&mut h, 0, db.to_str().unwrap());
    input(&mut h, 1, "Operator");
    for action in ["Queue sample check", "Run check", "Propose finding"] {
        press(&mut h, action)
    }
    input(&mut h, 2, "Checked the unit");
    press(&mut h, "Accept finding");
    h.get_by_label("Accepted · Operator · Checked the unit");
    let id = VerificationStore::open_read_only(&db)
        .unwrap()
        .tasks()
        .unwrap()[0]
        .id
        .clone();
    press(&mut h, "Local handoffs");
    press(&mut h, "Load handoff history");
    press(&mut h, "Enable local transfers");
    input(&mut h, 2, PURPOSE);
    press(&mut h, "Replikacja · replication");
    press(&mut h, &format!("Draft handoff · {id}"));
    press(&mut h, "Approve this handoff");
    press(&mut h, "Deliver locally");
    input(&mut h, 3, REASON);
    press(&mut h, "Request verification");
    drop(h);
    let before = history(&db);
    let child = Command::new(std::env::current_exe().unwrap())
        .args(["--ignored", "--exact", "reopen_journey", "--nocapture"])
        .env(DB, &db)
        .output()
        .unwrap();
    let out = String::from_utf8_lossy(&child.stdout);
    assert!(
        child.status.success() && out.contains("restored pinned sample"),
        "{out}\n{}",
        String::from_utf8_lossy(&child.stderr)
    );
    assert_eq!(before, history(&db));
}

#[test]
#[ignore = "child of a16_claim_to_recipient_and_fresh_window"]
fn reopen_journey() {
    let Some(path) = std::env::var_os(DB) else {
        return;
    };
    let db = Path::new(&path);
    let mut h = open(db);
    press(&mut h, "Checks");
    input(&mut h, 0, db.to_str().unwrap());
    press(&mut h, "Load tasks");
    h.get_by_label("Accepted · Operator · Checked the unit");
    press(&mut h, "Local handoffs");
    press(&mut h, "Load handoff history");
    h.get_by_label(PURPOSE);
    h.get_by_label(&format!("Verification requested · Operator · {REASON}"));
    press(&mut h, "Decision trail");
    h.get_by_label("Operator · Checked the unit");
    press(&mut h, "Open recipient study");
    h.get_by_label("Study relationships · 1");
    press(&mut h, "Checks");
    press(&mut h, "Open handoff sample");
    press(&mut h, "Samples · absolute magnitude");
    h.get_by_label("Selected sample  ·  A-02  ·  18.4 ms");
    println!("restored pinned sample");
}
