//! What the pictures of `snapshot_workbench.rs` share: the demo window and the steps to a state.
#[path = "../menu_line/mod.rs"]
mod menu_line;
use eframe::egui::{self, accesskit::Role, Key, Modifiers};
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness, Node,
};
use pulse::{
    solution::{digest, Mapping, Workspace},
    verification::{Action, FrozenSample, Outcome, VerificationStore},
};
use pulse_ui::PulseApp;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
    time::Duration,
};

pub type WorkbenchWindow = Harness<'static, PulseApp>;

pub const WIDE: egui::Vec2 = egui::vec2(1440., 900.);
pub const OVER_LIMIT: &str = "Point S013 is over the limit";

pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_owned()
}

pub fn demo_mapping() -> Mapping {
    let examples = root().join("docs/examples/experiments");
    let mut mapping: Mapping =
        serde_json::from_slice(&fs::read(examples.join("local.json")).unwrap()).unwrap();
    for entry in mapping.values_mut() {
        entry.path = root().join(&entry.path);
    }
    mapping
}

/// One of the labs in `docs/examples/experiments`, with LF line endings (see `with_lf`).
pub fn lab_file(lab: &str) -> PathBuf {
    with_lf(&root().join("docs/examples/experiments").join(lab), lab)
}

/// A lab file with LF line endings. The window draws the fingerprint of the bytes of this file, so
/// a checkout that holds it with CRLF endings would draw another picture. A file without `\r` is
/// used where it lies; any other is copied with LF endings, and the copy is called `name`.
pub fn with_lf(original: &Path, name: &str) -> PathBuf {
    // Tests run on several threads: none may read the copy while another writes it.
    static WRITING: Mutex<()> = Mutex::new(());
    let text = fs::read_to_string(original).unwrap();
    if !text.contains('\r') {
        return original.to_owned();
    }
    let text = text.replace("\r\n", "\n");
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("pulse-pictures")
        .join("labs");
    let copy = dir.join(name);
    let _writing = WRITING.lock().unwrap();
    if fs::read(&copy).ok().as_deref() != Some(text.as_bytes()) {
        fs::create_dir_all(&dir).unwrap();
        fs::write(&copy, &text).unwrap();
    }
    copy
}

/// The window as the program draws it: the test harness alone puts 8 px around a ui.
fn whole(ui: &mut egui::Ui, app: &mut PulseApp) {
    let rect = ui.ctx().content_rect();
    let mut window = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    window.set_clip_rect(rect);
    app.draw(&mut window);
}

/// `ready` is a text the first page shows: a lab with an unmapped folder opens on the setup page.
pub fn open(mapping: &Mapping, size: egui::Vec2, ready: &str) -> WorkbenchWindow {
    open_lab("history.solution.json", mapping, size, ready)
}

/// One of the labs in `docs/examples/experiments`.
pub fn open_lab(lab: &str, mapping: &Mapping, size: egui::Vec2, ready: &str) -> WorkbenchWindow {
    open_file(&lab_file(lab), mapping, size, ready)
}

/// A lab file that lies anywhere, as a changed copy does.
pub fn open_file(
    manifest: &Path,
    mapping: &Mapping,
    size: egui::Vec2,
    ready: &str,
) -> WorkbenchWindow {
    let map = tempfile::NamedTempFile::new().unwrap();
    serde_json::to_writer(map.as_file(), mapping).unwrap();
    let mut app = PulseApp::new(None);
    app.open_solution(manifest, map.path());
    let mut h = Harness::builder()
        .with_size(size)
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(30)
        .with_accessibility_check(false)
        .build_ui_state(whole, app);
    // A picture must not show the folder of this checkout.
    pulse_ui::write_paths_from(&h.ctx, &root());
    expect(&mut h, ready);
    // A blinking caret would differ from run to run.
    h.ctx
        .all_styles_mut(|s| s.visuals.text_cursor.blink = false);
    h.run();
    h
}

pub fn demo() -> WorkbenchWindow {
    open(&demo_mapping(), WIDE, "Palette")
}

pub fn has(h: &WorkbenchWindow, text: &str) -> bool {
    h.query_all_by_label_contains(text).next().is_some()
}

pub fn expect(h: &mut WorkbenchWindow, text: &str) {
    // A read of the lab takes longer while the computer is busy.
    let started = std::time::Instant::now();
    while started.elapsed() < Duration::from_secs(30) {
        h.step();
        if has(h, text) {
            h.run();
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let shown: Vec<_> = h
        .root()
        .children_recursive()
        .filter_map(|node| {
            let node = node.accesskit_node();
            node.label().or_else(|| node.value())
        })
        .collect();
    panic!("Workbench did not render {text}; shown: {shown:?}");
}

/// A control found by its whole label.
pub fn click(h: &mut WorkbenchWindow, label: &str) {
    menu_line::reveal(h, label);
    h.query_all_by_label(label)
        .find(|node| matches!(node.accesskit_node().role(), Role::Button | Role::Link))
        .unwrap_or_else(|| {
            let shown: Vec<_> = h
                .root()
                .children_recursive()
                .filter_map(|node| node.accesskit_node().label())
                .collect();
            panic!("No control \"{label}\"; shown: {shown:?}")
        })
        .focus();
    h.run();
    press(h, Modifiers::NONE, Key::Enter);
}

/// The lowest button or link with this text: a panel row when a page says the same sentence.
pub fn control<'a>(h: &'a WorkbenchWindow, text: &'a str) -> Node<'a> {
    h.query_all_by_label_contains(text)
        .filter(|node| {
            matches!(
                node.accesskit_node().role(),
                Role::Button | Role::Link | Role::CheckBox | Role::RadioButton
            )
        })
        .max_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
        .unwrap_or_else(|| panic!("No control with \"{text}\""))
}

pub fn activate(h: &mut WorkbenchWindow, text: &str) {
    expect(h, text);
    control(h, text).focus();
    h.run();
    h.key_press(Key::Enter);
    h.run();
}

pub fn type_into(h: &mut WorkbenchWindow, name: &str, text: &str) {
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

/// `run`, but a spinner over a background read does not fail the test.
pub fn settle(h: &mut WorkbenchWindow) {
    for _ in 0..100 {
        if h.try_run().is_ok() {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("The window did not settle");
}

pub fn press(h: &mut WorkbenchWindow, modifiers: Modifiers, key: Key) {
    h.key_press_modifiers(modifiers, key);
    settle(h);
}

pub fn palette(h: &mut WorkbenchWindow, query: &str) {
    press(h, Modifiers::COMMAND, Key::P);
    h.event(egui::Event::Text(query.into()));
    h.run();
    press(h, Modifiers::NONE, Key::Enter);
}

/// A project's page, asked for by name in the palette: no other tab comes with it.
pub fn open_project(h: &mut WorkbenchWindow, name: &str) {
    palette(h, name);
    expect(h, &format!("Tab · Project {name}"));
}

pub fn show_panel(h: &mut WorkbenchWindow, panel: &str) {
    palette(h, &format!("Show panel · {panel}"));
}

pub fn tree_buttons<'a>(
    h: &'a WorkbenchWindow,
    label: &'a str,
) -> impl Iterator<Item = Node<'a>> + 'a {
    h.query_all_by_label(label)
        .filter(|node| node.accesskit_node().role() == Role::Button)
        .filter(|node| node.rect().left() < 260.)
}

pub fn seed_claim(h: &WorkbenchWindow) -> Node<'_> {
    // Both projects declare C-017@2. SEED is first in manifest order.
    tree_buttons(h, "C-017@2")
        .min_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
        .expect("SEED claim tree row")
}

/// The result's token on the claim page: not the tree row of the same name at the left.
pub fn result_token<'a>(h: &'a WorkbenchWindow, code: &'a str) -> Node<'a> {
    h.query_all_by_label(code)
        .find(|node| {
            matches!(node.accesskit_node().role(), Role::Button | Role::Link)
                && node.rect().left() > 360.
        })
        .unwrap_or_else(|| panic!("No result token \"{code}\" on the page"))
}

pub fn focus_tree_row(h: &mut WorkbenchWindow, label: &str) {
    tree_buttons(h, label)
        .next()
        .unwrap_or_else(|| panic!("No tree row \"{label}\""))
        .focus();
    settle(h);
}

pub fn open_claim(h: &mut WorkbenchWindow) {
    palette(h, "C-017");
    expect(h, "Claim tab · C-017@2");
}

pub fn open_point(h: &mut WorkbenchWindow) {
    press(h, Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::M);
    activate(h, OVER_LIMIT);
    expect(h, "Tab · Measurements · S013");
    // "Can I rely on this?" starts folded: a picture of its answers opens it first.
}

/// The person closes the bottom panel, which stands open on "Needs attention" at the start.
pub fn hide_bottom_panel(h: &mut WorkbenchWindow) {
    click(h, "Hide panel · Needs attention");
}

/// Folds or unfolds a part of Details by its head; a page may hold the same head further left.
pub fn toggle_in_details(h: &mut WorkbenchWindow, head: &str) {
    expect(h, head);
    h.query_all_by_label(head)
        .max_by(|a, b| a.rect().left().total_cmp(&b.rect().left()))
        .unwrap()
        .focus();
    h.run();
    press(h, Modifiers::NONE, Key::Enter);
}

/// Turns the wheel over the list in the bottom panel until it stands at its top again.
pub fn scroll_bottom_list_to_top(h: &mut WorkbenchWindow) {
    h.event(egui::Event::PointerMoved(egui::pos2(720., 780.)));
    h.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0., 10_000.),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: Modifiers::NONE,
    });
    settle(h);
}

/// The same point asked for by its code in the palette, so that neither a row of the bottom list
/// nor a row of the tree is chosen. SEED's point comes before SYNAPSE's of the same code.
pub fn open_point_by_code(h: &mut WorkbenchWindow) {
    // Points stand behind the mark ":"; without it the palette offers none.
    palette(h, ":S013");
    expect(h, "Tab · Measurements · S013");
}

/// Details, the panel at the right, say these words.
pub fn details_say(h: &WorkbenchWindow, words: &str) {
    assert!(
        h.query_all_by_label(words)
            .any(|node| node.rect().left() > 1100.),
        "Details do not say {words}"
    );
}

/// Picks the claim in the tree while its check is reviewed, so that Details are about it.
pub fn pick_claim_beside_review(h: &mut WorkbenchWindow) {
    click(h, "Lab panel");
    seed_claim(h).focus();
    settle(h);
    show_panel(h, "To review");
}

/// Takes the picture; only a build with pictures has it, other tests use this module for its steps.
#[cfg(feature = "snapshots")]
pub fn capture_workbench(h: &mut WorkbenchWindow, name: &str) {
    h.event(egui::Event::PointerGone);
    h.run();
    h.snapshot(name);
}

/// Rests the pointer long enough for a delayed card, without moving it away.
pub fn rest_on(h: &mut WorkbenchWindow, at: egui::Pos2) {
    h.event(egui::Event::PointerMoved(at));
    for _ in 0..60 {
        h.step();
    }
    h.run();
}

/// A check of S013 with a proposed finding that nobody judged. The folder is the same on every
/// run, so no random path can reach a picture.
pub struct Proposal {
    pub database: PathBuf,
    pub mapping: Mapping,
    pub data: PathBuf,
}

/// An empty folder of one test, the same on every run.
fn fresh_folder(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("pulse-pictures")
        .join(name);
    if dir.exists() {
        fs::remove_dir_all(&dir).unwrap();
    }
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// A copy of the SEED data in `data`, which the mapping then names instead of the fixture.
fn copy_of_seed(data: &Path, mapping: &mut Mapping) {
    fs::create_dir(data).unwrap();
    for entry in fs::read_dir(root().join("fixtures/seed")).unwrap() {
        let entry = entry.unwrap();
        fs::copy(entry.path(), data.join(entry.file_name())).unwrap();
    }
    mapping.get_mut("seed-data").unwrap().path = data.to_owned();
}

fn bare_digest(path: &Path) -> String {
    let full = digest(&fs::read(path).unwrap());
    full.rsplit(':').next().unwrap().to_owned()
}

/// The demo lab's data with a description of its columns beside the CSV.
pub fn described_seed(name: &str) -> Mapping {
    let data = fresh_folder(name).join("seed");
    let mut mapping = demo_mapping();
    copy_of_seed(&data, &mut mapping);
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

pub fn proposal(name: &str, copy_seed: bool) -> Proposal {
    let dir = fresh_folder(name);
    let mut mapping = demo_mapping();
    let data = dir.join("seed");
    if copy_seed {
        copy_of_seed(&data, &mut mapping);
    }
    let manifest = lab_file("history.solution.json");
    let workspace = Workspace::load(fs::read_to_string(manifest).unwrap(), &mapping).unwrap();
    let target = FrozenSample::from_experiment(&workspace, "seed-grid", "fine", "S013").unwrap();
    let database = dir.join("checks.sqlite");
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
    Proposal {
        database,
        mapping,
        data,
    }
}

/// The data file and the checksum the rule file declares for it, so PULSE can recalculate.
pub fn change_data(data: &Path) {
    let replace = |path: &Path, from: &str, to: &str| {
        let text = fs::read_to_string(path).unwrap();
        assert!(text.contains(from), "{from} not in {}", path.display());
        fs::write(path, text.replace(from, to)).unwrap();
    };
    let csv = data.join("seed.csv");
    let bare = || {
        digest(&fs::read(&csv).unwrap())
            .rsplit(':')
            .next()
            .unwrap()
            .to_owned()
    };
    let before = bare();
    replace(
        &csv,
        "S013,0.0125,1.0160212182758726,fine",
        "S013,0.0125,1.0176413437983374,fine",
    );
    replace(&data.join("manifest.json"), &before, &bare());
}

/// `change_data`, and a copy of the lab file that pins the changed files, so that the history
/// file stays readable. Returns that copy.
pub fn change_data_keeping_history(data: &Path) -> PathBuf {
    let pinned = [data.join("manifest.json"), data.join("seed.csv")];
    let before = pinned.each_ref().map(|path| bare_digest(path));
    change_data(data);
    let mut text = fs::read_to_string(lab_file("history.solution.json")).unwrap();
    for (path, old) in pinned.iter().zip(before) {
        assert!(
            text.contains(&old),
            "the lab does not pin {}",
            path.display()
        );
        text = text.replace(&old, &bare_digest(path));
    }
    let copy = data.with_file_name("history.solution.json");
    fs::write(&copy, text).unwrap();
    copy
}

pub fn load_tasks(h: &mut WorkbenchWindow, database: &Path) {
    click(h, "Checks");
    type_into(h, "Local SQLite file", database.to_str().unwrap());
    type_into(h, "Your name", "Test reviewer");
    click(h, "Load tasks");
    expect(h, "Test analyst");
    click(h, "Research");
}

pub fn open_review(h: &mut WorkbenchWindow, database: &Path) {
    load_tasks(h, database);
    show_panel(h, "To review");
    expect(h, "Waiting for your judgement");
    // "Needs attention" under the page names the same check and opens the point; the queue, the
    // one furthest left, opens the review.
    let item = "local check of point S013";
    expect(h, item);
    h.query_all_by_label_contains(item)
        .filter(|node| matches!(node.accesskit_node().role(), Role::Button | Role::Link))
        .min_by(|a, b| a.rect().left().total_cmp(&b.rect().left()))
        .expect("the check in the review queue")
        .focus();
    h.run();
    press(h, Modifiers::NONE, Key::Enter);
    expect(h, "Your judgement");
}
