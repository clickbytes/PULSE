use eframe::egui;
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness,
};
use pulse_ui::PulseApp;
use std::{path::Path, time::Duration};

#[test]
fn keyboard_history_restores_the_document_tab_and_survives_reload() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let demo = repo.join("docs/examples/solution");
    let temp = tempfile::tempdir().unwrap();
    let local = temp.path().join("local.json");
    let mut map: pulse::solution::Mapping =
        serde_json::from_slice(&std::fs::read(demo.join("local.json")).unwrap()).unwrap();
    for mapping in map.values_mut() {
        mapping.path = repo.join(&mapping.path);
    }
    std::fs::write(&local, serde_json::to_vec(&map).unwrap()).unwrap();
    let mut app = PulseApp::new(None);
    app.open_solution(&demo.join("research.solution.json"), &local);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1420., 950.))
        .build_ui_state(|ui, app: &mut PulseApp| app.draw(ui), app);
    let paper = "C-0013 · Opóźnienia · papers";
    let replication = "C-0013 · Replikacja · model";
    for _ in 0..200 {
        h.step();
        if h.query_all_by_label("Tab · Start").next().is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    // The window opens with the Start tab; the journey begins in the view under it.
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::W);
    h.run();
    assert!(h.query_by_label("Tab · Start").is_none());
    h.query_all_by_label(paper).next().unwrap().click();
    h.run();
    h.get_by_label("Samples · absolute magnitude").click();
    h.run();
    h.get_by_label_contains("A-02").scroll_to_me();
    h.run();
    h.get_by_label_contains("A-02").click();
    h.run();
    h.get_by_label_contains("Selected sample  ·  A-02");
    // Both lie below the fold of the page, where a pointer would hit the bottom panel.
    h.query_all_by_label(replication)
        .next()
        .unwrap()
        .scroll_to_me();
    h.run();
    h.query_all_by_label(replication).next().unwrap().click();
    h.run();

    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
    h.run();
    h.get_by_label("Search research").focus();
    h.run();
    h.event(egui::Event::Text("C-0013".into()));
    h.run();
    h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowLeft);
    h.run();
    assert!(h.get_by_label("Search research").is_focused());
    assert!(h
        .query_all_by_label_contains("Selected sample")
        .next()
        .is_none());
    h.query_all_by_label(replication).next().unwrap().focus();
    h.run();
    h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowLeft);
    h.run();
    assert!(h.query_all_by_label(paper).any(|node| node.is_focused()));
    h.get_by_label_contains("Selected sample  ·  A-02");

    h.key_press(egui::Key::F5);
    h.step();
    for _ in 0..200 {
        h.step();
        if h.query_all_by_label("Reading…").next().is_none() {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(h.query_all_by_label("Reading…").next().is_none());
    assert!(h.query_all_by_label(paper).any(|node| node.is_focused()));
    h.get_by_label_contains("Selected sample  ·  A-02");
    assert_eq!(
        h.get_by_label("Search research").value().as_deref(),
        Some("C-0013")
    );

    h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowRight);
    h.run();
    assert!(h
        .query_all_by_label(replication)
        .any(|node| node.is_focused()));
    assert!(h
        .query_all_by_label_contains("Selected sample")
        .next()
        .is_none());
}

// ---- focus risks from docs/RESEARCH-NEXT.md section 2

/// The experiment fixture of `solution_discovery.rs`, with `copies` more experiments, in a window of
/// `size` logical points drawn at `scale` pixels per point.
fn experiments(
    size: egui::Vec2,
    scale: f32,
    copies: usize,
) -> (tempfile::TempDir, Harness<'static, PulseApp>) {
    let temp = tempfile::tempdir().unwrap();
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let fixture = repo.join("docs/examples/experiments");
    let mapped = temp.path().join("local.json");
    let manifest = temp.path().join("research.solution.json");
    let mut mapping: pulse::solution::Mapping =
        serde_json::from_slice(&std::fs::read(fixture.join("local.json")).unwrap()).unwrap();
    for entry in mapping.values_mut() {
        entry.path = repo.join(&entry.path);
    }
    let mut raw: serde_json::Value =
        serde_json::from_slice(&std::fs::read(fixture.join("research.solution.json")).unwrap())
            .unwrap();
    let list = raw["experiments"].as_array_mut().unwrap();
    let original = list[0].clone();
    for index in 0..copies {
        let mut copy = original.clone();
        copy["id"] = serde_json::Value::String(format!("fixture-{index:02}"));
        list.push(copy);
    }
    std::fs::write(&mapped, serde_json::to_vec(&mapping).unwrap()).unwrap();
    std::fs::write(&manifest, serde_json::to_vec(&raw).unwrap()).unwrap();
    let mut app = PulseApp::new(None);
    app.open_solution(&manifest, &mapped);
    let mut h = Harness::builder()
        .with_size(size)
        .with_pixels_per_point(scale)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    // The worker reads the sources; wait for its result, not for a number of frames.
    let started = std::time::Instant::now();
    while started.elapsed() < Duration::from_secs(60) {
        h.step();
        if h.query_by_label("2 of 2 folders found").is_some() {
            h.run();
            return (temp, h);
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("the label \"2 of 2 folders found\" was not rendered within 60 s of opening the experiment fixture")
}

fn press(h: &mut Harness<'_, PulseApp>, label: &str) {
    h.get_by_label(label).focus();
    h.run();
    assert!(h.get_by_label(label).is_focused(), "{label} took no focus");
    h.key_press(egui::Key::Enter);
    h.run();
}

fn search(h: &mut Harness<'_, PulseApp>, query: &str) {
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
    h.run();
    h.get_by_label("Search research").focus();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.event(egui::Event::Text(query.into()));
    h.run();
}

/// The node that has keyboard focus, which must be on screen and have a name a reader can hear.
fn visible_focus(h: &Harness<'_, PulseApp>, size: egui::Vec2) -> String {
    let node = h
        .root()
        .children_recursive()
        .find(|node| node.is_focused())
        .expect("nothing has keyboard focus");
    let view = egui::Rect::from_min_size(egui::Pos2::ZERO, size).expand(1.0);
    assert!(
        view.contains_rect(node.rect()) && node.rect().area() > 0.0,
        "the focused control {:?} is outside the viewport: {:?}",
        node.accesskit_node().label(),
        node.rect()
    );
    node.accesskit_node().label().unwrap_or_default()
}

#[test]
fn focus_stays_visible_after_back_from_an_experiment_at_wide_and_narrow_sizes() {
    for (size, narrow) in [
        (egui::vec2(1500., 900.), false),
        (egui::vec2(660., 900.), true),
    ] {
        let (_temp, mut h) = experiments(size, 1.0, 0);
        if narrow {
            press(&mut h, "Browse");
        }
        search(&mut h, "S013");
        press(&mut h, "seed-grid · fine · S013");
        h.get_by_label("physics/seed/D-031@1#S013");
        // Back by keyboard: the study entry has no document tab to take the focus.
        h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowLeft);
        h.run();
        let name = visible_focus(&h, size);
        assert!(
            !name.is_empty(),
            "narrow={narrow}: focused control has no name"
        );
        // And with the Back button itself.
        press(&mut h, "Forward");
        press(&mut h, "Back");
        visible_focus(&h, size);
    }
}

#[test]
fn the_experiment_pager_keeps_focus_on_screen_at_high_scaling() {
    // 660 x 420 points at 2.0 pixels per point is the layout of a 1320 x 840 pixel window.
    let size = egui::vec2(660., 420.);
    let (_temp, mut h) = experiments(size, 2.0, 22);
    press(&mut h, "Browse");
    search(&mut h, "fixture-");
    h.get_by_label("Experiment results · 44");
    h.get_by_label("Next experiments").scroll_to_me();
    h.run();
    h.get_by_label("Next experiments").focus();
    h.run();
    assert_eq!(visible_focus(&h, size), "Next experiments");
    h.key_press(egui::Key::Enter);
    h.run();
    // The page changed; focus is still on a control that can be seen.
    visible_focus(&h, size);
}

#[test]
fn views_of_one_study_keep_their_own_vertical_scroll_offset() {
    // A short window, so that an experiment page needs scrolling.
    let size = egui::vec2(1500., 560.);
    let (_temp, mut h) = experiments(size, 1.0, 0);
    search(&mut h, "seed-grid");
    press(&mut h, "seed-grid · fine");
    let heading = "Grid coverage · 17 / 17";
    let top = |h: &Harness<'_, PulseApp>| h.get_by_label(heading).rect().min.y;
    let first = top(&h);
    assert!(
        first >= 0.0 && first < size.y,
        "the heading starts in view: {first}"
    );
    // Scroll the content down with the wheel over its middle.
    h.hover_at(egui::pos2(750., 200.));
    h.run_steps(4);
    for _ in 0..6 {
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0., -80.),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(8);
    }
    let scrolled = top(&h);
    assert!(
        scrolled < first,
        "the fine view scrolled: {first} -> {scrolled}"
    );

    // The coarse view of the same study starts at its own top, not at the fine view's offset.
    press(&mut h, "seed-grid · coarse");
    let other = h
        .query_all_by_label_contains("Grid coverage")
        .next()
        .expect("the coarse view has its coverage heading")
        .rect()
        .min
        .y;
    assert!(
        (other - first).abs() < 2.0,
        "the coarse view inherited an offset: {other} against {first}"
    );
    // Back to the fine view: its own offset is there again.
    press(&mut h, "seed-grid · fine");
    let again = top(&h);
    assert!(
        (again - scrolled).abs() < 2.0,
        "the fine view lost its offset: {again} against {scrolled}"
    );
}
