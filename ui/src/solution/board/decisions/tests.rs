use super::*;
use crate::{solution::testkit, PulseApp};
use egui_kittest::{kittest::Queryable, Harness};
use pulse::solution::relations::{EntityKind, EvidenceRole};
use pulse::solution::timeline::{ReviewChange, ReviewEvent, ReviewJournal};
use pulse::solution::{Mapping, Workspace};
use pulse::verification::{Assessment, Attempt, ProposedFinding, VerificationStore};
use serde_json::json;

const EN: Lang = Lang(false);

/// The repository example. It has measured claims and a question, but no decision or task records.
pub(in crate::solution::board) fn demo() -> Workspace {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let example = root.join("docs/examples/solution");
    let mut mapping: Mapping =
        serde_json::from_slice(&std::fs::read(example.join("local.json")).unwrap()).unwrap();
    for mount in mapping.values_mut() {
        mount.path = root.join(&mount.path);
    }
    Workspace::load(
        std::fs::read_to_string(example.join("research.solution.json")).unwrap(),
        &mapping,
    )
    .unwrap()
}

/// The window on the repository example with one bottom panel in front, showing `shows`.
pub(in crate::solution::board) fn panel_window(
    panel: &str,
    shows: &str,
) -> Harness<'static, PulseApp> {
    let mut app = PulseApp::new(None);
    let studio = &mut app.model.solution;
    studio.active = true;
    studio.install(Box::new(demo()), false);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1440., 900.))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(20)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    testkit::settle(&mut h);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::P);
    h.run();
    h.event(egui::Event::Text(format!("> Show panel · {panel}")));
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    assert!(h.query_all_by_label_contains(shows).next().is_some());
    h
}

/// Reads a check database with one judged check, written into `folder`, into the open window.
pub(in crate::solution::board) fn load_tasks(h: &mut Harness<'_, PulseApp>, folder: &Path) {
    let file = folder.join("checks.db");
    let mut store = VerificationStore::open(&file).unwrap();
    let w = h.state().model.solution.workspace.clone().unwrap();
    testkit::seed_accepted_sample(&mut store, &w);
    let tasks = store.tasks().unwrap();
    let studio = &mut h.state_mut().model.solution;
    studio.checks.path = file.display().to_string();
    studio.loaded_tasks(studio.checks.path.clone(), tasks);
    testkit::settle(h);
}

/// Opens another project of the lab, which is what gives the bottom panels another scope. The
/// "Whole lab / This project" switch only filters Needs attention.
pub(in crate::solution::board) fn open_project(h: &mut Harness<'_, PulseApp>, node: &str) {
    let studio = &mut h.state_mut().model.solution;
    let w = studio.workspace.clone().unwrap();
    assert_ne!(
        w.manifest.scope(&studio.nav.current.node),
        w.manifest.scope(node)
    );
    studio
        .nav
        .apply(&w, pulse::command::Navigate::Node(node.into()))
        .unwrap();
    testkit::settle(h);
}

/// Two projects with decision and task records written for these tests.
pub(in crate::solution::board) fn records() -> Workspace {
    let tmp = tempfile::tempdir().unwrap();
    for (path, text) in [
        (
            "a/decisions/D-0001.md",
            "---\nid: D-0001\nkind: decision\ntitle: \"Keep one validator\"\nstatus: accepted\ndate: 2026-01-02\n---\n\n## Context\n\n<!-- guidance -->\nTwo validators drifted apart.\n\n## Decision\n\nSee T-0001.\n",
        ),
        (
            "a/decisions/D-0002.md",
            "---\nid: D-0002\nkind: decision\n---\n\n## Decision\n\nNothing else.\n",
        ),
        (
            "a/tasks/T-0001.md",
            "---\nid: T-0001\nkind: task\ntitle: \"Choose the scoring\"\nstatus: open\nsort: decide\nneeds: [author]\n---\n",
        ),
        (
            "a/tasks/T-0002.md",
            "---\nid: T-0002\nkind: task\ntitle: \"Measure again\"\nstatus: open\nsort: work\nneeds: [data]\n---\n",
        ),
        (
            "a/tasks/T-0003.md",
            "---\nid: T-0003\nkind: task\ntitle: \"Old item\"\nstatus: done\n---\n",
        ),
        (
            "b/tasks/T-0001.md",
            "---\nid: T-0001\nkind: task\ntitle: \"Wait for the input\"\nstatus: open\nsort: blocked\nneeds: []\n---\n",
        ),
        (
            "b/decisions/D-0001.md",
            "---\nid: D-0001\nkind: decision\ntitle: \"Stop the direction\"\nstatus: superseded\nreason: No signal.\n---\n",
        ),
    ] {
        let file = tmp.path().join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }
    let mapping: Mapping = serde_json::from_value(json!({
        "a": {"provider": "folder", "path": tmp.path().join("a")},
        "b": {"provider": "folder", "path": tmp.path().join("b")},
    }))
    .unwrap();
    let manifest = json!({
        "formatVersion": 1, "framework": "research-boilerplate",
        "labId": "lab", "solutionId": "sol", "entry": "top",
        "repositories": [{"id": "a", "name": "A"}, {"id": "b", "name": "B"}],
        "nodes": [
            {"id": "top", "kind": "group", "name": "Top", "children": ["one", "two"]},
            {"id": "one", "kind": "research", "name": "One",
             "bindings": [{"repo": "a", "role": "main", "root": "."}]},
            {"id": "two", "kind": "research", "name": "Two",
             "bindings": [{"repo": "b", "role": "main", "root": "."}]}
        ]
    });
    Workspace::load(manifest.to_string(), &mapping).unwrap()
}

pub(in crate::solution::board) fn document(w: &Workspace, repo: &str, id: &str) -> String {
    w.view
        .documents
        .iter()
        .find(|(_, doc)| doc.repo == repo && doc.id == id)
        .map(|(key, _)| key.clone())
        .unwrap()
}

pub(in crate::solution::board) fn queued(w: &Workspace, id: &str) -> Task {
    let key = document(w, "papers", "C-0013");
    Task {
        id: id.into(),
        target: FrozenSample::from_workspace(w, &key, "A-02").unwrap(),
        attempts: vec![Attempt {
            id: format!("attempt:{id}"),
            requested_by: "ann".into(),
            observation: None,
            finding: None,
            assessment: None,
        }],
    }
}

pub(in crate::solution::board) fn observed(w: &Workspace, id: &str) -> Task {
    let mut task = queued(w, id);
    task.attempts[0].observation = Some(Observation {
        input_hash: task.target.hash().into(),
        value: task.target.value(),
        unit: task.target.unit().into(),
        threshold: task.target.threshold(),
        result: CheckResult::AtOrBelowThreshold,
        method: None,
    });
    task
}

pub(in crate::solution::board) fn proposed(w: &Workspace, id: &str) -> Task {
    let mut task = observed(w, id);
    task.attempts[0].finding = Some(ProposedFinding {
        id: format!("finding:{id}"),
        author: "bea".into(),
    });
    task
}

pub(in crate::solution::board) fn assessed(w: &Workspace, id: &str) -> Task {
    let mut task = proposed(w, id);
    task.attempts[0].assessment = Some(Assessment {
        id: format!("assessment:{id}"),
        finding: format!("finding:{id}"),
        decision: Decision::Accept,
        reviewer: "cyd".into(),
        reason: "Checked the raw row.".into(),
        record: Default::default(),
    });
    task
}

fn all(w: &Workspace) -> BTreeSet<String> {
    w.manifest.scope(&w.manifest.entry)
}

#[test]
fn records_give_title_status_reason_and_source_as_written() {
    let w = records();
    let rows = collect(EN, &w, &w.relationships, &[], &all(&w));
    assert_eq!(rows.len(), 3);
    let first = &rows[0];
    assert_eq!(first.title, "D-0001 · Keep one validator");
    assert_eq!(first.status, "accepted");
    assert_eq!(first.date.as_deref(), Some("2026-01-02"));
    assert_eq!(
        first.reason.as_deref(),
        Some("Two validators drifted apart.")
    );
    assert_eq!(first.written, "a/decisions/D-0001.md");
    assert!(first.revision.is_some());
    assert!(first.page.is_some());
    assert!(first.concerns.contains(&"Project: One".to_owned()));
    assert!(first.concerns.contains(&"Mentions: T-0001".to_owned()));
    assert_eq!(rows[1].reason, None);
    assert_eq!(rows[1].date, None);
    assert_eq!(rows[1].status, "No status written down");
    assert_eq!(rows[2].reason.as_deref(), Some("No signal."));
}

#[test]
fn the_current_project_filters_records() {
    let w = records();
    let rows = collect(EN, &w, &w.relationships, &[], &w.manifest.scope("two"));
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].written, "b/decisions/D-0001.md");
}

#[test]
fn an_assessment_keeps_reviewer_decision_and_reason_without_a_time() {
    let w = demo();
    let tasks = [assessed(&w, "task:1"), proposed(&w, "task:2")];
    let rows = collect(EN, &w, &w.relationships, &tasks, &all(&w));
    assert_eq!(rows.len(), 1);
    let row = &rows[0];
    assert_eq!(row.status, "Accepted");
    assert_eq!(row.who.as_deref(), Some("Reviewer: cyd"));
    assert_eq!(row.reason.as_deref(), Some("Checked the raw row."));
    assert_eq!(row.date, None);
    assert!(row.written.contains("task:1"));
    assert!(row
        .concerns
        .contains(&"Within the limit · 18.4 ms · limit 20 ms".to_owned()));
    assert!(row.check.is_some());
    assert!(collect(
        EN,
        &w,
        &w.relationships,
        &tasks,
        &w.manifest.scope("replication")
    )
    .is_empty());
}

#[test]
fn journal_entries_in_force_are_listed_and_withdrawn_ones_are_not() {
    let w = demo();
    let endpoint = |repo: &str, id: &str| {
        let key = document(&w, repo, id);
        let endpoint = w
            .relationships
            .endpoints(EntityKind::Document, &key)
            .next()
            .cloned()
            .unwrap();
        endpoint
    };
    let claim = endpoint("papers", "C-0013");
    let basis = vec![endpoint("papers", "Q-0001")];
    let event = |id: &str, sequence, change| ReviewEvent {
        id: id.into(),
        sequence,
        occurred_at: 86_400,
        author: "ann".into(),
        reviewer: "cyd".into(),
        claim: claim.clone(),
        change,
    };
    let record = |reason: &str| ReviewChange::Record {
        role: EvidenceRole::Challenges,
        basis: basis.clone(),
        reason: reason.into(),
    };
    let journal = ReviewJournal {
        lab_id: w.manifest.lab_id.clone(),
        solution_id: w.manifest.solution_id.clone(),
        events: vec![
            event("kept", 1, record("Row A-04 is above the limit.")),
            event("taken-back", 2, record("Entered twice.")),
            event(
                "withdrawal",
                3,
                ReviewChange::Withdraw {
                    supersedes: "taken-back".into(),
                    reason: "Duplicate.".into(),
                },
            ),
        ],
    };
    let graph = journal.graph(&w, u64::MAX).unwrap();
    let rows = collect(EN, &w, &graph.index, &[], &all(&w));
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].status, "Challenges");
    assert_eq!(
        rows[0].reason.as_deref(),
        Some("Row A-04 is above the limit.")
    );
    assert_eq!(rows[0].date.as_deref(), Some("1970-01-02 00:00 UTC"));
    assert!(rows[0].written.ends_with("#1 · kept"));
    assert!(rows[0].page.is_some());
}

#[test]
fn a_judgement_resting_on_its_own_claim_is_called_circular() {
    let w = demo();
    let endpoint = |id: &str| {
        let key = document(&w, "papers", id);
        let endpoint = w
            .relationships
            .endpoints(EntityKind::Document, &key)
            .next()
            .cloned()
            .unwrap();
        endpoint
    };
    let event = |id: &str, sequence, claim: &str, basis: &str| ReviewEvent {
        id: id.into(),
        sequence,
        occurred_at: 86_400,
        author: "ann".into(),
        reviewer: "cyd".into(),
        claim: endpoint(claim),
        change: ReviewChange::Record {
            role: EvidenceRole::Supports,
            basis: vec![endpoint(basis)],
            reason: "Each cites the other.".into(),
        },
    };
    let journal = ReviewJournal {
        lab_id: w.manifest.lab_id.clone(),
        solution_id: w.manifest.solution_id.clone(),
        events: vec![
            event("one", 1, "C-0013", "Q-0001"),
            event("two", 2, "Q-0001", "C-0013"),
        ],
    };
    let graph = journal.graph(&w, u64::MAX).unwrap();
    let rows = collect(EN, &w, &graph.index, &[], &all(&w));
    assert_eq!(rows.len(), 2);
    for row in &rows {
        assert_eq!(row.status, "Supports · circular basis");
        assert!(row
            .concerns
            .iter()
            .any(|line| line.contains("not independent evidence")));
    }
}

#[test]
fn the_workspace_links_alone_mean_no_journal_is_loaded() {
    let w = demo();
    assert!(!journal_loaded(&w, &w.relationships));
}

#[test]
fn recorded_seconds_read_as_a_utc_date() {
    assert_eq!(utc(0), "1970-01-01 00:00 UTC");
    assert_eq!(utc(-1), "1969-12-31 23:59 UTC");
    assert_eq!(utc(951_827_640), "2000-02-29 12:34 UTC");
}

#[test]
fn an_unchanged_frame_does_not_rebuild_the_decisions() {
    let folder = tempfile::tempdir().unwrap();
    let mut h = panel_window("Decisions", "so assessments of checks are not listed");
    let builds = || BUILDS.with(std::cell::Cell::get);
    let opened = builds();
    assert!(opened > 0);
    h.run_steps(5);
    assert_eq!(builds(), opened);

    load_tasks(&mut h, folder.path());
    let read = builds();
    assert!(read > opened);
    h.run_steps(5);
    assert_eq!(builds(), read);

    testkit::click(&mut h, "PL / EN");
    assert!(builds() > read);
}

#[test]
fn opening_another_project_rebuilds_the_decisions_once() {
    let mut h = panel_window("Decisions", "so assessments of checks are not listed");
    let builds = || BUILDS.with(std::cell::Cell::get);
    let opened = builds();
    assert!(opened > 0);

    open_project(&mut h, "replication");
    assert_eq!(builds(), opened + 1);
    h.run_steps(5);
    assert_eq!(builds(), opened + 1);
}
