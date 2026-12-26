//! Opening and switching projects in the repository face (issue #53).
mod menu_line;
mod repo_support;
mod support;

use eframe::egui::{self, vec2, Key, Modifiers};
use egui_kittest::{kittest::Queryable, Harness};
use pulse_ui::PulseApp;
use repo_support::{click, open, restart, restart_in_polish, shows, WIDE};
use std::path::{Path, PathBuf};
use std::time::Duration;
use support::{clone_bundle, clone_bundle_as, clone_into, window, Win};

type Window = Harness<'static, PulseApp>;

/// Wide enough for the research window, as its own tests use it.
const LAB: egui::Vec2 = egui::vec2(1420.0, 860.0);

fn settle(h: &mut Window) {
    for _ in 0..400 {
        h.run();
        if !h.state().model.is_pending() {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    h.run();
}

/// The new face with no repository open: the start screen.
fn start(state: Option<PathBuf>, size: egui::Vec2) -> Window {
    let mut app = PulseApp::with_state(None, state);
    app.set_repo_frame(true);
    let mut h = Harness::builder()
        .with_size(size)
        .with_max_steps(20)
        .with_accessibility_check(false)
        .build_ui_state(|ui, app: &mut PulseApp| app.draw(ui), app);
    settle(&mut h);
    h
}

fn has(h: &Window, label: &str) -> bool {
    h.query_all_by_label(label).next().is_some()
}

fn says(h: &Window, part: &str) -> bool {
    h.query_all_by_label_contains(part).next().is_some()
}

/// Only the card of projects has this button.
fn card_shown(h: &Window) -> bool {
    has(h, "Add folder")
}

fn press(h: &mut Window, label: &str) {
    h.get_by_label(label).click();
    settle(h);
}

fn key(h: &mut Window, key: Key) {
    h.key_press(key);
    settle(h);
}

fn chord(h: &mut Window, modifiers: Modifiers, key: Key) {
    h.key_press_modifiers(modifiers, key);
    settle(h);
}

fn type_into(h: &mut Window, field: &str, text: &str) {
    press(h, field);
    h.event(egui::Event::Text(text.to_string()));
    settle(h);
}

fn add(h: &mut Window, path: &Path, as_root: bool) {
    let m = &mut h.state_mut().model;
    m.open_text = path.display().to_string();
    m.add_project(as_root);
    settle(h);
}

fn names(h: &Window) -> Vec<String> {
    let found = h.state().model.visible_projects();
    found.iter().map(|e| e.name.clone()).collect()
}

fn same_folder(a: &Path, b: &Path) -> bool {
    std::fs::canonicalize(a).unwrap() == std::fs::canonicalize(b).unwrap()
}

fn open_repo_is(h: &Window, path: &Path) -> bool {
    let repo = h.state().model.repo.as_deref();
    repo.is_some_and(|repo| same_folder(repo, path))
}

/// The start screen with half-life-3 and a folder that only looks like a repository, both pinned.
fn two_pinned(size: egui::Vec2) -> (tempfile::TempDir, Window, PathBuf, PathBuf) {
    let tmp = tempfile::tempdir().unwrap();
    let hl3 = tmp.path().join("half-life-3");
    clone_into("half-life-3", &hl3);
    let other = tmp.path().join("other");
    std::fs::create_dir_all(other.join(".git")).unwrap();
    let mut h = start(None, size);
    add(&mut h, &hl3, false);
    add(&mut h, &other, false);
    h.state_mut().model.project_note = None;
    settle(&mut h);
    (tmp, h, hl3, other)
}

/// Steps until `done`: a lab is read on its own thread, with a spinner that never lets `run` end.
fn step_until(h: &mut Window, what: &str, done: impl Fn(&Window) -> bool) {
    for _ in 0..800 {
        h.step();
        if done(h) {
            h.run();
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("did not happen: {what}");
}

/// Whether the example lab is on the screen.
fn in_lab(h: &Window) -> bool {
    says(h, "3 of 3 folders found")
}

/// Opens the example lab over the window.
fn open_lab(w: &mut Win) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/examples/solution");
    let mut map: pulse::solution::Mapping =
        serde_json::from_slice(&std::fs::read(root.join("local.json")).unwrap()).unwrap();
    for m in map.values_mut() {
        m.path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join(&m.path);
    }
    let local = w.state.with_file_name("map.json");
    std::fs::write(&local, serde_json::to_string(&map).unwrap()).unwrap();
    w.h.state_mut()
        .open_solution(&root.join("research.solution.json"), &local);
    step_until(&mut w.h, "the lab is read", in_lab);
}

/// The fixture in the new face with a second clone pinned, then the lab over it.
fn lab_with_a_project() -> (tempfile::TempDir, Win, PathBuf) {
    let mut w = open(LAB);
    let (tmp, other) = clone_bundle_as("half-life-3", "second-project");
    add(&mut w.h, &other, false);
    open_lab(&mut w);
    (tmp, w, other)
}

#[test]
fn projects_are_added_listed_kept_and_opened_by_keys() {
    let tmp = tempfile::tempdir().unwrap();
    let state = tmp.path().join("state.json");
    let root = tmp.path().join("projects");
    for name in ["alpha", "beta"] {
        std::fs::create_dir_all(root.join(name).join(".git")).unwrap();
    }
    std::fs::create_dir_all(root.join("notes")).unwrap();
    let (_t, hl3) = clone_bundle("half-life-3");
    let gone = tmp.path().join("gone");
    std::fs::create_dir_all(&gone).unwrap();

    let mut h = start(Some(state.clone()), WIDE);
    assert!(says(&h, "No projects yet"));
    add(&mut h, &root, true);
    add(&mut h, &hl3, false);
    add(&mut h, &gone, false);
    add(&mut h, &hl3, false);
    assert!(says(&h, "already"), "the refusal is on the card");
    std::fs::remove_dir_all(&gone).unwrap();
    h.state_mut().save_now();

    let mut h = start(Some(state), WIDE);
    assert_eq!(names(&h), ["half-life-3", "gone", "alpha", "beta"]);
    for name in ["half-life-3", "gone", "alpha", "beta"] {
        assert!(has(&h, name), "{name}");
    }
    assert!(has(&h, "pinned \u{b7} missing"));
    assert!(!has(&h, "notes"), "a folder without .git is not listed");
    let top = |label: &str| h.get_by_label(label).rect().top();
    assert!(top("half-life-3") < top("gone") && top("gone") < top("alpha"));

    key(&mut h, Key::ArrowDown);
    key(&mut h, Key::Enter);
    assert!(h.state().model.session.is_none());
    assert!(says(&h, "is missing"));

    h.state_mut().model.project_filter = "half".into();
    h.state_mut().model.project_sel = 0;
    settle(&mut h);
    key(&mut h, Key::Enter);
    assert!(
        h.state().model.session.is_some(),
        "{}",
        h.state().model.status
    );
    assert!(has(&h, "11 shown of 11"));

    chord(&mut h, Modifiers::COMMAND, Key::O);
    assert!(h.state().model.open_dialog);
    assert!(card_shown(&h) && has(&h, "Projects"));
    key(&mut h, Key::Escape);
    assert!(!h.state().model.open_dialog);
    assert!(!card_shown(&h));
}

#[test]
fn a_projects_folder_is_added_and_removed_by_its_buttons_and_stays_on_disk() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("projects");
    std::fs::create_dir_all(root.join("alpha").join(".git")).unwrap();
    let mut h = start(None, WIDE);
    h.state_mut().model.open_text = root.display().to_string();
    press(&mut h, "Add folder");
    assert!(has(&h, "Projects folders"));
    assert!(has(&h, "projects"), "the row says which folder it is in");
    assert!(has(&h, "alpha"));
    press(&mut h, "Remove");
    assert!(names(&h).is_empty());
    assert!(!has(&h, "Projects folders"));
    assert!(says(&h, "removed "));
    assert!(root.join("alpha").join(".git").is_dir());
}

#[test]
fn a_rescan_result_arrives_and_lists_both_repositories() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("projects");
    for name in ["alpha", "beta"] {
        std::fs::create_dir_all(root.join(name).join(".git")).unwrap();
    }
    let mut h = start(None, WIDE);
    assert!(says(&h, "No projects yet"));
    let m = &mut h.state_mut().model;
    m.open_text = root.display().to_string();
    m.add_project(true);
    assert!(m.is_pending(), "the scan is on its way until it is taken");
    settle(&mut h);
    assert!(!h.state().model.is_pending());
    assert_eq!(names(&h), ["alpha", "beta"]);
    assert!(has(&h, "alpha") && has(&h, "beta"));
}

#[test]
fn sh1_1_remove_in_a_row_removes_and_does_not_open() {
    let (_t, mut h, _, _) = two_pinned(WIDE);
    h.query_all_by_label("Remove").next().unwrap().click();
    settle(&mut h);
    assert!(h.state().model.session.is_none(), "the row was not opened");
    assert_eq!(names(&h), ["other"]);
}

#[test]
fn sh1_2_delete_removes_the_selected_pinned_project() {
    let (_t, mut h, _, _) = two_pinned(WIDE);
    key(&mut h, Key::ArrowDown);
    key(&mut h, Key::Delete);
    assert_eq!(names(&h), ["half-life-3"]);
}

#[test]
fn sh1_3_enter_on_a_focused_button_is_the_buttons() {
    let (_t, mut h, _, other) = two_pinned(WIDE);
    h.state_mut().model.open_text = other.display().to_string();
    h.get_by_label("Open").focus();
    h.run();
    key(&mut h, Key::Enter);
    let m = &h.state().model;
    assert!(m.session.is_none(), "half-life-3 was not opened");
    assert!(m.status.contains("other"), "{}", m.status);
    assert!(
        says(&h, "Error: "),
        "why it cannot be opened is on the card"
    );
}

#[test]
fn sh1_5_shell_keys_wait_while_the_dialog_is_open() {
    let (_t, mut h, _, _) = two_pinned(WIDE);
    key(&mut h, Key::Enter);
    assert!(h.state().model.session.is_some());
    chord(&mut h, Modifiers::COMMAND, Key::O);
    chord(&mut h, Modifiers::COMMAND, Key::R);
    assert!(!h.state().model.picker_open);
    assert!(h.state().model.open_dialog);
}

#[test]
fn ctrl_b_and_ctrl_j_hide_and_restore_the_side_places() {
    let (_t, mut h, _, _) = two_pinned(WIDE);
    key(&mut h, Key::Enter);
    let places =
        |h: &Window| ["Records", "Queue"].map(|title| has(h, &format!("Hide panel · {title}")));
    assert_eq!(places(&h), [true, true]);
    chord(&mut h, Modifiers::COMMAND, Key::B);
    assert_eq!(places(&h), [false, true]);
    chord(&mut h, Modifiers::COMMAND, Key::J);
    assert_eq!(places(&h), [false, false]);
    chord(&mut h, Modifiers::COMMAND, Key::J);
    chord(&mut h, Modifiers::COMMAND, Key::B);
    assert_eq!(places(&h), [true, true]);
}

#[test]
fn the_records_tree_lists_the_project_and_a_click_selects() {
    let (_t, mut h, _, _) = two_pinned(vec2(1280.0, 1600.0));
    key(&mut h, Key::Enter);
    settle(&mut h);
    assert!(has(&h, "claims (33)"));
    // The queue repeats ids further right; the tree's row is the leftmost.
    h.query_all_by_label("D-0001")
        .min_by(|a, b| a.rect().left().total_cmp(&b.rect().left()))
        .unwrap()
        .click();
    settle(&mut h);
    assert_eq!(h.state().model.ui.selected.as_deref(), Some("D-0001"));
}

#[test]
fn the_open_project_is_marked() {
    let (_t, mut h, hl3, _) = two_pinned(WIDE);
    assert_eq!(h.state().model.project_is_open, [false, false]);
    key(&mut h, Key::Enter);
    assert!(open_repo_is(&h, &hl3), "half-life-3 is the first row");
    assert_eq!(h.state().model.project_is_open, [true, false]);
}

#[test]
fn sh2_1_a_hidden_place_survives_a_restart() {
    let mut w = open(WIDE);
    w.ctrl(Key::B);
    w.h.run();
    assert!(!shows(&w, "Records"));
    restart(&mut w, WIDE, true);
    assert!(!shows(&w, "Records"));
    w.ctrl(Key::B);
    w.h.run();
    assert!(shows(&w, "Records"));
}

#[test]
fn sh2_2_ctrl_b_brings_back_a_closed_records_panel() {
    let mut w = open(WIDE);
    click(&mut w, "Hide panel · Records");
    assert!(!shows(&w, "Records"));
    w.ctrl(Key::B);
    w.h.run();
    assert!(shows(&w, "Records"));
}

#[test]
fn sh2_3_ctrl_b_on_the_start_screen_is_not_held() {
    let (_t, mut h, _, _) = two_pinned(WIDE);
    chord(&mut h, Modifiers::COMMAND, Key::B);
    key(&mut h, Key::Enter);
    assert!(h.state().model.session.is_some());
    assert!(has(&h, "Hide panel · Records"));
}

#[test]
fn a_row_says_what_is_wrong_and_a_click_on_a_good_one_opens_it() {
    let tmp = tempfile::tempdir().unwrap();
    let plain = tmp.path().join("plain");
    std::fs::create_dir_all(&plain).unwrap();
    let (_t, hl3) = clone_bundle("half-life-3");
    let mut h = start(None, WIDE);
    add(&mut h, &plain, false);
    add(&mut h, &hl3, false);
    assert!(has(&h, "pinned \u{b7} not a repository"));
    assert!(has(&h, "pinned"));
    press(&mut h, "plain");
    assert!(h.state().model.session.is_none());
    assert!(says(&h, "is not a git repository"));
    press(&mut h, "half-life-3");
    assert!(open_repo_is(&h, &hl3));
}

#[test]
fn the_filter_narrows_the_rows_and_says_when_none_match() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("projects");
    for name in ["alpha", "beta"] {
        std::fs::create_dir_all(root.join(name).join(".git")).unwrap();
    }
    let mut h = start(None, WIDE);
    add(&mut h, &root, true);
    type_into(&mut h, "Filter projects", "alp");
    assert!(has(&h, "alpha") && !has(&h, "beta"));
    type_into(&mut h, "Filter projects", "zzz");
    assert!(has(&h, "No project matches the filter."));
}

#[test]
fn a_typed_path_opens_with_enter_and_a_recent_one_with_a_click() {
    let (_a, first) = clone_bundle("half-life-3");
    let (_b, second) = clone_bundle_as("half-life-3", "second-project");
    let mut h = start(None, WIDE);
    type_into(&mut h, "Path to a folder", &first.display().to_string());
    key(&mut h, Key::Enter);
    assert!(open_repo_is(&h, &first));
    chord(&mut h, Modifiers::COMMAND, Key::O);
    h.state_mut().model.open_text = second.display().to_string();
    press(&mut h, "Open");
    assert!(open_repo_is(&h, &second));
    assert!(!h.state().model.open_dialog);
    chord(&mut h, Modifiers::COMMAND, Key::O);
    assert!(has(&h, "Recent"));
    h.get_by_role_and_label(egui::accesskit::Role::Link, &first.display().to_string())
        .click();
    settle(&mut h);
    assert!(open_repo_is(&h, &first));
}

#[test]
fn add_project_in_the_tree_opens_the_dialog_and_escape_gives_the_keys_back() {
    let mut w = open(WIDE);
    // The head of the records tree is the leftmost thing with the repository's name.
    w.h.query_all_by_label("half-life-3")
        .min_by(|a, b| a.rect().left().total_cmp(&b.rect().left()))
        .unwrap()
        .click();
    w.settle();
    w.h.run();
    click(&mut w, "Add project");
    assert!(card_shown(&w.h));
    w.key(Key::Escape);
    w.h.run();
    assert!(!card_shown(&w.h));
    w.ctrl(Key::B);
    w.h.run();
    assert!(!shows(&w, "Records"), "the shell has its keys again");
}

#[test]
fn a_click_outside_closes_the_dialog() {
    let mut w = open(WIDE);
    w.ctrl(Key::O);
    w.h.run();
    let outside = egui::pos2(20.0, 700.0);
    w.h.event(egui::Event::PointerMoved(outside));
    w.h.run();
    for pressed in [true, false] {
        w.h.event(egui::Event::PointerButton {
            pos: outside,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        });
    }
    w.settle();
    w.h.run();
    assert!(!w.h.state().model.open_dialog);
    assert!(!card_shown(&w.h));
}

#[test]
fn the_close_button_closes_the_dialog_over_a_repository() {
    let mut w = open(WIDE);
    w.ctrl(Key::O);
    w.h.run();
    click(&mut w, "Close (Esc)");
    assert!(!w.h.state().model.open_dialog);
    assert!(!card_shown(&w.h));
    w.ctrl(Key::B);
    w.h.run();
    assert!(!shows(&w, "Records"), "the shell has its keys again");
}

#[test]
fn the_start_screen_has_no_close_button_and_speaks_of_arrows_only_over_rows() {
    let tmp = tempfile::tempdir().unwrap();
    let plain = tmp.path().join("plain");
    std::fs::create_dir_all(&plain).unwrap();
    let mut h = start(None, WIDE);
    assert!(card_shown(&h));
    assert!(!has(&h, "Close (Esc)"), "there is nothing to go back to");
    assert!(says(&h, "Enter a path to a folder"));
    assert!(!says(&h, "to choose a project"));
    add(&mut h, &plain, false);
    assert!(says(&h, "to choose a project"));
    type_into(&mut h, "Filter projects", "zzz");
    assert!(!says(&h, "to choose a project"), "no row is listed");
}

#[test]
fn the_help_takes_the_place_of_the_dialog_while_it_is_open() {
    let mut w = open(WIDE);
    w.ctrl(Key::O);
    w.h.run();
    assert!(card_shown(&w.h));
    w.key(Key::F1);
    w.h.run();
    assert!(w.h.state().model.help_open && !card_shown(&w.h));
    w.key(Key::F1);
    w.h.run();
    assert!(card_shown(&w.h));
}

#[test]
fn research_solution_on_the_start_screen_goes_to_the_research_window() {
    let mut h = start(None, LAB);
    h.get_by_label("Research solution\u{2026}").click();
    step_until(&mut h, "the research window", |h| has(h, "Open solution"));
    assert!(!card_shown(&h));
}

#[test]
fn a_lab_path_typed_in_the_dialog_shows_the_lab_without_the_dialog() {
    let mut w = open(LAB);
    w.ctrl(Key::O);
    w.h.run();
    let lab = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../docs/examples/solution/research.solution.json");
    // Over a repository the field starts with its path, as in the old dialog: select it all first.
    press(&mut w.h, "Path to a folder");
    chord(&mut w.h, Modifiers::COMMAND, Key::A);
    w.h.event(egui::Event::Text(lab.display().to_string()));
    settle(&mut w.h);
    assert_eq!(w.h.state().model.open_text, lab.display().to_string());
    // Only the rail of the repository face has this; both faces have a "Records panel".
    assert!(has(&w.h, "Projects (Ctrl+O)"));
    w.h.key_press(Key::Enter);
    // The lab is read on its own thread; a few frames are enough for the faces to change.
    for _ in 0..20 {
        w.h.step();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(
        !has(&w.h, "Projects (Ctrl+O)"),
        "the repository face is gone"
    );
    assert!(has(&w.h, "More"));
    assert!(!w.h.state().model.open_dialog);
    assert!(!card_shown(&w.h));
}

#[test]
fn ctrl_o_over_a_lab_opens_the_dialog_and_the_lab_gets_no_keys_behind_it() {
    let (_t, mut w, _) = lab_with_a_project();
    w.h.get_by_label("Tab · Start");
    chord(&mut w.h, Modifiers::COMMAND, Key::O);
    assert!(card_shown(&w.h) && has(&w.h, "second-project"));
    assert!(in_lab(&w.h), "the lab stays behind");
    assert!(!says(&w.h, "F1 shows all shortcuts"));
    chord(&mut w.h, Modifiers::COMMAND, Key::W);
    assert!(has(&w.h, "Tab · Start"), "the lab did not close its tab");
    key(&mut w.h, Key::Escape);
    assert!(!card_shown(&w.h));
    chord(&mut w.h, Modifiers::COMMAND, Key::W);
    assert!(!has(&w.h, "Tab · Start"), "and it has its keys again");
}

#[test]
fn enter_in_the_dialog_over_a_lab_opens_the_project() {
    let (_t, mut w, other) = lab_with_a_project();
    chord(&mut w.h, Modifiers::COMMAND, Key::O);
    key(&mut w.h, Key::Enter);
    assert!(!in_lab(&w.h));
    assert!(open_repo_is(&w.h, &other));
    assert!(!card_shown(&w.h));
    assert!(shows(&w, "Records"));
}

#[test]
fn altgr_o_over_a_lab_opens_nothing() {
    let (_t, mut w, _) = lab_with_a_project();
    chord(&mut w.h, Modifiers::COMMAND | Modifiers::ALT, Key::O);
    assert!(!w.h.state().model.open_dialog);
    assert!(!card_shown(&w.h));
}

#[test]
fn more_projects_opens_the_dialog_over_the_lab() {
    let (_t, mut w, _) = lab_with_a_project();
    menu_line::reveal(&mut w.h, "Projects");
    // Details of the lab has a row of the same name; the menu line is the button.
    w.h.get_by_role_and_label(egui::accesskit::Role::Button, "Projects")
        .click();
    settle(&mut w.h);
    assert!(card_shown(&w.h));
    assert!(in_lab(&w.h));
    press(&mut w.h, "Close (Esc)");
    assert!(!card_shown(&w.h) && in_lab(&w.h));
}

#[test]
fn with_the_switch_off_the_old_dialog_and_the_lab_are_as_before() {
    let mut w = window();
    w.ctrl(Key::O);
    w.h.run();
    assert!(card_shown(&w.h));
    assert!(
        !has(&w.h, "Filter projects"),
        "the old card, not the new one"
    );
    w.key(Key::Escape);
    w.h.run();
    assert!(!card_shown(&w.h));

    open_lab(&mut w);
    chord(&mut w.h, Modifiers::COMMAND, Key::O);
    assert!(!w.h.state().model.open_dialog);
    assert!(!card_shown(&w.h));
    menu_line::reveal(&mut w.h, "Projects");
    w.h.get_by_role_and_label(egui::accesskit::Role::Button, "Projects")
        .click();
    settle(&mut w.h);
    assert!(!in_lab(&w.h));
    assert!(has(&w.h, "Explorer (Ctrl+B)"), "back at the repository");
    assert!(!card_shown(&w.h), "with no dialog");
}

#[test]
fn the_dialog_speaks_polish() {
    let mut w = open(WIDE);
    let tmp = tempfile::tempdir().unwrap();
    let plain = tmp.path().join("plain");
    std::fs::create_dir_all(&plain).unwrap();
    add(&mut w.h, &plain, false);
    restart_in_polish(&mut w, WIDE);
    w.ctrl(Key::O);
    w.h.run();
    for words in [
        "Dodaj folder",
        "Otwórz",
        "Usuń",
        "Rozwiązanie badawcze\u{2026}",
        "przypięty \u{b7} to nie repozytorium",
        "Zamknij (Esc)",
    ] {
        assert!(has(&w.h, words), "{words}");
    }
    for words in ["Add folder", "Open", "Remove"] {
        assert!(!has(&w.h, words), "{words}");
    }
}
