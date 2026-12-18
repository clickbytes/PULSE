//! Iteration 3 regressions found while closing review findings.
mod support;
use eframe::egui;
use support::*;

/// U12 first trimmed the filter text inside the command. The window writes that text back into
/// its filter box after each command, so a space typed between two words vanished and
/// "dead carbon" could not be typed. The text is now stored as typed and trimmed only when the
/// queue filters.
#[test]
fn a_space_typed_in_the_filter_box_stays() {
    let mut w = window();
    w.ctrl(egui::Key::K);
    for piece in ["dead", " ", "c"] {
        w.h.event(egui::Event::Text(piece.to_string()));
        w.settle();
    }
    assert_eq!(w.h.state().model.filter_text, "dead c");
    assert_eq!(w.h.state().model.ui.filter.text, "dead c");
}

/// CL1-9: F5 retries the path of a failed open. An empty repository gets its first commit, and
/// F5 then opens it and the queue appears.
#[test]
fn f5_retries_a_failed_open() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("fresh");
    std::fs::create_dir_all(&dir).unwrap();
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
            .args(["-c", "commit.gpgsign=false", "-C"])
            .arg(&dir)
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}");
    };
    git(&["init", "--quiet", "-b", "main"]);
    let app = pulse_ui::PulseApp::new(Some(&dir));
    let mut h = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .with_accessibility_check(false)
        .build_ui_state(|ui, app: &mut pulse_ui::PulseApp| app.draw(ui), app);
    h.run();
    assert!(h.state().model.session.is_none());
    // Still empty: F5 tries, fails, and says why.
    h.key_press(egui::Key::F5);
    h.run();
    assert!(h.state().model.session.is_none());
    assert!(
        h.state().model.status.contains("no commits yet"),
        "{}",
        h.state().model.status
    );
    std::fs::write(dir.join("a.txt"), "x").unwrap();
    git(&["add", "-A"]);
    git(&["commit", "--quiet", "-m", "first"]);
    h.key_press(egui::Key::F5);
    for _ in 0..200 {
        h.run();
        if h.state().model.session.is_some() && !h.state().model.is_pending() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let m = &h.state().model;
    assert!(m.session.is_some());
    assert!(m.open_error.is_none());
    assert!(matches!(m.queue_view(), Some(Ok(_))), "the queue appears");
}

/// A paragraph that ends in a colon is shown with the list it introduces, under the title (T-0001
/// of the half-life-3 bundle), not alone.
#[test]
fn the_inspector_keeps_a_paragraph_with_its_list() {
    let mut w = window();
    w.select("T-0001");
    w.settle();
    let text = "Two choices, both the author's:";
    use egui_kittest::kittest::Queryable;
    assert!(
        w.h.query_all_by_label_contains(text).next().is_some(),
        "the paragraph is shown"
    );
    assert!(
        w.h.query_all_by_label_contains("1. The first formulation")
            .next()
            .is_some(),
        "the list is shown with it"
    );
}
