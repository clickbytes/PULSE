//! The window at 400 by 700 on the demo lab, and the two checks every page gets.
#[path = "../menu_line/mod.rs"]
mod menu_line;
use eframe::egui::{self, accesskit::Role, Key, Modifiers};
use egui_kittest::{
    kittest::{By, NodeT, Queryable},
    Harness, Node,
};
use pulse::{
    solution::{Mapping, Workspace},
    verification::{Action, Decision, FrozenSample, Outcome, VerificationStore},
};
use pulse_ui::PulseApp;
use std::{
    path::{Path, PathBuf},
    time::Duration,
};
use tempfile::TempDir;

pub type Window = Harness<'static, PulseApp>;

const WIDTH: f32 = 400.;
const HEIGHT: f32 = 700.;

pub struct Files {
    pub dir: TempDir,
    pub manifest: PathBuf,
    pub mapping: PathBuf,
    pub database: PathBuf,
}

/// The demo lab and a check database with one proposal on point S013, judged or not.
pub fn files(judged: bool) -> Files {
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
        task: task.clone(),
        attempt: attempt.clone(),
        author: "Test analyst".into(),
    };
    let Outcome::Proposed { finding } = store.execute("propose", &propose).unwrap() else {
        panic!("expected a proposal");
    };
    if judged {
        let assess = Action::Assess {
            task,
            attempt,
            finding: finding.id.clone(),
            decision: Decision::Accept,
            reviewer: "Test reviewer".into(),
            reason: "Read the row.".into(),
            record: Default::default(),
        };
        store.execute("assess", &assess).unwrap();
    }
    Files {
        dir,
        manifest,
        mapping,
        database,
    }
}

pub fn settle(h: &mut Window) {
    h.step();
    let _ = h.try_run();
}

pub fn name(node: &Node<'_>) -> String {
    let node = node.accesskit_node();
    if node.role() == Role::Label {
        node.value().unwrap_or_default()
    } else {
        node.label().unwrap_or_default()
    }
}

pub fn is_control(node: &Node<'_>) -> bool {
    matches!(
        node.accesskit_node().role(),
        Role::Button | Role::Link | Role::CheckBox | Role::RadioButton
    )
}

pub fn has(h: &Window, text: &str) -> bool {
    h.query_all_by_label_contains(text).next().is_some()
}

pub fn wait(h: &mut Window, what: &str, ready: impl Fn(&Window) -> bool) {
    for _ in 0..400 {
        h.step();
        if ready(h) {
            let _ = h.try_run();
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("{what} did not appear");
}

pub fn expect(h: &mut Window, text: &str) {
    wait(h, text, |h| has(h, text));
}

pub fn press(h: &mut Window, modifiers: Modifiers, key: Key) {
    h.key_press_modifiers(modifiers, key);
    settle(h);
}

/// A control found by its whole label, focused and pressed. Only for getting to a page.
pub fn click(h: &mut Window, label: &str) {
    menu_line::reveal(h, label);
    h.query_all_by_label(label)
        .find(is_control)
        .unwrap_or_else(|| panic!("No control \"{label}\""))
        .focus();
    settle(h);
    press(h, Modifiers::NONE, Key::Enter);
}

fn type_into(h: &mut Window, editor: &str, text: &str) {
    h.query_all_by_label_contains(editor)
        .find(|node| node.accesskit_node().role() == Role::TextInput)
        .unwrap_or_else(|| panic!("No editor \"{editor}\""))
        .focus();
    settle(h);
    press(h, Modifiers::COMMAND, Key::A);
    h.event(egui::Event::Text(text.into()));
    settle(h);
}

pub fn palette(h: &mut Window, query: &str) {
    press(h, Modifiers::COMMAND, Key::P);
    h.event(egui::Event::Text(query.into()));
    settle(h);
    press(h, Modifiers::NONE, Key::Enter);
}

/// The window on the demo lab with the check database already loaded.
pub fn window(files: &Files) -> Window {
    let mut app = PulseApp::with_state(None, Some(files.dir.path().join("state.json")));
    app.open_solution(&files.manifest, &files.mapping);
    let mut h = Harness::builder()
        .with_size(egui::vec2(WIDTH, HEIGHT))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(30)
        .with_accessibility_check(false)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    expect(&mut h, "Palette");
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
    h
}

/// Controls and texts that end right of the window. The strip of open tabs scrolls sideways on
/// purpose and is left out.
fn past_the_edge(h: &Window) -> Vec<String> {
    const TABS: [&str; 4] = ["Tab · ", "Claim tab · ", "Karta · ", "Karta tezy · "];
    let strips: Vec<_> = h
        .query_all(By::new())
        .filter(|node| TABS.iter().any(|tab| name(node).starts_with(tab)))
        .map(|node| node.rect().y_range())
        .collect();
    h.query_all(By::new())
        .filter(|node| node.accesskit_node().bounding_box().is_some())
        .filter(|node| {
            let rect = node.rect();
            rect.right() > WIDTH + 0.5
                && !strips.iter().any(|strip| strip.contains(rect.center().y))
        })
        .map(|node| {
            let rect = node.rect();
            format!(
                "{:?} {:?} x {:.0}..{:.0}",
                node.accesskit_node().role(),
                name(&node),
                rect.left(),
                rect.right()
            )
        })
        .collect()
}

pub fn fits(h: &Window, page: &str) {
    let out = past_the_edge(h);
    assert!(out.is_empty(), "{page} reaches past the window: {out:#?}");
}

/// Presses Tab until `wanted` holds the focus.
pub fn tab_to(h: &mut Window, what: &str, wanted: impl Fn(&Node<'_>) -> bool) {
    for _ in 0..600 {
        if h.query_all(By::new())
            .any(|node| node.is_focused() && wanted(&node))
        {
            return;
        }
        press(h, Modifiers::NONE, Key::Tab);
    }
    panic!("Tab never reached {what}");
}

pub fn tab_and_enter(h: &mut Window, label: &str) {
    tab_to(h, label, |node| is_control(node) && name(node) == label);
    press(h, Modifiers::NONE, Key::Enter);
}
