//! The Checks tree, the list of check results, out-of-date checks, the hand-over card and the Log
//! (issue #61).
mod menu_line;
use eframe::egui::{self, accesskit::Role, Color32, Key, Modifiers, Rect, Shape};
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness, Node,
};
use pulse::{
    solution::{digest, Mapping, Workspace},
    verification::{Action, FrozenSample, Outcome, Task, VerificationStore},
};
use pulse_ui::PulseApp;
use std::{
    path::{Path, PathBuf},
    time::Duration,
};
use tempfile::TempDir;

type Window = Harness<'static, PulseApp>;

const OLD_ROW: &str = "S013,0.0125,1.0160212182758726,fine";
/// exp(0.0125) * 1.005, so the difference becomes +0.5 %.
const NEW_ROW: &str = "S013,0.0125,1.0176413437983374,fine";
/// The left panel ends here and the bottom panel begins; Details starts at the other one.
const LEFT_END: f32 = 380.0;
const RIGHT_START: f32 = 1120.0;
const QUEUE_AGAIN: &str = "Run the check again on the current data";
const SOURCES: &str = "Session, checksums and files";
const BODY: &str = "Recomputed by PULSE from";

struct Files {
    dir: TempDir,
    manifest: PathBuf,
    mapping: PathBuf,
    database: PathBuf,
    data: PathBuf,
}

/// A private copy of the SEED data and a check of S013 that was run on it.
fn files() -> Files {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("seed");
    std::fs::create_dir(&data).unwrap();
    for entry in std::fs::read_dir(root.join("fixtures/seed")).unwrap() {
        let entry = entry.unwrap();
        std::fs::copy(entry.path(), data.join(entry.file_name())).unwrap();
    }
    let manifest = root.join("docs/examples/experiments/history.solution.json");
    let mut map: Mapping = serde_json::from_slice(
        &std::fs::read(root.join("docs/examples/experiments/local.json")).unwrap(),
    )
    .unwrap();
    for (id, entry) in map.iter_mut() {
        entry.path = if id == "seed-data" {
            data.clone()
        } else {
            root.join(&entry.path)
        };
    }
    let mapping = dir.path().join("mapping.json");
    std::fs::write(&mapping, serde_json::to_vec(&map).unwrap()).unwrap();
    let database = dir.path().join("checks.sqlite");

    let workspace = Workspace::load(std::fs::read_to_string(&manifest).unwrap(), &map).unwrap();
    let target = FrozenSample::from_experiment(&workspace, "seed-grid", "fine", "S013").unwrap();
    let mut store = VerificationStore::open(&database).unwrap();
    let queue = Action::Queue {
        target: Box::new(target),
        requested_by: "Test analyst".into(),
    };
    let Outcome::Queued { task, attempt } = store.execute("queue", &queue).unwrap() else {
        panic!("expected a queued task");
    };
    let run = Action::Run {
        task: task.clone(),
        attempt: attempt.clone(),
    };
    store.execute("run", &run).unwrap();
    let propose = Action::Propose {
        task,
        attempt,
        author: "Test analyst".into(),
    };
    store.execute("propose", &propose).unwrap();

    Files {
        dir,
        manifest,
        mapping,
        database,
        data,
    }
}

fn replace(path: &Path, from: &str, to: &str) {
    let text = std::fs::read_to_string(path).unwrap();
    assert!(text.contains(from), "{from} not in {}", path.display());
    std::fs::write(path, text.replace(from, to)).unwrap();
}

/// The data file alone: the rule file still names the old bytes, so nothing can be recalculated.
fn change_data(files: &Files) {
    replace(&files.data.join("seed.csv"), OLD_ROW, NEW_ROW);
}

/// The data file and the checksum the rule file declares for it.
fn change_data_and_its_checksum(files: &Files) {
    let csv = files.data.join("seed.csv");
    let before = std::fs::read(&csv).unwrap();
    change_data(files);
    let after = std::fs::read(&csv).unwrap();
    let bare = |bytes: &[u8]| digest(bytes).rsplit(':').next().unwrap().to_owned();
    replace(
        &files.data.join("manifest.json"),
        &bare(&before),
        &bare(&after),
    );
}

fn stored(files: &Files) -> Vec<Task> {
    VerificationStore::open_read_only(&files.database)
        .unwrap()
        .tasks()
        .unwrap()
}

fn window(files: &Files) -> Window {
    let mut app = PulseApp::with_state(None, Some(files.dir.path().join("state.json")));
    app.open_solution(&files.manifest, &files.mapping);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1440., 1400.))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(600) // a slow read keeps the spinner turning
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    expect(&mut h, "Palette");
    h
}

fn has(h: &Window, text: &str) -> bool {
    h.query_all_by_label_contains(text).next().is_some()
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

fn is_control(node: &Node<'_>) -> bool {
    matches!(node.accesskit_node().role(), Role::Button | Role::Link)
}

fn words(node: &Node<'_>) -> String {
    let node = node.accesskit_node();
    node.label().or_else(|| node.value()).unwrap_or_default()
}

fn click(h: &mut Window, label: &str) {
    menu_line::reveal(h, label);
    h.query_all_by_label(label)
        .find(is_control)
        .unwrap_or_else(|| panic!("No control \"{label}\""))
        .focus();
    h.run();
    h.key_press(Key::Enter);
    h.run();
}

fn type_into(h: &mut Window, name: &str, text: &str) {
    h.query_all_by_label(name)
        .find(|node| node.accesskit_node().role() == Role::TextInput)
        .unwrap_or_else(|| panic!("No editor \"{name}\""))
        .focus();
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    if text.is_empty() {
        h.key_press(Key::Backspace);
    } else {
        h.event(egui::Event::Text(text.into()));
    }
    h.run();
}

fn palette(h: &mut Window, query: &str) {
    h.key_press_modifiers(Modifiers::COMMAND, Key::P);
    h.run();
    assert!(h.get_by_label("Search pages and commands").is_focused());
    h.event(egui::Event::Text(query.into()));
    h.run();
    h.key_press(Key::Enter);
    h.run();
}

fn load_tasks(h: &mut Window, files: &Files) {
    click(h, "Checks");
    type_into(h, "Local SQLite file", files.database.to_str().unwrap());
    type_into(h, "Your name", "Test reviewer");
    click(h, "Load tasks");
    expect(h, "Test analyst");
    click(h, "Research");
}

fn checks_panel(h: &mut Window) {
    palette(h, "Show panel · Checks");
    expect(h, "Recomputed from the files");
}

fn bottom_panel(h: &mut Window, title: &str) {
    palette(h, &format!("Show panel · {title}"));
    expect(h, &format!("Panel tab · {title}"));
}

fn reread(h: &mut Window) {
    h.key_press(Key::F5);
    for _ in 0..400 {
        h.step();
        if !has(h, "Reading…") {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    h.run();
}

/// The window on a lab whose data changed after its one saved check, with the database read.
fn changed(files: &Files, change: fn(&Files)) -> Window {
    let mut h = window(files);
    load_tasks(&mut h, files);
    change(files);
    reread(&mut h);
    load_tasks(&mut h, files);
    checks_panel(&mut h);
    expect(&mut h, "Local check database:");
    h
}

/// The boxes of the things in the left panel whose words hold `text`.
fn left(h: &Window, text: &str) -> Vec<Rect> {
    h.query_all_by_label_contains(text)
        .map(|node| node.rect())
        .filter(|rect| rect.center().x < LEFT_END)
        .collect()
}

fn one_left(h: &Window, text: &str) -> Rect {
    let found = left(h, text);
    assert_eq!(found.len(), 1, "\"{text}\" in the left panel: {found:?}");
    found[0]
}

/// The boxes of the things under the tabs of the bottom panel whose words hold `text`.
fn under(h: &Window, tab: &str, text: &str) -> Vec<Rect> {
    let below = h
        .get_by_label(&format!("Panel tab · {tab}"))
        .rect()
        .bottom();
    h.query_all_by_label_contains(text)
        .map(|node| node.rect())
        .filter(|rect| {
            rect.top() >= below && rect.center().x > LEFT_END && rect.center().x < RIGHT_START
        })
        .collect()
}

fn first_under(h: &Window, tab: &str, text: &str) -> Rect {
    under(h, tab, text)
        .into_iter()
        .min_by(|a, b| a.top().total_cmp(&b.top()))
        .unwrap_or_else(|| panic!("\"{text}\" is not in the bottom panel"))
}

/// Focuses the control under the tabs whose words hold `text` and presses Enter.
fn enter_under(h: &mut Window, tab: &str, text: &str) {
    let below = h
        .get_by_label(&format!("Panel tab · {tab}"))
        .rect()
        .bottom();
    h.query_all_by_label_contains(text)
        .find(|node| is_control(node) && node.rect().top() >= below)
        .unwrap_or_else(|| panic!("No control \"{text}\" in the bottom panel"))
        .focus();
    h.run();
    h.key_press(Key::Enter);
    h.run();
}

/// What is painted in a box, by the shapes the signs of the window are made of.
#[derive(Debug, Default)]
struct Marks {
    filled_triangles: usize,
    outlined_triangles: usize,
    rings: usize,
    half_discs: usize,
    strokes: usize,
}

fn count_marks(shape: &Shape, within: Rect, marks: &mut Marks) {
    let inside = within.contains(shape.visual_bounding_rect().center());
    match shape {
        Shape::Vec(shapes) => shapes
            .iter()
            .for_each(|shape| count_marks(shape, within, marks)),
        Shape::Path(path) if inside => {
            let filled = path.fill != Color32::TRANSPARENT;
            match path.points.len() {
                3 if filled => marks.filled_triangles += 1,
                3 if path.closed => marks.outlined_triangles += 1,
                25 if filled => marks.half_discs += 1,
                _ => {}
            }
        }
        Shape::Circle(circle) if inside && circle.fill == Color32::TRANSPARENT => marks.rings += 1,
        Shape::LineSegment { .. } if inside => marks.strokes += 1,
        _ => {}
    }
}

fn marks(h: &Window, within: Rect) -> Marks {
    let mut marks = Marks::default();
    for clipped in &h.output().shapes {
        count_marks(&clipped.shape, within, &mut marks);
    }
    marks
}

/// The start of a line of the tree, where its sign stands.
fn sign_of(h: &Window, row: Rect) -> Marks {
    let lead = Rect::from_min_max(row.min, egui::pos2(row.left() + 76.0, row.bottom()));
    marks(h, lead)
}

/// What the button of the Checks panel says about the checks, to the eye and to a screen reader.
fn checks_line(h: &Window) -> String {
    h.query_all_by_role(Role::Button)
        .filter_map(|node| node.accesskit_node().description())
        .find(|said| said.starts_with("Lab checks:"))
        .expect("the line about the checks on the button of their panel")
}

fn name_fields(h: &Window) -> usize {
    h.query_all_by_label("Your name")
        .filter(|node| node.accesskit_node().role() == Role::TextInput)
        .count()
}

fn queue_buttons_disabled(h: &Window) -> Vec<bool> {
    h.query_all_by_label(QUEUE_AGAIN)
        .filter(|node| node.rect().center().x < LEFT_END)
        .map(|node| node.accesskit_node().is_disabled())
        .collect()
}

#[test]
fn the_results_panel_starts_with_the_totals_and_lists_what_the_history_file_names() {
    let files = files();
    let mut h = window(&files);
    checks_panel(&mut h);

    let head = h
        .query_all_by_label("Results")
        .map(|node| node.rect())
        .find(|rect| rect.center().x < LEFT_END)
        .expect("the head of the panel");
    let totals = h
        .query_all_by_label_contains("Recomputed from the files:")
        .map(|node| words(&node))
        .next()
        .unwrap();
    for part in [
        "Only described runs, not run by PULSE: 2",
        "Hypotheses a claim tests, with no record: 1",
        "Older versions with no limit written, cannot be calculated: 1",
    ] {
        assert!(totals.contains(part), "{totals}");
    }
    let line = one_left(&h, "Recomputed from the files:");
    let project = one_left(&h, "Project SEED");
    assert!(head.bottom() <= line.top() + 1.0);
    assert!(line.bottom() <= project.top());

    let version = one_left(
        &h,
        "claim C-017, version 1 · Cannot be calculated: no limit written for this version",
    );
    let hypothesis = one_left(&h, "H-03 · tested by claim C-017 · Not run yet");
    let coarse_run = one_left(&h, "Run RUN-031 · view coarse · only described");
    let fine_run = one_left(&h, "Run RUN-041 · view fine · only described");
    assert_eq!(sign_of(&h, version).strokes, 1, "a dash: not applicable");
    assert_eq!(sign_of(&h, hypothesis).rings, 1, "a ring: not run");
    for run in [coarse_run, fine_run] {
        let ring = sign_of(&h, run);
        assert!(
            ring.strokes > 2 && ring.rings == 0,
            "a dashed ring: only described, {ring:?}"
        );
    }
}

#[test]
fn a_project_line_takes_the_sign_of_its_worst_check() {
    let clean = files();
    let mut h = window(&clean);
    checks_panel(&mut h);
    let coarse = one_left(&h, "View coarse · each point against the limit");
    let fine = one_left(&h, "View fine · each point against the limit");
    assert_eq!(sign_of(&h, coarse).filled_triangles, 0);
    assert_eq!(sign_of(&h, coarse).strokes, 2, "a tick: within");
    assert_eq!(sign_of(&h, fine).filled_triangles, 1);
    let project = one_left(&h, "Project SEED");
    assert_eq!(sign_of(&h, project).filled_triangles, 1);

    // Nothing can be recalculated, and the saved check is older than the data.
    let stale = files();
    let h = changed(&stale, change_data);
    let project = sign_of(&h, one_left(&h, "Project SEED"));
    assert_eq!(project.half_discs, 1, "{project:?}");
    assert_eq!(project.filled_triangles, 0, "{project:?}");
}

#[test]
fn the_list_of_results_has_one_line_per_check_and_shows_one_on_request() {
    let files = files();
    let mut h = window(&files);
    bottom_panel(&mut h, "Check results");

    for line in [
        "View coarse · each point against the limit · Within the limit · Recomputed at this read",
        "View fine · each point against the limit · Over the limit · Recomputed at this read",
        "claim C-017, version 1 · Cannot be calculated: no limit written for this version",
        "H-03 · tested by claim C-017 · Not run yet",
        "Run RUN-031 · view coarse · only described",
        "Run RUN-041 · view fine · only described",
    ] {
        assert_eq!(under(&h, "Check results", line).len(), 1, "{line}");
    }
    let fine = "View fine · each point against the limit · Over the limit";
    assert!(!has(&h, BODY));
    enter_under(&mut h, "Check results", fine);
    assert_eq!(h.query_all_by_label_contains(BODY).count(), 1);
    enter_under(&mut h, "Check results", fine);
    assert!(!has(&h, BODY));
}

#[test]
fn the_tree_the_checks_button_and_check_again_count_the_same_checks() {
    let files = files();
    let h = changed(&files, change_data_and_its_checksum);

    let marked = h
        .query_all_by_label_contains(" · Out of date · ")
        .filter(|node| is_control(node) && node.rect().center().x < LEFT_END)
        .count();
    assert_eq!(marked, 1);
    assert_eq!(queue_buttons_disabled(&h).len(), 1);
    // What is said about the files does not reach the count of the saved checks.
    let line = checks_line(&h);
    assert!(
        line.ends_with("from the files, not a saved run · saved checks out of date: 1"),
        "{line}"
    );
}

#[test]
fn check_again_needs_the_one_name_field_and_queues_the_check() {
    let files = files();
    let mut h = changed(&files, change_data_and_its_checksum);
    assert_eq!(name_fields(&h), 1);
    bottom_panel(&mut h, "Check results");
    assert_eq!(name_fields(&h), 1, "one field for the tree and the list");

    type_into(&mut h, "Your name", "");
    assert_eq!(queue_buttons_disabled(&h), [true]);
    let field = h
        .query_all_by_label("Your name")
        .find(|node| node.accesskit_node().role() == Role::TextInput)
        .unwrap()
        .rect();
    assert!(
        field.center().x < LEFT_END,
        "the field stands by the button"
    );

    type_into(&mut h, "Your name", "Second reviewer");
    assert_eq!(queue_buttons_disabled(&h), [false]);
    assert_eq!(stored(&files).len(), 1);
    h.query_all_by_label(QUEUE_AGAIN)
        .find(|node| node.rect().center().x < LEFT_END)
        .unwrap()
        .focus();
    h.run();
    h.key_press(Key::Enter);
    h.run();
    for _ in 0..400 {
        h.step();
        if stored(&files).len() == 2 {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(stored(&files).len(), 2);
    expect(&mut h, "A check of the current data is already stored");
    h.run();

    // The button is gone; its check keeps its line and the focus.
    assert!(queue_buttons_disabled(&h).is_empty());
    assert!(h.query_all_by_label_contains("S013").any(|node| {
        node.is_focused()
            && node.accesskit_node().role() == Role::Label
            && node.rect().center().x < LEFT_END
    }));
    assert!(checks_line(&h).ends_with("saved checks out of date: 1"));
}

#[test]
fn without_a_database_nothing_is_called_out_of_date() {
    let files = files();
    change_data_and_its_checksum(&files);
    let mut h = window(&files);
    checks_panel(&mut h);
    let line = checks_line(&h);
    assert!(!line.contains("out of date"), "{line}");
    assert!(!has(&h, "Out of date"));
    assert!(!has(&h, QUEUE_AGAIN));
}

#[test]
fn the_hand_over_card_counts_what_waits_and_links_the_rows_that_have_a_page() {
    let files = files();
    let mut h = window(&files);
    bottom_panel(&mut h, "Decisions");

    // The pills of the rows; the summary row says "… your decision" in other words.
    let below = h.get_by_label("Panel tab · Decisions").rect().bottom();
    let pills = h
        .query_all_by_label("needs your decision")
        .filter(|node| node.rect().top() >= below && node.rect().center().x < RIGHT_START)
        .count();
    assert!(pills > 0, "no matter waits");
    let summary = if pills == 1 {
        "1 thing needs your decision".to_owned()
    } else {
        format!("{pills} things need your decision")
    };
    let row = h.get_by_label(&summary).rect();
    let sign = Rect::from_min_max(
        egui::pos2(row.left() - 32.0, row.top() - 6.0),
        egui::pos2(row.left(), row.bottom() + 6.0),
    );
    assert_eq!(marks(&h, sign).outlined_triangles, 1, "the warning sign");
    let head = first_under(&h, "Decisions", "Waiting for your decision");
    assert!(row.bottom() <= head.top());

    // A matter with a page is a link and opens it.
    let tabs = |h: &Window| {
        h.query_all_by_label_contains("ab · ")
            .filter(|node| !words(node).starts_with("Panel tab"))
            .count()
    };
    let link = h
        .query_all_by_role(Role::Link)
        .find(|node| node.rect().top() > head.bottom() && words(node).contains("S013"))
        .expect("the matter of point S013 is a link");
    let before = tabs(&h);
    link.focus();
    h.run();
    h.key_press(Key::Enter);
    h.run();
    assert!(tabs(&h) > before, "the link opened no page");
}

#[test]
fn the_log_starts_with_its_rows_and_draws_the_calculations_before_the_rest() {
    let files = files();
    let mut h = window(&files);
    bottom_panel(&mut h, "Log");

    assert!(under(&h, "Log", "Work log").is_empty());
    assert!(under(&h, "Log", "Provenance").is_empty());
    let tab = h.get_by_label("Panel tab · Log").rect();
    let read = first_under(&h, "Log", "[read]");
    assert!(read.top() - tab.bottom() < 24.0, "{read:?} under {tab:?}");

    let check = first_under(&h, "Log", "[check]");
    let file = first_under(&h, "Log", "Read manifest.json · seed-grid");
    let lab = first_under(&h, "Log", "Read the lab file");
    assert!(file.top() < check.top());
    // The row of a check is a sentence; its fields are not in it.
    let coarse = "Checked seed-grid · view coarse";
    assert_eq!(under(&h, "Log", coarse).len(), 1);
    assert!(under(&h, "Log", "rule: ").is_empty());
    assert!(check.top() < lab.top());

    // In the fold the rows stand as they were collected: the lab file first.
    enter_under(&mut h, "Log", SOURCES);
    // Opening it scrolls, so rows may now stand above the tabs: only the Log says these words.
    let all = |h: &Window, text: &str| -> Vec<Rect> {
        h.query_all_by_label_contains(text)
            .map(|node| node.rect())
            .collect()
    };
    let listed = all(&h, "Read the lab file");
    let calculated = all(&h, "Calculated seed-grid · coarse");
    assert_eq!((listed.len(), calculated.len()), (2, 1));
    let lower = |rects: &[Rect]| rects.iter().map(Rect::top).fold(f32::MIN, f32::max);
    assert!(lower(&listed) < lower(&calculated));
}

#[test]
fn a_log_row_keeps_its_source_and_checksum_in_the_hover_text_and_in_the_fold() {
    let files = files();
    let mapping: Mapping = serde_json::from_slice(&std::fs::read(&files.mapping).unwrap()).unwrap();
    let workspace =
        Workspace::load(std::fs::read_to_string(&files.manifest).unwrap(), &mapping).unwrap();
    let hash = workspace.view.experiments["seed-grid"]
        .manifest
        .hash
        .clone();
    let short: String = hash.chars().take(18).collect();
    let mut h = window(&files);
    bottom_panel(&mut h, "Log");

    // One row is one sentence.
    assert!(under(&h, "Log", "seed-data/manifest.json").is_empty());
    assert!(under(&h, "Log", &short).is_empty());
    let row = first_under(&h, "Log", "Read manifest.json · seed-grid");
    h.hover_at(row.left_center() + egui::vec2(8.0, 0.0));
    for _ in 0..120 {
        h.step();
    }
    assert!(has(
        &h,
        &format!("seed-data/manifest.json\nRevision: {hash}")
    ));
    h.hover_at(egui::pos2(700.0, 100.0));
    h.run();

    enter_under(&mut h, "Log", SOURCES);
    assert!(!under(&h, "Log", "seed-data/manifest.json").is_empty());
    assert!(!under(&h, "Log", &short).is_empty());

    // New rows arrive with the database; the fold stays open.
    load_tasks(&mut h, &files);
    bottom_panel(&mut h, "Log");
    assert!(!under(&h, "Log", "[check database]").is_empty());
    assert!(!under(&h, "Log", &short).is_empty());
}

/// The window at the size of the pictures: what is on screen there needs no scrolling.
fn small_window(files: &Files, tab: &str) -> Window {
    let mut h = window(files);
    h.set_size(egui::vec2(1440., 900.));
    h.run();
    bottom_panel(&mut h, tab);
    h.run();
    h
}

/// The one row under the tabs that holds these words lies whole above the status bar.
fn on_screen(h: &Window, tab: &str, text: &str) {
    // The head of the tree says it too; the line at the foot is the lower one.
    let end = h
        .query_all_by_label_contains("folders found")
        .map(|node| node.rect().top())
        .fold(0.0, f32::max);
    let row = first_under(h, tab, text);
    assert!(end <= 900.0, "the status bar is at {end}");
    assert!(
        row.bottom() <= end,
        "\"{text}\" at {row:?} ends below {end}"
    );
}

#[test]
fn the_hand_over_card_shows_its_gaps_and_described_results_on_screen() {
    let files = files();
    let h = small_window(&files, "Decisions");
    for text in [
        "Ready to hand over?",
        "Gaps in the record that stay open: ",
        "Results in the history file: ",
    ] {
        on_screen(&h, "Decisions", text);
    }
}

#[test]
fn the_log_shows_the_rows_of_the_checks_on_screen() {
    let files = files();
    let h = small_window(&files, "Log");
    for text in [
        "Checked seed-grid · view coarse",
        "Checked seed-grid · view fine",
    ] {
        on_screen(&h, "Log", text);
    }
}
