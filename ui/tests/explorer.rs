//! The Explorer tab (the prototype's left column): its sections, the add row and the badges.
mod support;
use eframe::egui::vec2;
use egui_kittest::kittest::Queryable;
use support::{clone_bundle_as, window, window_stable, Win};

#[test]
fn the_explorer_shows_its_sections() {
    let w = window_stable("explorer_sections", vec2(1280.0, 800.0));
    for label in [
        "PROJECTS \u{b7} 1",
        "HALF-LIFE-3 \u{b7} RECORDS \u{b7} 98",
        "questions (10)",
        "KNOWLEDGE",
        "Needs author",
        "Ready",
        "Add project",
    ] {
        assert!(w.has(label), "no label {label:?}");
    }
    assert!(w
        .h
        .query_all_by_label_contains("RECORDS \u{b7} 98")
        .next()
        .is_some());
}

/// The window's repository is not in the project list, yet the Projects section shows it first,
/// under its folder name, the count includes that row, and the list's text no longer says there
/// are no projects.
#[test]
fn the_open_project_heads_the_projects_when_not_listed() {
    let w = window();
    assert!(w.h.state().model.project_scan.entries.is_empty());
    assert!(w.has("half-life-3"));
    assert!(w.has("PROJECTS \u{b7} 1"));
    assert!(!w.has("No projects in the list. Ctrl+O adds them."));
    assert!(w.has("Ctrl+O adds more projects."));
}

#[test]
fn add_project_asks_for_the_projects_dialog() {
    let mut w = window_stable("explorer_add_project", vec2(1280.0, 800.0));
    assert!(!w.h.state().model.open_dialog);
    w.h.get_by_label("Add project").click();
    w.h.run();
    assert!(w.h.state().model.open_dialog);
}

/// The badges show the counts of the unfiltered queue, the numbers the Queue's chips show.
#[test]
fn the_knowledge_badges_count_the_unfiltered_queue() {
    let mut w = window_stable("explorer_badges", vec2(1280.0, 800.0));
    w.settle();
    let base = w.h.state().model.base.as_ref().map(|(_, a)| a.clone());
    let Some(Ok(view)) = base else {
        panic!("the base queue has not answered");
    };
    let author = view.rows.iter().filter(|r| r.needs_author()).count();
    let ready = view.rows.iter().filter(|r| r.ready).count();
    assert!(w.h.query_all_by_label(&author.to_string()).next().is_some());
    assert!(w.h.query_all_by_label(&ready.to_string()).next().is_some());
}

/// With no repository open and no saved project, no row is shown, so the list says so.
#[test]
fn an_empty_list_with_no_open_project_says_so() {
    let mut w = window();
    w.h.state_mut().model.repo = None;
    w.h.run();
    assert!(w.h.state().model.project_scan.entries.is_empty());
    assert!(w.has("PROJECTS \u{b7} 0"));
    assert!(w.has("No projects in the list. Ctrl+O adds them."));
}

/// REVIEW-SHELL3 SH3-9: the tree is asked for only after the Queue and its base have answered,
/// and until it arrives the RECORDS section says so instead of showing an empty body. The test
/// checks both rules on every frame, so it does not depend on how fast the worker answers: on a
/// fast Linux machine the tree can arrive within the first `step`, because egui may run several
/// passes in one frame and each pass reads the worker's answers.
#[test]
fn the_records_section_says_it_is_reading_until_the_tree_arrives() {
    let (tmp, repo) = support::clone_bundle("half-life-3");
    let state = tmp.path().join("state.json");
    let app = pulse_ui::PulseApp::with_state(Some(&repo), Some(state));
    let mut h = egui_kittest::Harness::builder()
        .with_size(vec2(1280.0, 800.0))
        .with_accessibility_check(false)
        .build_ui_state(|ui, app: &mut pulse_ui::PulseApp| app.draw(ui), app);
    let reading = |h: &egui_kittest::Harness<'_, pulse_ui::PulseApp>| {
        h.query_all_by_label("reading records\u{2026}")
            .next()
            .is_some()
    };
    for _ in 0..400 {
        h.step();
        let m = &h.state().model;
        if m.pending_outline.is_some() {
            assert!(
                m.pending_queue.is_none() && m.pending_base.is_none(),
                "the tree was asked for before the Queue and its base answered"
            );
        }
        if m.outline.is_some() && !m.is_pending() {
            break;
        }
        if m.outline.is_none() {
            assert!(
                reading(&h),
                "no \"reading records\" line while the tree has not arrived"
            );
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    // Once it has arrived the line is gone.
    h.run();
    assert!(h.state().model.outline.is_some());
    assert!(!reading(&h));
    drop(h);
    drop(tmp);
}

/// REVIEW-SHELL3 SH3-11: the fold state of a kind is kept per project.
#[test]
fn folding_a_kind_in_one_project_leaves_it_open_in_another() {
    let mut w = window();
    let (other_tmp, other) = clone_bundle_as("half-life-3", "second-project");
    // The Explorer's row carries the id; folding the group removes it.
    let rows = |w: &Win| w.h.query_all_by_label("Q-0003").count();
    let open = rows(&w);
    assert!(open >= 1, "the Explorer shows Q-0003");
    w.h.get_by_label("questions (10)").click();
    w.h.run();
    assert_eq!(rows(&w), open - 1, "folded in the first project");
    w.h.state_mut()
        .model
        .open_repo(&other.display().to_string());
    w.settle();
    w.h.run();
    assert_eq!(rows(&w), open, "the second project's group is open");
    w.h.state_mut()
        .model
        .open_repo(&w.repo.display().to_string());
    w.settle();
    w.h.run();
    assert_eq!(rows(&w), open - 1, "the first project kept its fold");
    drop(w);
    drop(other_tmp);
}

/// SH3-10: the Explorer badge, the Queue chip and the core filter share one predicate, so a row
/// that needs `Author` (any letter case) is counted by all three.
#[test]
fn the_author_count_of_the_explorer_the_chip_and_the_filter_agree() {
    let q = |id: &str, needs: &str| {
        format!("---\nid: {id}\nstatus: open\nneeds: {needs}\n---\n\n## Statement\n\nA question.\n")
    };
    let (tmp, repo) = support::scratch_repo(&[
        ("questions/Q-0001.md", &q("Q-0001", "author")),
        ("questions/Q-0002.md", &q("Q-0002", "Author")),
        ("questions/Q-0003.md", &q("Q-0003", "agent")),
    ]);
    let state = tmp.path().join("state.json");
    let mut w = support::window_at(tmp, repo.clone(), state, vec2(1280.0, 800.0));
    w.settle();
    let view = w.h.state().model.base.as_ref().unwrap().1.clone().unwrap();
    let rows = view.rows.iter().filter(|r| r.needs_author()).count();
    let filtered = pulse::view::Session::open(&repo)
        .unwrap()
        .queue(
            &pulse::view::RevSpec::Head,
            &pulse::view::QueueFilter {
                only_author: true,
                ..Default::default()
            },
        )
        .unwrap()
        .rows
        .len();
    assert_eq!(rows, filtered);
    assert!(
        w.has(&format!("Needs author \u{b7} {rows} (off)")),
        "the chip"
    );
    assert!(
        w.h.query_all_by_label(&rows.to_string()).next().is_some(),
        "the Explorer badge"
    );
}
