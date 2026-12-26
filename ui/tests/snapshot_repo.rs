//! Pictures of the repository face: one per part, in a state a person reaches by ordinary steps.
#![cfg(feature = "snapshots")]
mod repo_support;
mod support;

use eframe::egui::{self, vec2, Key, Vec2};
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness,
};
use pulse_ui::PulseApp;
use repo_support::{at, click, double_click, open_stable, restart_in_polish, shows, tree_row};
use support::Win;

const SIZE: Vec2 = vec2(1440.0, 900.0);
const NARROW: Vec2 = vec2(780.0, 900.0);

fn take(w: &mut Win, name: &str) {
    w.h.event(egui::Event::PointerGone);
    w.h.run();
    w.h.snapshot(name);
}

fn says(w: &Win, part: &str) -> bool {
    w.h.query_all_by_label_contains(part).next().is_some()
}

/// Folds the groups above the claims and unfolds the claims, so that C-0012 is in view.
fn show_claims(w: &mut Win, groups: [&str; 4]) {
    for group in groups {
        click(w, group);
    }
}

const GROUPS: [&str; 4] = [
    "questions (10)",
    "tasks (8)",
    "decisions (10)",
    "claims (33)",
];

/// A click on the record's row in the tree.
fn choose(w: &mut Win, id: &str) {
    let pos = tree_row(w, id).center();
    w.h.event(egui::Event::PointerMoved(pos));
    w.h.run();
    for pressed in [true, false] {
        w.h.event(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        });
        w.h.step();
    }
    w.settle();
    w.h.run();
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some(id));
}

/// A double click on the record's row in the tree. The frames before it keep it from counting as
/// a third click after an earlier one.
fn open_from_tree(w: &mut Win, id: &str) {
    for _ in 0..6 {
        w.h.step();
    }
    let pos = tree_row(w, id).center();
    double_click(w, pos);
}

/// Whether the record's row in the tree is marked.
fn marked(w: &Win, id: &str) -> bool {
    let row = tree_row(w, id);
    w.h.query_all_by_label(id).any(|node| {
        node.rect() == row
            && node.accesskit_node().toggled() == Some(egui::accesskit::Toggled::True)
    })
}

#[test]
fn snapshot_repo_records_1440() {
    let mut w = open_stable("repo_records_1440", SIZE);
    show_claims(&mut w, GROUPS);
    open_from_tree(&mut w, "C-0012");
    assert!(marked(&w, "C-0012"), "the row is marked");
    assert!(says(&w, "Document · C-0012"));
    assert!(w.has("claim · C-0012"), "the page");
    assert!(w.has("Open in tab"), "Details shows the record");
    take(&mut w, "repo_records_1440");
}

#[test]
fn snapshot_repo_polish_1440() {
    let mut w = open_stable("repo_polish_1440", SIZE);
    restart_in_polish(&mut w, SIZE);
    show_claims(
        &mut w,
        ["Pytania (10)", "Zadania (8)", "Decyzje (10)", "Tezy (33)"],
    );
    open_from_tree(&mut w, "C-0012");
    assert!(marked(&w, "C-0012"));
    assert!(says(&w, "Dokument · C-0012"));
    assert!(w.has("teza · C-0012"));
    assert!(w.has("Otwórz w karcie"));
    take(&mut w, "repo_polish_1440");
}

#[test]
fn snapshot_repo_queue_1440() {
    let mut w = open_stable("repo_queue_1440", SIZE);
    click(&mut w, "Enlarge panel · Queue");
    for key in [Key::Home, Key::J, Key::J] {
        w.key(key);
        w.h.run();
    }
    let third = match w.h.state().model.queue_view() {
        Some(Ok(queue)) => queue.rows[2].id.clone(),
        _ => panic!("no queue"),
    };
    assert_eq!(
        w.h.state().model.ui.selected.as_deref(),
        Some(third.as_str())
    );
    assert!(w.has("Restore panel size · Queue"), "made large");
    assert!(w.has("11 shown of 11"));
    take(&mut w, "repo_queue_1440");
}

#[test]
fn snapshot_repo_history_1440() {
    let mut w = open_stable("repo_history_1440", SIZE);
    show_claims(&mut w, GROUPS);
    choose(&mut w, "C-0012");
    click(&mut w, "Panel tab · History");
    assert!(shows(&w, "History"));
    assert!(w.has("Timeline"));
    assert!(says(&w, "C-0012 · "), "whose history it is");
    take(&mut w, "repo_history_1440");
}

#[test]
fn snapshot_repo_relations_1440() {
    let mut w = open_stable("repo_relations_1440", SIZE);
    show_claims(&mut w, GROUPS);
    choose(&mut w, "C-0012");
    assert!(w.has("Relations of C-0012"));
    assert!(w.has("2 hops") && w.has("Zoom in"));
    let hops = match &w.h.state().model.graph {
        Some((_, Ok(graph))) => graph.hops,
        _ => panic!("no graph"),
    };
    assert_eq!(hops, 2);
    // The legend is painted, not a widget.
    fn painted(shape: &egui::Shape, word: &str) -> bool {
        match shape {
            egui::Shape::Vec(inner) => inner.iter().any(|shape| painted(shape, word)),
            egui::Shape::Text(text) => text.galley.text() == word,
            _ => false,
        }
    }
    let shapes = &w.h.output().shapes;
    assert!(shapes.iter().any(|s| painted(&s.shape, "claim")), "legend");
    take(&mut w, "repo_relations_1440");
}

/// The tab of `id` in the strip: it stands level with its close button, left of it.
fn tab(w: &Win, id: &str) -> egui::Pos2 {
    let close = at(w, &format!("Close {id}"));
    w.h.query_all_by_label(id)
        .map(|node| node.rect())
        .filter(|r| (r.center().y - close.center().y).abs() < 4.0 && r.center().x < close.left())
        .max_by(|a, b| a.left().total_cmp(&b.left()))
        .unwrap_or_else(|| panic!("no tab {id}"))
        .center()
}

#[test]
fn snapshot_repo_split_1440() {
    let mut w = open_stable("repo_split_1440", SIZE);
    show_claims(&mut w, GROUPS);
    open_from_tree(&mut w, "C-0012");
    open_from_tree(&mut w, "C-0013");
    w.ctrl(Key::Backslash);
    w.h.run();
    let left = tab(&w, "C-0012");
    w.h.event(egui::Event::PointerMoved(left));
    w.h.run();
    for pressed in [true, false] {
        w.h.event(egui::Event::PointerButton {
            pos: left,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        });
        w.h.step();
    }
    w.settle();
    w.h.run();
    assert!(w.has("Close split") && w.has("Make active"));
    assert!(says(&w, "Document · C-0012"), "the left page has the keys");
    let c12 = w.h.get_by_label("claim · C-0012").rect();
    let c13 = w.h.get_by_label("claim · C-0013").rect();
    assert!(c12.left() < c13.left(), "C-0012 left, C-0013 right");
    take(&mut w, "repo_split_1440");
}

#[test]
fn snapshot_repo_tabs_780() {
    let mut w = open_stable("repo_tabs_780", NARROW);
    click(&mut w, "Queue panel");
    let id = match w.h.state().model.queue_view() {
        Some(Ok(queue)) => queue.rows[0].id.clone(),
        _ => panic!("no queue"),
    };
    let row = tree_row(&w, &id).center();
    double_click(&mut w, row);
    assert!(!shows(&w, "Queue"), "the page is not covered");
    assert!(says(&w, &format!("Document · {id}")));
    assert!(w.has(&format!("Close {id}")), "its tab");
    take(&mut w, "repo_tabs_780");
}

#[test]
fn snapshot_repo_open_1440() {
    let mut w = open_stable("repo_open_1440", SIZE);
    let path = w.repo.display().to_string();
    let model = &mut w.h.state_mut().model;
    model.open_text = path;
    model.add_project(false);
    w.settle();
    let model = &mut w.h.state_mut().model;
    model.project_note = None;
    model.open_text.clear();
    // "Recent" writes paths whole, and this one is under the user's temporary folder.
    model.recent.clear();
    w.ctrl(Key::O);
    w.h.run();
    assert!(w.has("Add folder"), "the dialog");
    assert!(w.has("pinned"), "the open project's row");
    assert_eq!(w.h.state().model.project_is_open, [true]);
    assert!(!w.has("Recent"));
    take(&mut w, "repo_open_1440");
}

/// No repository and no saved state: the start screen.
#[test]
fn snapshot_repo_start_1440() {
    let mut app = PulseApp::with_state(None, None);
    app.set_repo_frame(true);
    let mut h = Harness::builder()
        .with_size(SIZE)
        .with_max_steps(20)
        .with_accessibility_check(false)
        .build_ui_state(|ui, app: &mut PulseApp| app.draw(ui), app);
    h.run();
    h.ctx
        .all_styles_mut(|s| s.visuals.text_cursor.blink = false);
    h.run();
    assert!(h.state().model.session.is_none());
    assert!(h.query_by_label("Add folder").is_some(), "the card");
    assert!(h.query_all_by_label_contains("No projects yet").count() > 0);
    h.event(egui::Event::PointerGone);
    h.run();
    h.snapshot("repo_start_1440");
}

/// A text of the status line, which stands at the foot and may take a second row.
fn in_line(w: &Win, words: &str) -> bool {
    let foot = w.h.ctx.content_rect().bottom() - 70.0;
    w.h.query_all_by_label_contains(words)
        .any(|node| node.rect().top() >= foot)
}

/// Whether the row of a dialog's list is the marked one.
fn lit(w: &Win, row: &str) -> bool {
    w.h.get_by_label(row).accesskit_node().toggled() == Some(egui::accesskit::Toggled::True)
}

#[test]
fn snapshot_repo_search_1440() {
    let mut w = open_stable("repo_search_1440", SIZE);
    w.ctrl(Key::K);
    w.h.event(egui::Event::Text("read".to_owned()));
    w.settle();
    w.h.run();
    // The first Down marks the first row, the second one the second.
    for _ in 0..2 {
        w.key(Key::ArrowDown);
        w.h.run();
    }
    // The records as the list takes them: by the tree's order, by id or title.
    let second = match &w.h.state().model.outline {
        Some((_, Ok(outline))) => outline
            .groups
            .iter()
            .flat_map(|group| group.items.iter())
            .filter(|item| {
                item.id.to_lowercase().contains("read")
                    || item.title.to_lowercase().contains("read")
            })
            .nth(1)
            .map(|item| item.id.clone())
            .expect("two records match"),
        _ => panic!("no outline"),
    };
    assert!(lit(&w, &format!("Suggestion {second}")), "the second row");
    assert!(w.has("Command refresh"), "a command is listed too");
    take(&mut w, "repo_search_1440");
}

#[test]
fn snapshot_repo_picker_1440() {
    let mut w = open_stable("repo_picker_1440", SIZE);
    w.ctrl(Key::R);
    w.h.run();
    assert!(lit(&w, "HEAD"), "the revision in view is marked");
    assert!(w.has("v0.1.0") && w.has("v0.7.0"));
    assert!(w.has("Typed revision"));
    take(&mut w, "repo_picker_1440");
}

#[test]
fn snapshot_repo_keys_1440() {
    let mut w = open_stable("repo_keys_1440", SIZE);
    w.key(Key::F1);
    w.h.run();
    assert!(w.has("F1 or ? opens this list, Esc closes it."));
    assert!(w.has("Close"));
    take(&mut w, "repo_keys_1440");
}

#[test]
fn snapshot_repo_status_1440() {
    let mut w = open_stable("repo_status_1440", SIZE);
    show_claims(&mut w, GROUPS);
    open_from_tree(&mut w, "C-0012");
    w.ctrl(Key::S);
    w.h.run();
    let commit = w.h.state().model.short_commit();
    assert!(in_line(&w, &format!("froze C-0012 at {commit}")));
    assert!(in_line(&w, "Document · C-0012"));
    take(&mut w, "repo_status_1440");
}

#[test]
fn snapshot_repo_status_780() {
    let mut w = open_stable("repo_status_780", NARROW);
    click(&mut w, "Queue panel");
    let id = match w.h.state().model.queue_view() {
        Some(Ok(queue)) => queue.rows[0].id.clone(),
        _ => panic!("no queue"),
    };
    let row = tree_row(&w, &id).center();
    double_click(&mut w, row);
    assert!(in_line(&w, &format!("Document · {id} · Tab")));
    assert!(!in_line(&w, "Queue · Tab"), "the queue is not on screen");
    take(&mut w, "repo_status_780");
}
