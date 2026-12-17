//! Polish round 2: the start screen, the help overlay, the queue without a KIND column, W8-W10.
mod support;
use eframe::egui::{self, Key};
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use pulse_ui::PulseApp;
use support::{clone_bundle, scratch_repo, window};

fn empty_window(state: Option<std::path::PathBuf>) -> Harness<'static, PulseApp> {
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

fn type_enter(h: &mut Harness<'static, PulseApp>, text: &str) {
    h.event(egui::Event::Text(text.into()));
    h.run();
    h.key_press(Key::Enter);
    settle(h);
}

fn has(h: &Harness<'static, PulseApp>, l: &str) -> bool {
    h.query_all_by_label_contains(l).next().is_some()
}

#[test]
fn the_start_screen_opens_a_path_and_keeps_the_last_five() {
    let tmp = tempfile::tempdir().unwrap();
    let state = tmp.path().join("state.json");
    let mut h = empty_window(Some(state.clone()));
    assert!(has(&h, "Open a research repository"));
    assert!(has(&h, "J/K"));
    assert!(has(&h, "Ctrl+K"));
    assert!(has(&h, "Ctrl+R"));
    assert!(has(&h, "F5"));
    type_enter(&mut h, "/no/such/place");
    assert!(
        has(&h, "Error: not a git repository: /no/such/place"),
        "{}",
        h.state().model.status
    );
    // A real repository: the field still has focus and the old text is replaced.
    let (_t, repo) = clone_bundle("half-life-3");
    h.key_press_modifiers(egui::Modifiers::COMMAND, Key::A);
    type_enter(&mut h, &repo.display().to_string());
    assert!(has(&h, "11 shown of 11"));
    assert_eq!(h.state().model.recent, vec![repo.clone()]);
    h.state_mut().save_now();
    // Reopened with no path given: the saved repository opens, and the list comes back.
    let mut app = PulseApp::with_state(None, Some(state.clone()));
    assert_eq!(app.model.recent, vec![repo.clone()]);
    // Six repositories keep five. Their folders are kept until both windows are gone: a folder a
    // window still reads cannot be removed on Windows, and `TempDir` would leave it behind.
    let mut scratch = Vec::new();
    for i in 0..6 {
        let (t, r) = scratch_repo(&[("a.txt", &i.to_string())]);
        app.model.open_repo(&r.display().to_string());
        scratch.push(t);
    }
    assert_eq!(app.model.recent.len(), 5);
    // One repository per window: the last one replaced the earlier ones.
    assert_eq!(app.model.repo, Some(app.model.recent[0].clone()));
    assert!(app.model.ui.selected.is_none());
    drop(app);
    drop(h);
}

/// Ctrl+W on the start screen has no tab to close; a held request would close tabs after the next
/// open, one per press, since requests are a queue (the same rule as Ctrl+B and Ctrl+J, SH2-3).
#[test]
fn ctrl_w_on_the_start_screen_queues_nothing() {
    let mut h = empty_window(None);
    assert!(h.state().model.session.is_none());
    for _ in 0..3 {
        h.key_press_modifiers(egui::Modifiers::COMMAND, Key::W);
        h.run();
    }
    assert_eq!(h.state().model.queued_requests(), 0);
}

#[test]
fn an_empty_repository_says_it_has_no_commits() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("empty");
    std::fs::create_dir_all(&dir).unwrap();
    let out = std::process::Command::new("git")
        .args(["init", "--quiet", "-b", "main"])
        .arg(&dir)
        .output()
        .unwrap();
    assert!(out.status.success());
    let mut h = empty_window(None);
    type_enter(&mut h, &dir.display().to_string());
    assert!(
        has(&h, "This repository has no commits yet"),
        "{}",
        h.state().model.status
    );
}

/// Found by the Linux window run of iteration 3: after a failed open, every later command said
/// only "no repository is open", hiding why the open failed. The reason now stays.
#[test]
fn a_command_after_a_failed_open_repeats_why_it_failed() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("empty");
    std::fs::create_dir_all(&dir).unwrap();
    let out = std::process::Command::new("git")
        .args(["init", "--quiet", "-b", "main"])
        .arg(&dir)
        .output()
        .unwrap();
    assert!(out.status.success());
    let mut app = pulse_ui::PulseApp::new(Some(&dir));
    let e = app
        .model
        .try_run(pulse::command::Command::SelectNext)
        .unwrap_err();
    assert!(e.contains("no commits yet"), "{e}");
    app.model.open_repo(tmp.path().to_str().unwrap());
    assert!(
        app.model.status.contains("not a git repository"),
        "{}",
        app.model.status
    );
}

#[test]
fn f1_lists_the_catalogue_and_escape_closes_it() {
    let mut w = window();
    w.key(Key::F1);
    for c in pulse::command::CATALOG {
        assert!(w.has(c.key), "{}", c.key);
    }
    assert!(w.has("F1 or ? opens this list, Esc closes it."));
    w.key(Key::Escape);
    assert!(!w.has("F1 or ? opens this list, Esc closes it."));
}

#[test]
fn the_queue_has_no_kind_column() {
    let w = window();
    assert!(!w.has("KIND"));
    assert!(w.has("ID") && w.has("STATUS") && w.has("TITLE"));
}

#[test]
fn enter_on_text_that_is_not_an_identifier_says_so() {
    let mut w = window();
    w.ctrl(Key::K);
    w.type_enter("lost city");
    assert!(w
        .h
        .state()
        .model
        .status
        .contains("not an identifier: lost city"));
    assert!(!w.h.state().model.status_is_error);
}

struct Unserializable;
impl serde::Serialize for Unserializable {
    fn serialize<S: serde::Serializer>(&self, _: S) -> Result<S::Ok, S::Error> {
        Err(serde::ser::Error::custom("no way"))
    }
}

#[test]
fn a_layout_that_cannot_be_serialised_is_reported() {
    let e = pulse_ui::encode_layout(&Unserializable, &[]).unwrap_err();
    assert!(e.contains("no way"));
    assert!(pulse_ui::encode_layout(&"x", &[]).is_ok());
}
