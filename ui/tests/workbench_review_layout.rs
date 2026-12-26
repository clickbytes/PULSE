//! The review page of one point, the page of a result and its tab, laid out as in the mockup.
mod menu_line;
use eframe::egui::{self, accesskit::Role, Key, Modifiers};
use egui_kittest::{
    kittest::{By, NodeT, Queryable},
    Harness, Node,
};
use pulse::{
    solution::{Mapping, Workspace},
    verification::{Action, FrozenSample, Outcome, VerificationStore},
};
use pulse_ui::PulseApp;
use std::{
    path::{Path, PathBuf},
    time::Duration,
};
use tempfile::TempDir;

type Window = Harness<'static, PulseApp>;

/// The demo lab with a history file, the same lab with names for its results, and the lab whose
/// claims are written in documents.
const HISTORY: &str = "docs/examples/experiments/history.solution.json";
const NAMED: &str = "docs/examples/experiments/named.solution.json";
const DOCUMENTS: &str = "docs/examples/solution/research.solution.json";

const CLAIM_WORDS: &str = "claim C-017, version 2";
const SAME_FILES: &str = "The files this check read are the same now.";
const NOT_JUDGED: &str = "No judgement of this item is saved in the check database.";
const RAW: &str = "the original data";
/// The page stands between the left panel and Details in a window 1440 wide.
const PAGE: std::ops::Range<f32> = 360.0..1120.0;
/// Tall enough that no part of a page is under the edge of the window.
const TALL: f32 = 2400.;

struct Files {
    dir: TempDir,
    manifest: PathBuf,
    mapping: PathBuf,
    database: PathBuf,
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// A lab, with the folders its mapping beside it names.
fn lab(manifest: &str) -> (Files, Mapping) {
    let manifest = root().join(manifest);
    let local = manifest.with_file_name("local.json");
    let mut map: Mapping = serde_json::from_slice(&std::fs::read(local).unwrap()).unwrap();
    for entry in map.values_mut() {
        entry.path = root().join(&entry.path);
    }
    let dir = tempfile::tempdir().unwrap();
    let mapping = dir.path().join("mapping.json");
    std::fs::write(&mapping, serde_json::to_vec(&map).unwrap()).unwrap();
    let database = dir.path().join("checks.sqlite");
    let files = Files {
        dir,
        manifest,
        mapping,
        database,
    };
    (files, map)
}

/// The lab and a check database with one proposal on this point that nobody has judged.
fn proposal(manifest: &str, point: impl FnOnce(&Workspace) -> FrozenSample) -> Files {
    let (files, map) = lab(manifest);
    let text = std::fs::read_to_string(&files.manifest).unwrap();
    let workspace = Workspace::load(text, &map).unwrap();
    let mut store = VerificationStore::open(&files.database).unwrap();
    let queue = Action::Queue {
        target: Box::new(point(&workspace)),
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
    files
}

fn seed_point() -> Files {
    proposal(HISTORY, |w| {
        FrozenSample::from_experiment(w, "seed-grid", "fine", "S013").unwrap()
    })
}

fn window(files: &Files, height: f32) -> Window {
    let mut app = PulseApp::with_state(None, Some(files.dir.path().join("state.json")));
    app.open_solution(&files.manifest, &files.mapping);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1440., height))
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
    matches!(
        node.accesskit_node().role(),
        Role::Button | Role::Link | Role::CheckBox | Role::RadioButton | Role::DisclosureTriangle
    )
}

/// The control furthest to the left that carries these words.
fn activate(h: &mut Window, text: &str) {
    expect(h, text);
    h.query_all_by_label_contains(text)
        .filter(is_control)
        .min_by(|a, b| a.rect().left().total_cmp(&b.rect().left()))
        .unwrap_or_else(|| panic!("No control with \"{text}\""))
        .focus();
    h.run();
    h.key_press(Key::Enter);
    h.run();
}

/// A control found by its whole label.
fn control<'a>(h: &'a Window, label: &'a str) -> Node<'a> {
    h.query_all_by_label(label)
        .find(is_control)
        .unwrap_or_else(|| panic!("No control \"{label}\""))
}

fn click(h: &mut Window, label: &str) {
    menu_line::reveal(h, label);
    control(h, label).focus();
    h.run();
    h.key_press(Key::Enter);
    h.run();
}

/// Rests the pointer on a place long enough for what it says on hover.
fn rest_on(h: &mut Window, at: egui::Pos2) {
    h.event(egui::Event::PointerMoved(at));
    for _ in 0..60 {
        h.step();
    }
    h.run();
}

fn type_into(h: &mut Window, name: &str, text: &str) {
    h.query_all_by_label_contains(name)
        .find(|node| {
            matches!(
                node.accesskit_node().role(),
                Role::TextInput | Role::MultilineTextInput
            )
        })
        .unwrap_or_else(|| panic!("No editor \"{name}\""))
        .focus();
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    h.event(egui::Event::Text(text.into()));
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

/// The review page of the queued point, opened from the queue as a person does it.
fn review(files: &Files, sample: &str, height: f32) -> Window {
    let mut h = window(files, height);
    click(&mut h, "Checks");
    type_into(
        &mut h,
        "Local SQLite file",
        files.database.to_str().unwrap(),
    );
    type_into(&mut h, "Your name", "Test reviewer");
    click(&mut h, "Load tasks");
    expect(&mut h, "Test analyst");
    click(&mut h, "Research");
    palette(&mut h, "Show panel · To review");
    expect(&mut h, "Waiting for your judgement");
    activate(&mut h, sample);
    expect(&mut h, "Your judgement");
    h
}

/// Where the bottom panel begins, whose rows stand under the page and repeat some of its words.
fn panel_top(h: &Window) -> f32 {
    h.query_all_by_label_contains("Missing or broken information")
        .map(|node| node.rect().top())
        .fold(f32::INFINITY, f32::min)
}

fn of_page(h: &Window, rect: egui::Rect) -> bool {
    PAGE.contains(&rect.left()) && rect.bottom() < panel_top(h)
}

/// Every text of the page that reads exactly this, controls left out.
fn words<'a>(h: &'a Window, label: &'a str) -> Vec<egui::Rect> {
    h.query_all_by_label(label)
        .filter(|node| node.accesskit_node().role() == Role::Label)
        .map(|node| node.rect())
        .filter(|rect| of_page(h, *rect))
        .collect()
}

/// Every text of the page that holds these words.
fn holding<'a>(h: &'a Window, part: &'a str) -> Vec<egui::Rect> {
    h.query_all_by_label_contains(part)
        .filter(|node| node.accesskit_node().role() == Role::Label)
        .map(|node| node.rect())
        .filter(|rect| of_page(h, *rect))
        .collect()
}

/// The one place of the page that reads this.
fn on_page(h: &Window, label: &str) -> egui::Rect {
    let places = words(h, label);
    assert_eq!(places.len(), 1, "{label}: {places:?}");
    places[0]
}

/// The one text of the page that holds these words.
fn line_with(h: &Window, part: &str) -> egui::Rect {
    let places = holding(h, part);
    assert_eq!(places.len(), 1, "{part}: {places:?}");
    places[0]
}

/// The number in the small box right after the title of a card.
fn counted(h: &Window, title: &str, count: &str) -> bool {
    let title = on_page(h, title);
    h.query_all_by_label(count).any(|node| {
        let rect = node.rect();
        (rect.center().y - title.center().y).abs() < 4.
            && rect.left() >= title.right()
            && rect.left() - title.right() < 30.
    })
}

fn toggled(h: &Window, label: &str) -> bool {
    control(h, label).accesskit_node().toggled() == Some(egui::accesskit::Toggled::True)
}

#[test]
fn the_head_of_the_review_page_names_the_queue_and_links_the_claim() {
    let files = seed_point();
    let mut h = review(&files, "S013", TALL);

    let caption = on_page(&h, "To review");
    let waiting = on_page(&h, "1 waiting for your judgement");
    assert!((caption.center().y - waiting.center().y).abs() < 4.);
    assert!(
        waiting.left() - caption.right() > 200.,
        "the count is right"
    );

    let kind = on_page(&h, "Local check");
    let link = h.get_by_role_and_label(Role::Link, CLAIM_WORDS).rect();
    assert!((kind.center().y - link.center().y).abs() < 6.);
    assert!(link.left() > kind.right());
    assert!(h.query_by_label("Open the claim").is_none());

    rest_on(&mut h, link.center());
    h.get_by_label("Open the claim");

    h.get_by_role_and_label(Role::Link, CLAIM_WORDS).focus();
    h.run();
    h.key_press(Key::Enter);
    h.run();
    h.get_by_label("Claim tab · C-017@2");
    assert!(h.query_by_label("Your judgement").is_none());
}

#[test]
fn the_name_stands_on_one_line_and_the_materials_are_toggle_words() {
    let files = seed_point();
    let mut h = review(&files, "S013", TALL);

    // A text that names a field is left out of a plain query, so it is asked for.
    let name = h
        .query_all(
            By::new()
                .label("Your name")
                .include_labels()
                .role(Role::Label),
        )
        .map(|node| node.rect())
        .find(|rect| of_page(&h, *rect))
        .expect("the words beside the name field");
    let field = h
        .query_all_by_label("Your name")
        .find(|node| node.accesskit_node().role() == Role::TextInput)
        .expect("the name field")
        .rect();
    assert!((name.center().y - field.center().y).abs() < 6.);
    assert!(field.left() >= name.right());

    for word in [RAW, "the calculation", "the conclusion"] {
        assert_eq!(control(&h, word).accesskit_node().role(), Role::Button);
        assert!(!toggled(&h, word), "{word} is not chosen for the reader");
        assert!(!control(&h, word).accesskit_node().is_disabled(), "{word}");
    }
    click(&mut h, "the conclusion");
    assert!(toggled(&h, "the conclusion"));
    click(&mut h, "the conclusion");
    assert!(!toggled(&h, "the conclusion"));

    for label in [RAW, "the calculation", "I checked it", "No mistake found"] {
        click(&mut h, label);
    }
    type_into(&mut h, "Why? (required)", "Read the row.");
    click(&mut h, "Count this result against the claim");
    let stored = || {
        VerificationStore::open_read_only(&files.database)
            .unwrap()
            .tasks()
            .unwrap()
    };
    for _ in 0..400 {
        h.step();
        if stored()[0].attempts[0].assessment.is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let tasks = stored();
    let assessment = tasks[0].attempts[0].assessment.as_ref().unwrap();
    assert_eq!(assessment.reviewer, "Test reviewer");
    assert_eq!(assessment.reason, "Read the row.");
    let saved = serde_json::to_string(&tasks).unwrap();
    for part in ["raw_data", "analysis", "no_issues_found"] {
        assert!(saved.contains(part), "{part} not stored: {saved}");
    }
    assert!(!saved.contains("interpretation"), "switched off again");
}

/// The box asks for this on the screen as it is first shown, with the bottom panel open.
#[test]
fn for_and_against_shows_its_first_row_without_scrolling() {
    let files = seed_point();
    let mut h = review(&files, "S013", 900.);
    expect(&mut h, SAME_FILES);
    let panel = h
        .query_all_by_label_contains("Missing or broken information")
        .next()
        .expect("the bottom panel is open")
        .rect()
        .top();
    let title = on_page(&h, "For and against");
    assert!(counted(&h, "For and against", "2"));
    // What disagrees comes first.
    let first = h
        .query_all_by_role_and_label(Role::Link, "F-057")
        .find(|node| PAGE.contains(&node.rect().left()))
        .expect("the result that disagrees")
        .rect();
    let second = h
        .query_all_by_role_and_label(Role::Link, "F-042")
        .find(|node| PAGE.contains(&node.rect().left()))
        .expect("the result that agrees")
        .rect();
    assert!(title.bottom() <= first.top());
    assert!(first.top() < second.top());
    assert!(first.bottom() < panel, "{first:?} is under {panel}");
}

#[test]
fn what_changed_is_a_card_with_the_unchanged_files_below_the_results() {
    let files = seed_point();
    let mut h = review(&files, "S013", TALL);
    expect(&mut h, SAME_FILES);
    let changed = on_page(&h, "What changed");
    let balance = on_page(&h, "For and against");
    let claim = line_with(&h, "Claim C-017, version 2: “");
    assert!(changed.bottom() <= claim.top() && claim.bottom() < balance.top());
    assert!(on_page(&h, SAME_FILES).top() > balance.bottom());

    click(&mut h, "F-057");
    h.get_by_label("Tab · F-057");
}

/// Nothing else is known about a check on a document, so the card must not be a head alone.
#[test]
fn a_check_on_a_document_keeps_the_unchanged_files_inside_what_changed() {
    let files = proposal(DOCUMENTS, |w| {
        let claim = "lab-01/latency/papers/claims/C-0013.md";
        FrozenSample::from_workspace(w, claim, "A-02").unwrap()
    });
    let mut h = review(&files, "A-02", TALL);
    expect(&mut h, SAME_FILES);
    let changed = on_page(&h, "What changed");
    let same = on_page(&h, SAME_FILES);
    let balance = on_page(&h, "For and against");
    assert!(changed.bottom() <= same.top() && same.bottom() < balance.top());
}

#[test]
fn original_data_counts_its_lines_and_keeps_two_rows_on_each_side() {
    let files = seed_point();
    let mut h = review(&files, "S013", TALL);
    click(&mut h, "Original data");

    // The line about the file and five rows.
    assert!(counted(&h, "Original data", "6"));
    let tops: Vec<_> = ["S011 · ", "S012 · ", "S013 · ", "S014 · ", "S015 · "]
        .into_iter()
        .map(|start| line_with(&h, start).top())
        .collect();
    assert!(tops.windows(2).all(|pair| pair[0] < pair[1]), "{tops:?}");
    assert!(holding(&h, "S010 · ").is_empty() && holding(&h, "S016 · ").is_empty());
    let open = h
        .query_all_by_role_and_label(Role::Link, "Open")
        .filter(|node| of_page(&h, node.rect()))
        .count();
    assert_eq!(open, 5);
    // With the same file the rows are what was checked; nothing is shown a second time.
    assert!(h.query_by_label("Saved with the check").is_none());
    on_page(&h, "The file is the one the check read.");
}

/// The screen as it is shown, bottom panel open: the test itself scrolls nothing.
#[test]
fn original_data_brings_the_file_and_the_neighbour_rows_into_view() {
    let files = seed_point();
    let mut h = review(&files, "S013", 900.);
    click(&mut h, "Original data");

    let above = h
        .query_all_by_label_contains(" › To review")
        .next()
        .expect("the path above the page")
        .rect()
        .bottom();
    // `line_with` takes only what ends above the bottom panel and starts inside the page.
    for start in ["seed.csv · data set D-031", "S012 · ", "S013 · "] {
        let line = line_with(&h, start);
        assert!(
            line.top() >= above,
            "{start} {line:?} is cut off above {above}"
        );
    }
}

#[test]
fn the_change_log_shows_three_lines_first_and_folds_the_rest() {
    let files = seed_point();
    let mut h = review(&files, "S013", TALL);
    click(&mut h, "Change log");

    assert!(counted(&h, "Change log", "3"));
    let step = line_with(&h, "Step R-041 · ");
    let result = line_with(&h, "Result F-057 · ");
    let missing = on_page(&h, NOT_JUDGED);
    assert!(step.top() < result.top() && result.top() < missing.top());
    let mark = on_page(&h, "missing");
    assert!(mark.top() >= missing.bottom());
    // Each line of the history file has its mark and its way to open it, under its own words.
    let described = words(&h, "only described");
    let open: Vec<_> = h
        .query_all_by_role_and_label(Role::Link, "Open")
        .map(|node| node.rect())
        .filter(|rect| of_page(&h, *rect))
        .collect();
    assert_eq!(
        (described.len(), open.len()),
        (2, 2),
        "{described:?} {open:?}"
    );
    for (line, next) in [(step, result), (result, missing)] {
        for part in [&described, &open] {
            let inside = part
                .iter()
                .filter(|rect| rect.top() >= line.bottom() - 1. && rect.bottom() <= next.top() + 1.)
                .count();
            assert_eq!(inside, 1, "{line:?} {next:?} {part:?}");
        }
    }
    // The third says what is missing, so there is nothing to open under it.
    assert!(open.iter().all(|rect| rect.bottom() <= missing.top()));
    assert!(holding(&h, "Step R-003 · ").is_empty());
    assert!(holding(&h, "Local check, attempt 1").is_empty());

    activate(&mut h, "Earlier steps and checks (");
    line_with(&h, "Step R-003 · ");
    assert!(line_with(&h, "Local check, attempt 1").top() > missing.bottom());
}

fn result_page(manifest: &str, finding: &str) -> (Files, Window) {
    let (files, _) = lab(manifest);
    let mut h = window(&files, TALL);
    palette(&mut h, finding);
    expect(&mut h, "Where this comes from");
    (files, h)
}

#[test]
fn the_head_of_a_result_says_in_words_what_the_files_hold() {
    let (_files, mut h) = result_page(HISTORY, "F-057");
    on_page(&h, "Result in the history file");
    on_page(&h, "disagrees with claim C-017, version 2");
    let title = on_page(&h, "View fine: S013 over the limit");
    // The same words stand in the row of this point under "Needs attention".
    let sentence = holding(&h, "Point S013 is over the limit: ");
    assert_eq!(sentence.len(), 1, "{sentence:?}");
    assert!(sentence[0].top() > title.bottom() - 1.);

    palette(&mut h, "F-042");
    expect(&mut h, "supports claim C-017, version 2");
    on_page(&h, "View coarse: no point over the limit");
    // Its run names no point, so no sentence speaks of one.
    assert!(holding(&h, "Point S013 is over the limit").is_empty());
}

#[test]
fn the_result_page_lists_its_origin_as_names_and_links() {
    let (_files, h) = result_page(HISTORY, "F-057");
    for (name, value, role) in [
        ("Run", "Run RUN-041 · only described", Role::Link),
        ("Result", "F-057", Role::Label),
    ] {
        let name = on_page(&h, name);
        let value = h
            .query_all_by_label(value)
            .filter(|node| node.accesskit_node().role() == role)
            .map(|node| node.rect())
            .find(|rect| (rect.center().y - name.center().y).abs() < 6.)
            .unwrap_or_else(|| panic!("no {value} beside its name"));
        assert!(value.left() > name.right() + 100., "{value:?} {name:?}");
    }
    let method = on_page(&h, "Method").top();
    assert!(method < on_page(&h, "Result").top());
    let path = on_page(&h, "seed-data / history.json");
    assert!(path.top() > on_page(&h, "Result").bottom());
    let repeat = line_with(&h, "Take the 17 points of the view fine.");
    assert!(repeat.top() > path.bottom());
    assert!(
        line_with(&h, "The points are made-up test data. This check holds no").top()
            > repeat.bottom()
    );
    assert_eq!(
        control(&h, "Show it in the data").accesskit_node().role(),
        Role::Button
    );
    assert_eq!(
        control(&h, "Map of the evidence").accesskit_node().role(),
        Role::Link
    );
    h.get_by_label("SEED + SYNAPSE › SEED › Results › F-057");
}

/// The words painted inside one tab. A reader of the screen hears the code, not these.
fn painted_in(h: &Window, tab: &str) -> Vec<String> {
    fn texts(shape: &egui::Shape, inside: egui::Rect, out: &mut Vec<String>) {
        match shape {
            egui::Shape::Text(text) if inside.contains(text.pos) => {
                out.push(text.galley.text().to_owned());
            }
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| texts(shape, inside, out)),
            _ => {}
        }
    }
    let inside = h.get_by_label(tab).rect();
    let mut all = Vec::new();
    for clipped in &h.output().shapes {
        texts(&clipped.shape, inside, &mut all);
    }
    all
}

#[test]
fn the_tab_of_a_result_shows_its_name_or_says_that_the_code_is_a_result() {
    let (_files, h) = result_page(HISTORY, "F-057");
    let shown = painted_in(&h, "Tab · F-057");
    assert!(shown.iter().any(|text| text == "Result F-057"), "{shown:?}");

    let (_files, h) = result_page(NAMED, "F-057");
    let shown = painted_in(&h, "Tab · F-057");
    let name = "Fine points: S013 is over the limit";
    assert!(shown.iter().any(|text| text == name), "{shown:?}");
    assert!(
        !shown.iter().any(|text| text == "Result F-057"),
        "{shown:?}"
    );
}
