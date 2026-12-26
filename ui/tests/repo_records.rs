//! The records tree of the repository face, in the left panel (issue #47).
mod repo_support;
mod support;

use eframe::egui::{self, vec2, Rect};
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness,
};
use pulse_ui::{PulseApp, TabId};
use repo_support::{at, double_click, open};
use std::path::Path;
use support::{clone_bundle, clone_bundle_as, scratch_repo, window_at, Win};

/// High enough for every row of the fixture's tree and the counts under it.
const TALL: egui::Vec2 = egui::vec2(1280.0, 1600.0);

/// Where the left panel ends: the queue and the other places repeat ids and words.
fn edge(w: &Win) -> f32 {
    at(w, "Hide panel · Records").right() + 12.0
}

/// Whether `rect` lies in the left panel, under its head: the top bar names the repository too.
fn in_left(w: &Win, rect: Rect) -> bool {
    rect.center().x < edge(w) && rect.top() >= at(w, "Hide panel · Records").bottom()
}

/// Where the things called `label` stand in the left panel.
fn found(w: &Win, label: &str) -> Vec<Rect> {
    w.h.query_all_by_label(label)
        .map(|node| node.rect())
        .filter(|rect| in_left(w, *rect))
        .collect()
}

fn in_panel(w: &Win, label: &str) -> bool {
    !found(w, label).is_empty()
}

fn row(w: &Win, label: &str) -> Rect {
    *found(w, label)
        .first()
        .unwrap_or_else(|| panic!("no {label:?} in the left panel"))
}

/// Clicks the thing called `label` in the left panel.
fn press(w: &mut Win, label: &str) {
    w.h.query_all_by_label(label)
        .find(|node| in_left(w, node.rect()))
        .unwrap_or_else(|| panic!("no {label:?} in the left panel"))
        .click();
    w.settle();
    w.h.run();
}

/// The words painted inside `rect`: codes and counts have no node of their own.
fn painted(w: &Win, rect: Rect) -> Vec<String> {
    fn walk(shape: &egui::Shape, rect: Rect, out: &mut Vec<String>) {
        match shape {
            egui::Shape::Vec(inner) => inner.iter().for_each(|shape| walk(shape, rect, out)),
            egui::Shape::Text(text) if rect.contains(text.pos) => {
                out.push(text.galley.text().to_owned());
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &w.h.output().shapes {
        walk(&clipped.shape, rect, &mut out);
    }
    out
}

/// A tooltip shows at once, under a pointer that has just arrived.
fn hover(w: &mut Win, pos: egui::Pos2) {
    w.h.ctx.all_styles_mut(|style| {
        style.interaction.tooltip_delay = 0.0;
        style.interaction.show_tooltips_only_when_still = false;
    });
    w.h.event(egui::Event::PointerMoved(pos));
    w.h.run();
    w.h.run();
}

/// The new frame on a repository of the caller's own.
fn framed(tmp: tempfile::TempDir, repo: std::path::PathBuf) -> Win {
    let state = tmp.path().join("state.json");
    let mut w = window_at(tmp, repo, state, TALL);
    w.h.state_mut().set_repo_frame(true);
    w.settle();
    w.h.run();
    w
}

fn same_folder(a: &Path, b: &Path) -> bool {
    std::fs::canonicalize(a).unwrap() == std::fs::canonicalize(b).unwrap()
}

#[test]
fn big_kinds_start_folded_and_folding_stays_with_its_project() {
    let mut w = open(TALL);
    let (other_tmp, other) = clone_bundle_as("half-life-3", "second-project");
    let model = &mut w.h.state_mut().model;
    model.open_text = other.display().to_string();
    model.add_project(false);
    w.settle();
    w.h.run();
    // 33 claims and 30 sources are over 12; the others are not.
    for group in ["claims (33)", "sources (30)"] {
        assert!(in_panel(&w, group), "{group}");
    }
    assert!(!in_panel(&w, "C-0013"), "a big kind starts folded");
    assert!(in_panel(&w, "Q-0003"));
    assert!(in_panel(&w, "D-0001"));
    // The row folds its kind, and so does the arrow.
    press(&mut w, "questions (10)");
    assert!(!in_panel(&w, "Q-0003"));
    press(&mut w, "Collapse decisions");
    assert!(!in_panel(&w, "D-0001"));
    assert!(in_panel(&w, "Expand decisions"));
    // A big kind that was opened stays open too.
    press(&mut w, "claims (33)");
    assert!(in_panel(&w, "C-0013"));

    press(&mut w, "half-life-3");
    press(&mut w, "second-project");
    assert!(same_folder(
        w.h.state().model.repo.as_deref().unwrap(),
        &other
    ));
    assert!(in_panel(&w, "Q-0003"), "the second project starts as usual");
    assert!(in_panel(&w, "D-0001"));
    assert!(!in_panel(&w, "C-0013"));

    let first = w.repo.display().to_string();
    w.h.state_mut().model.open_repo(&first);
    w.settle();
    w.h.run();
    assert!(!in_panel(&w, "Q-0003"), "the first project kept its folds");
    assert!(!in_panel(&w, "D-0001"));
    assert!(in_panel(&w, "C-0013"));
    drop(w);
    drop(other_tmp);
}

#[test]
fn a_click_selects_and_marks_the_row_and_a_double_click_opens_a_tab() {
    let mut w = open(TALL);
    press(&mut w, "D-0001");
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("D-0001"));
    let edge = edge(&w);
    let marked = |w: &Win, id: &str| {
        w.h.query_all_by_label(id)
            .find(|node| node.rect().center().x < edge)
            .unwrap()
            .accesskit_node()
            .toggled()
            == Some(egui::accesskit::Toggled::True)
    };
    assert!(marked(&w, "D-0001"));
    assert!(!marked(&w, "D-0002"));
    let record = TabId::record("D-0002");
    assert!(!w.h.state().repo_tabs().contains(&record));
    let pos = row(&w, "D-0002").center();
    double_click(&mut w, pos);
    assert!(w.h.state().repo_tabs().contains(&record));
}

#[test]
fn a_record_row_shows_its_title_and_the_whole_of_it_on_hover() {
    let mut w = open(TALL);
    let title = match &w.h.state().model.outline {
        Some((_, Ok(outline))) => outline
            .groups
            .iter()
            .flat_map(|group| &group.items)
            .find(|item| item.id == "D-0001")
            .map(|item| item.title.clone())
            .unwrap(),
        _ => panic!("no tree"),
    };
    let at_row = row(&w, "D-0001");
    let words = painted(&w, at_row);
    assert!(words.contains(&"D-0001".to_string()), "{words:?}");
    assert!(words.contains(&title), "{words:?}");
    hover(&mut w, at_row.center());
    assert!(w.has(&title));
}

#[test]
fn the_head_names_the_repository_and_its_path_is_its_hover() {
    let mut w = open(TALL);
    let head = row(&w, "half-life-3");
    assert!(head.top() < row(&w, "All records").top());
    let path =
        w.h.state()
            .model
            .repo
            .as_ref()
            .unwrap()
            .display()
            .to_string();
    hover(&mut w, head.center());
    assert!(w.has(&path));
}

#[test]
fn a_long_name_is_shortened_in_the_head_and_the_path_has_it_whole() {
    let long = "a-repository-folder-with-a-very-long-name-that-keeps-going-and-going-and-going";
    let (tmp, repo) = clone_bundle_as("half-life-3", long);
    let mut w = framed(tmp, repo);
    let tree = row(&w, "All records").top();
    let head =
        w.h.query_all_by_label_contains("a-repository")
            .map(|node| node.rect())
            .find(|rect| in_left(&w, *rect) && rect.top() < tree)
            .expect("the head");
    assert!(!in_panel(&w, long), "shortened");
    assert!(painted(&w, head)
        .iter()
        .any(|words| words.ends_with('\u{2026}')));
    let path =
        w.h.state()
            .model
            .repo
            .as_ref()
            .unwrap()
            .display()
            .to_string();
    hover(&mut w, head.center());
    assert!(w.has(&path));
}

#[test]
fn the_head_unfolds_the_other_projects_and_a_click_opens_one() {
    let mut w = open(TALL);
    assert!(!in_panel(&w, "Add project"), "folded at the start");
    press(&mut w, "half-life-3");
    assert!(in_panel(&w, "Projects \u{b7} 1"));
    assert!(in_panel(
        &w,
        "No other projects in the list. Ctrl+O adds them."
    ));

    let (other_tmp, other) = clone_bundle_as("half-life-3", "second-project");
    let gone = other_tmp.path().join("gone");
    std::fs::create_dir_all(gone.join(".git")).unwrap();
    let model = &mut w.h.state_mut().model;
    for path in [&other, &gone] {
        model.open_text = path.display().to_string();
        model.add_project(false);
    }
    w.settle();
    std::fs::remove_dir_all(&gone).unwrap();
    w.h.state_mut().model.rescan_projects();
    w.settle();
    w.h.run();
    // The open project is not in the saved list and is counted with it.
    assert!(in_panel(&w, "Projects \u{b7} 3"));
    assert!(!in_panel(
        &w,
        "No other projects in the list. Ctrl+O adds them."
    ));
    let broken = row(&w, "gone");
    assert!(painted(&w, broken).contains(&"cannot open".to_string()));
    let good = row(&w, "second-project");
    hover(&mut w, good.center());
    assert!(w.has(&other.display().to_string()));

    press(&mut w, "gone");
    assert!(same_folder(
        w.h.state().model.repo.as_deref().unwrap(),
        &w.repo
    ));
    press(&mut w, "second-project");
    assert!(same_folder(
        w.h.state().model.repo.as_deref().unwrap(),
        &other
    ));
    assert!(in_panel(&w, "second-project"), "the head names it now");
    assert!(!in_panel(&w, "Add project"), "the list is folded again");
    drop(w);
    drop(other_tmp);
}

#[test]
fn add_project_asks_for_the_projects_dialog() {
    let mut w = open(TALL);
    press(&mut w, "half-life-3");
    assert!(!w.h.state().model.open_dialog);
    press(&mut w, "Add project");
    assert!(w.h.state().model.open_dialog);
}

#[test]
fn the_records_head_has_the_total_and_folds_the_tree() {
    let mut w = open(TALL);
    let head = row(&w, "All records");
    assert!(painted(&w, head).contains(&"98".to_string()));
    press(&mut w, "All records");
    assert!(!in_panel(&w, "questions (10)"));
    assert!(!in_panel(&w, "Q-0003"));
    press(&mut w, "All records");
    assert!(in_panel(&w, "Q-0003"));
}

#[test]
fn an_empty_repository_says_that_it_has_no_records() {
    let (tmp, repo) = scratch_repo(&[("README.md", "nothing here\n")]);
    let w = framed(tmp, repo);
    assert!(in_panel(&w, "No records yet."));
    assert!(!in_panel(&w, "reading records\u{2026}"));
}

#[test]
fn a_tree_that_cannot_be_read_says_why() {
    let mut w = open(TALL);
    let model = &mut w.h.state_mut().model;
    let rev = model.outline.as_ref().unwrap().0.clone();
    model.outline = Some((rev, Err("the tree is broken".to_string())));
    w.h.run();
    assert!(in_panel(&w, "the tree is broken"));
    assert!(!in_panel(&w, "questions (10)"));
}

#[test]
fn the_tree_says_it_is_reading_until_it_arrives() {
    let (tmp, repo) = clone_bundle("half-life-3");
    let state = tmp.path().join("state.json");
    let mut app = PulseApp::with_state(Some(&repo), Some(state));
    app.set_repo_frame(true);
    let mut h = Harness::builder()
        .with_size(vec2(1280.0, 800.0))
        .with_accessibility_check(false)
        .build_ui_state(|ui, app: &mut PulseApp| app.draw(ui), app);
    let reading = |h: &Harness<'_, PulseApp>| {
        h.query_all_by_label("reading records\u{2026}")
            .next()
            .is_some()
    };
    for _ in 0..400 {
        h.step();
        let m = &h.state().model;
        if m.outline.is_some() && !m.is_pending() {
            break;
        }
        if m.outline.is_none() {
            assert!(reading(&h), "no line while the tree has not arrived");
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    h.run();
    assert!(h.state().model.outline.is_some());
    assert!(!reading(&h));
    drop(h);
    drop(tmp);
}

#[test]
fn the_knowledge_rows_count_the_unfiltered_queue() {
    let mut w = open(TALL);
    let (author, ready) = match &w.h.state().model.base {
        Some((_, Ok(queue))) => (
            queue.rows.iter().filter(|r| r.needs_author()).count(),
            queue.rows.iter().filter(|r| r.ready).count(),
        ),
        _ => panic!("the base queue has not answered"),
    };
    for (label, count) in [("Needs author", author), ("Ready", ready)] {
        let words = painted(&w, row(&w, label));
        assert!(words.contains(&format!("({count})")), "{label}: {words:?}");
    }
    press(&mut w, "Knowledge");
    assert!(!in_panel(&w, "Needs author"));
    press(&mut w, "Knowledge");

    let model = &mut w.h.state_mut().model;
    let rev = model.base.as_ref().unwrap().0.clone();
    model.base = Some((rev, Err("no count today".to_string())));
    w.h.run();
    assert!(in_panel(&w, "count unavailable"));
    assert!(in_panel(&w, "no count today"));
    for label in ["Needs author", "Ready"] {
        let words = painted(&w, row(&w, label));
        assert!(words.contains(&"(?)".to_string()), "{label}: {words:?}");
    }
}

#[test]
fn the_panel_speaks_polish() {
    let mut w = open(TALL);
    // The language is a saved preference of the window.
    w.h.state_mut().save_now();
    let text = std::fs::read_to_string(&w.state).unwrap();
    let mut file: serde_json::Value = serde_json::from_str(&text).unwrap();
    file["ui"]["layout"]["solutions"]["pl"] = true.into();
    std::fs::write(&w.state, file.to_string()).unwrap();
    let mut app = PulseApp::with_state(Some(&w.repo), Some(w.state.clone()));
    app.set_repo_frame(true);
    w.h = Harness::builder()
        .with_size(TALL)
        .with_max_steps(20)
        .with_accessibility_check(false)
        .build_ui_state(|ui, app: &mut PulseApp| app.draw(ui), app);
    w.settle();
    w.steady_caret();
    // The head of the frame is Polish too, so the panel's edge is found by its Polish name.
    let edge = at(&w, "Ukryj panel · Rekordy").right() + 12.0;
    let here = |label: &str| {
        w.h.query_all_by_label(label)
            .any(|node| node.rect().center().x < edge)
    };
    for words in [
        "Wszystkie rekordy",
        "Pytania (10)",
        "Wiedza",
        "Czeka na autora",
    ] {
        assert!(here(words), "{words}");
    }
    for words in ["All records", "questions (10)", "Knowledge", "Needs author"] {
        assert!(!here(words), "{words}");
    }
}
