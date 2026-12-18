//! The Relations tab (ui/src/graph.rs): it draws the links around the selected record and a click
//! on a node selects that record.

mod support;
#[allow(unused_imports)]
use pulse_ui::DockExt;

use eframe::egui;
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use pulse_ui::PulseApp;
use support::clone_bundle;

fn settle(h: &mut Harness<'_, PulseApp>) {
    for _ in 0..200 {
        h.run();
        if !h.state().model.is_pending() {
            h.run();
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    panic!("the window kept loading");
}

#[test]
fn the_relations_tab_draws_the_neighbours_and_a_click_selects() {
    let (_t, repo) = clone_bundle("half-life-3");
    let app = PulseApp::new(Some(&repo));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1400.0, 900.0))
        .with_max_steps(20)
        .with_accessibility_check(false)
        .build_ui_state(|ui, app: &mut PulseApp| app.draw(ui), app);
    settle(&mut h);
    h.state_mut()
        .model
        .run(pulse::command::Command::Select("C-0013".into()));
    settle(&mut h);
    h.get_by_label("Relations").click();
    settle(&mut h);
    // Two hops around C-0013 (oracle in tests/view.rs graph_view): its four sources, and the
    // three claims that share them.
    let g = &h.state().model.graph.as_ref().unwrap().1;
    let g = g.as_ref().unwrap();
    assert_eq!(g.center, "C-0013");
    assert_eq!(g.nodes.len(), 8);
    for id in [
        "S-0001", "S-0003", "S-0006", "S-0007", "C-0006", "C-0014", "C-0016",
    ] {
        assert!(h.query_all_by_label(id).next().is_some(), "{id} is drawn");
    }
    // One hop: the four sources only.
    h.get_by_label("1 hop").click();
    settle(&mut h);
    let g = h.state().model.graph.as_ref().unwrap().1.as_ref().unwrap();
    assert_eq!((g.hops, g.nodes.len()), (1, 5));
    h.get_by_label("2 hops").click();
    settle(&mut h);
    // S-0001 is also a link in the Evidence tab; the graph's node is the last one drawn.
    h.query_all_by_label("S-0001").last().unwrap().click();
    settle(&mut h);
    assert_eq!(h.state().model.ui.selected.as_deref(), Some("S-0001"));
    // The graph follows the selection.
    let g = h.state().model.graph.as_ref().unwrap();
    assert_eq!(g.0 .1, "S-0001");
}

/// The Inspector's "Show relations" brings the Relations tab forward, and back if it was closed.
#[test]
fn show_relations_in_the_inspector_brings_the_tab_back() {
    let (_t, repo) = clone_bundle("half-life-3");
    let mut app = PulseApp::new(Some(&repo));
    let p = app.dock.find_kind(pulse_ui::Tab::Relations).unwrap();
    app.dock.remove_tab(p);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1400.0, 900.0))
        .with_max_steps(20)
        .with_accessibility_check(false)
        .build_ui_state(|ui, app: &mut PulseApp| app.draw(ui), app);
    settle(&mut h);
    h.state_mut()
        .model
        .run(pulse::command::Command::Select("C-0013".into()));
    settle(&mut h);
    h.get_by_label("Show relations").click();
    settle(&mut h);
    assert!(h.state().dock.find_kind(pulse_ui::Tab::Relations).is_some());
    assert_eq!(h.state().model.focus, pulse_ui::Tab::Relations);
    assert_eq!(h.state().model.graph.as_ref().unwrap().0 .1, "C-0013");
}

/// REVIEW-SHELL3 SH3-2: an absent selection says so instead of "loading" for ever.
#[test]
fn sh3_2_an_absent_record_says_there_is_nothing_to_draw() {
    let (_t, repo) = clone_bundle("half-life-3");
    let app = PulseApp::new(Some(&repo));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1400.0, 900.0))
        .with_max_steps(20)
        .with_accessibility_check(false)
        .build_ui_state(|ui, app: &mut PulseApp| app.draw(ui), app);
    settle(&mut h);
    h.get_by_label("Relations").click();
    h.state_mut()
        .model
        .run(pulse::command::Command::Select("C-9999".into()));
    settle(&mut h);
    assert!(h
        .query_by_label_contains("C-9999 is not a record at")
        .is_some());
    assert!(h.query_by_label_contains("loading relations").is_none());
}

/// docs/THEME-COMPARE.md D6: the Inspector card lists the record's declared links from the
/// Relations answer, one row each, and a click on a row's id selects it.
#[test]
fn the_inspector_lists_direct_relations_and_a_click_selects() {
    let (_t, repo) = clone_bundle("half-life-3");
    let app = PulseApp::new(Some(&repo));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1400.0, 1800.0))
        .with_max_steps(20)
        .with_accessibility_check(false)
        .build_ui_state(|ui, app: &mut PulseApp| app.draw(ui), app);
    settle(&mut h);
    h.state_mut()
        .model
        .run(pulse::command::Command::Select("C-0013".into()));
    settle(&mut h);
    settle(&mut h);
    assert!(
        h.query_by_label("Open Relations to list the links")
            .is_none(),
        "the graph answer is there, so the list is drawn"
    );
    // C-0013 names four sources (tests/view.rs graph_view); each is a "sources" row.
    let rows = h.query_all_by_label("sources").count();
    assert!(rows >= 4, "{rows} \"sources\" rows");
    // S-0007 is in the list only (the Evidence tab shares the Inspector's column and is not shown).
    h.query_all_by_label("S-0007").last().unwrap().click();
    settle(&mut h);
    assert_eq!(h.state().model.ui.selected.as_deref(), Some("S-0007"));
}

/// The Inspector's "N status changes" link brings the History tab forward, also from a hidden
/// bottom region.
#[test]
fn the_status_changes_link_brings_history_forward() {
    let mut w = support::window();
    w.select("C-0012");
    w.h.state_mut().toggle(pulse_ui::Region::Bottom);
    w.settle();
    assert!(w.h.state().dock.find_kind(pulse_ui::Tab::History).is_none());
    w.h.get_by_label_contains("status change").click();
    w.settle();
    assert_eq!(w.h.state().model.focus, pulse_ui::Tab::History);
    assert!(w.h.state().dock.find_kind(pulse_ui::Tab::History).is_some());
    assert!(w.h.state().hidden_bottom.is_none());
}

/// The zoom buttons over the canvas: they set the zoom, "Fit" and another record clear it, and
/// the nodes of a zoomed graph still take clicks.
#[test]
fn zoom_buttons_change_the_zoom_and_fit_clears_it() {
    let mut w = support::window();
    w.select("C-0013");
    w.h.get_by_label("Relations").click();
    w.settle();
    let zoom = |w: &support::Win| w.h.state().model.graph_zoom;
    assert_eq!(zoom(&w), None);
    w.h.get_by_label("Zoom in").click();
    w.settle();
    let near = zoom(&w).expect("zoomed in");
    w.h.get_by_label("Zoom out").click();
    w.settle();
    assert!(zoom(&w).unwrap() < near);
    w.h.get_by_label("Fit").click();
    w.settle();
    assert_eq!(zoom(&w), None);
    w.h.get_by_label("Zoom out").click();
    w.settle();
    w.h.query_all_by_label("S-0001").last().unwrap().click();
    w.settle();
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("S-0001"));
    assert_eq!(zoom(&w), None);
}

/// A repository made here (the shared support module holds bundles only): `files` committed on
/// the default branch with a fixed identity.
fn scratch_repo(files: &[(String, String)]) -> (tempfile::TempDir, std::path::PathBuf) {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("repo");
    std::fs::create_dir_all(&dir).unwrap();
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .current_dir(&dir)
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}");
    };
    git(&["init", "--quiet"]);
    for (p, c) in files {
        let full = dir.join(p);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(full, c).unwrap();
    }
    git(&["add", "-A"]);
    git(&["commit", "--quiet", "-m", "x"]);
    (tmp, dir)
}

fn open_relations_of(repo: &std::path::Path, id: &str) -> Harness<'static, PulseApp> {
    let app = PulseApp::new(Some(repo));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1400.0, 900.0))
        .with_max_steps(20)
        .with_accessibility_check(false)
        .build_ui_state(|ui, app: &mut PulseApp| app.draw(ui), app);
    settle(&mut h);
    h.state_mut()
        .model
        .run(pulse::command::Command::Select(id.into()));
    settle(&mut h);
    h.get_by_label("Relations").click();
    settle(&mut h);
    h
}

/// SH3-7: the header counts present records, not nodes: an id that no record has is drawn as a
/// node but is not a record.
#[test]
fn the_relations_header_counts_records_and_not_absent_ids() {
    let (_t, repo) = scratch_repo(&[
        (
            "claims/C-0001.md".into(),
            "---\nid: C-0001\nstatus: reported\nsources: [S-0001, Z-9999]\n---\n\n## Statement\n\nOne.\n".into(),
        ),
        (
            "sources/S-0001.md".into(),
            "---\nid: S-0001\nstatus: read\nneeds: C-0001\n---\n\n## Statement\n\nA source.\n".into(),
        ),
    ]);
    let h = open_relations_of(&repo, "C-0001");
    let g = h.state().model.graph.as_ref().unwrap().1.as_ref().unwrap();
    assert_eq!((g.nodes.len(), g.records), (3, 2));
    assert!(h
        .query_by_label_contains("\u{b7} 2 records, 3 links, 2 hops")
        .is_some());
    assert!(h.query_by_label_contains("3 records").is_none());
}

/// SH3-7: a truncated graph names the limit the view used.
#[test]
fn a_truncated_relations_header_names_the_limit_of_the_view() {
    let mut files = vec![(
        "claims/C-0001.md".to_string(),
        "---\nid: C-0001\nstatus: reported\n---\n\n## Statement\n\nOne.\n".to_string(),
    )];
    for i in 1..=70 {
        files.push((
            format!("sources/S-{i:04}.md"),
            format!("---\nid: S-{i:04}\nstatus: read\nneeds: C-0001\n---\n\n## Statement\n\nA source.\n"),
        ));
    }
    let (_t, repo) = scratch_repo(&files);
    let h = open_relations_of(&repo, "C-0001");
    let g = h.state().model.graph.as_ref().unwrap().1.as_ref().unwrap();
    assert!(g.truncated);
    let expect = format!(
        "\u{b7} {} records, {} links, 2 hops, the nearest {} shown",
        g.records,
        g.edges.len(),
        g.limit
    );
    assert!(h.query_by_label_contains(&expect).is_some(), "{expect}");
}

fn relations_window() -> (tempfile::TempDir, Harness<'static, PulseApp>) {
    let (t, repo) = clone_bundle("half-life-3");
    let app = PulseApp::new(Some(&repo));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1400.0, 900.0))
        .with_max_steps(20)
        .with_accessibility_check(false)
        .build_ui_state(|ui, app: &mut PulseApp| app.draw(ui), app);
    settle(&mut h);
    h.state_mut()
        .model
        .run(pulse::command::Command::Select("C-0013".into()));
    settle(&mut h);
    h.get_by_label("Relations").click();
    settle(&mut h);
    (t, h)
}

/// The canvas of the Relations tab, between its first row of buttons and the History tab.
fn canvas_of(h: &Harness<'_, PulseApp>) -> egui::Rect {
    let hops = h.get_by_label("2 hops").rect();
    let fit = h.get_by_label("Fit").rect();
    let history = h.query_all_by_label("History").next().unwrap().rect();
    egui::Rect::from_min_max(
        egui::pos2(hops.left() - 12.0, hops.bottom()),
        egui::pos2(fit.right() + 12.0, history.top()),
    )
}

/// Asserts that the graph's centre node `id` lies inside the canvas.
fn assert_centre_in_view(h: &Harness<'_, PulseApp>, id: &str, when: &str) {
    let canvas = canvas_of(h);
    let centre = h
        .query_all_by_label(id)
        .map(|n| n.rect().center())
        .find(|p| p.x >= canvas.left() && p.x <= canvas.right() && p.y >= canvas.top());
    let centre = centre.unwrap_or_else(|| {
        let all: Vec<_> = h.query_all_by_label(id).map(|n| n.rect()).collect();
        panic!("{when}: no centre node {id}: {all:?} in {canvas:?}")
    });
    assert!(
        canvas.contains(centre),
        "{when}: the centre node {centre:?} left the canvas {canvas:?}"
    );
}

/// Zooming in keeps the centre node in the canvas (the scroll offset used to stay where it was, so
/// the node slid away from the view).
#[test]
fn zooming_in_keeps_the_centre_node_in_view() {
    let (_t, mut h) = relations_window();
    for step in 0..6 {
        assert_centre_in_view(&h, "C-0013", &format!("zoom step {step}"));
        h.get_by_label("Zoom in").click();
        settle(&mut h);
        h.run();
    }
}

/// A changed depth or a changed centre record starts with the centre node in view, however far
/// the canvas was zoomed and scrolled before.
#[test]
fn changing_hops_or_the_centre_keeps_the_centre_node_in_view() {
    let (_t, mut h) = relations_window();
    for _ in 0..5 {
        h.get_by_label("Zoom in").click();
        settle(&mut h);
        h.run();
    }
    assert_centre_in_view(&h, "C-0013", "zoomed in");
    h.get_by_label("1 hop").click();
    settle(&mut h);
    h.run();
    assert_centre_in_view(&h, "C-0013", "after 1 hop");
    h.get_by_label("2 hops").click();
    settle(&mut h);
    h.run();
    assert_centre_in_view(&h, "C-0013", "after 2 hops");
    // Another centre: a click on a neighbour makes it the centre.
    let canvas = canvas_of(&h);
    let node = h
        .query_all_by_label("S-0007")
        .map(|n| n.rect().center())
        .find(|p| canvas.contains(*p));
    if let Some(pos) = node {
        h.event(egui::Event::PointerMoved(pos));
        h.run();
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            });
            h.step();
        }
        settle(&mut h);
        h.run();
        assert_eq!(h.state().model.ui.selected.as_deref(), Some("S-0007"));
        assert_centre_in_view(&h, "S-0007", "after a new centre");
    }
}
