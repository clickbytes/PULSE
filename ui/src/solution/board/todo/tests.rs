use super::*;
use crate::solution::board::decisions::tests::{
    assessed, demo, load_tasks, observed, open_project, panel_window, proposed, queued, records,
};
use crate::solution::testkit;

const EN: Lang = Lang(false);

#[test]
fn a_proposed_task_is_not_finished() {
    assert!(is_open(None));
    assert!(is_open(Some("proposed")));
    assert!(is_open(Some("in-progress")));
    assert!(!is_open(Some("Done")));
    assert!(!is_open(Some("withdrawn")));
}

#[test]
fn a_check_opens_its_own_sample() {
    let w = demo();
    let task = queued(&w, "task:1");
    let Some(Page::Workspace(PageKind::Data, at)) = subject(EN, &w, &task.target).page else {
        panic!("a data page was expected");
    };
    assert_eq!(at.sample.as_deref(), Some("A-02"));
}

#[test]
fn only_proposals_without_a_judgement_wait_for_one() {
    let w = demo();
    let tasks = [
        proposed(&w, "task:1"),
        assessed(&w, "task:2"),
        queued(&w, "task:3"),
    ];
    let all = w.manifest.scope(&w.manifest.entry);
    assert_eq!(awaiting_judgement(&w, &tasks, &all), 1);
    let other = w.manifest.scope("replication");
    assert_eq!(awaiting_judgement(&w, &tasks, &other), 0);
}

#[test]
fn task_records_are_grouped_by_what_they_need() {
    let w = records();
    let items = collect(EN, &w, &[], &w.manifest.scope(&w.manifest.entry));
    let found: Vec<_> = items
        .iter()
        .map(|item| {
            (
                item.group,
                item.row.written.as_str(),
                item.row.status.as_str(),
            )
        })
        .collect();
    assert_eq!(
        found,
        [
            (Group::Yours, "a/tasks/T-0001.md", "open"),
            (Group::Ready, "a/tasks/T-0002.md", "open"),
            (Group::Blocked, "b/tasks/T-0001.md", "open"),
            (Group::Closed, "a/tasks/T-0003.md", "done"),
        ]
    );
    assert_eq!(items[0].row.title, "T-0001 · Choose the scoring");
    assert_eq!(items[1].row.who.as_deref(), Some("Needs: data"));
    let one = collect(EN, &w, &[], &w.manifest.scope("one"));
    assert!(one.iter().all(|item| item.row.written.starts_with("a/")));
}

#[test]
fn check_database_work_keeps_its_stage_and_drops_assessed_attempts() {
    let w = demo();
    let tasks = [
        queued(&w, "task:1"),
        observed(&w, "task:2"),
        proposed(&w, "task:3"),
        assessed(&w, "task:4"),
    ];
    let items = collect(EN, &w, &tasks, &w.manifest.scope(&w.manifest.entry));
    let found: Vec<_> = items
        .iter()
        .map(|item| (item.group, item.row.key.as_str(), item.row.status.as_str()))
        .collect();
    assert_eq!(
        found,
        [
            (
                Group::Yours,
                "task:3/attempt:task:3",
                "Waiting for your judgement"
            ),
            (Group::Ready, "task:1/attempt:task:1", "Queued"),
            (
                Group::Ready,
                "task:2/attempt:task:2",
                "Waiting for a proposal"
            ),
        ]
    );
    assert!(items[1]
        .row
        .concerns
        .iter()
        .all(|line| !line.contains("18.4")));
    assert!(collect(EN, &w, &tasks, &w.manifest.scope("replication")).is_empty());
}

#[test]
fn an_unchanged_frame_does_not_rebuild_the_todo() {
    let folder = tempfile::tempdir().unwrap();
    let mut h = panel_window("To do", "so queued checks are not listed");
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
fn opening_another_project_rebuilds_the_todo_once() {
    let mut h = panel_window("To do", "so queued checks are not listed");
    let builds = || BUILDS.with(std::cell::Cell::get);
    let opened = builds();
    assert!(opened > 0);

    open_project(&mut h, "replication");
    assert_eq!(builds(), opened + 1);
    h.run_steps(5);
    assert_eq!(builds(), opened + 1);
}
