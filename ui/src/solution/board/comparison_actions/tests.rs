use super::*;
use crate::{solution::testkit::*, PulseApp};
use egui_kittest::{kittest::Queryable, Harness};

const KEY: &str = "lab-01/latency/papers/claims/C-0013.md";
const OTHER: &str = "lab-01/replication/model/study/claims/C-0013.md";

#[test]
fn keyboard_compares_the_active_sample_and_returns_to_its_opener() {
    let dir = tempfile::tempdir().unwrap();
    let selected = dir.path().join("archive.json");
    let setup = dir.path().join("planned-new-file.json");
    let before = workspace();
    before.save(&selected, true).unwrap();
    let mut mapping = before.mapping.clone();
    let measurements = dir.path().join("measurements");
    std::fs::create_dir_all(measurements.join("series/a")).unwrap();
    let source = mapping.get_mut("measurements").unwrap();
    let file = "series/a/latency.samples.json";
    let raw = std::fs::read_to_string(source.path.join(file)).unwrap();
    std::fs::write(measurements.join(file), raw.replace("18.4", "24.7")).unwrap();
    source.path = measurements;
    let active = Workspace::load(before.receipt.manifest.clone(), &mapping).unwrap();
    let mut app = PulseApp::new(None);
    let s = &mut app.model.solution;
    s.active = true;
    s.install(Box::new(active), false);
    s.save_path = setup.display().to_string();
    s.prefs.snapshots.push(selected.display().to_string());
    let mounted = s.workspace.clone().unwrap();
    s.nav
        .apply(
            &mounted,
            Navigate::DocumentSample {
                document: KEY.into(),
                sample: "A-02".into(),
            },
        )
        .unwrap();
    let mut h = Harness::builder()
        .with_size(VIEW)
        .with_accessibility_check(true)
        .with_max_steps(80)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    h.run();
    press(&mut h, "Compare document");
    h.get_by_label("Selected sample · A-02");
    press(&mut h, "Use archive · #1");
    assert!(h.state().model.solution.pending.is_none());
    press(&mut h, "Run comparison");
    h.get_by_label("Document comparison");
    h.get_by_label("Compared archive");
    h.get_by_label("A-02 · Same measurement and unit");
    h.get_by_label("18.4 ms");
    h.get_by_label("24.7 ms");
    assert!(h.get_by_label("Close comparison").is_focused());
    press(&mut h, "Open comparison in tab");
    h.get_by_label("Tab · Compare");
    h.get_by_label("A-02 · Same measurement and unit");
    h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowLeft);
    settle(&mut h);
    assert!(h.get_by_label("Open comparison in tab").is_focused());
    let s = &mut h.state_mut().model.solution;
    assert!(!s.settings);
    assert_eq!(s.save_path, setup.display().to_string());
    s.nav
        .apply(&mounted, Navigate::Document(OTHER.into()))
        .unwrap();
    h.run();
    assert!(h.query_by_label("Document comparison").is_none());
    press(&mut h, "Compare document");
    use egui_kittest::kittest::NodeT;
    assert!(h
        .query_all_by_value(setup.to_str().unwrap())
        .any(|n| n.accesskit_node().role() == egui::accesskit::Role::TextInput));
    assert!(!h
        .query_all_by_value(selected.to_str().unwrap())
        .any(|n| n.accesskit_node().role() == egui::accesskit::Role::TextInput));
    h.state_mut()
        .model
        .solution
        .nav
        .apply(&mounted, Navigate::Back)
        .unwrap();
    h.run();
    h.get_by_label("Document comparison");
    press(&mut h, "Close comparison");
    assert!(h.get_by_label("Compare document").is_focused());
    let s = &h.state().model.solution;
    assert!(s.comparison.is_none());
    assert_eq!(s.nav.current.sample.as_deref(), Some("A-02"));
    assert!(Arc::ptr_eq(s.workspace.as_ref().unwrap(), &mounted));
    assert!(!setup.exists());
}

#[test]
fn keyboard_archive_failure_is_inline_and_returns_focus_to_the_same_opener() {
    let temp = tempfile::tempdir().unwrap();
    let file = temp.path().join("unretained.json");
    let workspace = workspace();
    workspace.save(&file, false).unwrap();
    let mut app = PulseApp::new(None);
    let s = &mut app.model.solution;
    s.active = true;
    s.install(Box::new(workspace), false);
    s.save_path = file.display().to_string();
    let mounted = s.workspace.clone().unwrap();
    s.nav
        .apply(
            &mounted,
            Navigate::DocumentSample {
                document: KEY.into(),
                sample: "A-02".into(),
            },
        )
        .unwrap();
    let mut h = Harness::builder()
        .with_size(VIEW)
        .with_accessibility_check(true)
        .with_max_steps(80)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    press(&mut h, "Compare document");
    press(&mut h, "Run comparison");
    h.get_by_label("Archive comparison failed");
    h.get_by_label("Attempted archive");
    h.get_by_label(file.to_str().unwrap());
    h.get_by_label("document archive comparison requires a retained receipt");
    assert!(h.get_by_label("Compare document").is_focused());
    let s = &mut h.state_mut().model.solution;
    assert!(!s.failed && s.message.is_empty());
    s.save_path = temp.path().join("different.json").display().to_string();
    h.run();
    assert!(h.query_by_label("Archive comparison failed").is_none());
}

#[cfg(feature = "snapshots")]
#[test]
#[ignore = "opt-in document comparison PNGs using local wgpu"]
fn render_compare_archive_on_board() {
    let output = tempfile::Builder::new()
        .prefix("compare-visual-")
        .tempdir_in(PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap()).join("pulse"))
        .unwrap()
        .keep();
    println!("board renders: {}", output.display());
    for (width, pl) in [(640, true), (1180, false)] {
        let mut app = PulseApp::new(None);
        let s = &mut app.model.solution;
        s.active = true;
        s.install(Box::new(workspace()), false);
        s.prefs.pl = pl;
        s.prefs.snapshots = (0..12)
            .map(|id| format!("Archive/Latency/2026-12/study-primary-{id:02}.json"))
            .collect();
        s.save_path = "Archive/Latency/2026-12/selected.json".to_owned();
        let mounted = s.workspace.clone().unwrap();
        s.nav
            .apply(
                &mounted,
                Navigate::DocumentSample {
                    document: KEY.into(),
                    sample: "A-02".into(),
                },
            )
            .unwrap();
        let mut h = Harness::builder()
            .with_size(egui::vec2(width as f32, 760.))
            .with_theme(egui::Theme::Dark)
            .with_accessibility_check(true)
            .with_max_steps(80)
            .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
        h.run();
        let l = Lang(pl);
        let open = l.t("Compare document", "Porównaj dokument");
        h.get_by_label(open).focus();
        h.run();
        h.key_press(egui::Key::Enter);
        h.run();
        let action = l.t("Run comparison", "Porównaj z archiwum");
        let bounds = h.get_by_label(action).rect();
        assert!(
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width as f32, 760.))
                .contains_rect(bounds),
            "{bounds:?}"
        );
        h.render()
            .unwrap()
            .save(output.join(format!("picker-{width}.png")))
            .unwrap();
    }
}
