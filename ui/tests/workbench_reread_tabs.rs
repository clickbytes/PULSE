//! "Check again" reads the lab anew; the open tabs that still name something stay (#38).
use eframe::egui::{self, accesskit::Toggled, Key, Modifiers};
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness,
};
use pulse::solution::Mapping;
use pulse_ui::PulseApp;
use std::{
    path::{Path, PathBuf},
    time::Duration,
};
use tempfile::TempDir;

type Window = Harness<'static, PulseApp>;

const START: &str = "Tab · Start";
const OVERVIEW: &str = "Tab · Lab overview";
const COMPARE: &str = "Tab · Compare";
const CLAIM: &str = "Claim tab · C-017@2";
/// A record's tab is called by its number, project and folder.
const RECORD: &str = "Q-0001 · Opóźnienia · papers";
const CLOSED: &str = "Closed tabs that no longer match the files";

const OLD_ROW: &str = "S013,0.0125,1.0160212182758726,fine";
const NEW_ROW: &str = "S013,0.0125,1.0176413437983374,fine";

struct Lab {
    dir: TempDir,
    manifest: PathBuf,
    mapping: PathBuf,
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

fn mapping_of(examples: &Path) -> Mapping {
    serde_json::from_slice(&std::fs::read(examples.join("local.json")).unwrap()).unwrap()
}

/// A private copy of the lab of records: two projects, no experiments.
fn records() -> Lab {
    let examples = root().join("docs/examples/solution");
    let dir = tempfile::tempdir().unwrap();
    let mut map = mapping_of(&examples);
    for (id, entry) in map.iter_mut() {
        let copy = dir.path().join(id);
        copy_dir(&root().join(&entry.path), &copy);
        entry.path = copy;
    }
    let manifest = dir.path().join("research.solution.json");
    std::fs::copy(examples.join("research.solution.json"), &manifest).unwrap();
    let mapping = dir.path().join("mapping.json");
    std::fs::write(&mapping, serde_json::to_vec(&map).unwrap()).unwrap();
    Lab {
        dir,
        manifest,
        mapping,
    }
}

/// The lab with the claim C-017, over a private copy of its data.
fn claims() -> Lab {
    let examples = root().join("docs/examples/experiments");
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("seed");
    copy_dir(&root().join("fixtures/seed"), &data);
    let mut map = mapping_of(&examples);
    for (id, entry) in map.iter_mut() {
        entry.path = if id == "seed-data" {
            data.clone()
        } else {
            root().join(&entry.path)
        };
    }
    let mapping = dir.path().join("mapping.json");
    std::fs::write(&mapping, serde_json::to_vec(&map).unwrap()).unwrap();
    Lab {
        dir,
        manifest: examples.join("history.solution.json"),
        mapping,
    }
}

fn window(lab: &Lab) -> Window {
    let mut app = PulseApp::with_state(None, Some(lab.dir.path().join("state.json")));
    app.open_solution(&lab.manifest, &lab.mapping);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1440., 960.))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(600) // a slow read keeps the spinner turning
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    expect(&mut h, START);
    h
}

fn has(h: &Window, text: &str) -> bool {
    h.query_all_by_label_contains(text).next().is_some()
}

/// Something with exactly this name is on screen.
fn shows(h: &Window, label: &str) -> bool {
    h.query_all_by_label(label).next().is_some()
}

fn expect(h: &mut Window, text: &str) {
    for _ in 0..400 {
        h.step();
        if has(h, text) {
            h.run();
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("\"{text}\" did not appear");
}

fn press(h: &mut Window, modifiers: Modifiers, key: Key) {
    h.key_press_modifiers(modifiers, key);
    h.run();
}

fn palette(h: &mut Window, query: &str) {
    press(h, Modifiers::COMMAND, Key::P);
    assert!(h.get_by_label("Search pages and commands").is_focused());
    h.event(egui::Event::Text(query.into()));
    h.run();
    press(h, Modifiers::NONE, Key::Enter);
    assert!(h.query_by_label("Search pages and commands").is_none());
}

fn choose(h: &mut Window, tab: &str) {
    h.get_by_label(tab).focus();
    h.run();
    press(h, Modifiers::NONE, Key::Enter);
}

fn is_front(h: &Window, tab: &str) -> bool {
    h.get_by_label(tab).accesskit_node().toggled() == Some(Toggled::True)
}

fn left(h: &Window, tab: &str) -> f32 {
    h.get_by_label(tab).rect().left()
}

fn check_again(h: &mut Window) {
    h.key_press(Key::F5);
    for _ in 0..400 {
        h.step();
        if !has(h, "Reading…") {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(!has(h, "Reading…"));
    h.run();
}

/// Start, the record Q-0001 and the lab overview, the overview in front; then the record's
/// file is removed and the lab is checked again.
fn check_again_without_the_record(lab: &Lab) -> Window {
    let mut h = window(lab);
    palette(&mut h, "Q-0001");
    assert!(shows(&h, RECORD));
    palette(&mut h, "Lab overview");
    assert!(is_front(&h, OVERVIEW));
    std::fs::remove_file(lab.dir.path().join("papers/questions/Q-0001.md")).unwrap();
    check_again(&mut h);
    h
}

#[test]
fn check_again_keeps_the_three_tabs_and_the_one_in_front() {
    let lab = claims();
    let mut h = window(&lab);
    palette(&mut h, "Lab overview");
    choose(&mut h, CLAIM);
    assert!(is_front(&h, CLAIM));

    check_again(&mut h);

    assert_eq!(h.query_all_by_label_contains("Tab · ").count(), 2);
    assert_eq!(h.query_all_by_label_contains("Claim tab · ").count(), 1);
    assert!(left(&h, START) < left(&h, CLAIM));
    assert!(left(&h, CLAIM) < left(&h, OVERVIEW));
    assert!(is_front(&h, CLAIM));
    assert!(!is_front(&h, START));
    assert!(!is_front(&h, OVERVIEW));
    assert!(!has(&h, CLOSED));
}

#[test]
fn check_again_closes_the_tab_of_a_removed_record_and_names_it() {
    let lab = records();
    let h = check_again_without_the_record(&lab);

    assert!(!shows(&h, RECORD));
    h.get_by_label(&format!("{CLOSED}: {RECORD}"));
    h.get_by_label(START);
    assert!(is_front(&h, OVERVIEW));
}

#[test]
fn check_again_brings_another_tab_forward_when_the_one_in_front_is_closed() {
    let lab = claims();
    let mut h = window(&lab);
    assert!(is_front(&h, CLAIM));
    // The data no longer matches the checksum its rule file declares.
    let data = lab.dir.path().join("seed/seed.csv");
    let text = std::fs::read_to_string(&data).unwrap();
    assert!(text.contains(OLD_ROW));
    std::fs::write(&data, text.replace(OLD_ROW, NEW_ROW)).unwrap();

    check_again(&mut h);

    assert!(!shows(&h, CLAIM));
    h.get_by_label(&format!("{CLOSED}: Claim C-017"));
    assert!(is_front(&h, START));
}

#[test]
fn check_again_closes_a_comparison_and_names_it() {
    let lab = records();
    let mut h = window(&lab);
    palette(&mut h, "Q-0001");
    palette(&mut h, "Compare");
    assert!(is_front(&h, COMPARE));

    check_again(&mut h);

    assert!(!shows(&h, COMPARE));
    h.get_by_label(&format!("{CLOSED}: Compare"));
    assert!(shows(&h, RECORD));
    assert!(is_front(&h, START));
}

#[test]
fn opening_another_lab_does_not_carry_the_tabs() {
    let first = records();
    let second = claims();
    let mut h = window(&first);
    palette(&mut h, "Q-0001");
    palette(&mut h, "Lab overview");

    h.state_mut()
        .open_solution(&second.manifest, &second.mapping);
    expect(&mut h, CLAIM);

    assert!(!shows(&h, OVERVIEW));
    assert!(!shows(&h, RECORD));
    assert!(!has(&h, CLOSED));
}

#[test]
fn the_closed_tabs_line_goes_when_the_person_moves_on() {
    let lab = records();
    let mut h = check_again_without_the_record(&lab);
    assert!(has(&h, CLOSED));

    check_again(&mut h);

    assert!(!has(&h, CLOSED));
    h.get_by_label(START);
    assert!(is_front(&h, OVERVIEW));
}
