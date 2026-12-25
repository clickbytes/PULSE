#[path = "../../../tests/support/startup_alias.rs"]
pub(super) mod startup_alias;
use super::*;
use crate::PulseApp;
use egui_kittest::{kittest::Queryable, Harness};
use pulse::verification::VerificationStore;
use pulse::verification::{Action, Decision, FrozenSample, Outcome as CheckOutcome};
use std::time::Duration;

pub(super) const VIEW: egui::Vec2 = egui::vec2(640., 560.);

pub(super) fn workspace() -> Workspace {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut mapping: Mapping =
        serde_json::from_str(include_str!("../../../docs/examples/solution/local.json")).unwrap();
    for entry in mapping.values_mut() {
        entry.path = root.join(&entry.path);
    }
    Workspace::load(
        include_str!("../../../docs/examples/solution/research.solution.json").into(),
        &mapping,
    )
    .unwrap()
}

pub(super) fn seed_accepted_sample(store: &mut VerificationStore, w: &Workspace) {
    let target =
        FrozenSample::from_workspace(w, "lab-01/latency/papers/claims/C-0013.md", "A-02").unwrap();
    seed_target(store, target);
}
pub(super) fn seed_target(store: &mut VerificationStore, target: FrozenSample) {
    seed_named_target(store, "", target);
}

pub(super) fn seed_named_target(store: &mut VerificationStore, suffix: &str, target: FrozenSample) {
    let CheckOutcome::Queued { task, attempt } = store
        .execute(
            &format!("q{suffix}"),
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
            &format!("r{suffix}"),
            &Action::Run {
                task: task.clone(),
                attempt: attempt.clone(),
            },
        )
        .unwrap();
    let CheckOutcome::Proposed { finding } = store
        .execute(
            &format!("p{suffix}"),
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
            &format!("a{suffix}"),
            &Action::Assess {
                task,
                attempt,
                finding: finding.id,
                decision: Decision::Accept,
                reviewer: "Reviewer".into(),
                reason: "Frozen observation checked.".into(),
                record: Default::default(),
            },
        )
        .unwrap();
}

pub(super) fn settle(h: &mut Harness<'_, PulseApp>) {
    for _ in 0..400 {
        h.step();
        if h.state().model.solution.pending.is_none()
            && !h.state().model.solution.startup.checking()
        {
            h.run();
            let studio = &h.state().model.solution;
            assert!(!studio.failed, "{}", studio.message);
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("local worker did not finish");
}

pub(super) fn type_in(h: &mut Harness<'_, PulseApp>, index: usize, text: &str) {
    h.query_all_by_role(egui::accesskit::Role::TextInput)
        .nth(index)
        .unwrap()
        .focus();
    h.run();
    h.event(egui::Event::Text(text.into()));
    h.run();
}

/// Opens the top bar's menu when `label` is one of its lines and is not on screen.
pub(super) fn reveal<S>(h: &mut Harness<'_, S>, label: &str) {
    use egui_kittest::kittest::NodeT;
    const LINES: [&str; 10] = [
        "Checks",
        "Inbox",
        "Draft claim",
        "Setup",
        "Refresh · F5",
        "Projects",
        "PL / EN",
        "Open start page",
        "Reset layout",
        "Startup review",
    ];
    let shown = h
        .query_all_by_label(label)
        .any(|node| node.accesskit_node().role() != egui::accesskit::Role::Label);
    if LINES.contains(&label) && !shown {
        h.get_by_label("More").focus();
        h.run_steps(2);
        h.key_press(egui::Key::Enter);
        h.run_steps(3);
    }
}

pub(super) fn click(h: &mut Harness<'_, PulseApp>, label: &str) {
    reveal(h, label);
    h.get_by_label(label).scroll_to_me();
    h.run();
    h.get_by_label(label).click();
    settle(h);
}

pub(super) fn press(h: &mut Harness<'_, PulseApp>, label: &str) {
    reveal(h, label);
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
