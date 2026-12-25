//! A15 headless checks use logical egui viewports at the requested native scales.
use eframe::egui;
use egui_kittest::{kittest::Queryable, Harness};
use pulse::{
    solution::Mapping,
    verification::{Decision, VerificationStore},
};
use pulse_ui::PulseApp;
use std::{
    path::Path,
    time::{Duration, Instant},
};

const PAPER: &str = "C-0013 · Opóźnienia · papers";
const SOURCES: &str = "3 of 3 folders found";

fn keyboard_action(h: &mut Harness<'_, PulseApp>, viewport: egui::Vec2, label: &str) {
    h.query_all_by_label(label)
        .next()
        .unwrap_or_else(|| panic!("missing {label}"))
        .focus();
    h.run();
    let node = h
        .query_all_by_label(label)
        .find(|node| node.is_focused())
        .unwrap_or_else(|| panic!("{label} could not gain focus"));
    assert!(
        in_view(node.rect(), viewport),
        "{label} gained focus outside the viewport: {:?}",
        node.rect()
    );
    h.key_press(egui::Key::Enter);
    h.run_steps(2);
}

/// The longest any one wait may take. The worker's own time varies with the load of the machine
/// (a workspace test run on a slow runner took far longer than a fixed number of frames), so the
/// wait is on the real condition, the label appearing, with this generous bound as the only limit.
const WAIT: Duration = Duration::from_secs(60);

fn wait_for(h: &mut Harness<'_, PulseApp>, label: &str) {
    let started = Instant::now();
    while started.elapsed() < WAIT {
        h.step();
        if h.query_all_by_label(label).next().is_some() {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!(
        "{label:?} was not rendered within {WAIT:?} of waiting for the local worker to complete"
    );
}

fn in_view(rect: egui::Rect, viewport: egui::Vec2) -> bool {
    egui::Rect::from_min_size(egui::Pos2::ZERO, viewport)
        .expand(1.0)
        .contains_rect(rect)
}

fn fixture() -> (
    tempfile::TempDir,
    std::path::PathBuf,
    std::path::PathBuf,
    std::path::PathBuf,
) {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let demo = repo.join("docs/examples/solution");
    let temp = tempfile::tempdir().unwrap();
    let manifest = demo.join("research.solution.json");
    let mapping = temp.path().join("local.json");
    let database = temp.path().join("verification.sqlite");
    let mut map: Mapping =
        serde_json::from_slice(&std::fs::read(demo.join("local.json")).unwrap()).unwrap();
    for entry in map.values_mut() {
        entry.path = repo.join(&entry.path);
    }
    std::fs::write(&mapping, serde_json::to_vec(&map).unwrap()).unwrap();
    (temp, manifest, mapping, database)
}

fn scale_case(physical: egui::Vec2, scale: f32, narrow: bool, expected: Decision) {
    let started = Instant::now();
    let viewport = physical / scale;
    let (_temp, manifest, mapping, database) = fixture();
    let mut app = PulseApp::new(None);
    app.open_solution(&manifest, &mapping);
    let mut h = Harness::builder()
        .with_size(viewport)
        .with_pixels_per_point(scale)
        .with_max_steps(25)
        .with_accessibility_check(true)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    wait_for(&mut h, SOURCES);
    assert_eq!(h.output().pixels_per_point, scale);
    assert_eq!(h.query_all_by_label("Browse").next().is_some(), narrow);
    let toolbar = ["Back", "Forward", "Palette", "Help", "More", SOURCES];
    let bounds: Vec<_> = toolbar
        .iter()
        .map(|label| h.query_all_by_label(label).next().unwrap().rect())
        .collect();
    for (i, rect) in bounds.iter().enumerate() {
        assert!(
            in_view(*rect, viewport),
            "toolbar item {:?} out of view: {rect:?}",
            toolbar[i]
        );
        for (j, other) in bounds.iter().enumerate().skip(i + 1) {
            assert!(
                !rect.shrink(0.5).intersects(other.shrink(0.5)),
                "toolbar items {:?} and {:?} overlap",
                toolbar[i],
                toolbar[j]
            );
        }
    }

    if narrow {
        keyboard_action(&mut h, viewport, "Browse");
        assert!(h.query_all_by_label("Research overview").next().is_none());
    }
    // Search and its document list live in Find.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
    h.run();
    keyboard_action(&mut h, viewport, PAPER);
    keyboard_action(&mut h, viewport, "Samples · absolute magnitude");
    keyboard_action(&mut h, viewport, "A-02  ·  18.4 ms");
    h.get_by_label("Selected sample  ·  A-02  ·  18.4 ms");
    h.get_by_label(SOURCES);

    keyboard_action(&mut h, viewport, "More");
    keyboard_action(&mut h, viewport, "Checks");
    for (i, text) in [database.to_string_lossy().into_owned(), "Reviewer".into()]
        .into_iter()
        .enumerate()
    {
        h.query_all_by_role(egui::accesskit::Role::TextInput)
            .nth(i)
            .unwrap()
            .focus();
        h.run();
        h.event(egui::Event::Text(text));
        h.run();
    }
    keyboard_action(&mut h, viewport, "Queue sample check");
    wait_for(&mut h, "Run check");
    h.get_by_label("Queued");
    keyboard_action(&mut h, viewport, "Run check");
    wait_for(&mut h, "Propose finding");
    h.get_by_label("At or below threshold");
    keyboard_action(&mut h, viewport, "Propose finding");
    wait_for(&mut h, "Review reason");
    for _ in 0..40 {
        if h.query_all_by_role(egui::accesskit::Role::TextInput)
            .nth(2)
            .unwrap()
            .is_focused()
        {
            break;
        }
        h.key_press(egui::Key::Tab);
        h.run();
    }
    let reason = h
        .query_all_by_role(egui::accesskit::Role::TextInput)
        .nth(2)
        .unwrap();
    assert!(
        reason.is_focused(),
        "Tab traversal never reached the review reason"
    );
    assert!(in_view(reason.rect(), viewport));
    h.event(egui::Event::Text("Examined the frozen observation.".into()));
    h.run();
    let accept = "Accept finding";
    let dismiss = "Dismiss finding";
    h.key_press(egui::Key::Tab);
    h.run();
    assert!(h.get_by_label(accept).is_focused());
    assert!(in_view(h.get_by_label(accept).rect(), viewport));
    h.key_press(egui::Key::Tab);
    h.run();
    assert!(h.get_by_label(dismiss).is_focused());
    assert!(in_view(h.get_by_label(dismiss).rect(), viewport));
    assert!(!h
        .get_by_label(accept)
        .rect()
        .intersects(h.get_by_label(dismiss).rect()));
    if expected == Decision::Accept {
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::Tab);
        h.run();
        assert!(h.get_by_label(accept).is_focused());
    }
    h.key_press(egui::Key::Enter);
    h.step();
    let verdict = if expected == Decision::Accept {
        "Accepted"
    } else {
        "Dismissed"
    };
    wait_for(
        &mut h,
        &format!("{verdict} · Reviewer · Examined the frozen observation."),
    );
    keyboard_action(&mut h, viewport, "New attempt");
    wait_for(&mut h, "Run check");
    let store = VerificationStore::open(&database).unwrap();
    let tasks = store.tasks().unwrap();
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0].target.sample(), "A-02");
    assert_eq!(tasks[0].attempts.len(), 2);
    assert!(tasks[0].attempts[1].observation.is_none());
    assert_eq!(
        tasks[0].attempts[0].assessment.as_ref().unwrap().decision,
        expected
    );

    keyboard_action(&mut h, viewport, "Research");
    h.get_by_label("Selected sample  ·  A-02  ·  18.4 ms");
    h.get_by_label(SOURCES);
    eprintln!(
        "{physical:?} @ {scale}×, {}: {:.2?}, verdict persisted and sample retained",
        if narrow { "drawer" } else { "wide" },
        started.elapsed()
    );
}

#[test]
fn keyboard_review_at_requested_window_sizes_and_scales() {
    use Decision::{Accept, Dismiss};
    for (width, height, scale, narrow, decision) in [
        (1366., 768., 1.25, false, Accept),
        (1366., 768., 1.50, true, Dismiss),
        (1366., 768., 2.00, true, Accept),
        (1920., 1080., 1.25, false, Dismiss),
        (1920., 1080., 1.50, false, Accept),
        (1920., 1080., 2.00, false, Dismiss),
    ] {
        eprintln!("checking {width}×{height} at {scale}×");
        scale_case(egui::vec2(width, height), scale, narrow, decision);
    }
}
