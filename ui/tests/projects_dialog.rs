//! The start dialog over the user's project list (docs/SHELL.md, slice 1).
mod support;
use eframe::egui::{self, Key};
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
#[allow(unused_imports)]
use pulse_ui::DockExt;
use pulse_ui::PulseApp;
use support::{clone_bundle, clone_into};

fn window(state: Option<std::path::PathBuf>) -> Harness<'static, PulseApp> {
    let app = PulseApp::with_state(None, state);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .with_max_steps(20)
        .with_accessibility_check(false)
        .build_ui_state(|ui, app: &mut PulseApp| app.draw(ui), app);
    settle(&mut h);
    h
}

fn settle(h: &mut Harness<'static, PulseApp>) {
    for _ in 0..400 {
        h.run();
        if !h.state().model.is_pending() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    h.run();
}

fn has(h: &Harness<'static, PulseApp>, l: &str) -> bool {
    h.query_all_by_label_contains(l).next().is_some()
}

/// A projects folder with two repositories, plus one pinned from elsewhere and one that is gone:
/// the dialog lists them, survives a restart, refuses the missing one and opens a real one by keys.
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

    let mut h = window(Some(state.clone()));
    assert!(has(&h, "No projects yet"));
    let m = &mut h.state_mut().model;
    m.open_text = root.display().to_string();
    m.add_project(true);
    m.open_text = hl3.display().to_string();
    m.add_project(false);
    m.open_text = gone.display().to_string();
    m.add_project(false);
    m.open_text = hl3.display().to_string();
    m.add_project(false);
    assert!(
        m.project_note
            .as_ref()
            .is_some_and(|(t, e)| *e && t.contains("already")),
        "{:?}",
        m.project_note
    );
    std::fs::remove_dir_all(&gone).unwrap();
    h.state_mut().save_now();

    // A restart keeps the list; the scan sees that `gone` went away.
    let mut h = window(Some(state.clone()));
    let names: Vec<String> = h
        .state()
        .model
        .visible_projects()
        .iter()
        .map(|e| e.name.clone())
        .collect();
    assert_eq!(names, ["half-life-3", "gone", "alpha", "beta"]);
    assert!(has(&h, "missing"));
    assert!(!has(&h, "notes"), "a folder without .git is not listed");

    // Down to `gone`, Enter: refused with the reason, nothing opens.
    h.key_press(Key::ArrowDown);
    h.key_press(Key::Enter);
    h.run();
    assert!(h.state().model.session.is_none());
    assert!(has(&h, "is missing"));

    // The filter narrows to half-life-3; Enter opens it.
    h.state_mut().model.project_filter = "half".into();
    h.state_mut().model.project_sel = 0;
    h.run();
    h.key_press(Key::Enter);
    settle(&mut h);
    assert!(
        h.state().model.session.is_some(),
        "{}",
        h.state().model.status
    );
    assert!(has(&h, "11 shown of 11"));

    // Ctrl+O brings the dialog back over the open repository; Esc closes it.
    h.key_press_modifiers(egui::Modifiers::COMMAND, Key::O);
    h.run();
    assert!(h.state().model.open_dialog);
    assert!(has(&h, "Projects"));
    h.key_press(Key::Escape);
    h.run();
    assert!(!h.state().model.open_dialog);
}

/// Removing a projects folder takes its repositories off the list; the folders stay on disk.
#[test]
fn removing_a_projects_folder_never_touches_the_disk() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("projects");
    std::fs::create_dir_all(root.join("alpha").join(".git")).unwrap();
    let mut h = window(None);
    let m = &mut h.state_mut().model;
    m.open_text = root.display().to_string();
    m.add_project(true);
    settle(&mut h);
    assert_eq!(h.state().model.visible_projects().len(), 1);
    h.state_mut().model.remove_project(&root);
    settle(&mut h);
    assert!(h.state().model.visible_projects().is_empty());
    assert!(root.join("alpha").join(".git").is_dir());
}

/// The scan runs on its own thread: until its answer is taken the dialog keeps the last list, and
/// once it has landed a folder added as a projects folder lists both of its repositories.
#[test]
fn a_rescan_result_arrives_and_lists_both_repositories() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("projects");
    for name in ["alpha", "beta"] {
        std::fs::create_dir_all(root.join(name).join(".git")).unwrap();
    }
    let mut h = window(None);
    assert!(has(&h, "No projects yet"));
    let m = &mut h.state_mut().model;
    m.open_text = root.display().to_string();
    m.add_project(true);
    assert!(m.is_pending(), "the scan is on its way until it is taken");
    settle(&mut h);
    assert!(!h.state().model.is_pending());
    let names: Vec<String> = h
        .state()
        .model
        .visible_projects()
        .iter()
        .map(|e| e.name.clone())
        .collect();
    assert_eq!(names, ["alpha", "beta"]);
    assert!(has(&h, "alpha") && has(&h, "beta"));
}

fn with_two_pinned() -> (
    tempfile::TempDir,
    Harness<'static, PulseApp>,
    std::path::PathBuf,
) {
    let tmp = tempfile::tempdir().unwrap();
    // The clone lives in the folder the caller holds, so it goes with it (it was leaked before).
    let hl3 = tmp.path().join("half-life-3");
    clone_into("half-life-3", &hl3);
    let other = tmp.path().join("other");
    std::fs::create_dir_all(other.join(".git")).unwrap();
    let mut h = window(None);
    let m = &mut h.state_mut().model;
    for p in [&hl3, &other] {
        m.open_text = p.display().to_string();
        m.add_project(false);
    }
    m.project_note = None;
    settle(&mut h);
    (tmp, h, hl3)
}

/// REVIEW-SHELL1 SH1-1: the Remove button of a row removes it and does not open it.
#[test]
fn sh1_1_remove_in_a_row_removes_and_does_not_open() {
    let (_t, mut h, _) = with_two_pinned();
    h.query_all_by_label("Remove").next().unwrap().click();
    h.run();
    settle(&mut h);
    assert!(h.state().model.session.is_none(), "the row was not opened");
    assert_eq!(h.state().model.visible_projects().len(), 1);
}

/// SH1-2: Delete removes the selected pinned project.
#[test]
fn sh1_2_delete_removes_the_selected_pinned_project() {
    let (_t, mut h, _) = with_two_pinned();
    h.key_press(Key::ArrowDown);
    h.key_press(Key::Delete);
    h.run();
    settle(&mut h);
    let names: Vec<String> = h
        .state()
        .model
        .visible_projects()
        .iter()
        .map(|e| e.name.clone())
        .collect();
    assert_eq!(names, ["half-life-3"]);
}

/// SH1-3: Enter on the focused Open button opens the typed path, not the highlighted row.
#[test]
fn sh1_3_enter_on_a_focused_button_is_the_buttons() {
    let (t, mut h, _) = with_two_pinned();
    // The highlighted row is half-life-3; the typed path is `other` (not a real history, so
    // opening it fails with git's reason, which shows it was the typed path that was tried).
    let typed = t.path().join("other").display().to_string();
    h.state_mut().model.open_text = typed.clone();
    h.get_by_label("Open").focus();
    h.run();
    h.key_press(Key::Enter);
    settle(&mut h);
    let m = &h.state().model;
    assert!(m.session.is_none(), "half-life-3 was not opened");
    assert!(m.status.contains("other"), "{}", m.status);
}

/// SH1-5: while the dialog is over an open repository, Ctrl+R does not open the revision picker
/// behind it.
#[test]
fn sh1_5_shell_keys_wait_while_the_dialog_is_open() {
    let (_t, mut h, _) = with_two_pinned();
    h.key_press(Key::Enter);
    settle(&mut h);
    assert!(h.state().model.session.is_some());
    h.key_press_modifiers(egui::Modifiers::COMMAND, Key::O);
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, Key::R);
    h.run();
    assert!(!h.state().model.picker_open);
    assert!(h.state().model.open_dialog);
}

/// docs/SHELL.md S2: Ctrl+B and Ctrl+J hide the left and bottom regions and put them back; on the
/// default layout two presses give back the same layout.
#[test]
fn ctrl_b_and_ctrl_j_hide_and_restore_the_side_regions() {
    let (_t, mut h, _) = with_two_pinned();
    h.key_press(Key::Enter);
    settle(&mut h);
    assert!(h.state().model.session.is_some());
    let before = serde_json::to_value(&h.state().dock).unwrap();
    h.key_press_modifiers(egui::Modifiers::COMMAND, Key::B);
    h.run();
    assert!(h.state().dock.find_kind(pulse_ui::Tab::Explorer).is_none());
    h.key_press_modifiers(egui::Modifiers::COMMAND, Key::J);
    h.run();
    assert!(h.state().dock.find_kind(pulse_ui::Tab::History).is_none());
    assert!(h.state().dock.find_kind(pulse_ui::Tab::Queue).is_some());
    h.key_press_modifiers(egui::Modifiers::COMMAND, Key::J);
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, Key::B);
    h.run();
    let after = serde_json::to_value(&h.state().dock).unwrap();
    let tabs = |v: &serde_json::Value| -> Vec<String> {
        let mut out = vec![];
        fn walk(v: &serde_json::Value, out: &mut Vec<String>) {
            match v {
                serde_json::Value::Object(o) => {
                    if let Some(serde_json::Value::Array(t)) = o.get("tabs") {
                        out.push(format!("{t:?}"));
                    }
                    o.values().for_each(|x| walk(x, out));
                }
                serde_json::Value::Array(a) => a.iter().for_each(|x| walk(x, out)),
                _ => {}
            }
        }
        walk(v, &mut out);
        out.sort();
        out
    };
    assert_eq!(tabs(&before), tabs(&after), "the same leaves come back");
}

/// docs/SHELL.md S3: the Explorer lists every record of the open project by kind (98 in
/// half-life-3 at HEAD, counted outside the core in tests/view.rs) and a click selects one.
#[test]
fn the_explorer_lists_the_records_and_a_click_selects() {
    let (_t, mut h, _) = with_two_pinned();
    h.key_press(Key::Enter);
    settle(&mut h);
    settle(&mut h);
    assert!(
        has(&h, "RECORDS \u{b7} 98"),
        "{:?}",
        h.state()
            .model
            .outline
            .as_ref()
            .map(|o| o.1.as_ref().map(|o| o.total))
    );
    assert!(has(&h, "claims (33)"));
    // Rows out of view are not in the accessibility tree: fold the first two groups so the
    // decisions are in view, then click one (decisions are not in the Queue).
    for g in ["questions (10)", "tasks (8)"] {
        h.get_by_label(g).click();
        for _ in 0..30 {
            h.run();
        }
    }
    h.get_by_label("D-0001").click();
    h.run();
    settle(&mut h);
    assert_eq!(h.state().model.ui.selected.as_deref(), Some("D-0001"));
}

/// The Explorer marks the open project; the mark is worked out when the repository or the list
/// changes, not per frame.
#[test]
fn the_open_project_is_marked() {
    let (_t, mut h, hl3) = with_two_pinned();
    assert_eq!(h.state().model.project_is_open, [false, false]);
    h.key_press(Key::Enter);
    settle(&mut h);
    // Compared by identity: a temporary folder may be an 8.3 short name on CI.
    let canon = |p: &std::path::Path| std::fs::canonicalize(p).unwrap();
    assert_eq!(
        canon(h.state().model.repo.as_deref().unwrap()),
        canon(&hl3),
        "half-life-3 is the first row"
    );
    assert_eq!(h.state().model.project_is_open, [true, false]);
}

/// REVIEW-SHELL2 SH2-1: a region hidden when the state is saved comes back after a restart.
#[test]
fn sh2_1_a_hidden_region_survives_a_restart() {
    let (tmp, repo) = clone_bundle("half-life-3");
    let state = tmp.path().join("state.json");
    let mut app = PulseApp::with_state(Some(&repo), Some(state.clone()));
    app.toggle(pulse_ui::Region::Left);
    assert!(app.dock.find_kind(pulse_ui::Tab::Explorer).is_none());
    app.save_now();
    let app2 = PulseApp::with_state(Some(&repo), Some(state));
    assert!(app2.dock.find_kind(pulse_ui::Tab::Explorer).is_some());
}

/// SH2-2: a closed Explorer (or a layout from before S2) comes back with Ctrl+B.
#[test]
fn sh2_2_ctrl_b_brings_back_a_closed_explorer() {
    let (_t, repo) = clone_bundle("half-life-3");
    let mut app = PulseApp::new(Some(&repo));
    let p = app.dock.find_kind(pulse_ui::Tab::Explorer).unwrap();
    app.dock.remove_tab(p);
    app.toggle(pulse_ui::Region::Left);
    assert!(app.dock.find_kind(pulse_ui::Tab::Explorer).is_some());
}

/// SH2-3: Ctrl+B on the start card does nothing, also after a project opens.
#[test]
fn sh2_3_ctrl_b_on_the_start_card_is_not_held() {
    let (_t, mut h, _) = with_two_pinned();
    h.key_press_modifiers(egui::Modifiers::COMMAND, Key::B);
    h.run();
    h.key_press(Key::Enter);
    settle(&mut h);
    assert!(h.state().model.session.is_some());
    assert!(h.state().dock.find_kind(pulse_ui::Tab::Explorer).is_some());
}
