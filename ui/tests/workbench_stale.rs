//! Scenario S-G: one value changes in a copy of the data; the old answer stays beside the new one.
mod menu_line;
use eframe::egui::{self, accesskit::Role, Key, Modifiers};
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
const OLD_ANSWER: &str = "S013: +0.34 %, over the limit";
const NEW_ANSWER: &str = "worst S013: +0.5 %";
const OUTDATED: &str = "Out of date";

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

/// The data file alone. The rule file still names the old bytes.
fn change_data(files: &Files) {
    replace(&files.data.join("seed.csv"), OLD_ROW, NEW_ROW);
}

/// The data file and the checksum the rule file declares for it, so PULSE can recalculate.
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

/// The line of the fine view that PULSE recomputes itself.
const FINE_LINE: &str = "View fine · each point against the limit";

/// Shows what is written under one check of the left panel, unless it already shows.
fn open_check(h: &mut Window, name: &str) {
    let folded = {
        let line = h
            .query_all_by_label_contains(name)
            .find(|node| {
                let label = node.accesskit_node().label();
                is_control(node) && label.is_some_and(|label| label.starts_with(name))
            })
            .unwrap_or_else(|| panic!("No check \"{name}\""));
        let folded = line.accesskit_node().toggled() != Some(egui::accesskit::Toggled::True);
        if folded {
            line.focus();
        }
        folded
    };
    if folded {
        h.run();
        h.key_press(Key::Enter);
        h.run();
    }
}

/// The window with the database open, before anything changes.
fn opened(files: &Files) -> Window {
    let mut h = window(files);
    load_tasks(&mut h, files);
    checks_panel(&mut h);
    expect(&mut h, "Local check database:");
    h
}

/// Reads the sources again, then the database again.
fn reread(h: &mut Window, files: &Files) {
    h.key_press(Key::F5);
    for _ in 0..400 {
        h.step();
        if !has(h, "Reading…") {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    h.run();
    load_tasks(h, files);
    checks_panel(h);
    expect(h, "Local check database:");
}

#[test]
fn reading_unchanged_data_again_marks_nothing() {
    let files = files();
    let mut h = opened(&files);
    reread(&mut h, &files);
    open_check(&mut h, FINE_LINE);
    assert!(has(&h, OLD_ANSWER));
    assert!(!has(&h, OUTDATED));
    assert!(!has(&h, NEW_ANSWER));
}

#[test]
fn a_changed_value_shows_the_old_answer_and_the_new_one() {
    let files = files();
    let mut h = opened(&files);
    let before = stored(&files);
    assert!(has(&h, OLD_ANSWER));
    assert!(!has(&h, OUTDATED));

    change_data_and_its_checksum(&files);
    reread(&mut h, &files);

    assert!(has(&h, OUTDATED));
    assert!(has(&h, OLD_ANSWER), "the recorded value is kept");
    open_check(&mut h, FINE_LINE);
    assert!(has(&h, NEW_ANSWER), "the value of the new file is shown");
    assert!(has(&h, "Made-up test data"), "changed data stay made up");
    assert_eq!(stored(&files), before, "rereading writes nothing");
}

#[test]
fn an_out_of_date_check_is_not_counted_as_current() {
    let files = files();
    let mut h = opened(&files);
    change_data_and_its_checksum(&files);
    reread(&mut h, &files);
    let summary = h
        .query_all_by_label_contains("Local check database:")
        .find_map(|node| node.accesskit_node().value())
        .unwrap();
    // The files, the database and what was never run share one line.
    let database = summary
        .split(" · Only")
        .next()
        .and_then(|line| line.find("Local check database:").map(|at| &line[at..]))
        .unwrap();
    assert_eq!(database, "Local check database: 1 × Out of date");
}

#[test]
fn data_that_cannot_be_recalculated_keeps_the_old_answer() {
    let files = files();
    let mut h = opened(&files);
    let before = stored(&files);

    change_data(&files);
    reread(&mut h, &files);

    assert!(has(&h, OUTDATED));
    assert!(has(&h, OLD_ANSWER));
    open_check(&mut h, "seed-grid · Cannot be calculated");
    assert!(has(&h, "could not be loaded"));
    assert!(!has(&h, NEW_ANSWER));
    assert_eq!(stored(&files), before);
}

#[test]
fn the_claim_page_says_that_a_check_is_out_of_date() {
    let files = files();
    let mut h = opened(&files);
    change_data_and_its_checksum(&files);
    reread(&mut h, &files);
    palette(&mut h, "Show panel · Explorer");
    palette(&mut h, "C-017");
    expect(&mut h, "Claim tab · C-017@2");
    assert!(has(&h, OUTDATED));
}
