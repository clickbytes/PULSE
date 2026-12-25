use pulse::{
    solution::{relations::EvidenceRole, Mapping, Workspace},
    verification::{
        editorial::{EditorialAction, EditorialScope},
        inbox::{
            EditorialSelection as Selection, Inbox, InboxKey, InboxRecord, SourceAvailability,
        },
        Action, Decision, FrozenSample, Outcome, VerificationStore,
    },
};
use std::{fs, path::Path};

const CLAIM: &str = "lab-01/latency/papers/claims/C-0013.md";
const OTHER: &str = "lab-01/replication/model/study/claims/C-0013.md";

fn workspace(manifest: &str, map: &str) -> Workspace {
    let mut mapping: Mapping = serde_json::from_str(map).unwrap();
    for location in mapping.values_mut() {
        location.path = Path::new(env!("CARGO_MANIFEST_DIR")).join(&location.path);
    }
    Workspace::load(manifest.into(), &mapping).unwrap()
}

fn link(
    store: &mut VerificationStore,
    workspace: &Workspace,
    target: &FrozenSample,
    label: &str,
    role: EvidenceRole,
) -> InboxKey {
    let Outcome::Queued { task, attempt } = store
        .execute(
            &format!("queue-{label}"),
            &Action::Queue {
                target: Box::new(target.clone()),
                requested_by: "researcher".into(),
            },
        )
        .unwrap()
    else {
        panic!("expected queued attempt")
    };
    store
        .execute(
            &format!("run-{label}"),
            &Action::Run {
                task: task.clone(),
                attempt: attempt.clone(),
            },
        )
        .unwrap();
    let Outcome::Proposed { finding } = store
        .execute(
            &format!("propose-{label}"),
            &Action::Propose {
                task: task.clone(),
                attempt: attempt.clone(),
                author: "researcher".into(),
            },
        )
        .unwrap()
    else {
        panic!("expected proposed finding")
    };
    store
        .execute(
            &format!("accept-{label}"),
            &Action::Assess {
                task: task.clone(),
                attempt: attempt.clone(),
                finding: finding.id,
                decision: Decision::Accept,
                reviewer: "reader".into(),
                reason: "checked".into(),
                record: Default::default(),
            },
        )
        .unwrap();
    let scope = EditorialScope::from_workspace(workspace);
    let finding = store.editorial_candidate(&scope, &task, &attempt).unwrap();
    let event = store
        .execute_editorial(
            &format!("link-{label}"),
            &scope,
            Some(workspace),
            &EditorialAction::Link {
                finding,
                role,
                editor: "reader".into(),
                reason: "recorded reason".into(),
                occurred_at: None,
            },
        )
        .unwrap();
    InboxKey::Editorial(event.id)
}

#[test]
fn document_and_sample_queries_keep_scope_and_reject_stale_paired_inputs() {
    let w = workspace(
        include_str!("../docs/examples/solution/research.solution.json"),
        include_str!("../docs/examples/solution/local.json"),
    );
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("store.sqlite");
    let mut store = VerificationStore::open(&path).unwrap();
    let a = FrozenSample::from_workspace(&w, CLAIM, "A-02").unwrap();
    let b = FrozenSample::from_workspace(&w, CLAIM, "A-04").unwrap();
    let first = link(&mut store, &w, &a, "a", EvidenceRole::Challenges);
    let second = link(&mut store, &w, &b, "b", EvidenceRole::Supports);
    let snapshot = store.inbox_snapshot(&w).unwrap();
    drop(store);
    let inbox = Inbox::project(&w, &snapshot).unwrap();
    let before = fs::read(&path).unwrap();
    assert_eq!(
        inbox
            .editorial_for(&snapshot, &w, Selection::Document(CLAIM))
            .unwrap(),
        [first.clone(), second.clone()]
    );
    assert_eq!(
        inbox
            .editorial_for(&snapshot, &w, Selection::Sample(&b))
            .unwrap(),
        std::slice::from_ref(&second)
    );
    assert!(inbox
        .editorial_for(&snapshot, &w, Selection::Document(OTHER))
        .unwrap()
        .is_empty());
    assert!(inbox
        .editorial_for(&snapshot, &w, Selection::Document("C-0013"))
        .is_err());
    let Some(InboxRecord::Editorial(link)) = inbox.record(&snapshot, &second) else {
        panic!("expected link")
    };
    assert_eq!(link.role, EvidenceRole::Supports);
    assert_eq!(link.sequence, 2);
    assert_eq!(fs::read(path).unwrap(), before);

    let equivalent = Workspace::load(w.receipt.manifest.clone(), &w.mapping).unwrap();
    assert!(inbox
        .editorial_for(&snapshot, &equivalent, Selection::Document(CLAIM))
        .is_err());
    let other = VerificationStore::open(&temp.path().join("other.sqlite"))
        .unwrap()
        .inbox_snapshot(&w)
        .unwrap();
    assert!(inbox
        .editorial_for(&other, &w, Selection::Document(CLAIM))
        .is_err());
    let mut map = w.mapping.clone();
    map.remove("measurements");
    let changed = Workspace::load(w.receipt.manifest.clone(), &map).unwrap();
    let changed_inbox = Inbox::project(&changed, &snapshot).unwrap();
    assert_eq!(
        changed_inbox.row(&first).unwrap().source,
        SourceAvailability::Missing
    );
    assert!(changed_inbox
        .editorial_for(&snapshot, &changed, Selection::Document(CLAIM))
        .unwrap()
        .is_empty());
    assert!(changed_inbox
        .editorial_for(&snapshot, &changed, Selection::Sample(&a))
        .is_err());

    let receipt = temp.path().join("retained.json");
    w.save(&receipt, true).unwrap();
    let retained = Workspace::reopen(&receipt, &Mapping::default()).unwrap();
    let retained_inbox = Inbox::project(&retained, &snapshot).unwrap();
    assert_eq!(
        retained_inbox
            .editorial_for(&snapshot, &retained, Selection::Document(CLAIM))
            .unwrap()
            .len(),
        2
    );
    let data = &retained.receipt.versions["measurements"].files["series/a/latency.samples.json"];
    fs::remove_file(temp.path().join("retained.json.files").join(&data.hash)).unwrap();
    let damaged = Workspace::reopen(&receipt, &Mapping::default()).unwrap();
    assert_eq!(damaged.receipt.session, retained.receipt.session);
    assert!(damaged.view.unavailable.contains_key("measurements"));
    assert!(retained_inbox
        .editorial_for(&snapshot, &damaged, Selection::Document(CLAIM))
        .is_err());
}

#[test]
fn experiment_links_keep_equal_aliases_sample_ids_and_view_pins_distinct() {
    let w = workspace(
        include_str!("../docs/examples/experiments/research.solution.json"),
        include_str!("../docs/examples/experiments/local.json"),
    );
    let seed = FrozenSample::from_experiment(&w, "seed-grid", "fine", "S013").unwrap();
    let shared_coarse = FrozenSample::from_experiment(&w, "seed-grid", "coarse", "S012").unwrap();
    let shared_fine = FrozenSample::from_experiment(&w, "seed-grid", "fine", "S012").unwrap();
    let same_label = FrozenSample::from_experiment(&w, "synapse-budget", "all", "S013").unwrap();
    let temp = tempfile::tempdir().unwrap();
    let mut store = VerificationStore::open(&temp.path().join("checks.sqlite")).unwrap();
    let fine = link(&mut store, &w, &seed, "fine", EvidenceRole::Challenges);
    let coarse = link(
        &mut store,
        &w,
        &shared_coarse,
        "coarse",
        EvidenceRole::Supports,
    );
    let synapse = link(
        &mut store,
        &w,
        &same_label,
        "synapse",
        EvidenceRole::Inconclusive,
    );
    let snapshot = store.inbox_snapshot(&w).unwrap();
    let inbox = Inbox::project(&w, &snapshot).unwrap();
    assert_eq!(
        inbox
            .editorial_for(&snapshot, &w, Selection::Experiment("seed-grid"))
            .unwrap(),
        [fine, coarse]
    );
    assert_eq!(
        inbox
            .editorial_for(&snapshot, &w, Selection::Experiment("synapse-budget"))
            .unwrap(),
        std::slice::from_ref(&synapse)
    );
    assert_eq!(
        inbox
            .editorial_for(&snapshot, &w, Selection::Sample(&same_label))
            .unwrap(),
        [synapse]
    );
    assert!(inbox
        .editorial_for(&snapshot, &w, Selection::Sample(&shared_fine))
        .unwrap()
        .is_empty());
    assert!(inbox
        .editorial_for(&snapshot, &w, Selection::Experiment("C-017"))
        .is_err());
}
