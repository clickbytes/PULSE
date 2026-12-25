use pulse::{
    solution::{relations::EvidenceRole, Mapping, Workspace},
    verification::{
        editorial::{
            AcceptedFindingRef, EditorialAction, EditorialChange, EditorialClaim, EditorialScope,
        },
        Action, Decision, FrozenSample, Outcome, VerificationStore,
    },
};
use serde_json::{json, Value};
use std::{fs, path::Path};

const CLAIM: &str = "lab-01/latency/papers/claims/C-0013.md";

fn measurement(root: &Path) -> Workspace {
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/examples/solution");
    for path in [
        "papers/claims/C-0013.md",
        "model/study/claims/C-0013.md",
        "measurements/series/a/latency.samples.json",
    ] {
        let destination = root.join(path);
        fs::create_dir_all(destination.parent().unwrap()).unwrap();
        fs::copy(examples.join(path), destination).unwrap();
    }
    let mut map: Mapping =
        serde_json::from_slice(&fs::read(examples.join("local.json")).unwrap()).unwrap();
    for (id, local) in &mut map {
        local.path = root.join(id);
    }
    Workspace::load(
        include_str!("../docs/examples/solution/research.solution.json").into(),
        &map,
    )
    .unwrap()
}

fn experiment(root: &Path) -> Workspace {
    let mut mapping = json!({});
    for (id, file, manifest, csv) in [
        (
            "seed",
            "seed.csv",
            include_bytes!("../fixtures/seed/manifest.json").as_slice(),
            include_bytes!("../fixtures/seed/seed.csv").as_slice(),
        ),
        (
            "synapse",
            "synapse.csv",
            include_bytes!("../fixtures/synapse/manifest.json").as_slice(),
            include_bytes!("../fixtures/synapse/synapse.csv").as_slice(),
        ),
    ] {
        let path = root.join(id);
        fs::create_dir(&path).unwrap();
        fs::write(path.join("manifest.json"), manifest).unwrap();
        fs::write(path.join(file), csv).unwrap();
        mapping[format!("{id}-data")] = json!({"provider":"folder","path":path});
    }
    Workspace::load(
        include_str!("../docs/examples/experiments/research.solution.json").into(),
        &serde_json::from_value(mapping).unwrap(),
    )
    .unwrap()
}

fn finding(
    store: &mut VerificationStore,
    target: FrozenSample,
    prefix: &str,
    decision: Decision,
    reason: &str,
) -> (String, String) {
    let Outcome::Queued { task, attempt } = store
        .execute(
            &format!("{prefix}-queue"),
            &Action::Queue {
                target: Box::new(target),
                requested_by: "analyst".into(),
            },
        )
        .unwrap()
    else {
        panic!("expected queued attempt")
    };
    store
        .execute(
            &format!("{prefix}-run"),
            &Action::Run {
                task: task.clone(),
                attempt: attempt.clone(),
            },
        )
        .unwrap();
    let Outcome::Proposed { finding } = store
        .execute(
            &format!("{prefix}-propose"),
            &Action::Propose {
                task: task.clone(),
                attempt: attempt.clone(),
                author: "analyst".into(),
            },
        )
        .unwrap()
    else {
        panic!("expected proposed finding")
    };
    store
        .execute(
            &format!("{prefix}-accept"),
            &Action::Assess {
                task: task.clone(),
                attempt: attempt.clone(),
                finding: finding.id,
                decision,
                reviewer: "reviewer".into(),
                reason: reason.into(),
                record: Default::default(),
            },
        )
        .unwrap();
    (task, attempt)
}

fn accepted(
    store: &mut VerificationStore,
    target: FrozenSample,
    prefix: &str,
) -> AcceptedFindingRef {
    let scope = EditorialScope {
        lab: target.lab().into(),
        solution: target.solution().into(),
    };
    let (task, attempt) = finding(
        store,
        target,
        prefix,
        Decision::Accept,
        "checked original data",
    );
    store.editorial_candidate(&scope, &task, &attempt).unwrap()
}

fn link(finding: AcceptedFindingRef, role: EvidenceRole) -> EditorialAction {
    EditorialAction::Link {
        finding,
        role,
        editor: "editor".into(),
        reason: "evidence applies to the frozen claim".into(),
        occurred_at: Some(33),
    }
}

fn correction(head: &str, reason: &str) -> EditorialAction {
    EditorialAction::Correct {
        head: head.into(),
        role: EvidenceRole::Inconclusive,
        editor: "editor".into(),
        reason: reason.into(),
        occurred_at: Some(33),
    }
}

fn withdraw(head: &str) -> EditorialAction {
    EditorialAction::Withdraw {
        head: head.into(),
        editor: "editor".into(),
        reason: "source interpretation withdrawn".into(),
        occurred_at: None,
    }
}

#[test]
fn document_link_keeps_chronology_after_retry_and_input_drift() {
    let tmp = tempfile::tempdir().unwrap();
    let w = measurement(tmp.path());
    let scope = EditorialScope::from_workspace(&w);
    let db = tmp.path().join("checks.sqlite");
    let mut store = VerificationStore::open(&db).unwrap();
    let accepted = accepted(
        &mut store,
        FrozenSample::from_workspace(&w, CLAIM, "A-02").unwrap(),
        "original",
    );
    assert!(store
        .editorial_at(&scope, u64::MAX)
        .unwrap()
        .events
        .is_empty());
    store
        .execute(
            "retry",
            &Action::Retry {
                task: accepted.task.clone(),
                attempt: accepted.attempt.clone(),
                requested_by: "reviewer".into(),
            },
        )
        .unwrap();
    let request = link(accepted.clone(), EvidenceRole::Supports);
    let first = store
        .execute_editorial("link", &scope, Some(&w), &request)
        .unwrap();
    let EditorialChange::Link {
        finding,
        claim,
        role,
    } = &first.change
    else {
        panic!("expected link")
    };
    assert_eq!(finding.as_ref(), &accepted);
    assert_eq!(*role, EvidenceRole::Supports);
    let EditorialClaim::Document {
        key,
        source,
        statement,
        ..
    } = claim.as_ref()
    else {
        panic!("expected document pin")
    };
    assert_eq!(key, CLAIM);
    assert_eq!(source.revision, w.receipt.versions["papers"].revision);
    assert!(statement.contains("20 ms"));
    let corrected = store
        .execute_editorial(
            "correct",
            &scope,
            Some(&w),
            &correction(&first.id, "limited coverage"),
        )
        .unwrap();
    assert_eq!((first.sequence, corrected.sequence), (1, 2));
    assert_eq!(first.occurred_at, corrected.occurred_at);
    let wrong = EditorialAction::Correct {
        head: first.id.clone(),
        role: EvidenceRole::Challenges,
        editor: "other editor".into(),
        reason: "stale decision".into(),
        occurred_at: None,
    };
    assert!(store
        .execute_editorial("stale", &scope, Some(&w), &wrong)
        .unwrap_err()
        .0
        .contains("stale"));
    assert!(store
        .execute_editorial("repeat-link", &scope, Some(&w), &request)
        .is_err());
    drop(store);

    let document = tmp.path().join("papers/claims/C-0013.md");
    let original = fs::read(&document).unwrap();
    fs::remove_file(&document).unwrap();
    let moved = Workspace::load(w.receipt.manifest.clone(), &w.mapping).unwrap();
    let mut store = VerificationStore::open(&db).unwrap();
    assert!(store
        .execute_editorial(
            "after-drift",
            &scope,
            Some(&moved),
            &correction(&corrected.id, "late")
        )
        .unwrap_err()
        .0
        .contains("frozen workspace"));
    assert_eq!(
        store
            .execute_editorial("link", &scope, None, &request)
            .unwrap(),
        first
    );
    let last = store
        .execute_editorial("withdraw", &scope, None, &withdraw(&corrected.id))
        .unwrap();
    assert_eq!(last.sequence, 3);
    assert_eq!(last.occurred_at, None);
    let complete = store.editorial_at(&scope, u64::MAX).unwrap();
    assert!(complete.active.is_empty());
    assert_eq!(complete.events, [first.clone(), corrected.clone(), last]);
    let historical = store.editorial_at(&scope, 1).unwrap();
    assert_eq!(historical.active[0].head, first.id);
    assert_eq!(historical.active[0].role, EvidenceRole::Supports);
    let between = store.editorial_at(&scope, 2).unwrap();
    assert_eq!(between.active[0].head, corrected.id);
    assert_eq!(between.active[0].role, EvidenceRole::Inconclusive);
    let task = store.task(&accepted.task).unwrap().unwrap();
    assert_eq!(task.attempts.len(), 2);
    assert_eq!(
        task.attempts[0].assessment.as_ref().unwrap().decision,
        Decision::Accept
    );
    assert_eq!(
        store
            .execute_editorial("link", &scope, None, &request)
            .unwrap(),
        first
    );
    fs::write(document, original).unwrap();
    let matched = Workspace::load(w.receipt.manifest.clone(), &w.mapping).unwrap();
    let restored = store
        .execute_editorial("relink", &scope, Some(&matched), &request)
        .unwrap();
    assert_eq!(restored.sequence, 4);
    assert_ne!(restored.link, first.link);
    assert_eq!(store.editorial_at(&scope, 3).unwrap().active.len(), 0);
    assert_eq!(
        store.editorial_at(&scope, 4).unwrap().active[0].link,
        restored.link
    );
}

#[test]
fn experiment_uses_its_own_claim_pin_and_rejects_altered_refs_or_target_json() {
    let tmp = tempfile::tempdir().unwrap();
    let w = experiment(tmp.path());
    let scope = EditorialScope::from_workspace(&w);
    let mut store = VerificationStore::open(&tmp.path().join("checks.sqlite")).unwrap();
    let seed = accepted(
        &mut store,
        FrozenSample::from_experiment(&w, "seed-grid", "fine", "S013").unwrap(),
        "seed",
    );
    let syn = accepted(
        &mut store,
        FrozenSample::from_experiment(&w, "synapse-budget", "all", "S013").unwrap(),
        "syn",
    );
    let mut wrong = seed.clone();
    wrong.record_hash = syn.record_hash.clone();
    assert!(store
        .execute_editorial(
            "wrong-ref",
            &scope,
            Some(&w),
            &link(wrong, EvidenceRole::Challenges)
        )
        .is_err());
    assert!(serde_json::from_value::<EditorialAction>(json!({
        "kind":"link","finding":seed,"role":"challenges","editor":"editor","reason":"reason",
        "claim":{"alias":"fabricated"}
    }))
    .is_err());
    for (id, reference, role, project) in [
        ("seed-link", seed, EvidenceRole::Challenges, "seed"),
        ("syn-link", syn, EvidenceRole::OutsideScope, "synapse"),
    ] {
        let request = link(reference, role);
        let encoded = serde_json::to_value(&request).unwrap();
        assert_eq!(encoded["kind"], "link");
        let action: EditorialAction = serde_json::from_value(encoded).unwrap();
        let event = store
            .execute_editorial(id, &scope, Some(&w), &action)
            .unwrap();
        assert!(
            matches!(event.change, EditorialChange::Link { claim, role: selected, .. }
            if matches!(claim.as_ref(), EditorialClaim::Experiment { bundle_project, claim, source, .. }
                if bundle_project == project && !claim.alias.is_empty() && source.path == "manifest.json")
            && selected == role)
        );
    }
    assert_eq!(store.editorial_at(&scope, 2).unwrap().active.len(), 2);
}

#[test]
fn scoped_heads_and_accepted_records_cannot_be_reused_across_stores() {
    let tmp = tempfile::tempdir().unwrap();
    let w = measurement(tmp.path());
    let scope = EditorialScope::from_workspace(&w);
    let target = FrozenSample::from_workspace(&w, CLAIM, "A-02").unwrap();
    let mut a = VerificationStore::open(&tmp.path().join("a.db")).unwrap();
    let mut b = VerificationStore::open(&tmp.path().join("b.db")).unwrap();
    let mut c = VerificationStore::open(&tmp.path().join("c.db")).unwrap();
    let first = accepted(&mut a, target.clone(), "reused");
    let identical = accepted(&mut c, target.clone(), "reused");
    let (task, attempt) = finding(
        &mut b,
        target,
        "reused",
        Decision::Accept,
        "different local decision reason",
    );
    let second = b.editorial_candidate(&scope, &task, &attempt).unwrap();
    assert_eq!(first.assessment, second.assessment);
    assert_eq!(first.input_hash, second.input_hash);
    assert_ne!(first.record_hash, second.record_hash);
    assert_eq!(first.record_hash, identical.record_hash);
    assert_ne!(first.store_id, identical.store_id);
    let c_task = c.task(&identical.task).unwrap().unwrap();
    let c_projection = c.editorial_at(&scope, u64::MAX).unwrap();
    assert_eq!(
        c_projection.candidate(&c_task, &identical.attempt).unwrap(),
        identical
    );
    let mut missing_store = serde_json::to_value(&first).unwrap();
    missing_store.as_object_mut().unwrap().remove("store_id");
    assert!(serde_json::from_value::<AcceptedFindingRef>(missing_store).is_err());
    let request = link(first, EvidenceRole::Supports);
    let a_event = a
        .execute_editorial("same", &scope, Some(&w), &request)
        .unwrap();
    assert!(b
        .execute_editorial("wrong", &scope, Some(&w), &request)
        .is_err());
    assert!(c
        .execute_editorial("same", &scope, Some(&w), &request)
        .unwrap_err()
        .0
        .contains("different store"));
    let c_event = c
        .execute_editorial(
            "same",
            &scope,
            Some(&w),
            &link(identical, EvidenceRole::Supports),
        )
        .unwrap();
    assert_ne!(a_event.id, c_event.id);
    assert!(c
        .execute_editorial("same", &scope, None, &request)
        .unwrap_err()
        .0
        .contains("different store"));
    assert_eq!(c.editorial_at(&scope, u64::MAX).unwrap().events, [c_event]);
    let b_event = b
        .execute_editorial(
            "same",
            &scope,
            Some(&w),
            &link(second, EvidenceRole::Supports),
        )
        .unwrap();
    assert_ne!(a_event.id, b_event.id);
    assert!(b
        .execute_editorial("wrong-head", &scope, None, &withdraw(&a_event.id))
        .unwrap_err()
        .0
        .contains("different store"));
    assert_eq!(
        b.editorial_at(&scope, u64::MAX).unwrap().active[0].head,
        b_event.id
    );
}

#[test]
fn legacy_store_cannot_issue_editorial_candidates_or_migrate_on_read() {
    let tmp = tempfile::tempdir().unwrap();
    let w = measurement(tmp.path());
    let scope = EditorialScope::from_workspace(&w);
    for version in [1, 2] {
        let db = tmp.path().join(format!("legacy-{version}.db"));
        let mut current = VerificationStore::open(&db).unwrap();
        let finding = accepted(
            &mut current,
            FrozenSample::from_workspace(&w, CLAIM, "A-02").unwrap(),
            "source",
        );
        drop(current);
        let raw = rusqlite::Connection::open(&db).unwrap();
        raw.execute_batch("DROP TABLE editorial_events; DROP TABLE editorial_store;")
            .unwrap();
        if version == 1 {
            raw.execute_batch(
                "DROP TABLE handoff_policy; DROP TABLE handoffs; DROP TABLE handoff_commands;",
            )
            .unwrap();
        }
        raw.pragma_update(None, "user_version", version).unwrap();
        drop(raw);
        let before = fs::read(&db).unwrap();
        let legacy = VerificationStore::open_read_only(&db).unwrap();
        assert_eq!(legacy.editorial_store_id().unwrap(), None);
        let projection = legacy.editorial_at(&scope, u64::MAX).unwrap();
        assert!(projection.store_id.is_none());
        assert!(legacy
            .editorial_candidate(&scope, &finding.task, &finding.attempt)
            .unwrap_err()
            .0
            .contains("migrated database"));
        let task = legacy.task(&finding.task).unwrap().unwrap();
        assert!(projection.candidate(&task, &finding.attempt).is_err());
        drop(legacy);
        assert_eq!(fs::read(&db).unwrap(), before);
    }
}

#[test]
fn concurrent_corrections_commit_one_head_and_reject_stale_replays() {
    let tmp = tempfile::tempdir().unwrap();
    let w = measurement(tmp.path());
    let scope = EditorialScope::from_workspace(&w);
    let db = tmp.path().join("checks.sqlite");
    let mut store = VerificationStore::open(&db).unwrap();
    let accepted = accepted(
        &mut store,
        FrozenSample::from_workspace(&w, CLAIM, "A-02").unwrap(),
        "source",
    );
    let first = store
        .execute_editorial(
            "link",
            &scope,
            Some(&w),
            &link(accepted, EvidenceRole::Supports),
        )
        .unwrap();
    let action = correction(&first.id, "explicit change");
    let gate = std::sync::Barrier::new(4);
    let outcomes: Vec<_> = std::thread::scope(|scope_threads| {
        let workers: Vec<_> = (0..4)
            .map(|_| {
                scope_threads.spawn(|| {
                    let mut store = VerificationStore::open(&db).unwrap();
                    gate.wait();
                    store
                        .execute_editorial("correct", &scope, Some(&w), &action)
                        .unwrap()
                })
            })
            .collect();
        workers
            .into_iter()
            .map(|worker| worker.join().unwrap())
            .collect()
    });
    assert!(outcomes.iter().all(|event| event == &outcomes[0]));
    assert!(store
        .execute_editorial(
            "correct",
            &scope,
            Some(&w),
            &correction(&first.id, "conflict")
        )
        .unwrap_err()
        .0
        .contains("conflicting"));
    assert!(store
        .execute_editorial("independent-stale", &scope, Some(&w), &action)
        .unwrap_err()
        .0
        .contains("stale"));
    let result = store.editorial_at(&scope, u64::MAX).unwrap();
    assert_eq!(result.recorded_through, 2);
    assert_eq!(result.events.len(), 2);
    assert_eq!(result.active[0].head, outcomes[0].id);
}

#[test]
fn previous_version_read_and_migration_preserve_the_source_and_reject_corrupt_history() {
    let tmp = tempfile::tempdir().unwrap();
    let w = measurement(tmp.path());
    let scope = EditorialScope::from_workspace(&w);
    let db = tmp.path().join("checks.sqlite");
    let mut store = VerificationStore::open(&db).unwrap();
    let accepted = accepted(
        &mut store,
        FrozenSample::from_workspace(&w, CLAIM, "A-02").unwrap(),
        "source",
    );
    drop(store);
    let raw = rusqlite::Connection::open(&db).unwrap();
    raw.execute_batch(
        "DROP TABLE editorial_events; DROP TABLE editorial_store; PRAGMA user_version = 2;",
    )
    .unwrap();
    let old = VerificationStore::open_read_only(&db).unwrap();
    let projection = old.editorial_at(&scope, u64::MAX).unwrap();
    assert!(projection.store_id.is_none());
    assert!(projection.events.is_empty());
    assert_eq!(
        raw.query_row("PRAGMA user_version", [], |row| row.get::<_, u32>(0))
            .unwrap(),
        2
    );
    drop(old);

    let mut store = VerificationStore::open(&db).unwrap();
    let restored = store
        .editorial_candidate(&scope, &accepted.task, &accepted.attempt)
        .unwrap();
    assert_eq!(restored.record_hash, accepted.record_hash);
    assert_ne!(restored.store_id, accepted.store_id);
    assert!(store
        .execute_editorial(
            "stale-store",
            &scope,
            Some(&w),
            &link(accepted, EvidenceRole::Supports)
        )
        .is_err());
    let accepted = restored;
    let first = store
        .execute_editorial(
            "link",
            &scope,
            Some(&w),
            &link(accepted.clone(), EvidenceRole::Supports),
        )
        .unwrap();
    assert_eq!(
        raw.query_row("PRAGMA user_version", [], |row| row.get::<_, u32>(0))
            .unwrap(),
        3
    );
    assert_eq!(
        VerificationStore::open(&db)
            .unwrap()
            .editorial_at(&scope, 1)
            .unwrap()
            .store_id
            .as_deref(),
        Some(first.store_id.as_str())
    );

    let changed = correction(&first.id, "correction");
    raw.execute_batch(
        "CREATE TRIGGER editorial_fail BEFORE INSERT ON editorial_events
         WHEN NEW.command_id = 'correct' BEGIN SELECT RAISE(ABORT, 'interrupted'); END;",
    )
    .unwrap();
    assert!(store
        .execute_editorial("correct", &scope, Some(&w), &changed)
        .is_err());
    assert_eq!(
        store
            .editorial_at(&scope, u64::MAX)
            .unwrap()
            .recorded_through,
        1
    );
    raw.execute_batch("DROP TRIGGER editorial_fail").unwrap();
    let second = store
        .execute_editorial("correct", &scope, Some(&w), &changed)
        .unwrap();
    assert_eq!(second.sequence, 2);

    let body: String = raw
        .query_row(
            "SELECT body FROM editorial_events WHERE command_id = 'correct'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    let state: String = raw
        .query_row(
            "SELECT state FROM verification_tasks WHERE id = ?1",
            [&accepted.task],
            |row| row.get(0),
        )
        .unwrap();
    raw.execute(
        "UPDATE editorial_events SET body = '{} ' WHERE command_id = 'correct'",
        [],
    )
    .unwrap();
    assert!(store
        .editorial_at(&scope, 2)
        .unwrap_err()
        .0
        .contains("checksum"));
    raw.execute(
        "UPDATE editorial_events SET body = ?1 WHERE command_id = 'correct'",
        [&body],
    )
    .unwrap();
    let mut corrupt: Value = serde_json::from_str(&state).unwrap();
    corrupt["attempts"][0]["assessment"]["reason"] = json!("edited outside the store");
    raw.execute(
        "UPDATE verification_tasks SET state = ?1 WHERE id = ?2",
        [corrupt.to_string(), accepted.task],
    )
    .unwrap();
    assert!(store
        .editorial_at(&scope, 2)
        .unwrap_err()
        .0
        .contains("differs from the stored attempt"));
}

#[test]
fn append_preflights_prior_scope_gaps_and_unrelated_accepted_content() {
    let tmp = tempfile::tempdir().unwrap();
    let w = measurement(tmp.path());
    let scope = EditorialScope::from_workspace(&w);
    let db = tmp.path().join("checks.db");
    let mut store = VerificationStore::open(&db).unwrap();
    let target = FrozenSample::from_workspace(&w, CLAIM, "A-02").unwrap();
    let first = accepted(&mut store, target.clone(), "first");
    let second = accepted(&mut store, target.clone(), "second");
    let third = accepted(&mut store, target, "third");
    store
        .execute_editorial(
            "one",
            &scope,
            Some(&w),
            &link(first.clone(), EvidenceRole::Supports),
        )
        .unwrap();
    let second_action = link(second, EvidenceRole::Inconclusive);
    let second_event = store
        .execute_editorial("two", &scope, Some(&w), &second_action)
        .unwrap();
    let pending = link(third, EvidenceRole::Challenges);
    let raw = rusqlite::Connection::open(&db).unwrap();
    let task: String = raw
        .query_row(
            "SELECT state FROM verification_tasks WHERE id = ?1",
            [&first.task],
            |row| row.get(0),
        )
        .unwrap();
    let mut damaged: Value = serde_json::from_str(&task).unwrap();
    damaged["attempts"][0]["assessment"]["reason"] = json!("edited previous acceptance");
    raw.execute(
        "UPDATE verification_tasks SET state = ?1 WHERE id = ?2",
        [damaged.to_string(), first.task.clone()],
    )
    .unwrap();
    let error = store
        .execute_editorial("three", &scope, Some(&w), &pending)
        .unwrap_err();
    assert!(
        error.0.contains("differs from the stored attempt"),
        "{}",
        error.0
    );
    let events = || {
        let mut query = raw
            .prepare("SELECT sequence FROM editorial_events ORDER BY sequence")
            .unwrap();
        query
            .query_map([], |row| row.get::<_, i64>(0))
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap()
    };
    assert_eq!(events(), [1, 2]);
    raw.execute(
        "UPDATE verification_tasks SET state = ?1 WHERE id = ?2",
        [task, first.task],
    )
    .unwrap();
    raw.execute("DELETE FROM editorial_events WHERE command_id = 'one'", [])
        .unwrap();
    let error = store
        .execute_editorial("three", &scope, Some(&w), &pending)
        .unwrap_err();
    assert!(error.0.contains("recording sequence gap"), "{}", error.0);
    assert_eq!(events(), [2]);
    assert_eq!(
        store
            .execute_editorial("two", &scope, None, &second_action)
            .unwrap(),
        second_event
    );
}

#[test]
fn editorial_candidate_refuses_an_altered_value_in_the_same_threshold_band() {
    let tmp = tempfile::tempdir().unwrap();
    let w = experiment(tmp.path());
    let scope = EditorialScope::from_workspace(&w);
    let db = tmp.path().join("checks.db");
    let mut store = VerificationStore::open(&db).unwrap();
    let reference = accepted(
        &mut store,
        FrozenSample::from_experiment(&w, "synapse-budget", "all", "S013").unwrap(),
        "actual",
    );
    let raw = rusqlite::Connection::open(&db).unwrap();
    let task: String = raw
        .query_row(
            "SELECT state FROM verification_tasks WHERE id = ?1",
            [&reference.task],
            |row| row.get(0),
        )
        .unwrap();
    let mut damaged: Value = serde_json::from_str(&task).unwrap();
    assert_eq!(damaged["attempts"][0]["observation"]["value"], -1.0);
    damaged["attempts"][0]["observation"]["value"] = json!(-999.0);
    raw.execute(
        "UPDATE verification_tasks SET state = ?1 WHERE id = ?2",
        [damaged.to_string(), reference.task.clone()],
    )
    .unwrap();
    assert!(store
        .editorial_candidate(&scope, &reference.task, &reference.attempt)
        .is_err());
    assert!(store
        .execute_editorial(
            "fabricated",
            &scope,
            Some(&w),
            &link(reference, EvidenceRole::Supports)
        )
        .is_err());
    assert!(store
        .editorial_at(&scope, u64::MAX)
        .unwrap()
        .events
        .is_empty());
}

#[test]
fn cli_compares_only_against_a_verified_review_point_in_the_same_store() {
    let dir = tempfile::tempdir().unwrap();
    let w = measurement(dir.path());
    let scope = EditorialScope::from_workspace(&w);
    let path = dir.path().join("checks.db");
    let previous = dir.path().join("previous.json");
    let mut store = VerificationStore::open(&path).unwrap();
    let read = |since: bool| {
        let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_pulse"));
        cmd.args(["verify", "challenges"]).arg(&path).args([
            "--lab",
            &scope.lab,
            "--solution",
            &scope.solution,
        ]);
        if since {
            cmd.arg("--since").arg(&previous);
        }
        cmd.output().unwrap()
    };
    let initial = read(false);
    assert!(initial.status.success());
    let initial: Value = serde_json::from_slice(&initial.stdout).unwrap();
    assert!(initial["comparison"].is_null());
    assert_eq!(initial["cut"]["through"], 0);
    fs::write(&previous, serde_json::to_vec(&initial).unwrap()).unwrap();
    let accepted = accepted(
        &mut store,
        FrozenSample::from_workspace(&w, CLAIM, "A-02").unwrap(),
        "challenge-cli",
    );
    let e = store
        .execute_editorial(
            "raise",
            &scope,
            Some(&w),
            &link(accepted, EvidenceRole::Challenges),
        )
        .unwrap();
    let after = read(true);
    assert!(
        after.status.success(),
        "{}",
        String::from_utf8_lossy(&after.stderr)
    );
    let after: Value = serde_json::from_slice(&after.stdout).unwrap();
    assert_eq!(after["comparison"]["rows"][0]["status"], "new");
    assert_eq!(after["comparison"]["rows"][0]["current_head"]["id"], e.id);
    assert_eq!(after["comparison"]["rows"][0]["link"], e.link);
    assert_eq!(
        after["comparison"]["rows"][0]["current_head"]["sequence"],
        1
    );
    assert_eq!(
        after["comparison"]["rows"][0]["current_head"]["role"],
        "challenges"
    );
    assert_eq!(after["comparison"]["counts"]["new"], 1);
    assert_eq!(after["comparison"]["page"]["limit"], 25);
    assert!(!after
        .to_string()
        .contains("evidence applies to the frozen claim"));
    assert!(!after.to_string().contains("\"editor\""));
    assert!(after["comparison"]["rows"][0].get("claim").is_none());
    store
        .execute_editorial("retract", &scope, None, &withdraw(&e.id))
        .unwrap();
    let history = fs::read(&path).unwrap();
    let interval: Value = serde_json::from_slice(&read(true).stdout).unwrap();
    assert_eq!(interval["comparison"]["rows"][0]["status"], "transient");
    fs::write(&previous, serde_json::to_vec(&after["cut"]).unwrap()).unwrap();
    let point: Value = serde_json::from_slice(&read(true).stdout).unwrap();
    assert_eq!(point["comparison"]["rows"][0]["status"], "removed");
    let mut damaged = after["cut"].clone();
    damaged["prefix_digest"] = json!("0".repeat(64));
    fs::write(&previous, serde_json::to_vec(&damaged).unwrap()).unwrap();
    assert!(!read(true).status.success());
    assert_eq!(fs::read(&path).unwrap(), history);
}

#[test]
fn cli_challenges_pages_and_rejects_nonregular_or_oversized_review_points() {
    let dir = tempfile::tempdir().unwrap();
    let w = measurement(dir.path());
    let scope = EditorialScope::from_workspace(&w);
    let database = dir.path().join("checks.db");
    let mut store = VerificationStore::open(&database).unwrap();
    let invoke = |database: &Path, args: &[&str]| {
        std::process::Command::new(env!("CARGO_BIN_EXE_pulse"))
            .args(["verify", "challenges"])
            .arg(database)
            .args(["--lab", &scope.lab, "--solution", &scope.solution])
            .args(args)
            .output()
            .unwrap()
    };
    let json = |output: std::process::Output| {
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_slice::<Value>(&output.stdout).unwrap()
    };
    let initial = json(invoke(&database, &[]));
    let checkpoint = dir.path().join("checkpoint.json");
    fs::write(&checkpoint, serde_json::to_vec(&initial["cut"]).unwrap()).unwrap();
    let target = FrozenSample::from_workspace(&w, CLAIM, "A-02").unwrap();
    let links: Vec<_> = (0..3)
        .map(|index| {
            let accepted = accepted(&mut store, target.clone(), &format!("accept-page-{index}"));
            store
                .execute_editorial(
                    &format!("link-page-{index}"),
                    &scope,
                    Some(&w),
                    &link(accepted, EvidenceRole::Challenges),
                )
                .unwrap()
        })
        .collect();
    let withdrawn = store
        .execute_editorial("withdraw-middle", &scope, None, &withdraw(&links[1].id))
        .unwrap();
    let history = fs::read(&database).unwrap();
    let since = ["--since", checkpoint.to_str().unwrap()];
    let page = |offset: &str| {
        let mut args = since.to_vec();
        args.extend(["--offset", offset, "--limit", "1"]);
        json(invoke(&database, &args))
    };
    for (offset, expected, next) in [
        ("0", &links[0], json!(1)),
        ("1", &links[2], json!(2)),
        ("2", &withdrawn, Value::Null),
    ] {
        let result = page(offset);
        assert_eq!(result["cut"]["through"], 4);
        let comparison = &result["comparison"];
        assert_eq!(
            comparison["page"],
            json!({
                "offset": offset.parse::<usize>().unwrap(), "limit": 1, "total": 3, "next_offset": next
            })
        );
        assert_eq!(
            comparison["counts"],
            json!({
                "new":2, "updated":0, "unchanged":0, "removed":0, "transient":1
            })
        );
        assert_eq!(comparison["rows"][0]["current_head"]["id"], expected.id);
        assert_eq!(comparison["rows"][0]["link"], expected.link);
    }
    let beyond = page("1000");
    assert_eq!(beyond["comparison"]["rows"], json!([]));
    assert_eq!(beyond["comparison"]["page"]["next_offset"], Value::Null);
    let transient = page("2");
    assert_eq!(
        transient["comparison"]["rows"][0]["effective_role"],
        Value::Null
    );
    assert_eq!(
        transient["comparison"]["rows"][0]["became_challenge"]["id"],
        links[1].id
    );

    fs::write(&checkpoint, serde_json::to_vec(&transient).unwrap()).unwrap();
    let same = json(invoke(&database, &since));
    assert_eq!(same["comparison"]["counts"]["unchanged"], 2);
    assert_eq!(same["comparison"]["page"]["total"], 2);
    assert_eq!(same["cut"], transient["cut"]);
    assert!(!invoke(&database, &["--limit", "1"]).status.success());
    for (option, value) in [
        ("--limit", "0"),
        ("--limit", "101"),
        ("--offset", "-1"),
        ("--offset", "x"),
    ] {
        let mut args = since.to_vec();
        args.extend([option, value]);
        assert!(!invoke(&database, &args).status.success());
    }
    let dir_error = invoke(&database, &["--since", dir.path().to_str().unwrap()]);
    assert!(!dir_error.status.success());
    assert!(String::from_utf8_lossy(&dir_error.stderr).contains("regular file"));
    fs::OpenOptions::new()
        .write(true)
        .open(&checkpoint)
        .unwrap()
        .set_len(4 * 1024 * 1024 + 1)
        .unwrap();
    let huge_error = invoke(&database, &since);
    assert!(!huge_error.status.success());
    assert!(String::from_utf8_lossy(&huge_error.stderr).contains("4 MiB"));

    let separate = dir.path().join("separate.db");
    drop(VerificationStore::open(&separate).unwrap());
    fs::write(&checkpoint, serde_json::to_vec(&initial).unwrap()).unwrap();
    let separate_error = invoke(&separate, &since);
    assert!(!separate_error.status.success());
    assert!(String::from_utf8_lossy(&separate_error.stderr).contains("another store"));
    fs::write(&checkpoint, br#"{"cut":42,"comparison":null}"#).unwrap();
    assert!(!invoke(&database, &since).status.success());
    assert_eq!(fs::read(&database).unwrap(), history);
}
