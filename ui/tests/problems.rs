//! The queue's "could not be read" line and the Inspector's duplicate-id warning, on a scratch
//! repository: a duplicated id and a record without front matter.
mod support;
use eframe::egui::Key;
use egui_kittest::kittest::Queryable;
use support::{scratch_repo, window_at, Win};

fn rec(id: &str, kind: &str, needs: &str) -> String {
    format!(
        "---\nid: {id}\nkind: {kind}\nstatus: open\ntitle: \"x\"\nneeds: [{needs}]\n---\n\n## Statement\n\nx\n"
    )
}

fn scratch_window(unreadable: usize) -> Win {
    let mut files: Vec<(String, String)> = vec![
        ("IDS.txt".into(), "Q-0001\nT-0001\nT-0002\nT-0003\n".into()),
        (
            "questions/Q-0001.md".into(),
            rec("Q-0001", "question", "Author"),
        ),
        ("tasks/Q-0001.md".into(), rec("Q-0001", "task", "")),
        ("tasks/T-0001.md".into(), rec("T-0001", "task", "")),
    ];
    for n in 0..unreadable {
        files.push((
            format!("tasks/T-000{}.md", n + 2),
            "no front matter\n".into(),
        ));
    }
    let refs: Vec<(&str, &str)> = files
        .iter()
        .map(|(a, b)| (a.as_str(), b.as_str()))
        .collect();
    let (tmp, repo) = scratch_repo(&refs);
    let state = tmp.path().join("state.json");
    window_at(tmp, repo, state, eframe::egui::vec2(1280.0, 800.0))
}

#[test]
fn one_unreadable_record_is_reported_in_the_singular() {
    let w = scratch_window(1);
    assert!(w.has("1 file could not be read"));
    assert!(!w.has("1 files could not be read"));
}

#[test]
fn several_unreadable_records_are_reported_in_the_plural() {
    let w = scratch_window(2);
    assert!(w.has("2 files could not be read"));
}

#[test]
fn a_duplicated_id_is_named_in_the_inspector() {
    let mut w = scratch_window(1);
    w.select("Q-0001");
    let found =
        w.h.query_all_by_label_contains("Q-0001 also exists in")
            .next()
            .is_some();
    assert!(found, "warning line missing");
    w.key(Key::Escape);
}
