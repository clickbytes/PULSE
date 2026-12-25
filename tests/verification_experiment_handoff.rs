use pulse::{
    rules::Method,
    solution::{
        digest,
        relations::{Endpoint, EntityKind},
        Local, Mapping, Provider, Workspace,
    },
    verification::{
        handoff::{
            ExperimentComparison, HandoffAction, HandoffOutcome, HandoffPayload, RecipientDecision,
        },
        Action, CheckResult, Decision, FrozenSample, Outcome, VerificationStore,
    },
};
use serde_json::{json, Value};
use std::{fs, path::Path};

const SOLUTION: &str = include_str!("../docs/examples/experiments/research.solution.json");
const SEED: &str = include_str!("../fixtures/seed/seed.csv");
const SEED_CONTRACT: &str = include_str!("../fixtures/seed/manifest.json");

fn copies(root: &Path) -> Mapping {
    let mut mapping = Mapping::new();
    for (name, data, contract) in [
        ("seed", SEED, SEED_CONTRACT),
        (
            "synapse",
            include_str!("../fixtures/synapse/synapse.csv"),
            include_str!("../fixtures/synapse/manifest.json"),
        ),
    ] {
        let path = root.join(name);
        fs::create_dir_all(&path).unwrap();
        fs::write(path.join(format!("{name}.csv")), data).unwrap();
        fs::write(path.join("manifest.json"), contract).unwrap();
        mapping.insert(
            format!("{name}-data"),
            Local {
                provider: Provider::Folder,
                path,
            },
        );
    }
    mapping
}

fn accepted(
    store: &mut VerificationStore,
    w: &Workspace,
    id: &str,
    view: &str,
) -> (String, String, String) {
    let target = FrozenSample::from_experiment(w, id, view, "S013").unwrap();
    let Outcome::Queued { task, attempt } = store
        .execute(
            &format!("queue-{id}"),
            &Action::Queue {
                target: Box::new(target),
                requested_by: "Requester".into(),
            },
        )
        .unwrap()
    else {
        panic!("expected a queued check")
    };
    store
        .execute(
            &format!("run-{id}"),
            &Action::Run {
                task: task.clone(),
                attempt: attempt.clone(),
            },
        )
        .unwrap();
    let Outcome::Proposed { finding } = store
        .execute(
            &format!("finding-{id}"),
            &Action::Propose {
                task: task.clone(),
                attempt: attempt.clone(),
                author: "Analyst".into(),
            },
        )
        .unwrap()
    else {
        panic!("expected a proposed finding")
    };
    let Outcome::Assessed { assessment } = store
        .execute(
            &format!("review-{id}"),
            &Action::Assess {
                task: task.clone(),
                attempt: attempt.clone(),
                finding: finding.id,
                decision: Decision::Accept,
                reviewer: "Reviewer".into(),
                reason: "Exact signed sample checked.".into(),
                record: Default::default(),
            },
        )
        .unwrap()
    else {
        panic!("expected an accepted finding")
    };
    (task, attempt, assessment.id)
}

fn endpoint(w: &Workspace, node: &str) -> Endpoint {
    Endpoint {
        kind: EntityKind::Study,
        key: format!("{}/{}/{node}", w.manifest.lab_id, w.manifest.solution_id),
        revision: w.receipt.manifest_hash.clone(),
    }
}

fn propose(task: &str, attempt: &str, recipient: Endpoint, purpose: &str) -> HandoffAction {
    HandoffAction::ProposeExperiment {
        task: task.into(),
        attempt: attempt.into(),
        recipient,
        purpose: purpose.into(),
        author: "Sender".into(),
    }
}

fn approve(id: &str) -> HandoffAction {
    HandoffAction::Approve {
        handoff: id.into(),
        reviewer: "Operator".into(),
    }
}

fn set_policy(store: &mut VerificationStore, w: &Workspace, id: &str, enabled: bool) {
    store
        .execute_handoff(
            id,
            w,
            &HandoffAction::SetEnabled {
                enabled,
                actor: "Operator".into(),
            },
        )
        .unwrap();
}

#[test]
fn explicitly_delivers_both_signed_policies_and_preserves_receipted_assessment() {
    let temp = tempfile::tempdir().unwrap();
    let w = Workspace::load(SOLUTION.into(), &copies(temp.path())).unwrap();
    let path = temp.path().join("checks.sqlite");
    let mut store = VerificationStore::open(&path).unwrap();
    set_policy(&mut store, &w, "enable", true);
    for (key, view, sender, recipient_node, method, comparison, value, result) in [
        (
            "seed-grid",
            "fine",
            "seed",
            "synapse",
            Method::ExpV1,
            ExperimentComparison::Absolute,
            0.34,
            CheckResult::AboveThreshold,
        ),
        (
            "synapse-budget",
            "all",
            "synapse",
            "seed",
            Method::BudgetV1,
            ExperimentComparison::Upper,
            -1.,
            CheckResult::AtOrBelowThreshold,
        ),
    ] {
        let (task, attempt, assessment) = accepted(&mut store, &w, key, view);
        let recipient = endpoint(&w, recipient_node);
        let action = propose(&task, &attempt, recipient.clone(), "Review signed sample.");
        let command = format!("handoff-{key}");
        let proposed = store.execute_handoff(&command, &w, &action).unwrap();
        assert_eq!(
            store.execute_handoff(&command, &w, &action).unwrap(),
            proposed
        );
        assert!(store
            .execute_handoff(&format!("duplicate-{key}"), &w, &action)
            .is_err());
        assert!(store
            .execute_handoff(
                &command,
                &w,
                &propose(&task, &attempt, recipient.clone(), "Different purpose")
            )
            .is_err());

        let HandoffOutcome::Proposed { handoff } = proposed else {
            panic!("expected proposal")
        };
        assert!(store.handoff_for(&w, &recipient, &handoff).is_err());
        let HandoffOutcome::Approved { approval } = store
            .execute_handoff(&format!("approve-{key}"), &w, &approve(&handoff))
            .unwrap()
        else {
            panic!("expected approval")
        };
        assert!(store.handoff_for(&w, &recipient, &handoff).is_err());
        store
            .execute_handoff(
                &format!("deliver-{key}"),
                &w,
                &HandoffAction::Deliver {
                    handoff: handoff.clone(),
                    approval: approval.id,
                    actor: "Operator".into(),
                },
            )
            .unwrap();
        assert!(store
            .handoff_for(&w, &endpoint(&w, sender), &handoff)
            .is_err());

        let received = store.handoff_for(&w, &recipient, &handoff).unwrap();
        let evidence = received.payload.experiment().unwrap();
        assert_eq!(received.route, [endpoint(&w, sender), recipient.clone()]);
        assert_eq!(evidence.selection.method, method);
        assert_eq!(evidence.selection.view, view);
        assert_eq!(evidence.comparison, comparison);
        assert_eq!(
            evidence.coverage.samples,
            if method == Method::ExpV1 { 17 } else { 3 }
        );
        assert_eq!(received.payload.assessment, assessment);
        assert!((received.payload.value - value).abs() < 1e-9);
        assert_eq!(received.payload.result, result);
        assert_eq!(received.payload.unit, method.unit());
        assert_eq!(
            received.payload.input_hash,
            store.task(&task).unwrap().unwrap().target.hash()
        );
        let wire = serde_json::to_value(&received.payload).unwrap();
        assert!(wire.get("document").is_none());
        assert!(wire.get("measurement").is_none());
        let serialized = serde_json::to_string(&received.payload).unwrap();
        for secret_field in [
            "claim_text",
            "raw_input",
            "observed_bits",
            "latency_bits",
            "manifest_input",
            "dataset_input",
        ] {
            assert!(!serialized.contains(secret_field));
        }
        assert_eq!(
            serde_json::from_value::<HandoffPayload>(wire).unwrap(),
            received.payload
        );
        assert!(serde_json::from_value::<HandoffAction>(json!({
            "kind": "propose_experiment", "task": task, "attempt": attempt, "recipient": recipient,
            "purpose": "Forward received payload", "author": "Operator", "forward_from": handoff
        }))
        .is_err());

        let count_before = store.tasks().unwrap().len();
        store
            .execute_handoff(
                &format!("answer-{key}"),
                &w,
                &HandoffAction::Respond {
                    handoff: handoff.clone(),
                    recipient: recipient.clone(),
                    decision: RecipientDecision::RequestVerification,
                    actor: "Recipient".into(),
                    reason: "An independent check is needed.".into(),
                },
            )
            .unwrap();
        assert_eq!(store.tasks().unwrap().len(), count_before);
        let original = store.task(&task).unwrap().unwrap();
        store
            .execute(
                &format!("retry-{key}"),
                &Action::Retry {
                    task: task.clone(),
                    attempt: attempt.clone(),
                    requested_by: "Requester".into(),
                },
            )
            .unwrap();
        let retried = store.task(&task).unwrap().unwrap();
        assert_eq!(
            received.recorded_attempt(&retried),
            Some(&original.attempts[0])
        );
        store
            .execute_handoff(
                &format!("withdraw-{key}"),
                &w,
                &HandoffAction::Withdraw {
                    handoff: handoff.clone(),
                    actor: "Sender".into(),
                    reason: "Withdraw local delivery.".into(),
                },
            )
            .unwrap();
        assert!(store.handoff_for(&w, &recipient, &handoff).is_err());
        let audited = store.handoff(&handoff).unwrap().unwrap();
        assert!(audited.withdrawal.is_some());
        assert_eq!(audited.payload, received.payload);
    }
    drop(store);
    assert_eq!(
        VerificationStore::open_read_only(&path)
            .unwrap()
            .exchange(&w)
            .unwrap()
            .records
            .len(),
        2
    );
}

#[test]
fn rejects_stale_recipient_data_and_policy_and_keeps_legacy_propose_document_only() {
    let temp = tempfile::tempdir().unwrap();
    let map = copies(temp.path());
    let w = Workspace::load(SOLUTION.into(), &map).unwrap();
    let mut store = VerificationStore::open(&temp.path().join("stale.sqlite")).unwrap();
    let (task, attempt, _) = accepted(&mut store, &w, "seed-grid", "fine");
    let recipient = endpoint(&w, "synapse");
    let action = propose(
        &task,
        &attempt,
        recipient.clone(),
        "Review captured evidence",
    );
    assert!(store
        .execute_handoff("draft", &w, &action)
        .unwrap_err()
        .0
        .contains("disabled"));
    set_policy(&mut store, &w, "enable", true);

    let legacy = HandoffAction::Propose {
        task: task.clone(),
        attempt: attempt.clone(),
        recipient: "synapse".into(),
        purpose: "Wrong action".into(),
        author: "Operator".into(),
        forward_from: None,
    };
    assert!(store
        .execute_handoff("legacy", &w, &legacy)
        .unwrap_err()
        .0
        .contains("unavailable for experiment checks"));
    assert!(store
        .execute_handoff(
            "self",
            &w,
            &propose(&task, &attempt, endpoint(&w, "seed"), "Wrong recipient")
        )
        .unwrap_err()
        .0
        .contains("repeats a study"));
    let mut raw: Value = serde_json::from_str(SOLUTION).unwrap();
    raw["nodes"][2]["name"] = json!("Renamed recipient");
    let revised_manifest = Workspace::load(raw.to_string(), &map).unwrap();
    assert!(store
        .execute_handoff("wrong-revision", &revised_manifest, &action)
        .unwrap_err()
        .0
        .contains("recipient revision"));

    let HandoffOutcome::Proposed { handoff } = store.execute_handoff("draft", &w, &action).unwrap()
    else {
        panic!("expected a draft")
    };
    let path = &map["seed-data"].path;
    let mut contract: Value = serde_json::from_str(SEED_CONTRACT).unwrap();
    let new_csv = format!("{SEED}\n");
    contract["dataset"]["sha256"] = json!(digest(new_csv.as_bytes()));
    contract["dataset"]["revision"] = json!(2);
    fs::write(path.join("seed.csv"), new_csv).unwrap();
    fs::write(path.join("manifest.json"), contract.to_string()).unwrap();
    let changed = Workspace::load(SOLUTION.into(), &map).unwrap();
    assert!(store
        .execute_handoff("approve-changed", &changed, &approve(&handoff))
        .unwrap_err()
        .0
        .contains("inputs changed"));
    let HandoffOutcome::Approved { approval } = store
        .execute_handoff("approve-exact", &w, &approve(&handoff))
        .unwrap()
    else {
        panic!("expected approval")
    };
    let deliver = HandoffAction::Deliver {
        handoff: handoff.clone(),
        approval: approval.id,
        actor: "Operator".into(),
    };
    assert!(store
        .execute_handoff("deliver-changed", &changed, &deliver)
        .unwrap_err()
        .0
        .contains("inputs changed"));
    assert!(store
        .execute_handoff("deliver-wrong-revision", &revised_manifest, &deliver)
        .unwrap_err()
        .0
        .contains("recipient revision"));
    let fingerprint = store.exchange(&w).unwrap().fingerprint().unwrap();
    set_policy(&mut store, &w, "disable", false);
    set_policy(&mut store, &w, "reenable", true);
    assert!(store
        .execute_handoff_checked("stale-screen", &w, &deliver, Some(&fingerprint))
        .unwrap_err()
        .0
        .contains("history changed"));
    assert!(store
        .execute_handoff("old-approval", &w, &deliver)
        .unwrap_err()
        .0
        .contains("generation stale"));
    assert!(store.handoff(&handoff).unwrap().unwrap().delivery.is_none());
    assert_eq!(store.exchange(&w).unwrap().records.len(), 1);
}

#[test]
fn legacy_payload_serializes_byte_for_byte_and_rejects_mixed_provenance() {
    let legacy = concat!(
        r#"{"finding":"f","assessment":"a","sample":"A-02","value":18.4,"unit":"ms","threshold":20.0,"result":"at_or_below_threshold","input_hash":"digest","#,
        r#""document":{"repository":"papers","path":"claims/C-0013.md","revision":"doc-rev","hash":"doc-hash","bytes":123},"#,
        r#""measurement":{"repository":"measurements","path":"series/a/samples.json","revision":"data-rev","hash":"data-hash","bytes":456}}"#
    );
    let decoded: HandoffPayload = serde_json::from_str(legacy).unwrap();
    assert_eq!(serde_json::to_string(&decoded).unwrap(), legacy);
    assert_eq!(
        decoded.measurement().unwrap().document.path,
        "claims/C-0013.md"
    );
    let mut mixed: Value = serde_json::from_str(legacy).unwrap();
    mixed["experiment"] = json!({"comparison":"upper"});
    assert!(serde_json::from_value::<HandoffPayload>(mixed).is_err());
}
