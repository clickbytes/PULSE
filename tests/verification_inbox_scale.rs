use pulse::{
    solution::{relations::EvidenceRole, Mapping, Workspace},
    verification::{
        editorial::{AcceptedFindingRef, EditorialAction, EditorialEvent, EditorialScope},
        inbox::{Inbox, InboxKey, InboxRecord, InboxSource},
        Action, Decision, FrozenSample, Outcome, VerificationStore,
    },
};
use std::{hint::black_box, time::Instant};

struct Demo {
    workspace: Workspace,
    target: FrozenSample,
    scope: EditorialScope,
}

impl Demo {
    fn new() -> Self {
        let map: Mapping =
            serde_json::from_str(include_str!("../docs/examples/solution/local.json")).unwrap();
        let workspace = Workspace::load(
            include_str!("../docs/examples/solution/research.solution.json").into(),
            &map,
        )
        .unwrap();
        let scope = EditorialScope::from_workspace(&workspace);
        let target = FrozenSample::from_workspace(
            &workspace,
            "lab-01/latency/papers/claims/C-0013.md",
            "A-02",
        )
        .unwrap();
        Self {
            workspace,
            target,
            scope,
        }
    }

    fn accepted(&self, store: &mut VerificationStore, index: usize) -> AcceptedFindingRef {
        let Outcome::Queued { task, attempt } = store
            .execute(
                &format!("queue-{index}"),
                &Action::Queue {
                    target: Box::new(self.target.clone()),
                    requested_by: "analyst".into(),
                },
            )
            .unwrap()
        else {
            panic!("expected queue outcome")
        };
        store
            .execute(
                &format!("run-{index}"),
                &Action::Run {
                    task: task.clone(),
                    attempt: attempt.clone(),
                },
            )
            .unwrap();
        let Outcome::Proposed { finding } = store
            .execute(
                &format!("propose-{index}"),
                &Action::Propose {
                    task: task.clone(),
                    attempt: attempt.clone(),
                    author: "analyst".into(),
                },
            )
            .unwrap()
        else {
            panic!("expected proposal")
        };
        store
            .execute(
                &format!("accept-{index}"),
                &Action::Assess {
                    task: task.clone(),
                    attempt: attempt.clone(),
                    finding: finding.id,
                    decision: Decision::Accept,
                    reviewer: "reviewer".into(),
                    reason: "checked fixture".into(),
                    record: Default::default(),
                },
            )
            .unwrap();
        store
            .editorial_candidate(&self.scope, &task, &attempt)
            .unwrap()
    }

    fn execute(
        &self,
        store: &mut VerificationStore,
        command: &str,
        action: &EditorialAction,
    ) -> EditorialEvent {
        store
            .execute_editorial(command, &self.scope, Some(&self.workspace), action)
            .unwrap()
    }
}

fn link(finding: AcceptedFindingRef) -> EditorialAction {
    EditorialAction::Link {
        finding,
        role: EvidenceRole::Challenges,
        editor: "editor".into(),
        reason: "initial reading".into(),
        occurred_at: Some(1_700_000_000),
    }
}

fn correct(head: String) -> EditorialAction {
    EditorialAction::Correct {
        head,
        role: EvidenceRole::Challenges,
        editor: "editor".into(),
        reason: "refined reading".into(),
        occurred_at: Some(1_700_000_001),
    }
}

#[derive(Default)]
struct Measurements {
    snapshot_ms: Vec<f64>,
    projection_ms: Vec<f64>,
    navigation_us: Vec<f64>,
    link_ms: Vec<f64>,
    correct_ms: Vec<f64>,
    replay_ms: Vec<f64>,
}

fn milliseconds(start: Instant) -> f64 {
    start.elapsed().as_secs_f64() * 1_000.0
}

fn describe(label: &str, values: &mut [f64]) {
    values.sort_by(f64::total_cmp);
    println!(
        "{label} min={:.3} median={:.3} max={:.3}",
        values[0],
        values[values.len() / 2],
        values[values.len() - 1]
    );
}

fn exercise(links: usize, corrections: usize, repeats: usize, nav_iterations: usize, report: bool) {
    let demo = Demo::new();
    let scratch = tempfile::tempdir().unwrap();
    let database = scratch.path().join("scale.sqlite");
    let setup = Instant::now();
    let mut store = VerificationStore::open(&database).unwrap();
    let mut root = None;
    for index in 0..links {
        let finding = demo.accepted(&mut store, index);
        let event = demo.execute(&mut store, &format!("link-{index}"), &link(finding));
        assert_eq!(event.sequence as usize, index + 1);
        if index == 0 {
            root = Some(event.id);
        }
    }
    let root = root.unwrap();
    let mut head = root.clone();
    for index in 0..corrections {
        head = demo
            .execute(&mut store, &format!("correction-{index}"), &correct(head))
            .id;
    }
    let reserved: Vec<_> = (links..links + repeats)
        .map(|index| demo.accepted(&mut store, index))
        .collect();
    let db_bytes = std::fs::metadata(&database).unwrap().len();
    let setup_ms = milliseconds(setup);
    let read = VerificationStore::open_read_only(&database).unwrap();
    let key = InboxKey::Editorial(root);

    let mut timings = Measurements::default();
    for (index, candidate) in reserved.into_iter().enumerate() {
        let tasks = links + repeats;
        let events = links + corrections + 2 * index;
        let start = Instant::now();
        let snapshot = read.inbox_snapshot(&demo.workspace).unwrap();
        timings.snapshot_ms.push(milliseconds(start));
        assert_eq!(snapshot.tasks.len(), tasks);
        assert!(snapshot.exchange.records.is_empty());
        let editorial = snapshot.editorial.as_ref().unwrap();
        assert_eq!(editorial.events.len(), events);
        assert_eq!(editorial.recorded_through as usize, events);
        assert_eq!(editorial.active.len(), links + index);
        let start = Instant::now();
        let inbox = Inbox::project(&demo.workspace, &snapshot).unwrap();
        timings.projection_ms.push(milliseconds(start));
        assert_eq!(inbox.counts.recorded, tasks + links + index);
        assert_eq!(
            inbox.counts.work + inbox.counts.decisions + inbox.counts.blocked,
            0
        );
        let start = Instant::now();
        for _ in 0..nav_iterations {
            let Some(InboxRecord::Editorial(record)) =
                inbox.record(black_box(&snapshot), black_box(&key))
            else {
                panic!("expected exact editorial navigation")
            };
            assert_eq!(record.head, head);
        }
        timings
            .navigation_us
            .push(milliseconds(start) * 1_000.0 / nav_iterations as f64);

        let action = link(candidate);
        let command = format!("fresh-link-{index}");
        let start = Instant::now();
        let event = demo.execute(&mut store, &command, &action);
        timings.link_ms.push(milliseconds(start));
        assert_eq!(event.sequence as usize, events + 1);
        let action = correct(head);
        let command = format!("fresh-correct-{index}");
        let start = Instant::now();
        let event = demo.execute(&mut store, &command, &action);
        timings.correct_ms.push(milliseconds(start));
        assert_eq!(event.sequence as usize, events + 2);
        let start = Instant::now();
        let replay = store
            .execute_editorial(&command, &demo.scope, None, &action)
            .unwrap();
        timings.replay_ms.push(milliseconds(start));
        assert_eq!(replay, event);
        head = event.id;
    }
    let end = read.inbox_snapshot(&demo.workspace).unwrap();
    assert_eq!(
        end.editorial.unwrap().events.len(),
        links + corrections + 2 * repeats
    );

    if report {
        println!("roots={links} corrections={corrections} repeats={repeats} database_bytes={db_bytes} setup_ms={setup_ms:.3}");
        describe("snapshot_ms", &mut timings.snapshot_ms);
        describe("projection_ms", &mut timings.projection_ms);
        describe("navigation_us", &mut timings.navigation_us);
        describe("link_ms", &mut timings.link_ms);
        describe("correct_ms", &mut timings.correct_ms);
        describe("replay_ms", &mut timings.replay_ms);
    }

    let raw = rusqlite::Connection::open(&database).unwrap();
    for task in [
        "task:queue-0".to_owned(),
        format!("task:queue-{}", links + repeats - 1),
    ] {
        let state: String = raw
            .query_row(
                "SELECT state FROM verification_tasks WHERE id = ?1",
                [&task],
                |row| row.get(0),
            )
            .unwrap();
        raw.execute(
            "UPDATE verification_tasks SET state = json_set(state, '$.attempts[0].assessment.reason', 'different review') WHERE id = ?1",
            [&task],
        ).unwrap();
        let error = read.inbox_snapshot(&demo.workspace).unwrap_err();
        assert_eq!(error.source, InboxSource::Editorial);
        assert!(error.error.to_string().contains("reference differs"));
        assert_eq!(
            error.error.to_string(),
            read.editorial_at(&demo.scope, u64::MAX)
                .unwrap_err()
                .to_string()
        );
        raw.execute(
            "UPDATE verification_tasks SET state = ?1 WHERE id = ?2",
            [&state, &task],
        )
        .unwrap();
    }

    let first_state: String = raw
        .query_row(
            "SELECT state FROM verification_tasks WHERE id = 'task:queue-0'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    raw.execute(
        "DELETE FROM verification_tasks WHERE id = 'task:queue-0'",
        [],
    )
    .unwrap();
    let error = read.inbox_snapshot(&demo.workspace).unwrap_err();
    assert_eq!(error.source, InboxSource::Editorial);
    assert!(error.error.to_string().contains("source task unavailable"));
    assert_eq!(
        error.error.to_string(),
        read.editorial_at(&demo.scope, u64::MAX)
            .unwrap_err()
            .to_string()
    );
    raw.execute(
        "INSERT INTO verification_tasks (id, state) VALUES ('task:queue-0', ?1)",
        [first_state],
    )
    .unwrap();
    raw.execute(
        "UPDATE editorial_events SET checksum='damaged' WHERE sequence=1",
        [],
    )
    .unwrap();
    assert_eq!(
        read.inbox_snapshot(&demo.workspace).unwrap_err().source,
        InboxSource::Editorial,
    );
    assert!(store
        .execute_editorial(
            "must-not-append",
            &demo.scope,
            Some(&demo.workspace),
            &correct(head)
        )
        .is_err());
    let count: i64 = raw
        .query_row("SELECT COUNT(*) FROM editorial_events", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(
        usize::try_from(count).unwrap(),
        links + corrections + 2 * repeats
    );
}

#[test]
fn inbox_scale_smoke_preserves_counts_and_fails_closed() {
    exercise(4, 6, 3, 5, false);
}

#[test]
#[ignore = "opt-in timing with serial SQLite writes"]
fn inbox_scale_timings() {
    for count in [100, 500, 1_000] {
        exercise(count, count, 7, 512, true);
    }
}
