use super::*;
use crate::solution::board::decisions::tests::{
    assessed, demo, document, load_tasks, open_project, panel_window, queued,
};
use crate::solution::testkit;
use pulse::command::Navigate;
use pulse::solution::{Mapping, Workspace};

const EN: Lang = Lang(false);

fn seed(mapped: bool) -> Workspace {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let example = root.join("docs/examples/experiments");
    let mut mapping: Mapping =
        serde_json::from_slice(&std::fs::read(example.join("local.json")).unwrap()).unwrap();
    for mount in mapping.values_mut() {
        mount.path = root.join(&mount.path);
    }
    if !mapped {
        mapping.remove("seed-data");
    }
    Workspace::load(
        std::fs::read_to_string(example.join("history.solution.json")).unwrap(),
        &mapping,
    )
    .unwrap()
}

fn lines(w: &Workspace, node: &str, tasks: &[Task], visited: &[Location]) -> Vec<Line> {
    collect(
        EN,
        &Sources {
            w,
            graph: &w.relationships,
            tasks,
            visited: visited.iter().collect(),
            scope: &w.manifest.scope(node),
        },
    )
}

#[test]
fn a_load_lists_what_was_read_and_recalculated_with_exact_versions() {
    let w = seed(true);
    let found = lines(&w, &w.manifest.entry, &[], &[]);
    assert_eq!(
        found[0].revision.as_deref(),
        Some(w.receipt.manifest_hash.as_str())
    );
    let experiment = &w.view.experiments["seed-grid"];
    assert!(found.iter().any(|line| line.tag == Tag::Read
        && line.revision.as_ref() == Some(&experiment.dataset.hash)
        && line.text.contains("rows: 17")));
    let checks: Vec<_> = found
        .iter()
        .filter(|line| line.tag == Tag::Check && line.text.contains("seed-grid"))
        .collect();
    assert_eq!(checks.len(), 2);
    assert!(checks[0].text.contains("coarse · points: 9"));
    assert!(checks[0].text.contains("over the limit: 0"));
    assert!(checks[1].text.contains("fine · points: 17"));
    assert!(checks[1]
        .text
        .contains("over the limit: 1 · within the limit: 16"));
    assert!(found
        .iter()
        .any(|line| line.tag == Tag::Note && line.text.contains("RUN-031, RUN-041")));
    assert!(found.iter().all(|line| line.tag != Tag::Store));
}

#[test]
fn a_budget_view_does_not_call_its_largest_gap_a_difference() {
    let w = seed(true);
    let found = lines(&w, "synapse", &[], &[]);
    let checks: Vec<_> = found.iter().filter(|line| line.tag == Tag::Check).collect();
    assert!(!checks.is_empty());
    assert!(checks
        .iter()
        .all(|line| line.text.contains("largest gap to budget, over or under")));
}

#[test]
fn the_current_project_filters_reads_and_calculations() {
    let w = seed(true);
    let found = lines(&w, "synapse", &[], &[]);
    assert!(found.iter().all(|line| !line.text.contains("seed-grid")));
    assert!(found
        .iter()
        .any(|line| line.text.contains("synapse-budget")));
}

#[test]
fn a_source_without_a_folder_is_reported_missing() {
    let w = seed(false);
    let found = lines(&w, "seed", &[], &[]);
    assert!(found
        .iter()
        .any(|line| line.tag == Tag::Missing && line.text.starts_with("Not read: SEED")));
    assert!(found
        .iter()
        .any(|line| line.tag == Tag::Missing && line.text.contains("seed-grid")));
    assert!(found.iter().all(|line| line.tag != Tag::Check));
}

#[test]
fn store_actions_follow_the_recorded_order_of_each_attempt() {
    let w = demo();
    let tasks = [assessed(&w, "task:1"), queued(&w, "task:2")];
    let found = lines(&w, &w.manifest.entry, &tasks, &[]);
    let store: Vec<_> = found
        .iter()
        .filter(|line| line.tag == Tag::Store)
        .map(|line| line.text.as_str())
        .collect();
    assert_eq!(store.len(), 5);
    for (text, expected) in store.iter().zip([
        "queued by: ann",
        "check run: Within the limit",
        "finding proposed by: bea",
        "Accepted · cyd · Checked the raw row.",
        "queued by: ann",
    ]) {
        assert!(text.contains(expected), "{text}");
    }
}

#[test]
fn opened_documents_appear_once_per_consecutive_visit() {
    let w = demo();
    let at = |repo, id| Location {
        node: "latency".into(),
        document: Some(document(&w, repo, id)),
        ..Default::default()
    };
    let visited = [
        at("papers", "C-0013"),
        at("papers", "C-0013"),
        at("papers", "Q-0001"),
    ];
    let found = lines(&w, &w.manifest.entry, &[], &visited);
    let opened: Vec<_> = found
        .iter()
        .filter(|line| line.tag == Tag::Opened)
        .collect();
    assert_eq!(opened.len(), 2);
    assert!(opened[0].source.ends_with("C-0013.md"));
    assert!(opened[0].revision.is_some());
}

#[test]
fn an_unchanged_frame_does_not_rebuild_the_log() {
    let folder = tempfile::tempdir().unwrap();
    let mut h = panel_window("Log", "No time is shown unless one is recorded");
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

    // A record that is opened is a new line.
    let studio = &mut h.state_mut().model.solution;
    let w = studio.workspace.clone().unwrap();
    let key = document(&w, "papers", "C-0013");
    studio.nav.apply(&w, Navigate::Document(key)).unwrap();
    testkit::settle(&mut h);
    let visited = builds();
    assert!(visited > read);

    testkit::click(&mut h, "PL / EN");
    assert!(builds() > visited);
}

#[test]
fn opening_another_project_rebuilds_the_log_once() {
    let mut h = panel_window("Log", "No time is shown unless one is recorded");
    let builds = || BUILDS.with(std::cell::Cell::get);
    let opened = builds();
    assert!(opened > 0);

    open_project(&mut h, "replication");
    assert_eq!(builds(), opened + 1);
    h.run_steps(5);
    assert_eq!(builds(), opened + 1);
}
