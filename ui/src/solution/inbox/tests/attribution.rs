use super::*;
use pulse::verification::{Outcome as CheckOutcome, VerificationStore};

#[test]
fn retained_observation_belongs_to_the_exact_recorded_attempt_and_finding() {
    let dir = tempfile::tempdir().unwrap();
    let database = dir.path().join("attribution.sqlite");
    let archive = dir.path().join("snapshot.json");
    let w = workspace();
    w.save_selection(&archive, true, None, None).unwrap();

    let mut store = VerificationStore::open(&database).unwrap();
    seed_accepted_sample(&mut store, &w);
    let scope = EditorialScope::from_workspace(&w);
    let old = store
        .editorial_candidate(&scope, "task:q", "attempt:q")
        .unwrap();
    store
        .execute_editorial(
            "first-link",
            &scope,
            Some(&w),
            &EditorialAction::Link {
                finding: old,
                role: EvidenceRole::Challenges,
                editor: "Editor".into(),
                reason: "Inspect this attempt".into(),
                occurred_at: None,
            },
        )
        .unwrap();
    let CheckOutcome::Queued { task, attempt } = store
        .execute(
            "retry",
            &Action::Retry {
                task: "task:q".into(),
                attempt: "attempt:q".into(),
                requested_by: "Analyst".into(),
            },
        )
        .unwrap()
    else {
        panic!("retry should create another exact attempt");
    };

    let mut h = window(&database, w);
    h.state_mut().model.solution.save_path = archive.display().to_string();
    h.run();
    press(&mut h, "Recorded challenge · #1 · attempt:q");
    h.get_by_label("Recorded signed value · +18.4 ms");
    press(&mut h, "Inspect retained inputs");
    h.get_by_label("Observation reconstructed from this snapshot");
    h.get_by_label("Inspected snapshot");
    press(&mut h, "Back to inbox");

    press(&mut h, "Queued check · task:q · attempt:retry");
    assert!(h.query_by_label("Recorded observation").is_none());
    assert!(h.query_by_label("Inspect retained inputs").is_none());
    assert!(h.query_by_label("Retained evidence").is_none());
    press(&mut h, "Back to inbox");

    store
        .execute(
            "run-retry",
            &Action::Run {
                task: task.clone(),
                attempt: attempt.clone(),
            },
        )
        .unwrap();
    press(&mut h, "Reload inbox");
    press(&mut h, "Observation available · task:q · attempt:retry");
    assert!(h.query_by_label("Inspect retained inputs").is_none());
    press(&mut h, "Back to inbox");

    store
        .execute(
            "propose-retry",
            &Action::Propose {
                task,
                attempt,
                author: "Analyst".into(),
            },
        )
        .unwrap();
    press(&mut h, "Reload inbox");
    press(&mut h, "Recorded challenge · #1 · attempt:q");
    press(&mut h, "Inspect retained inputs");
    h.get_by_label("Observation reconstructed from this snapshot");
    press(&mut h, "Back to inbox");

    press(&mut h, "Review finding · task:q · attempt:retry");
    h.get_by_label("Recorded signed value · +18.4 ms");
    assert!(h.query_by_label("Retained evidence").is_none());
    press(&mut h, "Inspect retained inputs");
    h.get_by_label("Observation reconstructed from this snapshot");
    h.get_by_label("Recorded observation");
    assert_ne!(
        h.get_by_label("Recorded observation").rect(),
        h.get_by_label("Observation reconstructed from this snapshot")
            .rect(),
    );
    press(&mut h, "Back to inbox");
    press(&mut h, "Recorded challenge · #1 · attempt:q");
    assert!(h.query_by_label("Retained evidence").is_none());
}
