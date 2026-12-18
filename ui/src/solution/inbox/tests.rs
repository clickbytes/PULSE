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
