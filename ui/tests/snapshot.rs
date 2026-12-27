//! Local PNG snapshots (needs a GPU): `cargo test -p pulse-ui --features snapshots`.
//! `UPDATE_SNAPSHOTS=1` writes new images; they land in `ui/tests/snapshots/`.
#![cfg(feature = "snapshots")]
mod support;
use eframe::egui::{self, Key};
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness, Node,
};
use pulse_ui::{DockExt, PulseApp};
use std::{fs, path::Path, time::Duration};
use support::window_stable;

fn win(name: &str) -> support::Win {
    window_stable(name, eframe::egui::vec2(1280.0, 800.0))
}

type WorkbenchWindow = Harness<'static, PulseApp>;

/// The window as the program draws it: the test harness alone puts 8 px around a ui.
fn whole(ui: &mut egui::Ui, app: &mut PulseApp) {
    let rect = ui.ctx().content_rect();
    let mut window = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    window.set_clip_rect(rect);
    app.draw(&mut window);
}

fn workbench_snapshot(mount_synapse: bool, ready: &str) -> WorkbenchWindow {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let examples = root.join("docs/examples/experiments");
    let mut mapping: pulse::solution::Mapping =
        serde_json::from_slice(&fs::read(examples.join("local.json")).unwrap()).unwrap();
    for entry in mapping.values_mut() {
        entry.path = root.join(&entry.path);
    }
    if !mount_synapse {
        assert!(mapping.remove("synapse-data").is_some());
    }
    let map = tempfile::NamedTempFile::new().unwrap();
    serde_json::to_writer(map.as_file(), &mapping).unwrap();
    let mut app = PulseApp::new(None);
    app.open_solution(&examples.join("history.solution.json"), map.path());
    let mut h = Harness::builder()
        .with_size(egui::vec2(1440., 900.))
        .with_max_steps(20)
        .with_accessibility_check(false)
        .build_ui_state(whole, app);
    for _ in 0..400 {
        h.step();
        if h.query_by_label(ready).is_some() {
            h.run();
            return h;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("Workbench did not render {ready}");
}

fn tree_buttons<'a>(h: &'a WorkbenchWindow, label: &'a str) -> impl Iterator<Item = Node<'a>> + 'a {
    h.query_all_by_label(label)
        .filter(|node| node.accesskit_node().role() == egui::accesskit::Role::Button)
        .filter(|node| node.rect().left() < 260.)
}

fn seed_claim(h: &WorkbenchWindow) -> Node<'_> {
    // Both projects declare C-017@2. SEED is first in manifest order.
    tree_buttons(h, "C-017@2")
        .min_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
        .expect("SEED claim tree row")
}

fn capture_workbench(h: &mut WorkbenchWindow, name: &str) {
    h.event(egui::Event::PointerGone);
    h.run();
    h.snapshot(name);
}

#[test]
fn snapshot_workbench_tree_topic() {
    let mut h = workbench_snapshot(true, "Open lab overview");
    h.get_by_label("By topic");
    seed_claim(&h).focus();
    h.run();
    h.get_by_label("Details");
    assert!(h
        .query_all_by_label(
            "For |s| <= 0.02 absolute relative error against exp(s) is at most 0.2%."
        )
        .any(|node| node.rect().left() > h.ctx.content_rect().center().x));
    capture_workbench(&mut h, "workbench_tree_topic_1440");
}

/// Opens or closes the part of Details that holds the technical lines; it is the one furthest
/// right, as a page may have a part of the same name.
fn toggle_origin<S>(h: &mut egui_kittest::Harness<'_, S>) {
    h.query_all_by_label("Session, checksums and files")
        .max_by(|a, b| a.rect().left().total_cmp(&b.rect().left()))
        .expect("the closed part about where this comes from")
        .click();
    h.run();
}

#[test]
fn snapshot_workbench_tree_files() {
    let mut h = workbench_snapshot(true, "Open lab overview");
    h.get_by_label("Files").click();
    h.run();
    tree_buttons(&h, "seed.csv")
        .next()
        .expect("SEED dataset file tree row")
        .focus();
    h.run();
    h.get_by_label("is → Data set D-031");
    toggle_origin(&mut h);
    h.get_by_label("Source available in this read");
    h.get_by_label("seed · seed-data / seed.csv");
    assert!(h
        .query_all_by_label_contains("File stamp · ")
        .next()
        .is_some());
    toggle_origin(&mut h);
    tree_buttons(&h, "seed.csv")
        .next()
        .expect("SEED dataset file tree row")
        .focus();
    h.run();
    capture_workbench(&mut h, "workbench_tree_files_1440");
}

#[test]
fn snapshot_workbench_tree_unmapped() {
    let mut h = workbench_snapshot(false, "1 of 2 folders found");
    h.query_all_by_label("Research")
        .find(|node| node.accesskit_node().role() == egui::accesskit::Role::Button)
        .expect("Research toolbar button")
        .click();
    h.run();
    if let Some(seed) = h.query_by_label("Collapse SEED") {
        seed.click();
        h.run();
    }
    // Only the project of the open page starts unfolded; the other one is unfolded by hand.
    if let Some(synapse) = h.query_by_label("Expand SYNAPSE") {
        synapse.click();
        h.run();
    }
    h.get_by_label("Q-budget");
    h.get_by_label("synapse-budget");
    tree_buttons(&h, "synapse-data")
        .next()
        .expect("SYNAPSE binding tree row")
        .focus();
    h.run();
    h.get_by_label("No folder is chosen for synapse-data yet. Show PULSE where it is.");
    toggle_origin(&mut h);
    h.get_by_label("synapse · synapse-data / .");
    toggle_origin(&mut h);
    tree_buttons(&h, "synapse-data")
        .next()
        .expect("SYNAPSE binding tree row")
        .focus();
    h.run();
    capture_workbench(&mut h, "workbench_tree_unmapped_1440");
}

#[test]
fn snapshot_workbench_history() {
    let mut h = workbench_snapshot(true, "Open lab overview");
    seed_claim(&h).focus();
    h.run();
    h.key_press(Key::Enter);
    h.run();
    // The page says it and the status bar at the bottom says it again: the page is meant.
    let status_bar = h.ctx.content_rect().bottom() - 30.;
    assert!(h
        .query_all_by_label("Claim C-017, version 2")
        .any(|node| node.rect().bottom() < status_bar));
    h.snapshot("workbench_claim_1440");
    // A token on the claim page (a link); the tree row of the same name is at the left.
    h.query_all_by_label("F-057")
        .find(|node| {
            node.accesskit_node().role() == egui::accesskit::Role::Link && node.rect().left() > 360.
        })
        .expect("F-057 token on the SEED claim card")
        .focus();
    // By keyboard: the token can stand under the bottom panel, and focus scrolls it into view.
    h.run();
    h.key_press(Key::Enter);
    h.run();
    for link in ["Open run · RUN-041", "Open sample · fine · S013"] {
        h.get_by_label(link).focus();
        h.run();
        h.key_press(Key::Enter);
        h.run();
    }
    h.get_by_label("Recomputed observation");
    h.get_by_label("SEED · seed-grid · S013");
    h.get_by_label("Grid coverage · 17 / 17");
    h.get_by_label("Over limit · +0.34 %");
    // The search results, scoped to this experiment's view, live in Find.
    h.get_by_label("Find panel").click();
    h.run();
    for _ in 0..400 {
        h.step();
        if h.query_by_label("Experiment results · 2").is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    h.get_by_label("Experiment results · 2");
    h.get_by_label("Lab panel").click();
    h.run();
    h.event(eframe::egui::Event::PointerGone);
    h.run();
    h.snapshot("workbench_sample_1440");
}

fn open_c0013_from_suggestion_with_q0001_selected(w: &mut support::Win) {
    w.select("Q-0001");
    w.clear_filter();
    w.ctrl(Key::K);
    w.h.event(eframe::egui::Event::Text("C-0013".to_owned()));
    w.settle();
    w.key(Key::ArrowDown);
    w.h.key_press_modifiers(eframe::egui::Modifiers::SHIFT, Key::Enter);
    w.settle();
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("Q-0001"));
    assert!(w.h.state().dock.find_record("C-0013").is_some());
    w.h.event(eframe::egui::Event::PointerMoved(eframe::egui::pos2(
        1260.0, 790.0,
    )));
    w.h.run();
}

#[test]
fn snapshot_c0013_selected() {
    let mut w = win("snapshot_c0013_selected");
    w.select("C-0013");
    // Clear the filter text the jump left behind, so the whole queue is visible.
    w.clear_filter();
    w.h.snapshot("window_c0013");
}

#[test]
fn snapshot_document_c0013() {
    let mut w = win("snapshot_document_c0013");
    open_c0013_from_suggestion_with_q0001_selected(&mut w);
    w.h.snapshot("window_document_c0013");
}

#[test]
fn snapshot_document_relations_c0013() {
    let mut w = win("snapshot_document_relations_c0013");
    open_c0013_from_suggestion_with_q0001_selected(&mut w);
    w.h.get_by_label("Show relations · C-0013").click();
    w.settle();
    w.h.run();
    w.h.snapshot("window_document_relations_c0013");
}

#[test]
fn snapshot_document_narrow_800() {
    let mut w = window_stable(
        "snapshot_document_narrow_800",
        eframe::egui::vec2(800.0, 700.0),
    );
    w.h.state_mut().open_record_tab("C-0013");
    w.settle();
    w.h.run();
    w.h.snapshot("window_document_narrow");
}

#[test]
fn snapshot_relations_c0013() {
    let mut w = win("snapshot_relations_c0013");
    w.select("C-0013");
    w.clear_filter();
    w.h.get_by_label("Relations").click();
    for _ in 0..40 {
        w.h.run();
    }
    w.h.snapshot("window_relations_c0013");
}

#[test]
fn snapshot_queue_row_selected() {
    let mut w = win("snapshot_queue_row_selected");
    w.key(Key::J);
    w.key(Key::J);
    w.h.snapshot("window_queue_selected");
}

#[test]
fn snapshot_retro_c0012_at_9444f6d_parent() {
    let mut w = win("snapshot_retro_c0012_at_9444f6d_parent");
    w.ctrl(Key::R);
    w.type_enter("9444f6d^");
    w.select("C-0012");
    w.clear_filter();
    w.h.snapshot("window_retro_c0012");
}

#[test]
fn snapshot_narrow_800() {
    let mut w = window_stable("snapshot_narrow_800", eframe::egui::vec2(800.0, 700.0));
    w.key(Key::J);
    w.h.snapshot("window_narrow");
}

#[test]
fn snapshot_history_c0012_at_head() {
    let mut w = win("snapshot_history_c0012_at_head");
    w.select("C-0012");
    w.h.state_mut().focus_tab(pulse_ui::Tab::History);
    w.h.run();
    w.h.snapshot("window_history_c0012");
}

#[test]
fn snapshot_start_screen() {
    let app = pulse_ui::PulseApp::new(None);
    let mut h = egui_kittest::Harness::builder()
        .with_size(eframe::egui::vec2(1000.0, 600.0))
        .with_max_steps(20)
        .with_accessibility_check(false)
        .build_ui_state(|ui, app: &mut pulse_ui::PulseApp| app.draw(ui), app);
    h.run();
    // The path field has the keyboard; a blinking caret would differ from run to run. Set after
    // the first frames, which apply the theme (as `Win::steady_caret` does).
    h.ctx
        .all_styles_mut(|s| s.visuals.text_cursor.blink = false);
    h.run();
    h.snapshot("window_start");
}

#[test]
fn snapshot_help_overlay() {
    let mut w = win("snapshot_help_overlay");
    w.key(Key::F1);
    w.h.snapshot("window_help");
}

/// The start dialog with a projects folder of three repositories, one pinned project and one
/// pinned folder that is gone (docs/SHELL.md slice 1). The scan runs on a unique temp fixture under
/// the repository target directory; only after verifying its real results are paths normalized for
/// the snapshot so the image is stable across Cargo target-dir overrides and checkout locations.
#[test]
fn snapshot_projects_dialog() {
    let target_tmp = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("ui crate parent")
        .join("target")
        .join("tmp");
    std::fs::create_dir_all(&target_tmp).unwrap();
    let fixture = tempfile::Builder::new()
        .prefix("pulse-projects-snapshot-")
        .tempdir_in(&target_tmp)
        .unwrap();
    let base = fixture.path();
    let root = base.join("projects");
    for name in ["fate-of-carbon", "half-life-3", "time-matters"] {
        std::fs::create_dir_all(root.join(name).join(".git")).unwrap();
    }
    let elsewhere = base.join("elsewhere").join("seed");
    std::fs::create_dir_all(elsewhere.join(".git")).unwrap();
    let gone = base.join("old-thing");
    std::fs::create_dir_all(&gone).unwrap();
    let mut app = pulse_ui::PulseApp::new(None);
    for (p, as_root) in [(&root, true), (&elsewhere, false), (&gone, false)] {
        app.model.open_text = p.display().to_string();
        app.model.add_project(as_root);
    }
    std::fs::remove_dir(&gone).unwrap();
    app.model.rescan_projects();
    app.model.project_note = None;
    app.model.project_sel = 2;
    let mut h = egui_kittest::Harness::builder()
        .with_size(eframe::egui::vec2(1100.0, 700.0))
        .with_max_steps(20)
        .with_accessibility_check(false)
        .build_ui_state(|ui, app: &mut pulse_ui::PulseApp| app.draw(ui), app);
    h.run();
    // The scan runs on its own thread (S1b): draw until its answer is in.
    let t = std::time::Instant::now();
    while h.state().model.is_pending() && t.elapsed() < std::time::Duration::from_secs(10) {
        std::thread::sleep(std::time::Duration::from_millis(10));
        h.run();
    }
    assert!(!h.state().model.is_pending(), "the project scan completed");

    // Verify the live filesystem scan before replacing only its display paths for a stable image.
    use pulse::projects::{Health, Origin};
    let entries = &h.state().model.project_scan.entries;
    assert_eq!(
        entries.len(),
        5,
        "three root projects and two pinned entries"
    );
    assert!(entries
        .iter()
        .any(|e| { e.name == "seed" && e.path == elsewhere && e.health == Health::Repository }));
    assert!(entries
        .iter()
        .any(|e| { e.name == "old-thing" && e.path == gone && e.health == Health::Missing }));
    for name in ["fate-of-carbon", "half-life-3", "time-matters"] {
        assert!(entries.iter().any(|e| {
            e.name == name
                && e.path == root.join(name)
                && e.origin == Origin::Root(root.clone())
                && e.health == Health::Repository
        }));
    }

    let stable_base = std::path::Path::new("target")
        .join("tmp")
        .join("shell-snapshot");
    let stable_root = stable_base.join("projects");
    let stable_seed = stable_base.join("elsewhere").join("seed");
    let stable_gone = stable_base.join("old-thing");
    let model = &mut h.state_mut().model;
    model.projects.roots = vec![stable_root.clone()];
    model.projects.pinned = vec![stable_seed.clone(), stable_gone.clone()];
    for entry in &mut model.project_scan.entries {
        match entry.name.as_str() {
            "seed" => entry.path = stable_seed.clone(),
            "old-thing" => entry.path = stable_gone.clone(),
            name => {
                entry.path = stable_root.join(name);
                if let Origin::Root(root) = &mut entry.origin {
                    *root = stable_root.clone();
                }
            }
        }
    }
    model.mark_open_project();
    h.run();
    assert!(
        h.query_all_by_label_contains("pulse-projects-snapshot-")
            .next()
            .is_none(),
        "random fixture paths must not appear in the rendered dialog"
    );
    h.snapshot("window_projects");
}

#[test]
fn snapshot_suggestions() {
    let mut w = win("snapshot_suggestions");
    w.ctrl(Key::K);
    w.h.event(eframe::egui::Event::Text("re".to_string()));
    w.settle();
    w.key(Key::ArrowDown);
    w.h.snapshot("window_suggest");
}

#[test]
fn snapshot_wide_1920() {
    let mut w = window_stable("snapshot_wide_1920", eframe::egui::vec2(1920.0, 1080.0));
    w.select("C-0013");
    w.clear_filter();
    w.h.snapshot("window_wide");
}
