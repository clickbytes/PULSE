//! The start dialog over the user's project list (docs/SHELL.md, slice 1).
mod support;
use eframe::egui::{self, Key};
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use pulse_ui::PulseApp;
use support::clone_bundle;

fn window(state: Option<std::path::PathBuf>) -> Harness<'static, PulseApp> {
    let app = PulseApp::with_state(None, state);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .with_max_steps(20)
        .with_accessibility_check(false)
        .build_ui_state(|ui, app: &mut PulseApp| app.draw(ui), app);
    h.run();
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
    assert_eq!(m.visible_projects().len(), 1);
    m.remove_project(&root);
    assert!(m.visible_projects().is_empty());
    assert!(root.join("alpha").join(".git").is_dir());
}
