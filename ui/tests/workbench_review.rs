//! Scenario S-D: from the queue to a saved judgement that is still there after reopening.
mod menu_line;
use eframe::egui::{self, accesskit::Role, Key, Modifiers};
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness, Node,
};
use pulse::{
    solution::{Mapping, Workspace},
    verification::{Action, Decision, FrozenSample, Outcome, Task, VerificationStore},
};
use pulse_ui::PulseApp;
use std::{
    path::{Path, PathBuf},
    time::Duration,
};
use tempfile::TempDir;

type Window = Harness<'static, PulseApp>;

const REVIEWER: &str = "Test reviewer";
const REASON: &str = "Point S013 is above the declared limit.";
const QUEUE: &str = "Waiting for your judgement";
const FORM: &str = "Your judgement";
const RAW: &str = "the original data";
const ANALYSIS: &str = "the calculation";
const MEANING: &str = "I checked it";
const NO_MISTAKE: &str = "No mistake found";
const WHY: &str = "Why? (required)";
const COUNT: &str = "Count this result against the claim";
const DISMISS: &str = "Do not count this result";
/// How the line of what is still needed names each thing not chosen yet.
const NO_SCOPE: &str = "what you looked at";
const NO_MEANING: &str = "what your signature means";
const NO_FINDING: &str = "whether you found a mistake";

struct Files {
    dir: TempDir,
    manifest: PathBuf,
    mapping: PathBuf,
    database: PathBuf,
}

/// The demo lab and a check database with one proposal on point S013 that nobody has judged.
fn files() -> Files {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let manifest = root.join("docs/examples/experiments/history.solution.json");
    let mut map: Mapping = serde_json::from_slice(
        &std::fs::read(root.join("docs/examples/experiments/local.json")).unwrap(),
    )
    .unwrap();
    for entry in map.values_mut() {
        entry.path = root.join(&entry.path);
    }
    let dir = tempfile::tempdir().unwrap();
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
    }
}

fn stored(files: &Files) -> Vec<Task> {
    VerificationStore::open_read_only(&files.database)
        .unwrap()
        .tasks()
        .unwrap()
}

fn assessed(files: &Files) -> bool {
    stored(files)[0].attempts[0].assessment.is_some()
}

fn window(files: &Files, state: &str) -> Window {
    let mut app = PulseApp::with_state(None, Some(files.dir.path().join(state)));
    app.open_solution(&files.manifest, &files.mapping);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1440., 960.))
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
        Role::Button | Role::Link | Role::CheckBox | Role::RadioButton
    )
}

/// The control furthest to the left, where the queue and the activity bar are.
fn control<'a>(h: &'a Window, text: &'a str) -> Node<'a> {
    h.query_all_by_label_contains(text)
        .filter(is_control)
        .min_by(|a, b| a.rect().left().total_cmp(&b.rect().left()))
        .unwrap_or_else(|| panic!("No control with \"{text}\""))
}

fn activate(h: &mut Window, text: &str) {
    expect(h, text);
    control(h, text).focus();
    h.run();
    h.key_press(Key::Enter);
    h.run();
}

/// A control found by its whole label.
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

/// Loads the database through the local checks view and returns to the workbench.
fn open_database(h: &mut Window, files: &Files) {
    click(h, "Checks");
    type_into(h, "Local SQLite file", files.database.to_str().unwrap());
    type_into(h, "Your name", REVIEWER);
    click(h, "Load tasks");
    expect(h, "Test analyst");
    click(h, "Research");
}

fn open_queue(h: &mut Window) {
    palette(h, "Show panel · To review");
    expect(h, QUEUE);
}

fn open_judgement(files: &Files) -> Window {
    let mut h = window(files, "state.json");
    open_database(&mut h, files);
    open_queue(&mut h);
    activate(&mut h, "S013");
    expect(&mut h, FORM);
    h
}

/// Whether the line "Still needed before saving" names this.
fn needed(h: &Window, part: &str) -> bool {
    h.query_all_by_label_contains("Still needed before saving: ")
        .any(|line| {
            line.accesskit_node()
                .value()
                .is_some_and(|words| words.contains(part))
        })
}

fn disabled(h: &Window, label: &str) -> bool {
    h.query_all_by_label_contains(label)
        .find(is_control)
        .unwrap_or_else(|| panic!("No control \"{label}\""))
        .accesskit_node()
        .is_disabled()
}

#[test]
fn nothing_is_chosen_for_the_reader() {
    let files = files();
    let h = open_judgement(&files);
    for text in [NO_SCOPE, NO_MEANING, NO_FINDING] {
        assert!(needed(&h, text), "{text}");
    }
    assert!(has(&h, "0.34"));
    assert!(disabled(&h, COUNT));
    assert!(disabled(&h, DISMISS));
    assert!(!assessed(&files));
}

#[test]
fn the_buttons_stay_off_and_say_what_is_still_missing() {
    let files = files();
    let mut h = open_judgement(&files);

    type_into(&mut h, WHY, REASON);
    assert!(disabled(&h, COUNT), "a reason alone is not enough");
    assert!(needed(&h, NO_SCOPE));

    click(&mut h, RAW);
    assert!(!needed(&h, NO_SCOPE));
    assert!(disabled(&h, COUNT));
    assert!(needed(&h, NO_MEANING));

    click(&mut h, MEANING);
    assert!(!needed(&h, NO_MEANING));
    assert!(disabled(&h, COUNT));
    assert!(needed(&h, NO_FINDING));

    click(&mut h, NO_MISTAKE);
    assert!(!needed(&h, NO_FINDING));
    assert!(!disabled(&h, COUNT));
    assert!(!disabled(&h, DISMISS));

    type_into(&mut h, WHY, " ");
    assert!(disabled(&h, COUNT), "a blank reason is no reason");
    assert!(!assessed(&files), "choosing saves nothing");
}

#[test]
fn a_saved_judgement_is_still_there_after_reopening() {
    let files = files();
    let mut h = open_judgement(&files);
    click(&mut h, RAW);
    click(&mut h, ANALYSIS);
    click(&mut h, MEANING);
    click(&mut h, NO_MISTAKE);
    type_into(&mut h, WHY, REASON);
    click(&mut h, COUNT);
    for _ in 0..400 {
        h.step();
        if assessed(&files) {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    h.run();
    drop(h);

    let tasks = stored(&files);
    assert_eq!(tasks.len(), 1);
    let assessment = tasks[0].attempts[0].assessment.as_ref().unwrap();
    assert_eq!(assessment.decision, Decision::Accept);
    assert_eq!(assessment.reviewer, REVIEWER);
    assert_eq!(assessment.reason, REASON);
    let saved = serde_json::to_string(&tasks).unwrap();
    for part in ["raw_data", "analysis", "\"reviewed\"", "no_issues_found"] {
        assert!(saved.contains(part), "{part} not stored: {saved}");
    }
    assert!(!saved.contains("interpretation"), "not looked at");

    let mut again = window(&files, "second-state.json");
    open_database(&mut again, &files);
    palette(&mut again, "Show panel · Decisions");
    expect(&mut again, REASON);
    assert!(has(&again, REVIEWER));
}

#[test]
fn back_returns_to_the_queue_item_and_keeps_the_typed_reason() {
    let files = files();
    let mut h = open_judgement(&files);
    type_into(&mut h, WHY, REASON);

    click(&mut h, "Back");
    assert!(!has(&h, FORM));
    assert!(control(&h, "S013").is_focused());

    activate(&mut h, "S013");
    expect(&mut h, FORM);
    assert!(h
        .query_all_by_value(REASON)
        .next()
        .is_some_and(|node| node.accesskit_node().role() == Role::MultilineTextInput));
    assert!(!assessed(&files));
}
