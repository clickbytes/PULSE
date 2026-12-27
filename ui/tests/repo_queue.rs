//! The queue in the bottom panel of the repository face (issue #48).
mod repo_support;
mod support;

use eframe::egui::{self, accesskit::Role, accesskit::Toggled, pos2, Key, Modifiers, Pos2, Rect};
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness,
};
use pulse::command::Command;
use pulse::view::RevSpec;
use pulse_ui::{PulseApp, TabId};
use repo_support::{at, click, double_click, open, WIDE};
use support::{scratch_repo, window_at, Win};

/// High enough for every line of the fixture's queue once the panel is enlarged.
const TALL: egui::Vec2 = egui::vec2(1280.0, 1100.0);

fn open_whole_queue() -> Win {
    let mut w = open(TALL);
    click(&mut w, "Enlarge panel · Queue");
    w
}

fn scratch(files: &[(&str, &str)]) -> Win {
    let (tmp, repo) = scratch_repo(files);
    let state = tmp.path().join("state.json");
    let mut w = window_at(tmp, repo, state, WIDE);
    w.h.state_mut().set_repo_frame(true);
    w.settle();
    w.h.run();
    w
}

fn rec(id: &str, needs: &str) -> String {
    format!(
        "---\nid: {id}\nkind: question\nstatus: open\ntitle: \"x\"\nneeds: [{needs}]\n---\n\n## Statement\n\nx\n"
    )
}

/// The ids of the queue, in the order the answer has them.
fn ids(w: &Win) -> Vec<String> {
    let queue =
        w.h.state()
            .model
            .queue_view()
            .expect("queue answer")
            .as_ref()
            .expect("queue result");
    queue.rows.iter().map(|r| r.id.clone()).collect()
}

fn selected(w: &Win) -> Option<&str> {
    w.h.state().model.ui.selected.as_deref()
}

/// Below this line stands the bottom panel.
fn panel_top(w: &Win) -> f32 {
    at(w, "Panel tab · Queue").top()
}

/// The rows of the queue that are drawn: what each says and where it stands.
fn rows(w: &Win) -> Vec<(String, Rect)> {
    let top = panel_top(w);
    w.h.query_all_by_role(Role::Button)
        .filter_map(|node| {
            let name = node.accesskit_node().label()?;
            (name.contains(" · ") && node.rect().top() > top).then(|| (name, node.rect()))
        })
        .filter(|(name, _)| {
            ids(w)
                .iter()
                .any(|id| name.starts_with(&format!("{id} · ")))
        })
        .collect()
}

fn row(w: &Win, id: &str) -> (String, Rect) {
    rows(w)
        .into_iter()
        .find(|(name, _)| name.starts_with(&format!("{id} · ")))
        .unwrap_or_else(|| panic!("no row {id}"))
}

/// Where the text `label` stands inside the bottom panel (the tree repeats the ids).
fn in_queue(w: &Win, label: &str) -> Rect {
    let top = panel_top(w);
    w.h.query_all_by_label(label)
        .map(|node| node.rect())
        .find(|rect| rect.top() > top)
        .unwrap_or_else(|| panic!("no {label} in the queue"))
}

/// The one thing called `label` inside the bottom panel. The same words stand elsewhere: in the
/// top bar until it is redrawn (#54), and under "Knowledge" in the records panel, as low as the
/// queue is.
fn queue_node<'a>(w: &'a Win, label: &'a str) -> egui_kittest::Node<'a> {
    let top = panel_top(w);
    // From the first tab of the panel's head to the last of its tools.
    let left = at(w, "Panel tab · Queue").left() - 20.0;
    let right = at(w, "Hide panel · Queue").right();
    let mut found = w.h.query_all_by_label(label).filter(|node| {
        let rect = node.rect();
        rect.top() > top && rect.left() >= left && rect.right() <= right + 20.0
    });
    let node = found
        .next()
        .unwrap_or_else(|| panic!("no {label} in the queue"));
    assert!(found.next().is_none(), "two of {label} in the queue");
    node
}

fn click_in_queue(w: &mut Win, label: &str) {
    queue_node(w, label).click();
    w.settle();
    w.h.run();
}

fn on(w: &Win, label: &str) -> bool {
    queue_node(w, label).accesskit_node().toggled() == Some(Toggled::True)
}

fn press_at(w: &mut Win, pos: Pos2) {
    w.h.event(egui::Event::PointerMoved(pos));
    w.h.run();
    for pressed in [true, false] {
        w.h.event(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        });
    }
    w.h.step();
    w.settle();
    w.h.run();
}

#[test]
fn the_queue_shows_its_head_groups_count_and_rows_in_order() {
    let w = open_whole_queue();
    for words in ["ID", "STATUS", "TITLE"] {
        assert!(w.has(words), "column {words}");
    }
    assert!(w.has("11 shown of 11"));
    let needs = at(&w, "Needs you (2)");
    let waiting = at(&w, "Waiting (9)");
    let drawn = rows(&w);
    assert_eq!(drawn.len(), 11);
    // Two rows under the first heading, nine under the second, in the order of the answer.
    let order = ids(&w);
    let mut last = needs.top();
    for (at, id) in order.iter().enumerate() {
        let top = row(&w, id).1.top();
        assert!(top > last, "{id} is out of order");
        assert_eq!(top > waiting.top(), at >= 2, "{id} under the wrong heading");
        last = top;
    }
}

#[test]
fn a_row_shows_its_status_and_what_else_it_needs() {
    let question = rec("Q-0001", "Author, data");
    let w = scratch(&[
        ("IDS.txt", "Q-0001\n"),
        ("questions/Q-0001.md", question.as_str()),
    ]);
    assert!(w.has("Needs you (1)"));
    let name = row(&w, "Q-0001").0;
    assert_eq!(
        name, "Q-0001 · open · data · x",
        "the author is not repeated"
    );
    assert!(w.has("data"), "the chip");
}

#[test]
fn hovering_the_id_names_the_kind() {
    let mut w = open(WIDE);
    let id = in_queue(&w, "Q-0001");
    assert!(!w.has("question"));
    w.h.event(egui::Event::PointerMoved(id.center()));
    for _ in 0..8 {
        w.h.step();
    }
    assert!(w.has("question"));
}

#[test]
fn a_filter_that_leaves_nothing_says_how_to_see_the_items_again() {
    let mut w = open(WIDE);
    w.h.state_mut()
        .model
        .run(Command::SetFilterText("no-match-for-this-queue".into()));
    w.settle();
    w.h.run();
    assert!(w.has("0 shown of 11"));
    assert!(w.has("No queue items match the current filters. Clear the filters to see all items."));
    assert!(!w.has("No queue items in this repository yet."));
}

#[test]
fn a_repository_without_items_says_so() {
    let w = scratch(&[("README.md", "nothing here\n")]);
    assert!(w.has("0 shown of 0"));
    assert!(w.has("No queue items in this repository yet."));
}

#[test]
fn unreadable_files_are_counted_and_listed_after_a_click() {
    let question = rec("Q-0001", "Author");
    let mut w = scratch(&[
        ("IDS.txt", "Q-0001\nT-0002\nT-0003\n"),
        ("questions/Q-0001.md", question.as_str()),
        ("tasks/T-0002.md", "no front matter\n"),
        ("tasks/T-0003.md", "no front matter\n"),
    ]);
    // A line of the list names one file; the hover text holds both.
    let listed = |w: &Win, path: &str, other: &str| {
        w.h.query_all_by_label_contains(&format!("{path}: "))
            .filter_map(|node| {
                let data = node.accesskit_node();
                data.label().or_else(|| data.value())
            })
            .any(|name| !name.contains(other))
    };
    assert!(w.has("2 files could not be read"));
    assert!(!listed(&w, "tasks/T-0002.md", "T-0003"));
    click(&mut w, "2 files could not be read");
    assert!(listed(&w, "tasks/T-0002.md", "T-0003"));
    assert!(listed(&w, "tasks/T-0003.md", "T-0002"));
}

#[test]
fn a_queue_that_cannot_be_read_says_why() {
    let mut w = open(WIDE);
    if let Some((_, answer)) = w.h.state_mut().model.queue.as_mut() {
        *answer = Err("boom".into());
    }
    w.h.run();
    assert!(w.has("Error: cannot read repository: boom"));
    assert!(!w.has("11 shown of 11"));
}

#[test]
fn a_revision_change_greys_the_old_rows_and_says_it_is_loading() {
    let mut w = open(WIDE);
    w.ctrl(Key::R);
    w.h.event(egui::Event::Text("9444f6d^".into()));
    w.h.run();
    w.h.key_press(Key::Enter);
    let mut seen = false;
    for _ in 0..3 {
        w.h.step();
        if w.has("loading queue at 3c1912f\u{2026}") {
            let top = panel_top(&w);
            let greyed = w.h.query_all_by_role(Role::Button).any(|node| {
                let data = node.accesskit_node();
                let name = data.label().unwrap_or_default();
                name.starts_with("Q-0001 · ") && node.rect().top() > top && data.is_disabled()
            });
            assert!(greyed, "the old rows stay, greyed");
            seen = true;
        }
    }
    assert!(seen, "no loading line");
    w.settle();
}

#[test]
fn a_narrow_window_says_how_to_reach_the_records() {
    let mut w = open(egui::vec2(780.0, 800.0));
    click(&mut w, "Queue panel");
    assert!(w.has("Ctrl+B · Show records"));
}

#[test]
fn the_row_keys_move_the_selection_and_bring_the_row_into_view() {
    // The usual window: only some lines of the queue fit, so the ends are reached by scrolling.
    let mut w = open(WIDE);
    let order = ids(&w);
    let last = order.len() - 1;
    let view_top = at(&w, "TITLE").bottom();
    let steps = [
        (Key::End, last),
        (Key::K, last - 1),
        (Key::ArrowUp, last - 2),
        (Key::ArrowDown, last - 1),
        (Key::J, last),
        (Key::Home, 0),
    ];
    for (key, expected) in steps {
        w.key(key);
        w.h.run();
        let id = &order[expected];
        assert_eq!(selected(&w), Some(id.as_str()), "{key:?}");
        let rect = row(&w, id).1;
        assert!(rect.top() >= view_top - 0.5, "{key:?}: {rect:?} above");
        assert!(rect.bottom() <= WIDE.y - 20.0, "{key:?}: {rect:?} below");
        assert!(on(&w, &row(&w, id).0), "{key:?}: the row is not marked");
        assert!(!w.h.state().model.scroll_to_selected, "{key:?}");
    }
}

#[test]
fn a_click_selects_and_does_not_move_the_rows_under_the_pointer() {
    let mut w = open(WIDE);
    let view_top = at(&w, "TITLE").bottom();
    w.key(Key::End);
    w.h.run();
    // The list is scrolled to its end, so its first drawn row is cut by the head.
    let (name, rect) = rows(&w)
        .into_iter()
        .min_by(|a, b| a.1.top().total_cmp(&b.1.top()))
        .expect("a row");
    assert!(rect.top() < view_top - 1.0, "{rect:?} is not cut");
    assert!(rect.bottom() > view_top + 4.0, "{rect:?} cannot be clicked");
    let before = rows(&w);
    let inside = pos2(rect.center().x, (view_top + rect.bottom()) / 2.0);
    press_at(&mut w, inside);
    w.h.run();
    assert!(name.starts_with(&format!("{} · ", selected(&w).expect("selected"))));
    assert_eq!(rows(&w), before, "the rows moved");
}

#[test]
fn a_double_click_opens_the_record_and_shift_enter_does_too() {
    let mut w = open(WIDE);
    let pos = in_queue(&w, "Q-0001").center();
    double_click(&mut w, pos);
    assert!(w.h.state().repo_tabs().contains(&TabId::record("Q-0001")));

    let mut w = open(WIDE);
    w.key(Key::J);
    let id = selected(&w).expect("selected").to_owned();
    w.h.key_press_modifiers(Modifiers::SHIFT, Key::Enter);
    w.settle();
    w.h.run();
    assert!(w.h.state().repo_tabs().contains(&TabId::record(&id)));
}

#[test]
fn the_keys_and_the_two_buttons_filter_the_queue() {
    let mut w = open(WIDE);
    w.key(Key::A);
    assert!(w.has("2 shown of 11"));
    assert!(on(&w, "Needs author · 2"));
    w.key(Key::A);
    assert!(w.has("11 shown of 11"));
    w.key(Key::E);
    assert!(on(&w, "Ready"));
    w.key(Key::E);
    assert!(!on(&w, "Ready"));
    click_in_queue(&mut w, "Needs author · 2");
    assert!(w.has("2 shown of 11"));
    assert!(w.h.state().model.ui.filter.only_author);
    click_in_queue(&mut w, "Needs author · 2");
    assert!(w.has("11 shown of 11"));
    click_in_queue(&mut w, "Ready");
    assert!(w.h.state().model.ui.filter.only_ready);
    assert!(on(&w, "Ready"));
}

#[test]
fn a_count_that_failed_is_shown_as_an_error_not_as_zero() {
    let mut w = open(WIDE);
    w.h.state_mut().model.base = Some((RevSpec::Head, Err("boom".into())));
    w.h.run();
    assert!(w.has("Needs author · ?"));
    assert!(w.has("The count could not be read"));
    assert!(!w.has("Needs author · 0"));
}

#[test]
fn the_queue_speaks_polish() {
    let mut w = open_whole_queue();
    w.h.state_mut().save_now();
    let text = std::fs::read_to_string(&w.state).unwrap();
    let mut file: serde_json::Value = serde_json::from_str(&text).unwrap();
    file["ui"]["layout"]["solutions"]["pl"] = serde_json::json!(true);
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
    for words in [
        "Czeka na ciebie (2)",
        "Oczekujące (9)",
        "Czeka na autora · 2",
        "Gotowe",
        "Widoczne: 11 z 11",
        "STAN",
        "TYTUŁ",
    ] {
        assert!(w.has(words), "{words}");
    }
    for words in ["Needs you (2)", "Waiting (9)", "11 shown of 11", "STATUS"] {
        assert!(!w.has(words), "{words} is still in English");
    }
}
