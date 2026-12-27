//! Details in the frame of the lab window: the selected record and its evidence (issue #49).
mod repo_support;
mod support;

use eframe::egui::{self, accesskit, Key};
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness, Node,
};
use pulse::command::Command;
use pulse::view::RevSpec;
use pulse_ui::{PulseApp, Tab, TabId};
use repo_support::{open, shows};
use support::{scratch_repo, window_at, Win};

/// Tall, so that every section of a record is on screen at once.
const TALL: egui::Vec2 = egui::vec2(1280.0, 2000.0);
const LOW: f32 = 500.0;
/// Details is the right place; the tree, the Queue and the pages repeat the ids further left.
const DETAILS_LEFT: f32 = 960.0;
const ALSO: &str = "also supports: C-0006, C-0014, C-0016";

fn nodes<'a>(w: &'a Win, label: &'a str) -> Vec<Node<'a>> {
    let mut found: Vec<Node<'a>> =
        w.h.query_all_by_label(label)
            .filter(|node| node.rect().center().x > DETAILS_LEFT)
            .collect();
    found.sort_by(|a, b| a.rect().top().total_cmp(&b.rect().top()));
    found
}

fn there(w: &Win, label: &str) -> bool {
    !nodes(w, label).is_empty()
}

fn says(w: &Win, part: &str) -> bool {
    w.h.query_all_by_label_contains(part)
        .any(|node| node.rect().center().x > DETAILS_LEFT)
}

fn top(w: &Win, label: &str) -> f32 {
    nodes(w, label)
        .first()
        .unwrap_or_else(|| panic!("Details has no {label:?}"))
        .rect()
        .top()
}

fn settle(w: &mut Win) {
    w.settle();
    w.h.run();
}

/// Clicks the highest thing of Details called `label`.
fn press(w: &mut Win, label: &str) {
    nodes(w, label)
        .first()
        .unwrap_or_else(|| panic!("Details has no {label:?}"))
        .click();
    settle(w);
}

/// The row of a source under the "Rests on" head; the links list the same ids above it.
fn source<'a>(w: &'a Win, id: &'a str) -> Option<Node<'a>> {
    let from = top(w, "Rests on");
    let to = top(w, "Rests on it");
    nodes(w, id)
        .into_iter()
        .find(|node| node.rect().top() > from && node.rect().top() < to)
}

fn press_source(w: &mut Win, id: &str) {
    source(w, id).expect("a source row").click();
    settle(w);
}

fn chosen(w: &Win, id: &str) -> bool {
    let node = source(w, id).expect("a source row");
    node.accesskit_node().toggled() == Some(accesskit::Toggled::True)
}

fn run(w: &mut Win, command: Command) {
    w.h.state_mut().model.run(command);
    settle(w);
}

fn select(w: &mut Win, id: &str) {
    run(w, Command::Select(id.into()));
}

fn selected(w: &Win) -> Option<&str> {
    w.h.state().model.ui.selected.as_deref()
}

fn with_record(size: egui::Vec2, id: &str) -> Win {
    let mut w = open(size);
    select(&mut w, id);
    w
}

fn older(w: &mut Win) {
    run(w, Command::SetRevision(RevSpec::Commit("9444f6d^".into())));
}

fn rec(id: &str, kind: &str, extra: &str, words: &str) -> String {
    format!(
        "---\nid: {id}\nkind: {kind}\nstatus: reported\ntitle: \"t {id}\"\n{extra}---\n\n## Statement\n\n{words}\n"
    )
}

/// A repository of its own: the half-life-3 one has no source without a record.
fn scratch(files: &[(&str, &str)]) -> Win {
    let (tmp, repo) = scratch_repo(files);
    let state = tmp.path().join("state.json");
    let mut w = window_at(tmp, repo, state, TALL);
    w.h.state_mut().set_repo_frame(true);
    settle(&mut w);
    w
}

fn linked() -> Win {
    let one = rec("C-0001", "claim", "evidence: [S-0001, S-0009]\n", "x");
    let two = rec(
        "C-0002",
        "claim",
        "evidence: [S-0001]\nassumes: [C-0001]\n",
        "x",
    );
    let prose = rec("C-0004", "claim", "", "As C-0001 says.");
    let source = rec("S-0001", "source", "", "x");
    scratch(&[
        ("IDS.txt", "C-0001\nC-0002\nC-0004\nS-0001\n"),
        ("claims/C-0001.md", &one),
        ("claims/C-0002.md", &two),
        ("claims/C-0004.md", &prose),
        ("sources/S-0001.md", &source),
    ])
}

#[test]
fn every_section_stands_for_the_fixture_claim() {
    let w = with_record(TALL, "C-0013");
    let commit = match &w.h.state().model.inspector {
        Some((_, Ok(i))) => i.commit.clone(),
        other => panic!("no answer: {other:?}"),
    };
    for label in [
        "C-0013",
        "claim",
        commit.as_str(),
        "S08 Lost City methane: its carbon is radiocarbon-dead",
        "reported",
        "Open in tab",
        "Show relations",
        "sources",
        "suspect",
        "S08",
        ALSO,
    ] {
        assert!(there(&w, label), "Details has no {label:?}");
    }
    assert!(says(&w, "status change"), "the way to History");
    assert!(says(&w, "Lang et al. (2018, Table 1)"), "the lead");
    // The sections, in the order of the old panels.
    let order = [
        "Open in tab",
        "Links",
        "Fields",
        "Rests on",
        "Rests on it",
        "Cited in prose (not reliance)",
    ];
    for pair in order.windows(2) {
        assert!(top(&w, pair[0]) < top(&w, pair[1]), "{pair:?}");
    }
    let rows: Vec<f32> = ["S-0001", "S-0003", "S-0006", "S-0007"]
        .iter()
        .map(|id| source(&w, id).expect("a source row").rect().top())
        .collect();
    assert!(rows.windows(2).all(|pair| pair[0] < pair[1]), "{rows:?}");
}

#[test]
fn a_missing_source_is_named_and_the_other_lists_select() {
    let mut w = linked();
    select(&mut w, "C-0001");
    for label in ["missing", "also supports: C-0002", "\u{2190} assumes"] {
        assert!(there(&w, label), "Details has no {label:?}");
    }
    assert!(source(&w, "S-0009").is_some(), "the row of the missing one");
    let below = top(&w, "Rests on it");
    let cited = top(&w, "Cited in prose (not reliance)");
    let dependant = nodes(&w, "C-0002")
        .into_iter()
        .find(|node| node.rect().top() > below && node.rect().top() < cited)
        .expect("a row under Rests on it");
    dependant.click();
    settle(&mut w);
    assert_eq!(selected(&w), Some("C-0002"));
    select(&mut w, "C-0001");
    let cited = top(&w, "Cited in prose (not reliance)");
    let prose = nodes(&w, "C-0004")
        .into_iter()
        .find(|node| node.rect().top() > cited)
        .expect("a row under Cited in prose");
    prose.click();
    settle(&mut w);
    assert_eq!(selected(&w), Some("C-0004"));
}

#[test]
fn an_older_revision_shows_the_amber_line_and_the_later_correction() {
    let mut w = open(TALL);
    older(&mut w);
    select(&mut w, "C-0012");
    for label in [
        "Viewing 9444f6d^; later corrections shown in amber",
        "reported",
        "later correction: withdrawn",
    ] {
        assert!(there(&w, label), "Details has no {label:?}");
    }
    // The corrections that could not be read are said, not left out.
    let key = w.h.state().model.retro.as_ref().unwrap().0.clone();
    w.h.state_mut().model.retro = Some((key.clone(), Err("not an ancestor".into())));
    w.h.run();
    assert!(there(
        &w,
        "Error: cannot show later corrections: not an ancestor"
    ));
    w.h.state_mut().model.pending_retro = Some(key);
    w.h.step();
    assert!(says(&w, "loading corrections"));
}

#[test]
fn an_absent_record_says_so_and_shows_nothing_else() {
    let mut w = open(TALL);
    older(&mut w);
    select(&mut w, "I-0002");
    assert!(there(&w, "I-0002 is absent at 3c1912f"));
    for label in ["Open in tab", "Links", "Rests on"] {
        assert!(!there(&w, label), "{label:?} for an absent record");
    }
}

#[test]
fn with_nothing_selected_details_says_what_will_appear() {
    let w = open(TALL);
    for label in ["No record selected", "Choose a record in Records or Queue"] {
        assert!(there(&w, label), "Details has no {label:?}");
    }
    assert!(!there(&w, "Inspector preview"), "the name of the old panel");
}

#[test]
fn loading_and_a_failed_answer_are_said() {
    let mut w = with_record(TALL, "C-0013");
    w.h.state_mut().model.pending_inspector = Some((RevSpec::Head, "C-0012".into()));
    w.h.step();
    assert!(says(&w, "loading C-0012 at"));
    assert!(there(&w, "Open in tab"), "the record before stays");
    let model = &mut w.h.state_mut().model;
    model.pending_inspector = None;
    let key = model.inspector.as_ref().unwrap().0.clone();
    model.inspector = Some((key, Err("boom".into())));
    w.h.step();
    assert!(there(&w, "Error: boom"));
}

#[test]
fn a_duplicated_id_is_warned_about() {
    let question = rec("Q-0001", "question", "", "x");
    let task = rec("Q-0001", "task", "", "x");
    let mut w = scratch(&[
        ("IDS.txt", "Q-0001\n"),
        ("questions/Q-0001.md", &question),
        ("tasks/Q-0001.md", &task),
    ]);
    select(&mut w, "Q-0001");
    assert!(says(&w, "Q-0001 also exists in"));
}

#[test]
fn keys_move_over_the_sources_and_enter_selects_one() {
    let mut w = with_record(TALL, "C-0013");
    // A click in the sections gives them the keyboard.
    press(&mut w, ALSO);
    assert_eq!(w.h.state().model.focus, Tab::Evidence);
    for (key, at, id) in [
        (Key::Home, 0, "S-0001"),
        (Key::J, 1, "S-0003"),
        (Key::K, 0, "S-0001"),
        (Key::End, 3, "S-0007"),
    ] {
        w.key(key);
        w.h.run();
        assert_eq!(w.h.state().model.ev_cursor, Some(at), "{key:?}");
        assert!(chosen(&w, id), "{id} is marked after {key:?}");
    }
    w.key(Key::Enter);
    w.h.run();
    assert_eq!(selected(&w), Some("S-0007"));
}

#[test]
fn the_marked_source_is_scrolled_into_view() {
    let mut w = with_record(egui::vec2(1280.0, LOW), "C-0013");
    // The same way as in the old window: Queue, Inspector, Evidence.
    w.key(Key::Tab);
    w.key(Key::Tab);
    assert_eq!(w.h.state().model.focus, Tab::Evidence);
    w.key(Key::End);
    w.h.run();
    let row = source(&w, "S-0007").expect("the last source").rect();
    assert!(row.bottom() <= LOW, "{row:?}");
    assert!(!w.h.state().model.ev_scroll, "scrolled once");
}

#[test]
fn a_folded_section_opens_again_when_a_key_moves_in_it() {
    let mut w = with_record(TALL, "C-0013");
    press(&mut w, "Rests on");
    assert!(!there(&w, ALSO), "folded");
    assert_eq!(w.h.state().model.focus, Tab::Evidence);
    w.key(Key::J);
    w.h.run();
    assert!(there(&w, ALSO), "open again");
    // Folding stays possible after a key.
    press(&mut w, "Rests on");
    assert!(!there(&w, ALSO));
    // A click elsewhere in Details takes the keyboard back.
    press(
        &mut w,
        "S08 Lost City methane: its carbon is radiocarbon-dead",
    );
    assert_eq!(w.h.state().model.focus, Tab::Inspector);
}

#[test]
fn a_click_on_a_source_or_a_link_selects_it() {
    let mut w = with_record(TALL, "C-0013");
    press_source(&mut w, "S-0003");
    assert_eq!(selected(&w), Some("S-0003"));
    select(&mut w, "C-0013");
    // The highest S-0006 is the one under Links.
    assert!(top(&w, "S-0006") < top(&w, "Rests on"));
    press(&mut w, "S-0006");
    assert_eq!(selected(&w), Some("S-0006"));
}

#[test]
fn without_the_relations_tab_ids_in_fields_select_and_the_links_can_be_asked_for() {
    let mut w = open(TALL);
    repo_support::click(&mut w, "Close Relations");
    select(&mut w, "C-0013");
    assert!(there(&w, "Open Relations to list the links"));
    assert!(top(&w, "Fields") < top(&w, "S-0001"));
    press(&mut w, "S-0001");
    assert_eq!(selected(&w), Some("S-0001"));
    select(&mut w, "C-0013");
    press(&mut w, "Open Relations to list the links");
    assert!(w.h.state().repo_tabs().contains(&Tab::Relations.into()));
    assert!(!there(&w, "Open Relations to list the links"));
}

#[test]
fn the_buttons_open_the_record_its_relations_and_its_history() {
    let mut w = with_record(TALL, "C-0013");
    press(&mut w, "Open in tab");
    let record = TabId::record("C-0013");
    assert!(w.h.state().repo_tabs().contains(&record));
    press(&mut w, "Show relations");
    assert_eq!(w.h.state().model.focus, Tab::Relations);
    assert!(!shows(&w, "History"));
    w.h.query_all_by_label_contains("status change")
        .find(|node| node.rect().center().x > DETAILS_LEFT)
        .expect("the way to History")
        .click();
    settle(&mut w);
    assert!(shows(&w, "History"));
}

/// The window opened again on its own state file with the language set to Polish.
fn in_polish(w: &mut Win) {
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
}

#[test]
fn details_speaks_polish() {
    let mut w = open(TALL);
    in_polish(&mut w);
    select(&mut w, "C-0013");
    for label in [
        "Otwórz w karcie",
        "Opiera się na",
        "wspiera też: C-0006, C-0014, C-0016",
        "teza",
    ] {
        assert!(there(&w, label), "Details has no {label:?}");
    }
    for label in ["Open in tab", "Rests on", ALSO, "claim"] {
        assert!(!there(&w, label), "{label:?} left in English");
    }
}

#[test]
fn a_short_value_stands_beside_its_name() {
    let w = with_record(egui::vec2(1440.0, 2000.0), "C-0012");
    let at = |label: &str| {
        nodes(&w, label)
            .first()
            .unwrap_or_else(|| panic!("Details has no {label:?}"))
            .rect()
    };
    let (name, value) = (at("statement_check"), at("not compared"));
    assert!(
        (name.center().y - value.center().y).abs() < 2.0,
        "{name:?} {value:?}"
    );
    assert!(value.left() > name.right(), "{name:?} {value:?}");
}
