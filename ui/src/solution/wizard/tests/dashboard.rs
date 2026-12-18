//! A15 dashboard authoring and recovery through two egui viewport scales.
use super::*;
use std::{fs, path::Path, process::Command};

const RESTART: &str = "PULSE_DASHBOARD_RESTART_FIXTURE";
const RESTORE: &str = "Unhide these widgets on this device";
const CHILD: &str = "solution::wizard::tests::dashboard::reopen_dashboard_in_child";

fn viewport(case: &str) -> (egui::Vec2, f32) {
    match case {
        "narrow" => (egui::vec2(1366.0, 768.0) / 2.0, 2.0),
        "wide" => (egui::vec2(1920.0, 1080.0) / 1.25, 1.25),
        _ => panic!("unknown dashboard viewport {case}"),
    }
}

fn window(case: &str, mut app: PulseApp) -> Window {
    app.model.solution.active = true;
    let (size, scale) = viewport(case);
    let h = Harness::builder()
        .with_size(size)
        .with_pixels_per_point(scale)
        .with_max_steps(80)
        .with_accessibility_check(true)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    assert_eq!(h.output().pixels_per_point, scale);
    h
}

fn keyboard(h: &mut Window, size: egui::Vec2, label: &str) {
    h.get_by_label(label).focus();
    h.run();
    focused_in_view(h, size, label);
    h.key_press(egui::Key::Enter);
    settle(h);
}

fn focused_in_view(h: &Window, size: egui::Vec2, label: &str) {
    let node = h.get_by_label(label);
    assert!(node.is_focused(), "{label} could not gain focus");
    assert!(
        egui::Rect::from_min_size(egui::Pos2::ZERO, size)
            .expand(1.0)
            .contains_rect(node.rect()),
        "{label} clipped at {size:?}: {:?}",
        node.rect(),
    );
}

#[test]
fn keyboard_dashboard_authoring_and_fresh_process_recovery_at_requested_scales() {
    for case in ["narrow", "wide"] {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let manifest = root.join("dashboard.solution.json");
        let source = root.join("main");
        fs::create_dir(&source).unwrap();
        let (size, _) = viewport(case);
        let mut h = window(case, PulseApp::new(None));
        h.state_mut().model.solution.prefs.hidden =
            vec![Widget::Queue, Widget::Overview, Widget::Timeline];
        for action in [
            "Single research",
            "Edit dashboard",
            "Hide · Tasks",
            "Discard change",
            "Edit dashboard",
        ] {
            keyboard(&mut h, size, action);
        }
        h.get_by_label("Default dashboard");
        for widget in [
            "Measurements",
            "Inputs and dependencies",
            "Iterations and decisions",
            "Changes since previous load",
        ] {
            keyboard(&mut h, size, &format!("Hide · {widget}"));
        }
        for action in [
            "Move up · Tasks",
            "Apply change",
            "Review structure",
            "Portable dashboard · 2",
        ] {
            keyboard(&mut h, size, action);
        }
        h.get_by_label("1 · Tasks");
        h.get_by_label("2 · Research overview");
        fill(&mut h, "Local path · main", source.to_str().unwrap());
        fill(&mut h, "New file path", manifest.to_str().unwrap());
        keyboard(&mut h, size, "Create file");
        keyboard(&mut h, size, "Open created solution");
        h.get_by_label(RESTORE);
        let raw = fs::read(&manifest).unwrap();
        assert_eq!(
            Manifest::parse(std::str::from_utf8(&raw).unwrap())
                .unwrap()
                .widgets,
            [Widget::Queue, Widget::Overview],
        );
        fs::write(root.join("viewport"), case).unwrap();
        fs::write(
            root.join("prefs.json"),
            serde_json::to_vec(&h.state().model.solution.prefs).unwrap(),
        )
        .unwrap();
        drop(h);

        let child = Command::new(std::env::current_exe().unwrap())
            .args(["--ignored", "--exact", CHILD, "--nocapture"])
            .env(RESTART, root)
            .output()
            .unwrap();
        let output = String::from_utf8_lossy(&child.stdout);
        assert!(
            child.status.success() && output.contains("reopened dashboard and recovered widgets"),
            "{case}: {output}\n{}",
            String::from_utf8_lossy(&child.stderr),
        );
        println!("{case}: {output}");
        assert_eq!(fs::read(&manifest).unwrap(), raw);
    }
}

#[test]
#[ignore = "child of keyboard_dashboard_authoring_and_fresh_process_recovery_at_requested_scales"]
fn reopen_dashboard_in_child() {
    let Some(root) = std::env::var_os(RESTART) else {
        return;
    };
    let root = Path::new(&root);
    let case = fs::read_to_string(root.join("viewport")).unwrap();
    let (size, _) = viewport(&case);
    let prefs = serde_json::from_slice(&fs::read(root.join("prefs.json")).unwrap()).unwrap();
    let mut app = PulseApp::new(None);
    app.model.solution.restore(&prefs);
    let locator = app.model.solution.prefs.recent[0].clone();
    assert!(app.model.solution.workspace.is_none());
    let mut h = window(&case, app);
    keyboard(&mut h, size, &locator);
    let opened = h
        .state()
        .model
        .solution
        .opened_from
        .manifest_path()
        .unwrap();
    assert_eq!(
        opened.canonicalize().unwrap(),
        root.join("dashboard.solution.json").canonicalize().unwrap(),
    );
    h.get_by_label("Visibility is shared across solutions on this device.");
    keyboard(&mut h, size, RESTORE);
    assert!(h.query_by_label(RESTORE).is_none());
    assert!(
        h.get_by_label("Tasks").rect().max.y < h.get_by_label("Research overview").rect().min.y
    );
    assert_eq!(h.state().model.solution.prefs.hidden, [Widget::Timeline]);
    focused_in_view(&h, size, "Tasks");
    h.key_press(egui::Key::Tab);
    settle(&mut h);
    focused_in_view(&h, size, "Research overview");
    println!("reopened dashboard and recovered widgets; Tasks received focus and Tab reached Research overview");
}
