use eframe::egui::{self, Key, Modifiers};
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness,
};
use pulse::solution::{Local, Mapping, Provider};
use pulse_ui::PulseApp;
use std::{fs, path::Path, time::Duration};

type Window = Harness<'static, PulseApp>;

fn open(manifest: &Path, mapping: &Path, state: &Path, width: f32) -> Window {
    let mut app = PulseApp::with_mapped_solution_state(manifest, mapping, Some(state.into()));
    app.autosave = false;
    let mut window = Harness::builder()
        .with_size(egui::vec2(width, 960.))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(30)
        .with_accessibility_check(false)
        .build_ui_state(|ui, app: &mut PulseApp| app.draw(ui), app);
    wait(&mut window, "Palette");
    if ![
        "No previous visit to compare",
        "No changes to review",
        "Changed source · notebook",
    ]
    .iter()
    .any(|label| window.query_all_by_label(label).next().is_some())
    {
        click(&mut window, "What changed panel");
    }
    window
}

fn wait(window: &mut Window, label: &str) {
    for _ in 0..400 {
        window.step();
        if window.query_all_by_label(label).next().is_some() {
            window.run();
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("{label} did not appear");
}

fn click(window: &mut Window, label: &str) {
    window.get_by_label(label).scroll_to_me();
    window.run();
    window.get_by_label(label).click();
    window.run();
}

#[test]
fn confirmed_changes_open_the_captured_file_and_advance_only_on_acknowledgement() {
    confirm_from_changes(1440.);
}

#[test]
fn compact_changes_reopen_the_drawer_and_restore_the_focused_file() {
    confirm_from_changes(560.);
}

fn confirm_from_changes(width: f32) {
    let temp = tempfile::tempdir().unwrap();
    let repo = temp.path().join("notebook");
    fs::create_dir(&repo).unwrap();
    let document = repo.join("note.md");
    fs::write(&document, "Baseline note").unwrap();
    let manifest = temp.path().join("research.solution.json");
    fs::write(
        &manifest,
        include_str!("../../docs/examples/solution/single.solution.json"),
    )
    .unwrap();
    let map_file = temp.path().join("mapping.json");
    let map = Mapping::from([(
        "notebook".into(),
        Local {
            provider: Provider::Folder,
            path: repo,
        },
    )]);
    fs::write(&map_file, serde_json::to_vec(&map).unwrap()).unwrap();
    let state = temp.path().join("state.json");

    let mut first = open(&manifest, &map_file, &state, width);
    first.get_by_label("No previous visit to compare");
    first.get_by_label("I have seen these").click();
    wait(&mut first, "No changes to review");
    assert!(first.query_by_label("I have seen these").is_none());
    first.state_mut().save_now();
    drop(first);

    fs::write(&document, "Revised note from the current read").unwrap();
    let mut next = open(&manifest, &map_file, &state, width);
    next.get_by_label("Changed source · notebook");
    click(&mut next, "Changes in · Obserwacje");
    next.query_all_by_label("notebook/note.md")
        .find(|node| node.accesskit_node().role() == egui::accesskit::Role::Link)
        .unwrap()
        .click();
    next.run();
    next.get_by_label("Revised note from the current read");
    next.key_press_modifiers(Modifiers::ALT, Key::ArrowLeft);
    next.run();
    assert!(next
        .query_all_by_label("notebook/note.md")
        .any(|node| node.is_focused()));
    next.get_by_label("I have seen these").click();
    wait(&mut next, "No changes to review");
    next.state_mut().save_now();
    drop(next);

    let reopened = open(&manifest, &map_file, &state, width);
    reopened.get_by_label("No changes to review");
    assert!(reopened.query_by_label("I have seen these").is_none());
}
