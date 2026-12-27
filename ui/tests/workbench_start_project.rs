//! The Start page and the project pages say only what the lab's files hold.
use eframe::egui::{self, accesskit::Role, Key, Modifiers};
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness,
};
use pulse_ui::PulseApp;
use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

type Window = Harness<'static, PulseApp>;

/// The middle of a 1440 wide window: right of the tree, left of Details.
const PAGE: std::ops::Range<f32> = 364.0..1120.0;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

/// The demo lab after `change`, in a folder of its own; the folders named in `unmapped` are unset.
/// The window stays open over the returned manifest, so a test can change it and read again.
fn open(
    change: impl FnOnce(&mut Value),
    unmapped: &[&str],
) -> (tempfile::TempDir, PathBuf, Window) {
    open_over(change, unmapped, None)
}

/// As `open`, with one repository read from another folder.
fn open_over(
    change: impl FnOnce(&mut Value),
    unmapped: &[&str],
    moved: Option<(&str, &Path)>,
) -> (tempfile::TempDir, PathBuf, Window) {
    let examples = root().join("docs/examples/experiments");
    let mut lab: Value =
        serde_json::from_slice(&fs::read(examples.join("history.solution.json")).unwrap()).unwrap();
    change(&mut lab);
    let mut mapping: pulse::solution::Mapping =
        serde_json::from_slice(&fs::read(examples.join("local.json")).unwrap()).unwrap();
    for entry in mapping.values_mut() {
        entry.path = root().join(&entry.path);
    }
    mapping.retain(|repo, _| {
        !unmapped.contains(&repo.as_str())
            && lab["repositories"]
                .as_array()
                .unwrap()
                .iter()
                .any(|listed| listed["id"] == repo.as_str())
    });
    if let Some((repo, folder)) = moved {
        mapping.get_mut(repo).unwrap().path = folder.to_owned();
    }
    let temp = tempfile::tempdir().unwrap();
    let manifest = temp.path().join("lab.solution.json");
    let map = temp.path().join("local.json");
    fs::write(&manifest, serde_json::to_vec(&lab).unwrap()).unwrap();
    fs::write(&map, serde_json::to_vec(&mapping).unwrap()).unwrap();
    let mut app = PulseApp::new(None);
    app.open_solution(&manifest, &map);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1440., 1400.))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(30)
        .with_accessibility_check(false)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    for _ in 0..600 {
        h.step();
        // A lab with an unset folder opens on the setup page.
        if h.query_by_label("Local copies").is_some() && h.query_by_label("Palette").is_none() {
            h.get_by_label("Research").click();
            h.run();
        }
        if h.query_by_label("Palette").is_some() {
            h.run();
            // The bottom panel repeats headings of the pages.
            if h.query_by_label("Hide panel · Needs attention").is_some() {
                activate(&mut h, "Hide panel · Needs attention");
            }
            return (temp, manifest, h);
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("The window did not show the lab");
}

fn demo() -> (tempfile::TempDir, PathBuf, Window) {
    open(|_| {}, &[])
}

/// The demo lab with SEED as its only project.
fn only_seed(lab: &mut Value) {
    let keep = |list: &mut Value, key: &str, gone: &str| {
        list.as_array_mut()
            .unwrap()
            .retain(|item| item[key] != gone);
    };
    keep(&mut lab["repositories"], "id", "synapse-data");
    keep(&mut lab["experiments"], "id", "synapse-budget");
    keep(&mut lab["nodes"], "id", "synapse");
    lab["nodes"][0]["children"] = serde_json::json!(["seed"]);
}

fn no_synapse_experiment(lab: &mut Value) {
    lab["experiments"]
        .as_array_mut()
        .unwrap()
        .retain(|item| item["id"] != "synapse-budget");
}

fn activate(h: &mut Window, label: &str) {
    h.query_all_by_label(label)
        .find(|node| matches!(node.accesskit_node().role(), Role::Button | Role::Link))
        .unwrap_or_else(|| panic!("No control {label}"))
        .focus();
    h.run();
    h.key_press(Key::Enter);
    h.run();
}

fn start(h: &mut Window) {
    activate(h, "Tab · Start");
}

fn lab_overview(h: &mut Window) {
    h.key_press_modifiers(Modifiers::COMMAND, Key::P);
    h.run();
    h.event(egui::Event::Text("Lab overview".into()));
    h.run();
    h.key_press(Key::Enter);
    h.run();
}

/// SEED is 0 and SYNAPSE is 1, in the order of the lab file.
fn project(h: &mut Window, index: usize) {
    lab_overview(h);
    h.query_all_by_label("Open project")
        .nth(index)
        .expect("Open project")
        .focus();
    h.run();
    h.key_press(Key::Enter);
    h.run();
}

fn on_page(h: &Window, label: &str) -> Vec<egui::Rect> {
    h.query_all_by_label(label)
        .map(|node| node.rect())
        .filter(|rect| PAGE.contains(&rect.center().x))
        .collect()
}

fn once(h: &Window, label: &str) -> egui::Rect {
    let places = on_page(h, label);
    assert_eq!(places.len(), 1, "{label}: {places:?}");
    places[0]
}

fn links(h: &Window, label: &str) -> usize {
    h.query_all_by_role_and_label(Role::Link, label).count()
}

/// The number of the counter at the head of Start that ends with `words`.
fn counter(h: &Window, words: &str) -> usize {
    let found: Vec<usize> = h
        .query_all_by_label_contains(words)
        .filter_map(|node| {
            let node = node.accesskit_node();
            let label = node.label().or_else(|| node.value())?;
            label.strip_suffix(words)?.trim().parse().ok()
        })
        .collect();
    assert_eq!(found.len(), 1, "{words}: {found:?}");
    found[0]
}

#[test]
fn start_in_a_lab_with_one_project_names_it_and_its_made_up_data() {
    let (_temp, _, mut h) = open(only_seed, &[]);
    start(&mut h);
    h.get_by_label("Your project: SEED — made-up test data");
    h.get_by_label("This project uses made-up test data.");
    h.get_by_label("? checks out of date");
}

#[test]
fn start_says_nothing_about_made_up_data_where_no_history_says_so() {
    let (_temp, _, mut h) = open(
        |lab| {
            only_seed(lab);
            lab["experiments"][0]
                .as_object_mut()
                .unwrap()
                .remove("history");
        },
        &[],
    );
    start(&mut h);
    h.get_by_label("Your project: SEED");
    assert!(h
        .query_by_label("This project uses made-up test data.")
        .is_none());
}

#[test]
fn start_names_the_project_of_the_last_page_and_counts_only_for_it() {
    let (_temp, _, mut h) = demo();
    // A page of no project: the head is about the whole lab.
    lab_overview(&mut h);
    start(&mut h);
    h.get_by_label("Your lab: SEED + SYNAPSE · projects: 2");
    h.get_by_label("? checks out of date");
    let lab = (
        counter(&h, "things are missing"),
        counter(&h, "need your decision"),
    );

    let mut of = |index, head: &str| {
        project(&mut h, index);
        start(&mut h);
        h.get_by_label(head);
        h.get_by_label("? checks out of date in the lab");
        (
            counter(&h, "things are missing"),
            counter(&h, "need your decision"),
        )
    };
    let seed = of(0, "Your project: SEED — made-up test data");
    let synapse = of(1, "Your project: SYNAPSE");
    assert_eq!((seed.0 + synapse.0, seed.1 + synapse.1), lab);
    assert!(synapse.1 > 0 && seed.1 > 0);
}

#[test]
fn the_unknown_out_of_date_count_says_why_on_hover() {
    let (_temp, _, mut h) = demo();
    start(&mut h);
    let why = "Not known: no check database is open";
    assert!(h.query_by_label(why).is_none());
    h.get_by_label("? checks out of date in the lab").hover();
    for _ in 0..90 {
        h.step();
    }
    h.get_by_label(why);
}

#[test]
fn where_you_left_off_says_the_claim_and_lists_the_open_pages_without_start() {
    let (_temp, _, mut h) = demo();
    start(&mut h);
    h.get_by_label("Opens Claim C-017 · version 2");
    // With its version as the last page, in the words of its tab among the open ones.
    assert_eq!(links(&h, "Claim C-017 · version 2"), 1);
    assert_eq!(links(&h, "Claim C-017"), 1);
    h.get_by_label("Open pages");
    assert_eq!(links(&h, "Start"), 0);
    assert!(h.query_by_label_contains("point S0").is_none());
    h.query_all_by_role_and_label(Role::Link, "Claim C-017 · version 2")
        .next()
        .unwrap()
        .focus();
    h.run();
    h.key_press(Key::Enter);
    h.run();
    h.get_by_label("Claim tab · C-017@2");
    assert!(h.query_by_label("Open pages").is_none());
}

#[test]
fn a_saved_point_is_named_and_its_row_goes_with_the_page() {
    // SYNAPSE reads a copy of its data, which the test then changes.
    let data = tempfile::tempdir().unwrap();
    for name in ["manifest.json", "synapse.csv"] {
        fs::copy(
            root().join("fixtures/synapse").join(name),
            data.path().join(name),
        )
        .unwrap();
    }
    let (_temp, _, mut h) = open_over(|_| {}, &[], Some(("synapse-data", data.path())));
    project(&mut h, 1);
    activate(&mut h, "S002: took 16 ms, allowed 12 ms");
    h.get_by_label("Tab · Measurements · S002");
    start(&mut h);
    assert_eq!(links(&h, "Measurements · point S002"), 1);
    // Among the open pages in the words of its tab, and again under "Recent".
    assert_eq!(links(&h, "Measurements · S002"), 2);

    // The data no longer fit their description, so the point's page goes with the next read.
    let csv = data.path().join("synapse.csv");
    let mut rows = fs::read_to_string(&csv).unwrap();
    rows.push('\n');
    fs::write(&csv, rows).unwrap();
    h.key_press(Key::F5);
    h.step();
    for _ in 0..600 {
        h.step();
        // The tabs are not drawn while the files are read.
        if h.query_by_label("Tab · Start").is_some()
            && h.query_by_label("Tab · Measurements · S002").is_none()
            && h.query_by_label("Reading…").is_none()
        {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    h.run();
    start(&mut h);
    h.get_by_label("Where you left off");
    assert_eq!(links(&h, "Measurements · point S002"), 0);
    assert_eq!(links(&h, "Measurements · S002"), 0);
}

#[test]
fn project_pills_follow_the_title_with_the_state_first() {
    let (_temp, _, mut h) = demo();
    project(&mut h, 0);
    let title = once(&h, "Project SEED");
    let state = once(&h, "Its claim is challenged");
    let made_up = once(&h, "Made-up test data");
    assert!(title.right() <= state.left() && state.right() <= made_up.left());
    assert!((title.center().y - made_up.center().y).abs() < 8.0);
    assert!(on_page(&h, "Cannot be read: a folder is missing").is_empty());
    assert!(on_page(&h, "C-017, version 2: a result disagrees").is_empty());

    project(&mut h, 1);
    let title = once(&h, "Project SYNAPSE");
    let state = once(&h, "1 point is over the limit");
    assert!(title.right() <= state.left());
    assert!(on_page(&h, "Made-up test data").is_empty());
}

#[test]
fn what_the_data_says_stands_for_decisions_that_are_only_points_over_the_limit() {
    let (_temp, _, mut h) = demo();
    project(&mut h, 1);
    let claimed = once(&h, "What is claimed");
    let tested = once(&h, "How it is tested");
    let point = once(&h, "S002: took 16 ms, allowed 12 ms");
    assert!(claimed.bottom() <= point.top() && point.bottom() <= tested.top());
    assert!(!on_page(&h, "What the data says").is_empty());
    assert!(on_page(&h, "Needs your decision").is_empty());
    activate(&mut h, "S002: took 16 ms, allowed 12 ms");
    h.get_by_label("Tab · Measurements · S002");

    // SEED has other decisions waiting too, so it keeps their card.
    project(&mut h, 0);
    once(&h, "Needs your decision");
    assert!(on_page(&h, "What the data says").is_empty());
}

#[test]
fn a_project_whose_folder_is_missing_says_what_cannot_be_read() {
    let (_temp, _, mut h) = open(|_| {}, &["synapse-data"]);
    project(&mut h, 1);
    once(&h, "Cannot be read: a folder is missing");
    once(&h, "What is claimed");
    once(
        &h,
        "PULSE cannot read the claim while the folder is missing.",
    );
    once(&h, "The claim, the data and the checks of this project are in that folder, so PULSE cannot show them. The question and the method are in the lab file.");
    assert!(on_page(&h, "Needs your decision").is_empty());
    assert!(on_page(&h, "Nothing is waiting for your decision").is_empty());
    assert!(on_page(&h, "Unavailable sources").is_empty());

    project(&mut h, 0);
    assert!(on_page(&h, "Cannot be read: a folder is missing").is_empty());
}

#[test]
fn a_project_without_experiments_is_not_called_unreadable() {
    let (_temp, _, mut h) = open(no_synapse_experiment, &["synapse-data"]);
    project(&mut h, 1);
    once(&h, "Cannot be fully read: a folder is missing");
    assert!(on_page(&h, "Cannot be read: a folder is missing").is_empty());
    assert!(on_page(&h, "What is claimed").is_empty());
}

/// Selects the tree row and counts the places in Details that say its name.
fn said_in_details(h: &mut Window, row: &str) -> usize {
    h.query_all_by_role_and_label(Role::Button, row)
        .find(|node| node.rect().center().x < PAGE.start)
        .unwrap_or_else(|| panic!("No tree row {row}"))
        .focus();
    h.run();
    h.key_press(Key::Enter);
    h.run();
    h.query_all_by_label(row)
        .filter(|node| node.rect().center().x > PAGE.end)
        .count()
}

#[test]
fn data_that_cannot_be_read_stays_in_the_tree_under_one_name() {
    let (_temp, _, mut h) = open(|_| {}, &["synapse-data"]);
    project(&mut h, 1);
    assert!(said_in_details(&mut h, "synapse.csv") > 0);

    let (_temp, _, mut h) = open(
        |lab| lab["experiments"][1]["data"] = serde_json::json!({"name": "Latency table"}),
        &["synapse-data"],
    );
    project(&mut h, 1);
    assert!(said_in_details(&mut h, "Latency table") > 0);
}
