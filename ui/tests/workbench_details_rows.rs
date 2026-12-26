//! The rows of the Details panel for a folder, a file, a point, a result, the lab and a project,
//! and the order of the files in the Files tree.
use eframe::egui::{self, accesskit::Role, Key, Modifiers};
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness, Node,
};
use pulse::solution::{digest, Mapping};
use pulse_ui::PulseApp;
use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

type Window = Harness<'static, PulseApp>;

/// The Details panel is this wide at the right of the window; the tree is this wide at the left.
const DETAILS: f32 = 330.0;
const TREE: f32 = 370.0;
const FOLD: &str = "Session, checksums and files";
const OVER_LIMIT: &str = "Point S013 is over the limit";

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn examples() -> PathBuf {
    root().join("docs/examples/experiments")
}

fn mapping() -> Mapping {
    let mut mapping: Mapping =
        serde_json::from_slice(&fs::read(examples().join("local.json")).unwrap()).unwrap();
    for entry in mapping.values_mut() {
        entry.path = root().join(&entry.path);
    }
    mapping
}

/// A lab file in a 1440 by 900 window.
fn open(manifest: &Path, mapping: &Mapping) -> Window {
    let temp = tempfile::tempdir().unwrap();
    let map = temp.path().join("local.json");
    fs::write(&map, serde_json::to_vec(mapping).unwrap()).unwrap();
    let mut app = PulseApp::new(None);
    app.open_solution(manifest, &map);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1440., 900.))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(30)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    for _ in 0..400 {
        h.step();
        if h.query_by_label("Local copies").is_some() && h.query_by_label("Palette").is_none() {
            h.get_by_label("Research").click();
            h.run();
        }
        if h.query_by_label("Palette").is_some() {
            h.run();
            return h;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("Workbench did not mount the solution");
}

fn demo(mapping: &Mapping) -> Window {
    open(&examples().join("history.solution.json"), mapping)
}

/// A copy of the SEED folder that a test may change, mapped in place of the fixture.
fn copied_seed(temp: &Path, mapping: &mut Mapping) -> PathBuf {
    let data = temp.join("seed");
    fs::create_dir(&data).unwrap();
    for entry in fs::read_dir(root().join("fixtures/seed")).unwrap() {
        let entry = entry.unwrap();
        fs::copy(entry.path(), data.join(entry.file_name())).unwrap();
    }
    mapping.get_mut("seed-data").unwrap().path = data.clone();
    data
}

fn bare_digest(path: &Path) -> String {
    let full = digest(&fs::read(path).unwrap());
    full.rsplit(':').next().unwrap().to_owned()
}

/// The demo data with a description of its columns beside the CSV.
fn described(temp: &Path) -> Mapping {
    let mut mapping = mapping();
    let data = copied_seed(temp, &mut mapping);
    let description = serde_json::json!({
        "pulse": "data-v1",
        "name": "seed",
        "title": "Scan over a grid",
        "path": "seed.csv",
        "format": "csv",
        "hash": format!("sha256:{}", bare_digest(&data.join("seed.csv"))),
        "schema": {
            "fields": [
                {"name": "id", "type": "string", "title": "name of the point"},
                {"name": "s", "type": "number", "unit": "1", "title": "scan parameter"},
                {"name": "observed", "type": "number", "unit": "1", "title": "measured value"},
                {"name": "grid", "type": "string", "title": "which grid the point belongs to"}
            ],
            "missingValues": [""]
        },
        "shape": {"kind": "series", "x": "s", "y": ["observed"], "group": "grid"}
    });
    fs::write(data.join("seed.data.json"), description.to_string()).unwrap();
    mapping
}

fn button<'a>(h: &'a Window, label: &'a str) -> Node<'a> {
    h.query_all_by_label(label)
        .filter(|node| node.accesskit_node().role() == Role::Button)
        .min_by(|a, b| a.rect().left().total_cmp(&b.rect().left()))
        .unwrap_or_else(|| panic!("No button named {label}"))
}

fn click(h: &mut Window, label: &str) {
    button(h, label).scroll_to_me();
    h.run();
    button(h, label).click();
    h.run();
}

fn key(h: &mut Window, key: Key) {
    h.key_press(key);
    h.run();
}

/// The tree filter is typed in Find; the Lab tree then shows the matching rows.
fn filter(h: &mut Window, value: &str) {
    click(h, "Find panel");
    h.get_by_label("Filter tree").focus();
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    h.event(egui::Event::Text(value.into()));
    h.run();
    click(h, "Lab panel");
}

/// A click on a file row of the Files tree: the file is chosen and its Details stand open.
fn choose_file(h: &mut Window, name: &str) {
    click(h, "Files");
    filter(h, name);
    click(h, name);
    h.run();
}

/// The row of a folder in the Files tree, chosen with the keyboard.
fn choose_folder(h: &mut Window, name: &str) {
    click(h, "Files");
    filter(h, name);
    button(h, name).focus();
    h.run();
    key(h, Key::ArrowRight);
}

fn in_details<'a>(h: &'a Window, label: &'a str) -> Vec<Node<'a>> {
    let left = h.ctx.content_rect().right() - DETAILS;
    h.query_all_by_label(label)
        .filter(|node| node.rect().left() >= left)
        .collect()
}

/// The height at which the Details panel says this, once.
fn said(h: &Window, label: &str) -> f32 {
    let found = in_details(h, label);
    assert_eq!(found.len(), 1, "{label}");
    found[0].rect().top()
}

fn not_said(h: &Window, label: &str) {
    assert!(in_details(h, label).is_empty(), "{label}");
}

/// The one line of Details that holds these words.
fn line(h: &Window, words: &str) -> String {
    let left = h.ctx.content_rect().right() - DETAILS;
    let found: Vec<_> = h
        .query_all_by_label_contains(words)
        .filter(|node| node.rect().left() >= left)
        .filter_map(|node| {
            let node = node.accesskit_node();
            node.label().or_else(|| node.value())
        })
        .collect();
    assert_eq!(found.len(), 1, "{words}: {found:?}");
    found[0].clone()
}

type Ink = (egui::Color32, egui::Color32, Option<egui::Color32>);

/// Words the window painted, where, and in what colour. The grey words of a tree row and the
/// words on a button with its own accessible name are only painted.
fn painted(h: &Window) -> Vec<(String, egui::Pos2, Ink)> {
    fn walk(shape: &egui::Shape, out: &mut Vec<(String, egui::Pos2, Ink)>) {
        match shape {
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| walk(shape, out)),
            egui::Shape::Text(text) => {
                let job = &text.galley.job;
                let color = job
                    .sections
                    .first()
                    .map_or(egui::Color32::PLACEHOLDER, |section| section.format.color);
                let ink = (color, text.fallback_color, text.override_text_color);
                out.push((job.text.clone(), text.pos, ink));
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &h.output().shapes {
        walk(&clipped.shape, &mut out);
    }
    out
}

#[test]
fn a_folder_says_its_name_one_sentence_and_its_state_and_has_no_peek_button() {
    let mut h = demo(&mapping());
    choose_folder(&mut h, "seed-data");
    said(&h, "Folder in SEED");
    let name = said(&h, "seed-data");
    let sentence = said(
        &h,
        "The main folder of the project. Its data are in the same place.",
    );
    let state = said(&h, "Found");
    let rows = said(&h, "On this computer");
    assert!(name < sentence && sentence < state && state < rows);
    not_said(&h, "Main · Data");
    not_said(&h, "Peek");
    // The quick look is the tool in the head of the panel, and only that.
    assert_eq!(h.query_all_by_label("Peek selected item").count(), 1);
    said(&h, "Show its files");
}

#[test]
fn a_data_file_says_its_rows_and_fingerprint_and_folds_the_technical_lines() {
    let mut h = demo(&mapping());
    choose_file(&mut h, "seed.csv");
    let name = said(&h, "seed.csv");
    let sentence = said(&h, "PULSE reads the measured values from this file.");
    let state = said(&h, "Matches its description");
    let rows = said(&h, "Rows");
    assert!(name < sentence && sentence < state && state < rows);
    said(&h, "17");
    said(&h, "Fingerprint");
    said(&h, "4542a486…");
    // No description of the data: no row of columns.
    not_said(&h, "Columns");
    said(&h, "is → Data set D-031");
    not_said(&h, "Dataset · D-031@1");
    not_said(&h, "Setup");
    assert_eq!(h.query_all_by_label("Open source setup").count(), 0);

    not_said(&h, "seed · seed-data / seed.csv");
    not_said(&h, "Source available in this read");
    h.get_by_label(FOLD).scroll_to_me();
    h.run();
    h.get_by_label(FOLD).click();
    h.run();
    said(&h, "seed · seed-data / seed.csv");
    said(&h, "Source available in this read");
    line(&h, "File stamp · ");
    line(&h, "Folder · ");

    let chart = "Open the chart and table";
    assert_eq!(in_details(&h, chart).len(), 1);
    assert_eq!(
        in_details(&h, chart)[0].accesskit_node().role(),
        Role::Button
    );
    click(&mut h, chart);
    assert!(h
        .query_all_by_label_contains("Tab · Measurements")
        .next()
        .is_some());
}

#[test]
fn a_described_data_file_names_its_columns() {
    let temp = tempfile::tempdir().unwrap();
    let mut h = demo(&described(temp.path()));
    choose_file(&mut h, "seed.csv");
    said(&h, "Columns");
    said(&h, "id, s, observed, grid");
}

#[test]
fn files_stand_in_the_order_of_their_use_and_an_unused_one_says_so() {
    let mut h = demo(&mapping());
    click(&mut h, "Files");
    for row in ["SEED", "seed-data"] {
        let toggle = format!("Expand {row}");
        if h.query_by_label(&toggle).is_some() {
            click(&mut h, &toggle);
        }
    }
    let folder = button(&h, "seed-data").rect().top();
    let row = |name: &str| {
        h.query_all_by_label(name)
            .filter(|node| node.accesskit_node().role() == Role::Button)
            .filter(|node| node.rect().left() < TREE && node.rect().top() > folder)
            .map(|node| node.rect())
            .min_by(|a, b| a.top().total_cmp(&b.top()))
            .unwrap_or_else(|| panic!("No row {name}"))
    };
    let order = ["manifest.json", "seed.csv", "history.json", "expected.json"].map(row);
    assert!(order.windows(2).all(|pair| pair[0].top() < pair[1].top()));

    let words = painted(&h);
    let beside = |row: egui::Rect, text: &str| {
        words
            .iter()
            .find(|(found, at, _)| {
                found == text && at.x < TREE && row.y_range().contains(at.y + 6.0)
            })
            .map(|(_, _, ink)| *ink)
    };
    assert!(beside(order[3], "not used").is_some());
    for used in &order[..3] {
        assert!(beside(*used, "not used").is_none());
    }
    // The unused file is greyed: its name has another colour than the name of a used one.
    assert_ne!(
        beside(order[3], "expected.json").unwrap(),
        beside(order[2], "history.json").unwrap()
    );
}

#[test]
fn an_unused_file_says_that_nothing_reads_it() {
    let mut h = demo(&mapping());
    click(&mut h, "Files");
    filter(&mut h, "expected.json");
    button(&h, "expected.json").click();
    h.run();
    said(&h, "No known use in this project");
}

/// The measurements page of S013, opened from its row in the panel "Needs attention".
fn open_point(h: &mut Window) {
    h.key_press_modifiers(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::M);
    h.run();
    h.query_all_by_label_contains(OVER_LIMIT)
        .filter(|node| matches!(node.accesskit_node().role(), Role::Button | Role::Link))
        .max_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
        .expect("the row of the point over the limit")
        .focus();
    h.run();
    key(h, Key::Enter);
    h.get_by_label("Tab · Measurements · S013");
}

#[test]
fn a_point_says_where_it_stands_its_table_row_and_its_data_set() {
    let mut h = demo(&mapping());
    open_point(&mut h);
    said(&h, "Point in SEED");
    said(&h, "over the limit");
    let name = said(&h, "Point S013");
    let sentence = said(&h, "The one point of the fine view over the limit.");
    assert!(name < sentence);
    // The heads and numbers are those of the measurements table.
    let values = line(&h, "Measured: ");
    assert!(values.starts_with("s: 0.0125 · Measured: "), "{values}");
    // Rounded to read: the sixteen figures of the file stay in the table.
    assert!(values.contains("Measured: 1.01602 · "), "{values}");
    assert!(values.contains(" · exp(s): 1.01258 · "), "{values}");
    assert!(values.contains(" · Difference, %: +0.3"), "{values}");
    said(&h, "Version");
    said(&h, "data set D-031");
    said(&h, "on the views: fine");
    let limit = line(&h, "against a limit of");
    assert!(limit.ends_with("% against a limit of 0.2 %"), "{limit}");
    assert_eq!(limit.matches('%').count(), 2, "{limit}");
    not_said(&h, "Allowed");
    not_said(&h, "Grid");
}

#[test]
fn a_point_of_described_data_names_the_axis_as_the_chart_does() {
    let temp = tempfile::tempdir().unwrap();
    let mut h = demo(&described(temp.path()));
    open_point(&mut h);
    let values = line(&h, "Measured: ");
    assert!(
        values.starts_with("scan parameter = 0.0125 1 · Measured: "),
        "{values}"
    );
}

/// A result chosen in the tree and not opened.
fn choose_result(h: &mut Window, id: &str) {
    filter(h, id);
    click(h, id);
    h.run();
}

#[test]
fn a_result_says_no_version_its_run_and_what_it_says_about_the_claim() {
    let mut h = demo(&mapping());
    choose_result(&mut h, "F-057");
    said(&h, "Result in SEED");
    said(&h, "disagrees with claim C-017, version 2");
    let title = said(&h, "View fine: S013 over the limit");
    let sentence = said(&h, "Point S013 is over the limit: 0.34%, limit 0.2%");
    assert!(title < sentence && sentence < said(&h, "Version"));
    said(&h, "Version");
    said(&h, "no version");
    said(
        &h,
        "a result of the run RUN-041 (fine), which is only described",
    );
    said(&h, "point S013");
    assert_eq!(
        h.query_all_by_label_contains("Separate confirmation?")
            .filter(|node| node.rect().left() >= h.ctx.content_rect().right() - DETAILS)
            .count(),
        0
    );
}

#[test]
fn a_result_of_an_earlier_version_keeps_its_role_version_and_note() {
    let temp = tempfile::tempdir().unwrap();
    let mut mapping = mapping();
    let data = copied_seed(temp.path(), &mut mapping);
    let history = data.join("history.json");
    let before = bare_digest(&history);
    let text = fs::read_to_string(&history).unwrap();
    let from = r#"["F-042","supports","C-017@2""#;
    assert!(text.contains(from));
    fs::write(
        &history,
        text.replace(from, r#"["F-042","supports","C-017@1""#),
    )
    .unwrap();
    let lab = fs::read_to_string(examples().join("history.solution.json")).unwrap();
    assert!(lab.contains(&before));
    let manifest = temp.path().join("lab.json");
    fs::write(&manifest, lab.replace(&before, &bare_digest(&history))).unwrap();

    let mut h = open(&manifest, &mapping);
    choose_result(&mut h, "F-042");
    said(&h, "supports claim C-017, version 1");
    said(&h, "sampled subset only");
}

#[test]
fn a_folder_that_is_not_there_says_what_stops_working_and_offers_to_find_it() {
    let temp = tempfile::tempdir().unwrap();
    let mut mapping = mapping();
    mapping.get_mut("synapse-data").unwrap().path = temp.path().join("absent");
    let mut h = demo(&mapping);
    choose_folder(&mut h, "synapse-data");
    said(&h, "Folder in SYNAPSE");
    said(
        &h,
        "PULSE did not find the folder synapse-data. Nothing was deleted: show PULSE where it is now.",
    );
    said(&h, "Not found");
    // One wording for it: neither the old line nor the system's own words.
    not_said(&h, "Source unavailable");
    said(&h, "Looked in");
    said(&h, "What stops working");
    said(&h, "claim, data and checks of SYNAPSE");
    not_said(&h, "Also used by");
    not_said(&h, "Show its files");
    let right = h.ctx.content_rect().right() - DETAILS;
    assert!(painted(&h)
        .iter()
        .any(|(words, at, _)| words == "Find the folder…" && at.x >= right));
    assert_eq!(
        button(&h, "Open source setup").accesskit_node().role(),
        Role::Button
    );
    click(&mut h, "Open source setup");
    h.get_by_label("Local copies");
}

#[test]
fn a_folder_never_chosen_says_so() {
    let mut mapping = mapping();
    assert!(mapping.remove("synapse-data").is_some());
    let mut h = demo(&mapping);
    choose_folder(&mut h, "synapse-data");
    said(
        &h,
        "No folder is chosen for synapse-data yet. Show PULSE where it is.",
    );
    said(&h, "On this computer");
    said(&h, "no folder chosen");
    said(&h, "What stops working");
}

#[test]
fn the_details_of_the_lab_name_its_lab_file() {
    let mut h = demo(&mapping());
    click(&mut h, "Open lab overview");
    h.get_by_label("Tab · Lab overview");
    said(&h, "Projects");
    said(&h, "Folders found");
    said(&h, "2 of 2");
    said(&h, "Lab file");
    said(&h, "history.solution.json");
}

#[test]
fn a_project_says_its_states_after_its_question() {
    let mut h = demo(&mapping());
    click(&mut h, "SEED");
    let question = said(
        &h,
        "Does evaluating the intermediate grid points change the conclusion about the residual limit?",
    );
    let state = said(&h, "Its claim is challenged");
    let rows = said(&h, "Needs your decision");
    assert!(question < state && state < rows);
    said(&h, "Missing information");
    said(&h, "Checks of this project");
    said(&h, "Data");
    said(&h, "17 points, made-up test data");
    not_said(&h, "Decisions waiting");
    // A challenged project says that, not the count of points beside it.
    not_said(&h, "1 point is over the limit");

    click(&mut h, "SYNAPSE");
    said(&h, "1 point is over the limit");
    not_said(&h, "Its claim is challenged");
}

#[test]
fn a_chosen_project_keeps_the_buttons_to_its_overview_and_files() {
    let mut h = demo(&mapping());
    click(&mut h, "SEED");
    said(&h, "Open the overview");
    said(&h, "Show its files");
}

#[test]
fn a_data_set_of_one_file_has_the_rows_of_that_file() {
    let mut h = demo(&mapping());
    choose_result(&mut h, "D-031@1");
    said(&h, "seed.csv");
    said(&h, "Rows");
    said(&h, "Fingerprint");
}

#[test]
fn an_experiment_says_its_rule_and_runs_in_rows_and_its_links_in_words() {
    let mut h = demo(&mapping());
    choose_result(&mut h, "seed-grid");
    said(&h, "Rule");
    said(&h, "Runs");
    said(&h, "2, only described");
    said(&h, "answers → Question Q-grid");
    said(&h, "uses → Data set D-031");
    said(&h, "checks → Claim C-017, version 2");
    not_said(&h, "exp-v1 · Read threshold 0.2 %");
}

#[test]
fn the_legend_of_the_tree_names_a_missing_folder_only_when_one_is_missing() {
    let h = demo(&mapping());
    assert!(h.query_all_by_label("to decide").next().is_some());
    assert_eq!(h.query_all_by_label("folder missing").count(), 0);

    let mut mapping = mapping();
    assert!(mapping.remove("synapse-data").is_some());
    let h = demo(&mapping);
    assert_eq!(h.query_all_by_label("folder missing").count(), 1);
}
