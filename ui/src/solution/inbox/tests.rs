mod attribution;
use super::*;
use crate::{solution::testkit::*, PulseApp};
use egui_kittest::{kittest::Queryable, Harness};
use pulse::{
    solution::relations::EvidenceRole,
    verification::{
        editorial::{EditorialAction, EditorialScope},
        handoff::{HandoffAction, HandoffOutcome},
        Action, FrozenSample,
    },
};

fn window(path: &Path, w: Workspace) -> Harness<'static, PulseApp> {
    let mut app = PulseApp::new(None);
    let s = &mut app.model.solution;
    s.active = true;
    s.install(Box::new(w), false);
    s.checks.path = path.display().to_string();
    let mut h = Harness::builder()
        .with_size(VIEW)
        .with_max_steps(60)
        .with_accessibility_check(true)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    click(&mut h, "Checks");
    type_in(&mut h, 1, "Operator");
    press(&mut h, "Load research inbox");
    h
}

#[test]
fn explicit_inbox_opens_only_the_chosen_handoff_and_claim() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("desk.sqlite");
    let w = workspace();
    let mut store = VerificationStore::open(&path).unwrap();
    seed_accepted_sample(&mut store, &w);
    let scope = EditorialScope::from_workspace(&w);
    let finding = store
        .editorial_candidate(&scope, "task:q", "attempt:q")
        .unwrap();
    store
        .execute_editorial(
            "challenge",
            &scope,
            Some(&w),
            &EditorialAction::Link {
                finding,
                role: EvidenceRole::Challenges,
                editor: "Reviewer".into(),
                reason: "Investigate latency scope.".into(),
                occurred_at: None,
            },
        )
        .unwrap();
    store
        .execute_handoff(
            "enable",
            &w,
            &HandoffAction::SetEnabled {
                enabled: true,
                actor: "Operator".into(),
            },
        )
        .unwrap();
    let HandoffOutcome::Proposed { handoff } = store
        .execute_handoff(
            "send",
            &w,
            &HandoffAction::Propose {
                task: "task:q".into(),
                attempt: "attempt:q".into(),
                recipient: "replication".into(),
                purpose: "Review latency.".into(),
                author: "Operator".into(),
                forward_from: None,
            },
        )
        .unwrap()
    else {
        panic!()
    };
    let before = std::fs::read(&path).unwrap();
    let mut h = window(&path, w);
    h.get_by_label("Decisions · 1");
    press(
        &mut h,
        &format!("Review handoff proposal · {handoff} · attempt:q"),
    );
    press(&mut h, "Open in checks");
    h.get_by_label("Approve this handoff");
    assert!(h.query_by_label("Review correction").is_none());
    press(&mut h, "Back to inbox");
    press(&mut h, "Recorded challenge · #1 · attempt:q");
    h.get_by_label("Reviewer · Investigate latency scope.");
    press(&mut h, "Open in checks");
    h.get_by_label("Review correction");
    assert!(h.query_by_label("Approve this handoff").is_none());
    press(&mut h, "Back to inbox");
    press(&mut h, "Accepted finding · task:q · attempt:q");
    press(&mut h, "Open inbox sample");
    let s = &h.state().model.solution;
    assert!(!s.checks.shown && !s.inbox.shown);
    assert_eq!(s.nav.current.sample.as_deref(), Some("A-02"));
    let position = s.nav.current.clone();
    // Only the explicit snapshot is required for returning to this decision.
    drop(store);
    let detached = tmp.path().join("detached.db");
    std::fs::rename(&path, &detached).unwrap();
    press(&mut h, "Inbox links for claim");
    h.get_by_label("Editorial links for claim · 1");
    press(&mut h, "Recorded challenge · #1 · attempt:q");
    h.get_by_label("Reviewer · Investigate latency scope.");
    press(&mut h, "Back to links");
    h.get_by_label("Recorded through · #1");
    click(&mut h, "Research");
    assert_eq!(h.state().model.solution.nav.current, position);
    press(&mut h, "Inbox links for sample");
    h.get_by_label("Editorial links for sample · 1");
    press(&mut h, "Back to inbox");
    h.get_by_label("Decisions · 1");
    assert!(!path.exists());
    std::fs::rename(&detached, &path).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), before);
}

#[test]
fn a_concurrent_operator_cannot_silently_change_the_action_in_the_selected_row() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("desk.sqlite");
    let w = workspace();
    let mut store = VerificationStore::open(&path).unwrap();
    let target =
        FrozenSample::from_workspace(&w, "lab-01/latency/papers/claims/C-0013.md", "A-02").unwrap();
    store
        .execute(
            "q",
            &Action::Queue {
                target: Box::new(target),
                requested_by: "operator".into(),
            },
        )
        .unwrap();
    let mut h = window(&path, w);
    press(&mut h, "Queued check · task:q · attempt:q");
    store
        .execute(
            "r",
            &Action::Run {
                task: "task:q".into(),
                attempt: "attempt:q".into(),
            },
        )
        .unwrap();
    h.get_by_label("Open in checks").click_accesskit();
    for _ in 0..400 {
        h.step();
        if h.state().model.solution.failed {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let s = &h.state().model.solution;
    assert!(
        s.failed && s.message.contains("Inbox item changed"),
        "{}",
        s.message
    );
    h.get_by_label("Reload inbox").click_accesskit();
    settle(&mut h);
    press(&mut h, "Observation available · task:q · attempt:q");
    press(&mut h, "Open in checks");
    press(&mut h, "Propose finding");
    assert!(!h.state().model.solution.inbox.available());
    assert!(store.task("task:q").unwrap().unwrap().attempts[0]
        .finding
        .is_some());
}

#[test]
fn a_confirmed_review_compares_the_loaded_prefix_and_preserves_a_withdrawn_challenge() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("read.db");
    let w = workspace();
    let mut store = VerificationStore::open(&path).unwrap();
    seed_accepted_sample(&mut store, &w);
    let scope = EditorialScope::from_workspace(&w);
    let finding = store
        .editorial_candidate(&scope, "task:q", "attempt:q")
        .unwrap();
    let mut h = window(&path, w);
    press(&mut h, "Review challenges");
    press(&mut h, "Set review point");
    assert!(h.state().model.solution.prefs.editorial_points.is_empty());
    let w = h.state().model.solution.workspace.clone().unwrap();
    let event = store
        .execute_editorial(
            "new-challenge",
            &scope,
            Some(&w),
            &EditorialAction::Link {
                finding,
                role: EvidenceRole::Challenges,
                editor: "Person A".into(),
                reason: "A test does not establish a median".into(),
                occurred_at: Some(2),
            },
        )
        .unwrap();
    press(&mut h, "Confirm review point · #0");
    assert_eq!(
        h.state().model.solution.prefs.editorial_points[0]
            .known()
            .unwrap()
            .through(),
        0
    );
    let prefs = serde_json::to_value(&h.state().model.solution.prefs).unwrap();
    let text = prefs["editorial_points"].to_string();
    assert!(!text.contains("read.db") && !text.contains("Person A"));
    press(&mut h, "Review challenges · 1");
    press(&mut h, "#1 · New challenge · A-02");
    h.get_by_label("Person A · A test does not establish a median");
    h.get_by_label("Show active decision");
    store
        .execute_editorial(
            "withdraw",
            &scope,
            None,
            &EditorialAction::Withdraw {
                head: event.id,
                editor: "Person B".into(),
                reason: "Recheck interpretation".into(),
                occurred_at: Some(1),
            },
        )
        .unwrap();
    drop(h);
    let mut app = PulseApp::new(None);
    let s = &mut app.model.solution;
    s.active = true;
    s.restore(&prefs);
    s.install(Box::new(workspace()), false);
    s.checks.path = path.display().to_string();
    let mut h = Harness::builder()
        .with_size(VIEW)
        .with_max_steps(60)
        .with_accessibility_check(true)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    click(&mut h, "Checks");
    press(&mut h, "Load research inbox");
    press(&mut h, "Review challenges · 1");
    press(&mut h, "#2 · Raised and removed between reviews · A-02");
    h.get_by_label("Person A · A test does not establish a median");
    h.get_by_label("Person B · Recheck interpretation");
    assert!(h.query_by_label("Show active decision").is_none());
    press(&mut h, "Open inbox sample");
    let s = &h.state().model.solution;
    assert_eq!(s.nav.current.sample.as_deref(), Some("A-02"));
    assert_eq!(s.prefs.editorial_points[0].known().unwrap().through(), 0);
}

#[test]
fn challenge_shows_one_dataset_with_two_coverages_and_no_substitute_after_loss() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("experiment.db");
    let mut store = VerificationStore::open(&path).unwrap();
    let mut map = experiment_map();
    let raw = include_str!("../../../../docs/examples/experiments/annotated.solution.json");
    let w = Workspace::load(raw.into(), &map).unwrap();
    let scope = EditorialScope::from_workspace(&w);
    seed_target(
        &mut store,
        FrozenSample::from_experiment(&w, "seed-grid", "fine", "S013").unwrap(),
    );
    let mut h = window(&path, w);
    press(&mut h, "Review challenges");
    press(&mut h, "Set review point");
    press(&mut h, "Confirm review point · #0");
    let finding = store
        .editorial_candidate(&scope, "task:q", "attempt:q")
        .unwrap();
    let w = h.state().model.solution.workspace.clone().unwrap();
    store
        .execute_editorial(
            "seed",
            &scope,
            Some(&w),
            &EditorialAction::Link {
                finding,
                role: EvidenceRole::Challenges,
                editor: "Reviewer".into(),
                reason: "A counterexample in the fine grid".into(),
                occurred_at: None,
            },
        )
        .unwrap();
    press(&mut h, "Reload inbox");
    press(&mut h, "Review challenges · 1");
    press(&mut h, "#1 · New challenge · S013");
    h.get_by_label("seed-grid · C-017@2");
    h.get_by_label("coarse · 9 / 17");
    h.get_by_label("fine · 17 / 17");
    press(&mut h, "Show active decision");
    press(&mut h, "Open inbox sample");
    let focus = h
        .state()
        .model
        .solution
        .nav
        .current
        .experiment
        .as_ref()
        .unwrap();
    assert_eq!(focus.visible_sample(), Some("S013"));
    assert_eq!(focus.view, "fine");
    press(&mut h, "Inbox links for sample");
    h.get_by_label("Editorial links for sample · 1");
    h.get_by_label("seed-grid · fine · S013");
    press(&mut h, "Recorded challenge · #1 · attempt:q");
    press(&mut h, "Open inbox sample");
    press(&mut h, "coarse · 9");
    h.get_by_label("Inbox links for claim");
    assert!(h.query_by_label("Inbox links for sample").is_none());
    press(&mut h, "Inbox links for claim");
    h.get_by_label("Editorial links for claim · 1");
    click(&mut h, "Research");
    let other = FrozenSample::from_experiment(&w, "synapse-budget", "all", "S013").unwrap();
    h.state_mut()
        .model
        .solution
        .nav
        .apply(&w, pins::source(&other))
        .unwrap();
    h.run();
    press(&mut h, "Inbox links for sample");
    h.get_by_label("Editorial links for sample · 0");
    assert!(h
        .query_by_label("Recorded challenge · #1 · attempt:q")
        .is_none());
    let archive = tmp.path().join("retained.json");
    w.save(&archive, true).unwrap();
    map.remove("seed-data");
    let unavailable = Workspace::load(raw.into(), &map).unwrap();
    let s = &mut h.state_mut().model.solution;
    s.install(Box::new(unavailable), false);
    let w = s.workspace.clone().unwrap();
    s.load_inbox(&w, None);
    settle(&mut h);
    press(&mut h, "Review challenges · 1");
    let caption = "#1 · New challenge · S013";
    if h.query_by_label("Exact source unavailable in this view")
        .is_none()
    {
        press(&mut h, caption);
    }
    h.get_by_label("Exact source unavailable in this view");
    h.get_by_label("Reviewer · A counterexample in the fine grid");
    assert!(h.query_by_label("Open inbox sample").is_none());
    assert!(h.query_by_label("Coverage of this dataset").is_none());
    h.state_mut().model.solution.save_path = archive.display().to_string();
    h.run();
    press(&mut h, "Inspect retained inputs");
    h.get_by_label("Observation reconstructed from this snapshot");
    h.get_by_label("Comparison policy · Absolute magnitude");
    h.get_by_label("Above the threshold");
    assert!(h.query_by_label("Open inbox sample").is_none());
    assert!(w.view.unavailable.contains_key("seed-data"));
    assert!(Arc::ptr_eq(
        h.state().model.solution.workspace.as_ref().unwrap(),
        &w
    ));
}

#[test]
fn unknown_comparison_token_is_preserved_without_replacing_other_state() {
    let input = serde_json::json!({"editorial_points":[{"format":77,"review":"opaque"}],"pl":true,"recent":["bundle.json"]});
    let mut s = Studio::default();
    s.restore(&input);
    assert!(!s.failed);
    assert!(s.prefs.pl);
    assert_eq!(s.prefs.recent, ["bundle.json"]);
    assert!(s.prefs.editorial_points[0].known().is_none());
    assert_eq!(
        serde_json::to_value(&s.prefs).unwrap()["editorial_points"],
        input["editorial_points"]
    );
}

#[test]
fn journal_citations_follow_the_graph_cut_and_the_exact_claim_key() {
    use egui_kittest::kittest::NodeT;
    use serde_json::json;
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("checks.db");
    let file = tmp.path().join("journal.json");
    let w = workspace();
    let original = "lab-01/latency/papers/claims/C-0013.md";
    let related = "lab-01/replication/model/study/claims/C-0013.md";
    let find = |key: &str| {
        w.relationships
            .nodes()
            .find(|e| e.key == key)
            .unwrap()
            .clone()
    };
    let cited = find(original);
    let assessment = find(related);
    let mut other = cited.clone();
    other.revision.push('x');
    std::fs::write(&file,serde_json::to_vec(&json!({
        "lab_id":"lab-01","solution_id":"sol-01",
        "events":[
            {"id":"basis","sequence":1,"occurred_at":999,"author":"team","reviewer":"reader","claim":assessment,
                "change":{"kind":"record","role":"supports","basis":[cited],"reason":"Uses the original claim"}},
            {"id":"revision","sequence":2,"occurred_at":1,"author":"team","reviewer":"reader","claim":assessment,
                "change":{"kind":"correct","supersedes":"basis","role":"inconclusive","basis":[other],"reason":"Different revision"}}
        ]
    })).unwrap()).unwrap();
    let mut store = VerificationStore::open(&path).unwrap();
    seed_accepted_sample(&mut store, &w);
    let scope = EditorialScope::from_workspace(&w);
    let finding = store
        .editorial_candidate(&scope, "task:q", "attempt:q")
        .unwrap();
    store
        .execute_editorial(
            "link",
            &scope,
            Some(&w),
            &EditorialAction::Link {
                finding,
                role: EvidenceRole::Challenges,
                editor: "author".into(),
                reason: "Investigate".into(),
                occurred_at: Some(3),
            },
        )
        .unwrap();
    let before = std::fs::read(&path).unwrap();
    let mut h = window(&path, w);
    let item = "Recorded challenge · #1 · attempt:q";
    press(&mut h, item);
    h.get_by_label("To inspect dependent assessments, load a review journal in Setup.");
    click(&mut h, "Setup");
    for (name, value) in [
        ("Journal file", file.to_str().unwrap()),
        ("Recorded through sequence", "1"),
    ] {
        h.query_all_by_label(name)
            .find(|n| n.accesskit_node().role() == egui::accesskit::Role::TextInput)
            .unwrap()
            .focus();
        h.run();
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
        h.event(egui::Event::Text(value.into()));
        h.run();
    }
    click(&mut h, "Show later corrections");
    press(&mut h, "Dependent assessments at journal entry #1 · 1");
    h.get_by_label("Uses the original claim");
    press(&mut h, related);
    assert_eq!(
        h.state().model.solution.nav.current.document.as_deref(),
        Some(related)
    );
    click(&mut h, "Setup");
    click(&mut h, "Use latest recorded assessments in graph");
    click(&mut h, "Show later corrections");
    click(&mut h, "Inbox");
    // The dependency jump moved into the replication study.
    h.get_by_label("Recorded context · 0");
    click(&mut h, "Whole solution inbox");
    press(&mut h, item);
    press(&mut h, "Dependent assessments at journal entry #2 · 0");
    h.get_by_label("No citations of this revision at the selected cut.");
    assert!(h.query_by_label("Uses the original claim").is_none());
    assert_eq!(before, std::fs::read(path).unwrap());
}

#[test]
fn compared_wording_belongs_to_the_selected_receipt_and_loaded_link() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("checks.db");
    let file = dir.path().join("peer.json");
    let transient = dir.path().join("no-copies.json");
    let original = dir.path().join("original.json");
    let w = workspace();
    w.save(&original, true).unwrap();
    let mut mapping = w.mapping.clone();
    let papers = dir.path().join("papers");
    std::fs::create_dir_all(papers.join("claims")).unwrap();
    std::fs::write(
        papers.join("claims/C-0013.md"),
        "---\nid: C-0013\n---\n## Statement\nPeer wording\n## Scope\nSampled subset only.\n",
    )
    .unwrap();
    mapping.get_mut("papers").unwrap().path = papers;
    let selected = Workspace::load(w.receipt.manifest.clone(), &mapping).unwrap();
    selected.save(&file, true).unwrap();
    selected.save(&transient, false).unwrap();
    let mut store = VerificationStore::open(&db).unwrap();
    seed_accepted_sample(&mut store, &w);
    let scope = EditorialScope::from_workspace(&w);
    let finding = store
        .editorial_candidate(&scope, "task:q", "attempt:q")
        .unwrap();
    let mut h = window(&db, w);
    press(&mut h, "Review challenges");
    press(&mut h, "Set review point");
    press(&mut h, "Confirm review point · #0");
    let current = h.state().model.solution.workspace.clone().unwrap();
    store
        .execute_editorial(
            "review",
            &scope,
            Some(&current),
            &EditorialAction::Link {
                finding,
                role: EvidenceRole::Challenges,
                editor: "analyst".into(),
                reason: "Investigate".into(),
                occurred_at: None,
            },
        )
        .unwrap();
    press(&mut h, "Reload inbox");
    press(&mut h, "Review challenges · 1");
    press(&mut h, "#1 · New challenge · A-02");
    assert!(h.query_by_label("Compare claim wording").is_none());
    h.state_mut().model.solution.save_path = file.display().to_string();
    h.run();
    press(&mut h, "Compare claim wording");
    h.get_by_label("Peer wording");
    h.get_by_label("Sampled subset only.");
    press(&mut h, "Inspect retained inputs");
    h.get_by_label("Source differs from recorded pin");
    h.get_by_label("Exact reconstruction unavailable");
    h.get_by_label("Peer wording");
    press(&mut h, "Show active decision");
    h.get_by_label("Reviewed claim");
    h.get_by_label("Selected comparison claim");
    h.get_by_label("Exact reconstruction unavailable");
    h.state_mut().model.solution.save_path = original.display().to_string();
    h.run();
    assert!(h.query_by_label("Retained evidence").is_none());
    press(&mut h, "Inspect retained inputs");
    h.get_by_label("Observation reconstructed from this snapshot");
    h.get_by_label("Signed value · +18.4 ms");
    let data = &current.receipt.versions["measurements"].files["series/a/latency.samples.json"];
    std::fs::remove_file(dir.path().join("original.json.files").join(&data.hash)).unwrap();
    press(&mut h, "Inspect retained inputs");
    h.get_by_label("Recorded source missing");
    h.get_by_label("Exact source available");
    assert!(h.query_by_label("Signed value · +18.4 ms").is_none());
    assert!(Arc::ptr_eq(
        h.state().model.solution.workspace.as_ref().unwrap(),
        &current
    ));
    h.state_mut().model.solution.save_path = transient.display().to_string();
    h.run();
    assert!(h.query_by_label("Peer wording").is_none());
    press(&mut h, "Compare claim wording");
    h.get_by_label("claim comparison requires a retained receipt");
    let s = &mut h.state_mut().model.solution;
    let old = s.inbox.comparison.take().unwrap();
    let stale = s.inbox.inspected.take().unwrap();
    press(&mut h, "Reload inbox");
    h.state_mut().model.solution.claim_compared(old);
    assert!(h.state().model.solution.inbox.comparison.is_none());
    let s = &mut h.state_mut().model.solution;
    s.save_path = original.display().to_string();
    s.evidence_inspected(stale);
    assert!(s.inbox.inspected.is_none());
}

fn experiment_map() -> Mapping {
    let mut map: Mapping = serde_json::from_str(include_str!(
        "../../../../docs/examples/experiments/local.json"
    ))
    .unwrap();
    for local in map.values_mut() {
        local.path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join(&local.path);
    }
    map
}

#[test]
fn from_accepted_finding_attaches_only_its_exact_sample() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("draft.db");
    let mut store = VerificationStore::open(&path).unwrap();
    let w = Workspace::load(
        include_str!("../../../../docs/examples/experiments/history.solution.json").into(),
        &experiment_map(),
    )
    .unwrap();
    let seed = FrozenSample::from_experiment(&w, "seed-grid", "fine", "S013").unwrap();
    let synapse = FrozenSample::from_experiment(&w, "synapse-budget", "all", "S013").unwrap();
    seed_target(&mut store, seed.clone());
    seed_named_target(&mut store, "other", synapse);
    let unchanged = std::fs::read(&path).unwrap();
    let mut h = window(&path, w);
    let action = "Use sample in claim draft";
    press(&mut h, "Accepted finding · task:q · attempt:q");
    press(&mut h, action);
    let attached = format!("Attached · {} · S013", seed.document());
    h.get_by_label(&attached);
    type_in(&mut h, 0, "C-0042");
    type_in(&mut h, 1, "Study-local draft");
    click(&mut h, "Inbox");
    press(&mut h, "Accepted finding · task:qother · attempt:qother");
    h.get_by_label(action).click_accesskit();
    for _ in 0..400 {
        h.step();
        if h.state().model.solution.failed {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let s = &h.state().model.solution;
    assert!(
        s.failed && s.message.contains("another sample"),
        "{}",
        s.message
    );
    assert!(!s.drafts.shown && s.inbox.shown);
    reveal(&mut h, "Draft claim");
    h.get_by_label("Draft claim").click_accesskit();
    h.run();
    h.get_by_label(&attached);
    use egui_kittest::kittest::NodeT;
    assert!(h
        .query_all_by_value("Study-local draft")
        .any(|node| node.accesskit_node().role() == egui::accesskit::Role::TextInput));
    assert_eq!(std::fs::read(&path).unwrap(), unchanged);
}

#[test]
fn draft_route_is_cancelled_after_leaving_the_finding_and_disabled_for_changed_inputs() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("draft.db");
    let mut store = VerificationStore::open(&path).unwrap();
    let w = workspace();
    seed_accepted_sample(&mut store, &w);
    let mut h = window(&path, w);
    let item = "Accepted finding · task:q · attempt:q";
    let action = "Use sample in claim draft";
    press(&mut h, item);
    let s = &mut h.state_mut().model.solution;
    let mounted = s.workspace.clone().unwrap();
    let selected = s.inbox.selected.clone().unwrap();
    s.read_inbox(&mounted, Some(Destination::Draft(selected.clone())));
    s.inbox.close();
    s.inbox.open();
    s.inbox.selected = Some(selected);
    settle(&mut h);
    assert!(!h.state().model.solution.drafts.shown);
    assert!(h.state().model.solution.inbox.shown);
    click(&mut h, "Inbox");
    press(&mut h, item);
    press(&mut h, action);
    h.get_by_label("Attached · lab-01/latency/papers/claims/C-0013.md · A-02");
    let mut other = mounted.mapping.clone();
    other.remove("measurements");
    let next = Workspace::load(mounted.receipt.manifest.clone(), &other).unwrap();
    let s = &mut h.state_mut().model.solution;
    s.install(Box::new(next), false);
    s.load_inbox(&s.workspace.clone().unwrap(), None);
    settle(&mut h);
    press(&mut h, item);
    h.get_by_label("Exact source unavailable in this view");
    assert!(h.query_by_label(action).is_none());
}

#[test]
fn archive_override_is_local_to_this_loaded_inbox_and_never_opens_a_workspace() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("checks.db");
    let exact = dir.path().join("exact.json");
    let missing = dir.path().join("absent.json");
    let setup = dir.path().join("save-target.json");
    let w = workspace();
    w.save(&exact, true).unwrap();
    let mut store = VerificationStore::open(&db).unwrap();
    seed_accepted_sample(&mut store, &w);
    let unchanged = std::fs::read(&db).unwrap();
    let mut h = window(&db, w);
    let s = &mut h.state_mut().model.solution;
    s.save_path = setup.display().to_string();
    s.prefs.snapshots = vec![missing.display().to_string(), exact.display().to_string()];
    let mounted = s.workspace.clone().unwrap();
    let item = "Accepted finding · task:q · attempt:q";
    press(&mut h, item);
    press(&mut h, "Choose archive");
    press(&mut h, "Use archive · #1");
    assert!(!missing.exists());
    assert!(h.state().model.solution.pending.is_none());
    press(&mut h, "Use archive · #2");
    assert!(h.query_by_label("Retained evidence").is_none());
    press(&mut h, "Inspect retained inputs");
    h.get_by_label("Observation reconstructed from this snapshot");
    let s = &h.state().model.solution;
    assert_eq!(s.save_path, setup.display().to_string());
    assert!(Arc::ptr_eq(&mounted, s.workspace.as_ref().unwrap()));
    press(&mut h, "Use Setup path");
    assert!(h.query_by_label("Retained evidence").is_none());
    press(&mut h, "Use archive · #2");
    press(&mut h, "Reload inbox");
    press(&mut h, item);
    let s = &h.state().model.solution;
    assert_eq!(s.inbox.chooser.path(&s.save_path), s.save_path);
    assert!(!setup.exists());
    assert_eq!(std::fs::read(db).unwrap(), unchanged);
}
