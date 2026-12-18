use super::*;
use crate::PulseApp;
use egui_kittest::{kittest::Queryable, Harness};
use pulse::verification::{Action, FrozenSample, Outcome as CheckOutcome};
use std::time::Duration;

const PURPOSE: &str = "Check whether replication needs this measurement.";
const REASON: &str = "Compare against the replication series.";
const VIEW: egui::Vec2 = egui::vec2(640., 560.);

fn workspace() -> Workspace {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut mapping: Mapping = serde_json::from_str(include_str!(
        "../../../../docs/examples/solution/local.json"
    ))
    .unwrap();
    for entry in mapping.values_mut() {
        entry.path = root.join(&entry.path);
    }
    Workspace::load(
        include_str!("../../../../docs/examples/solution/research.solution.json").into(),
        &mapping,
    )
    .unwrap()
}

fn seed_accepted_sample(store: &mut VerificationStore, w: &Workspace) {
    let target =
        FrozenSample::from_workspace(w, "lab-01/latency/papers/claims/C-0013.md", "A-02").unwrap();
    seed_target(store, target);
}
fn seed_target(store: &mut VerificationStore, target: FrozenSample) {
    let CheckOutcome::Queued { task, attempt } = store
        .execute(
            "q",
            &Action::Queue {
                target: Box::new(target),
                requested_by: "Analyst".into(),
            },
        )
        .unwrap()
    else {
        panic!("queue should create an attempt")
    };
    store
        .execute(
            "r",
            &Action::Run {
                task: task.clone(),
                attempt: attempt.clone(),
            },
        )
        .unwrap();
    let CheckOutcome::Proposed { finding } = store
        .execute(
            "p",
            &Action::Propose {
                task: task.clone(),
                attempt: attempt.clone(),
                author: "Analyst".into(),
            },
        )
        .unwrap()
    else {
        panic!("check should produce a proposal")
    };
    store
        .execute(
            "a",
            &Action::Assess {
                task,
                attempt,
                finding: finding.id,
                decision: Decision::Accept,
                reviewer: "Reviewer".into(),
                reason: "Frozen observation checked.".into(),
            },
        )
        .unwrap();
}

fn settle(h: &mut Harness<'_, PulseApp>) {
    for _ in 0..400 {
        h.step();
        if h.state().model.solution.pending.is_none() {
            h.run();
            let studio = &h.state().model.solution;
            assert!(!studio.failed, "{}", studio.message);
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("handoff worker did not finish");
}

fn type_in(h: &mut Harness<'_, PulseApp>, index: usize, text: &str) {
    h.query_all_by_role(egui::accesskit::Role::TextInput)
        .nth(index)
        .unwrap()
        .focus();
    h.run();
    h.event(egui::Event::Text(text.into()));
    h.run();
}

fn click(h: &mut Harness<'_, PulseApp>, label: &str) {
    h.get_by_label(label).scroll_to_me();
    h.run();
    h.get_by_label(label).click();
    settle(h);
}

fn press(h: &mut Harness<'_, PulseApp>, label: &str) {
    h.get_by_label(label).focus();
    h.run();
    let node = h.get_by_label(label);
    assert!(node.is_focused());
    assert!(
        egui::Rect::from_min_size(egui::Pos2::ZERO, VIEW)
            .expand(1.)
            .contains_rect(node.rect()),
        "focused {label} is outside the viewport",
    );
    h.key_press(egui::Key::Enter);
    settle(h);
}

fn record(h: &Harness<'_, PulseApp>) -> Handoff {
    let history = h.state().model.solution.desk.history.as_ref().unwrap();
    assert_eq!(history.records.len(), 1);
    history.records[0].clone()
}

#[test]
fn local_handoff_keeps_approval_delivery_and_recipient_response_separate() {
    let temp = tempfile::tempdir().unwrap();
    let file = temp.path().join("verification.sqlite");
    let w = workspace();
    let mut store = VerificationStore::open(&file).unwrap();
    seed_accepted_sample(&mut store, &w);
    let mut app = PulseApp::new(None);
    let studio = &mut app.model.solution;
    studio.active = true;
    studio.install(Box::new(w), false);
    studio.checks.path = file.display().to_string();
    studio.loaded_tasks(studio.checks.path.clone(), store.tasks().unwrap());
    drop(store);
    let mut h = Harness::builder()
        .with_size(VIEW)
        .with_max_steps(30)
        .with_accessibility_check(true)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    click(&mut h, "Checks");
    type_in(&mut h, 1, "Local operator");
    click(&mut h, "Local handoffs");
    press(&mut h, "Load handoff history");
    click(&mut h, "Enable local transfers");
    type_in(&mut h, 2, PURPOSE);
    click(&mut h, "Opóźnienia · latency");
    h.get_by_label("Draft handoff · task:q").click_accesskit();
    settle(&mut h);
    assert!(h
        .state()
        .model
        .solution
        .desk
        .history
        .as_ref()
        .unwrap()
        .records
        .is_empty());
    click(&mut h, "Replikacja · replication");
    press(&mut h, "Draft handoff · task:q");
    let proposed = record(&h);
    assert!(proposed.approval.is_none());
    assert!(proposed.delivery.is_none());
    assert_eq!(proposed.purpose, PURPOSE);
    assert_eq!(proposed.recipient.key, "lab-01/sol-01/replication");
    h.get_by_label("Awaiting approval");

    h.get_by_label("Deliver locally").click_accesskit();
    settle(&mut h);
    assert!(record(&h).delivery.is_none());
    let approval_y = h.get_by_label("Approve this handoff").rect().center().y;
    let delivery_y = h.get_by_label("Deliver locally").rect().center().y;
    press(&mut h, "Approve this handoff");
    let approved = record(&h);
    assert!(approved.approval.is_some());
    assert!(approved.delivery.is_none());
    h.get_by_label("Approved by · Local operator");
    h.get_by_label("Delivery pending");
    assert_eq!(
        h.get_by_label("Deliver locally").rect().center().y
            - h.get_by_label("Approve this handoff").rect().center().y,
        delivery_y - approval_y
    );

    click(&mut h, "Deliver locally");
    let delivered = record(&h);
    assert!(delivered.delivery.is_some());
    assert!(delivered.response.is_none());
    h.get_by_label("Delivered locally · Local operator");
    type_in(&mut h, 3, REASON);
    press(&mut h, "Request verification");
    let answered = record(&h);
    let response = answered.response.as_ref().unwrap();
    assert_eq!(response.decision, RecipientDecision::RequestVerification);
    assert_eq!(response.reason, REASON);
    h.get_by_label(
        "Verification requested · Local operator · Compare against the replication series.",
    );
    let studio = &h.state().model.solution;
    assert_eq!(studio.desk.draft.purpose, PURPOSE);
    assert_eq!(studio.desk.draft.recipient, "replication");
    let persisted = VerificationStore::open(&file)
        .unwrap()
        .exchange(studio.workspace.as_ref().unwrap())
        .unwrap();
    assert_eq!(persisted.records, vec![answered]);

    // The operator can reopen the same database while inspecting another solution.
    // Its rows and unsent form context must follow the solution identity.
    let w = workspace();
    let mut raw: serde_json::Value = serde_json::from_str(&w.receipt.manifest).unwrap();
    raw["solutionId"] = serde_json::json!("another-solution");
    let other = Workspace::load(raw.to_string(), &w.mapping).unwrap();
    h.state_mut().model.solution.install(Box::new(other), false);
    h.run();
    click(&mut h, "Checks");
    type_in(&mut h, 0, &file.display().to_string());
    press(&mut h, "Load tasks");
    if h.query_all_by_label("Load handoff history")
        .next()
        .is_none()
    {
        click(&mut h, "Local handoffs");
    }
    press(&mut h, "Load handoff history");
    let desk = &h.state().model.solution.desk;
    assert!(desk.history.as_ref().unwrap().records.is_empty());
    assert!(desk.draft.purpose.is_empty());
    assert!(desk.draft.recipient.is_empty());
}

#[test]
fn changed_file_backed_manifest_blocks_local_handoff_mutation() {
    let tmp = tempfile::tempdir().unwrap();
    let db = tmp.path().join("checks.sqlite");
    let manifest = tmp.path().join("live.solution.json");
    let mapping = tmp.path().join("local.json");
    let w = workspace();
    std::fs::write(&manifest, &w.receipt.manifest).unwrap();
    std::fs::write(&mapping, serde_json::to_vec(&w.mapping).unwrap()).unwrap();
    let store = VerificationStore::open(&db).unwrap();
    let mut app = PulseApp::new(None);
    let studio = &mut app.model.solution;
    studio.open_mapped(&manifest, &mapping);
    drop(store);
    let mut h = Harness::builder()
        .with_size(VIEW)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    settle(&mut h);
    click(&mut h, "Checks");
    type_in(&mut h, 0, &db.display().to_string());
    type_in(&mut h, 1, "Local operator");
    press(&mut h, "Load tasks");
    click(&mut h, "Local handoffs");
    press(&mut h, "Load handoff history");
    let old = std::fs::read(&db).unwrap();
    let mut moved: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&manifest).unwrap()).unwrap();
    moved["nodes"][2]["name"] = serde_json::json!("Changed recipient context");
    std::fs::write(&manifest, moved.to_string()).unwrap();
    h.get_by_label("Enable local transfers").click_accesskit();
    for _ in 0..400 {
        h.step();
        if h.state().model.solution.pending.is_none() {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let studio = &h.state().model.solution;
    assert!(
        studio.message.contains("manifest changed on disk"),
        "{}",
        studio.message
    );
    assert_eq!(std::fs::read(&db).unwrap(), old);
}

#[test]
fn experiment_proposal_preserves_policy_and_opens_the_exact_source() {
    let temp = tempfile::tempdir().unwrap();
    let file = temp.path().join("experiment.sqlite");
    let mut map: Mapping = serde_json::from_str(include_str!(
        "../../../../docs/examples/experiments/local.json"
    ))
    .unwrap();
    for local in map.values_mut() {
        local.path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join(&local.path);
    }
    let w = Workspace::load(
        include_str!("../../../../docs/examples/experiments/research.solution.json").into(),
        &map,
    )
    .unwrap();

    let mut store = VerificationStore::open(&file).unwrap();
    seed_target(
        &mut store,
        FrozenSample::from_experiment(&w, "seed-grid", "fine", "S013").unwrap(),
    );
    let mut app = PulseApp::new(None);
    let studio = &mut app.model.solution;
    studio.active = true;
    studio.install(Box::new(w), false);
    studio.checks.path = file.display().to_string();
    studio.loaded_tasks(studio.checks.path.clone(), store.tasks().unwrap());
    drop(store);
    let mut h = Harness::builder()
        .with_size(VIEW)
        .with_max_steps(30)
        .with_accessibility_check(true)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    click(&mut h, "Checks");
    type_in(&mut h, 1, "Local operator");
    click(&mut h, "Local handoffs");
    press(&mut h, "Load handoff history");
    click(&mut h, "Enable local transfers");
    type_in(&mut h, 2, PURPOSE);

    click(&mut h, "SYNAPSE · synapse");
    press(&mut h, "Draft experiment handoff · task:q");
    let proposal = record(&h);
    assert!(proposal.approval.is_none());
    assert_eq!(proposal.recipient.key, "demo/rule-comparison/synapse");
    assert_eq!(
        proposal.payload.experiment().unwrap().comparison,
        ExperimentComparison::Absolute
    );
    click(&mut h, "Decision trail");
    press(&mut h, "Open handoff sample");
    let studio = &h.state().model.solution;
    assert!(!studio.checks.shown);
    let focus = studio.nav.current.experiment.as_ref().unwrap();
    assert_eq!(focus.visible_sample(), Some("S013"));
    assert_eq!(focus.view, "fine");
}
