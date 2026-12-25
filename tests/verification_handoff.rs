use pulse::{
    solution::{Mapping, Workspace},
    verification::{
        handoff::{HandoffAction as H, HandoffOutcome as O, RecipientDecision},
        Action, Decision, FrozenSample, Outcome, VerificationStore,
    },
};
use std::{
    fs,
    path::{Path, PathBuf},
};

const CLAIM: &str = "lab-01/latency/papers/claims/C-0013.md";
const SERIES: &str = "series/a/latency.samples.json";

struct Demo {
    raw: String,
    map: Mapping,
    workspace: Workspace,
    db: PathBuf,
}

fn demo(root: &Path) -> Demo {
    let mut map: Mapping =
        serde_json::from_str(include_str!("../docs/examples/solution/local.json")).unwrap();
    let source = map["measurements"].path.join(SERIES);
    map.get_mut("measurements").unwrap().path = root.join("measurements");
    let series = map["measurements"].path.join(SERIES);
    fs::create_dir_all(series.parent().unwrap()).unwrap();
    fs::copy(source, series).unwrap();
    let mut manifest: serde_json::Value = serde_json::from_str(include_str!(
        "../docs/examples/solution/research.solution.json"
    ))
    .unwrap();
    manifest["nodes"][0]["children"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!("followup"));
    manifest["nodes"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({
            "id": "followup", "name": "Follow-up", "kind": "research",
            "bindings": [{"repo": "papers", "role": "main", "root": "."}]
        }));
    let raw = manifest.to_string();
    Demo {
        workspace: Workspace::load(raw.clone(), &map).unwrap(),
        raw,
        map,
        db: root.join("verification.sqlite"),
    }
}

fn run(
    store: &mut VerificationStore,
    workspace: &Workspace,
    decision: Option<Decision>,
) -> (String, String) {
    let target = FrozenSample::from_workspace(workspace, CLAIM, "A-04").unwrap();
    let Outcome::Queued { task, attempt } = store
        .execute(
            "queue",
            &Action::Queue {
                target: Box::new(target),
                requested_by: "source researcher".into(),
            },
        )
        .unwrap()
    else {
        panic!("expected queued task")
    };
    store
        .execute(
            "run",
            &Action::Run {
                task: task.clone(),
                attempt: attempt.clone(),
            },
        )
        .unwrap();
    if let Some(decision) = decision {
        let Outcome::Proposed { finding } = store
            .execute(
                "finding",
                &Action::Propose {
                    task: task.clone(),
                    attempt: attempt.clone(),
                    author: "source researcher".into(),
                },
            )
            .unwrap()
        else {
            panic!("expected proposed finding")
        };
        store
            .execute(
                "review",
                &Action::Assess {
                    task: task.clone(),
                    attempt: attempt.clone(),
                    finding: finding.id,
                    decision,
                    reviewer: "source reviewer".into(),
                    reason: "sample scoped".into(),
                    record: Default::default(),
                },
            )
            .unwrap();
    }
    (task, attempt)
}

fn enable(store: &mut VerificationStore, workspace: &Workspace, command: &str, enabled: bool) {
    store
        .execute_handoff(
            command,
            workspace,
            &H::SetEnabled {
                enabled,
                actor: "owner".into(),
            },
        )
        .unwrap();
}

fn propose(task: &str, attempt: &str, recipient: &str, purpose: &str, parent: Option<&str>) -> H {
    H::Propose {
        task: task.into(),
        attempt: attempt.into(),
        recipient: recipient.into(),
        purpose: purpose.into(),
        author: "source researcher".into(),
        forward_from: parent.map(str::to_owned),
    }
}

fn create(
    store: &mut VerificationStore,
    workspace: &Workspace,
    command: &str,
    action: &H,
) -> String {
    let O::Proposed { handoff } = store.execute_handoff(command, workspace, action).unwrap() else {
        panic!("expected proposed handoff")
    };
    handoff
}

fn approval(
    store: &mut VerificationStore,
    workspace: &Workspace,
    command: &str,
    id: &str,
) -> String {
    let O::Approved { approval } = store
        .execute_handoff(
            command,
            workspace,
            &H::Approve {
                handoff: id.into(),
                reviewer: "handoff reviewer".into(),
            },
        )
        .unwrap()
    else {
        panic!("expected approved handoff")
    };
    approval.id
}

fn deliver(id: &str, approval: &str) -> H {
    H::Deliver {
        handoff: id.into(),
        approval: approval.into(),
        actor: "source researcher".into(),
    }
}

#[test]
fn local_handoff_reopens_with_exact_provenance_and_the_recipient_response() {
    let tmp = tempfile::tempdir().unwrap();
    let demo = demo(tmp.path());
    let w = &demo.workspace;
    let mut store = VerificationStore::open(&demo.db).unwrap();
    let (task, attempt) = run(&mut store, w, Some(Decision::Accept));
    let action = propose(
        &task,
        &attempt,
        "replication",
        "review this threshold crossing",
        None,
    );
    assert!(store.execute_handoff("propose", w, &action).is_err());
    enable(&mut store, w, "enable", true);
    let id = create(&mut store, w, "propose", &action);
    assert_eq!(create(&mut store, w, "propose", &action), id);
    assert!(store.execute_handoff("duplicate", w, &action).is_err());
    let proposed = store.handoff(&id).unwrap().unwrap();
    assert!(proposed.recipient.key.ends_with("/replication"));
    assert_eq!(proposed.recipient.revision, w.receipt.manifest_hash);
    assert_eq!(proposed.payload.value, 21.5);
    let measurement = &proposed.payload.measurement().unwrap().measurement;
    assert_eq!(measurement.path, SERIES);
    assert_eq!(
        measurement.revision,
        w.receipt.versions["measurements"].revision
    );
    assert!(proposed.delivery.is_none());
    assert!(store.handoff_for(w, &proposed.recipient, &id).is_err());
    assert!(store
        .execute_handoff("no approval", w, &deliver(&id, "wrong"))
        .is_err());
    let approved = approval(&mut store, w, "approve", &id);
    let delivered = store
        .execute_handoff("deliver", w, &deliver(&id, &approved))
        .unwrap();
    assert_eq!(
        store
            .execute_handoff("deliver", w, &deliver(&id, &approved))
            .unwrap(),
        delivered
    );
    assert!(store
        .execute_handoff("duplicate delivery", w, &deliver(&id, &approved))
        .is_err());
    assert!(store.handoff_for(w, &proposed.sender, &id).is_err());
    enable(&mut store, w, "pause after delivery", false);
    assert!(store.handoff_for(w, &proposed.recipient, &id).is_ok());
    let answer = H::Respond {
        handoff: id.clone(),
        recipient: proposed.recipient.clone(),
        decision: RecipientDecision::Dismiss,
        actor: "recipient researcher".into(),
        reason: "criterion outside recipient scope".into(),
    };
    let receipt = store.execute_handoff("response", w, &answer).unwrap();
    assert!(store
        .execute_handoff("duplicate answer", w, &answer)
        .is_err());
    drop(store);
    let mut store = VerificationStore::open(&demo.db).unwrap();
    assert_eq!(
        store.execute_handoff("response", w, &answer).unwrap(),
        receipt
    );
    let recovered = store.handoff(&id).unwrap().unwrap();
    assert_eq!(recovered.purpose, proposed.purpose);
    assert_eq!(recovered.payload, proposed.payload);
    assert_eq!(
        recovered.response.unwrap().decision,
        RecipientDecision::Dismiss
    );
    let source = store.task(&task).unwrap().unwrap();
    assert_eq!(
        source.attempts[0].assessment.as_ref().unwrap().decision,
        Decision::Accept
    );
    assert_eq!(store.tasks().unwrap().len(), 1);
}

#[test]
fn rejects_stale_policy_live_source_changes_and_out_of_scope_studies() {
    let tmp = tempfile::tempdir().unwrap();
    let demo = demo(tmp.path());
    let w = &demo.workspace;
    let mut store = VerificationStore::open(&demo.db).unwrap();
    let (task, attempt) = run(&mut store, w, Some(Decision::Accept));
    enable(&mut store, w, "enable", true);
    for recipient in ["unknown", "program", "latency", "another/sol/replication"] {
        let action = propose(&task, &attempt, recipient, "purpose", None);
        assert!(store.execute_handoff("invalid", w, &action).is_err());
    }
    let action = propose(&task, &attempt, "replication", "stale policy", None);
    let id = create(&mut store, w, "propose", &action);
    let first = approval(&mut store, w, "approve", &id);
    enable(&mut store, w, "disable", false);
    assert!(store
        .execute_handoff("while disabled", w, &deliver(&id, &first))
        .is_err());
    enable(&mut store, w, "reenable", true);
    assert!(store
        .execute_handoff("stale policy", w, &deliver(&id, &first))
        .is_err());
    assert!(store
        .execute_handoff("duplicate proposal", w, &action)
        .is_err());

    let action = propose(&task, &attempt, "replication", "stale source", None);
    let id = create(&mut store, w, "propose after policy change", &action);
    let source = demo.map["measurements"].path.join(SERIES);
    let original = fs::read(&source).unwrap();
    let mut changed: serde_json::Value = serde_json::from_slice(&original).unwrap();
    changed["samples"]["A-04"] = serde_json::json!(28.0);
    fs::write(&source, changed.to_string()).unwrap();
    let changed = Workspace::load(demo.raw.clone(), &demo.map).unwrap();
    let approve = H::Approve {
        handoff: id.clone(),
        reviewer: "reviewer".into(),
    };
    assert!(store
        .execute_handoff("changed sources", &changed, &approve)
        .is_err());
    fs::write(&source, &original).unwrap();
    let restored = Workspace::load(demo.raw.clone(), &demo.map).unwrap();
    let approved = approval(&mut store, &restored, "approve restored", &id);
    let mut renamed: serde_json::Value = serde_json::from_str(&demo.raw).unwrap();
    renamed["nodes"][2]["name"] = serde_json::json!("Changed recipient context");
    let new_context = Workspace::load(renamed.to_string(), &demo.map).unwrap();
    assert!(store
        .execute_handoff("changed recipient", &new_context, &deliver(&id, &approved))
        .is_err());
    fs::remove_file(source).unwrap();
    let missing = Workspace::load(demo.raw.clone(), &demo.map).unwrap();
    assert!(store
        .execute_handoff("missing source", &missing, &deliver(&id, &approved))
        .is_err());

    let mut foreign: serde_json::Value = serde_json::from_str(&demo.raw).unwrap();
    foreign["labId"] = serde_json::json!("foreign");
    let foreign = Workspace::load(foreign.to_string(), &demo.map).unwrap();
    assert!(store
        .execute_handoff("cross lab", &foreign, &approve)
        .is_err());
}

#[test]
fn forwarding_is_manual_and_cannot_loop_or_reuse_a_withdrawn_parent() {
    let tmp = tempfile::tempdir().unwrap();
    let demo = demo(tmp.path());
    let w = &demo.workspace;
    let mut store = VerificationStore::open(&demo.db).unwrap();
    let (task, attempt) = run(&mut store, w, Some(Decision::Accept));
    enable(&mut store, w, "enable", true);
    let parent = create(
        &mut store,
        w,
        "parent",
        &propose(&task, &attempt, "replication", "first hop", None),
    );
    let action = propose(&task, &attempt, "followup", "second hop", Some(&parent));
    assert!(store.execute_handoff("premature", w, &action).is_err());
    let approved = approval(&mut store, w, "approve parent", &parent);
    store
        .execute_handoff("send parent", w, &deliver(&parent, &approved))
        .unwrap();
    assert!(store
        .execute_handoff(
            "cycle",
            w,
            &propose(
                &task,
                &attempt,
                "latency",
                "return to origin",
                Some(&parent)
            )
        )
        .is_err());
    let child = create(&mut store, w, "child", &action);
    let child_before = store.handoff(&child).unwrap().unwrap();
    assert_eq!(child_before.route.len(), 3);
    assert_eq!(
        child_before.sender,
        store.handoff(&parent).unwrap().unwrap().recipient
    );
    let approved = approval(&mut store, w, "approve child", &child);
    store
        .execute_handoff("send child", w, &deliver(&child, &approved))
        .unwrap();
    let withdraw = H::Withdraw {
        handoff: parent,
        actor: "source researcher".into(),
        reason: "source withdrawn".into(),
    };
    store
        .execute_handoff("withdraw parent", w, &withdraw)
        .unwrap();
    assert!(store
        .handoff_for(w, &child_before.recipient, &child)
        .is_err());
    assert!(store.handoff(&child).unwrap().unwrap().delivery.is_some());
}

#[test]
fn unrelated_observation_does_not_create_a_handoff() {
    let tmp = tempfile::tempdir().unwrap();
    let demo = demo(tmp.path());
    let w = &demo.workspace;
    let mut store = VerificationStore::open(&demo.db).unwrap();
    let (task, attempt) = run(&mut store, w, None);
    enable(&mut store, w, "enable", true);
    let action = propose(&task, &attempt, "replication", "manual request", None);
    assert!(store.execute_handoff("propose", w, &action).is_err());
    assert!(store.handoff("handoff:propose").unwrap().is_none());
}

#[test]
fn upgrades_first_verification_schema_without_losing_source_tasks() {
    let tmp = tempfile::tempdir().unwrap();
    let demo = demo(tmp.path());
    let w = &demo.workspace;
    let mut store = VerificationStore::open(&demo.db).unwrap();
    let (task, attempt) = run(&mut store, w, Some(Decision::Accept));
    drop(store);
    let raw = rusqlite::Connection::open(&demo.db).unwrap();
    raw.execute_batch(
        "DROP TABLE handoff_policy;
         DROP TABLE handoffs;
         DROP TABLE handoff_commands;
         DROP TABLE editorial_events;
         DROP TABLE editorial_store;
         PRAGMA user_version = 1;",
    )
    .unwrap();
    drop(raw);
    let mut store = VerificationStore::open(&demo.db).unwrap();
    enable(&mut store, w, "enable upgraded store", true);
    let id = create(
        &mut store,
        w,
        "propose in upgraded store",
        &propose(
            &task,
            &attempt,
            "replication",
            "review after migration",
            None,
        ),
    );
    assert_eq!(store.handoff(&id).unwrap().unwrap().task, task);
}

#[test]
fn operator_trace_never_redirects_to_another_attempt_or_recipient_revision() {
    let tmp = tempfile::tempdir().unwrap();
    let demo = demo(tmp.path());
    let w = &demo.workspace;
    let mut store = VerificationStore::open(&demo.db).unwrap();
    let (task, attempt) = run(&mut store, w, Some(Decision::Accept));
    enable(&mut store, w, "enable", true);
    let id = create(
        &mut store,
        w,
        "send",
        &propose(&task, &attempt, "replication", "inspect", None),
    );
    let mut h = store.handoff(&id).unwrap().unwrap();
    store
        .execute(
            "retry",
            &Action::Retry {
                task,
                attempt: attempt.clone(),
                requested_by: "Author".into(),
            },
        )
        .unwrap();
    let task = store.tasks().unwrap().pop().unwrap();
    assert_eq!(h.recorded_attempt(&task).unwrap().id, attempt);
    assert_eq!(h.recipient_study(w), Some("replication"));
    h.recipient.revision = "other".into();
    assert!(h.recipient_study(w).is_none());
    h.payload.assessment = "unrelated".into();
    assert!(h.recorded_attempt(&task).is_none());
}
