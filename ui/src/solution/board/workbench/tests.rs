use crate::solution::look::status_bar;
use crate::{egui, solution::testkit, PulseApp};
use egui::{Key, Modifiers};
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness,
};
use pulse::{
    solution::{Mapping, Workspace},
    verification::VerificationStore,
};
use std::{fs, path::Path};

const CLAIM: &str = "C-017@2";
const CLAIM_TAB: &str = "Claim tab · C-017@2";
const FINDING: &str = "F-057";
const OPEN_RUN: &str = "Open run · RUN-041";
const OPEN_SAMPLE: &str = "Open sample · fine · S013";

/// The head of a result's page names its claim beside its caption; Details says the same words
/// on a line of its own.
fn on_result_head(h: &Harness<'_, PulseApp>, words: &str) {
    let head = h.get_by_label("Result in the history file").rect();
    let beside = h
        .query_all_by_label(words)
        .filter(|node| (node.rect().center().y - head.center().y).abs() < 6.)
        .count();
    assert_eq!(beside, 1, "{words}");
}

/// How often a place above the status line says this; the line repeats what is selected.
fn above_status(h: &Harness<'_, PulseApp>, label: &str) -> usize {
    let foot = h.ctx.content_rect().bottom() - status_bar::height();
    h.query_all_by_label(label)
        .filter(|node| node.rect().center().y < foot)
        .count()
}

fn research(database: Option<&Path>) -> Harness<'static, PulseApp> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let examples = root.join("docs/examples/experiments");
    let mut mapping: Mapping =
        serde_json::from_slice(&fs::read(examples.join("local.json")).unwrap()).unwrap();
    for entry in mapping.values_mut() {
        entry.path = root.join(&entry.path);
    }
    let workspace = Workspace::load(
        fs::read_to_string(examples.join("history.solution.json")).unwrap(),
        &mapping,
    )
    .unwrap();
    let mut app = PulseApp::new(None);
    let studio = &mut app.model.solution;
    studio.active = true;
    studio.install(Box::new(workspace), false);
    if let Some(database) = database {
        studio.checks.path = database.display().to_string();
        let w = studio.workspace.clone().unwrap();
        studio.load_inbox(&w, None);
    }
    let mut h = Harness::builder()
        .with_size(egui::vec2(1440., 900.))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(20)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    testkit::settle(&mut h);
    if database.is_some() {
        assert!(h.state().model.solution.inbox.available());
        h.state_mut().model.solution.inbox.close();
        h.run();
    }
    h
}

fn back(h: &mut Harness<'_, PulseApp>) {
    h.key_press_modifiers(Modifiers::ALT, Key::ArrowLeft);
    h.run();
}

#[test]
fn claim_tree_click_and_double_click_do_different_things() {
    let mut h = research(None);
    h.query_all_by_label(CLAIM)
        .find(|node| node.accesskit_node().role() == egui::accesskit::Role::Button)
        .expect("first project's claim in the tree")
        .click();
    h.run();
    h.get_by_label("Claim · SEED");
    assert_eq!(above_status(&h, "Claim C-017, version 2"), 0);
    assert!(h.query_by_label(CLAIM_TAB).is_none());

    // Let the first click expire, then queue both clicks without an intervening
    // idle run so they are inside egui's multi-click interval.
    h.run_steps(40);
    let row = h
        .query_all_by_label(CLAIM)
        .find(|node| node.accesskit_node().role() == egui::accesskit::Role::Button)
        .unwrap();
    row.click();
    row.click();
    h.run();
    assert_eq!(above_status(&h, "Claim C-017, version 2"), 1);
    h.get_by_label(CLAIM_TAB);

    // The projected card and tree may share the alias. The row lives at left.
    let tree_claim = h
        .query_all_by_label(CLAIM)
        .min_by(|a, b| a.rect().left().total_cmp(&b.rect().left()))
        .unwrap();
    tree_claim.focus();
    h.run();
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(h.query_all_by_label(CLAIM_TAB).count(), 1);
    h.get_by_label("SYNAPSE").scroll_to_me();
    h.run();
    h.get_by_label("SYNAPSE").click();
    h.run();
    assert_eq!(above_status(&h, "Claim C-017, version 2"), 1);
    assert!(h.query_by_label("Claim · SEED").is_none());
}

#[test]
fn keyboard_follows_exact_seed_provenance_and_back_restores_focus() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("verification.sqlite");
    drop(VerificationStore::open(&db).unwrap());
    let original_db = fs::read(&db).unwrap();
    let mut h = research(Some(&db));
    h.query_all_by_label("SEED")
        .find(|node| node.accesskit_node().role() == egui::accesskit::Role::Button)
        .unwrap()
        .focus();
    h.run();
    h.event(egui::Event::Text(CLAIM.into()));
    h.run();
    h.get_by_label("Claim · SEED");
    assert_eq!(above_status(&h, "Claim C-017, version 2"), 0);
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(above_status(&h, "Claim C-017, version 2"), 1);

    // The link may lie below the fold of the page, where a pointer would hit the bottom panel.
    let finding =
        |node: &egui_kittest::Node<'_>| node.accesskit_node().role() == egui::accesskit::Role::Link;
    h.query_all_by_label(FINDING)
        .find(finding)
        .expect("finding in the claim card")
        .scroll_to_me();
    h.run();
    h.query_all_by_label(FINDING).find(finding).unwrap().click();
    h.run();
    on_result_head(&h, "disagrees with claim C-017, version 2");
    testkit::click(&mut h, OPEN_RUN);
    h.get_by_label("Declared run");
    h.get_by_label("seed-data / history.json");
    testkit::click(&mut h, OPEN_SAMPLE);
    h.get_by_label("Recomputed observation");
    h.get_by_label("SEED · seed-grid · S013");
    h.get_by_label("Opened from declared run · RUN-041");
    h.get_by_label("Threshold · ±0.2%");
    h.get_by_label("Over limit · +0.34 %");
    h.get_by_label("seed-data / seed.csv");
    let loc = &h.state().model.solution.nav.current;
    assert_eq!(loc.node, "seed");
    let cursor = loc.experiment.as_ref().unwrap();
    assert_eq!(
        (&*cursor.id, &*cursor.view, cursor.visible_sample()),
        ("seed-grid", "fine", Some("S013"))
    );

    testkit::click(&mut h, "coarse · 9");
    h.get_by_label("Grid coverage · 9 / 17");
    h.get_by_label("Absent from this view · S013");
    assert!(h.query_by_label("Over limit · +0.34 %").is_none());
    let cursor = h
        .state()
        .model
        .solution
        .nav
        .current
        .experiment
        .as_ref()
        .unwrap();
    assert_eq!(cursor.sample.as_deref(), Some("S013"));
    assert_eq!(cursor.visible_sample(), None);
    testkit::click(&mut h, "fine · 17");
    h.get_by_label("Over limit · +0.34 %");
    assert_eq!(
        h.state()
            .model
            .solution
            .nav
            .current
            .experiment
            .as_ref()
            .unwrap()
            .visible_sample(),
        Some("S013")
    );

    back(&mut h);
    h.get_by_label("Absent from this view · S013");
    assert!(h.get_by_label("fine · 17").is_focused());
    back(&mut h);
    h.get_by_label("Over limit · +0.34 %");
    assert!(h.get_by_label("coarse · 9").is_focused());
    testkit::click(&mut h, "Forward");
    h.get_by_label("Absent from this view · S013");
    back(&mut h);
    h.get_by_label("Over limit · +0.34 %");
    testkit::click(&mut h, "Back");
    assert!(h.get_by_label(OPEN_SAMPLE).is_focused());
    back(&mut h);
    assert!(h.get_by_label(OPEN_RUN).is_focused());
    back(&mut h);
    h.get_by_label("Claim · SEED");
    assert_eq!(above_status(&h, "Claim C-017, version 2"), 1);
    assert!(h.query_all_by_label(FINDING).any(|node| {
        node.accesskit_node().role() == egui::accesskit::Role::Link && node.is_focused()
    }));
    back(&mut h);
    assert_eq!(above_status(&h, "Claim C-017, version 2"), 0);
    assert!(h.query_all_by_label(CLAIM).any(|node| node.is_focused()));

    assert_eq!(fs::read(&db).unwrap(), original_db);
    assert!(VerificationStore::open_read_only(&db)
        .unwrap()
        .tasks()
        .unwrap()
        .is_empty());
}

#[test]
fn the_status_line_names_the_open_thing_and_the_folders_and_the_tabs_say_the_counts() {
    let h = research(None);
    let foot = h.ctx.content_rect().bottom() - status_bar::height();
    // What a list scrolls out of sight can stand here too, so the old words are looked for.
    let shown = foot..h.ctx.content_rect().bottom();
    let line: Vec<String> = h
        .query_all_by_role(egui::accesskit::Role::Label)
        .filter(|node| shown.contains(&node.rect().center().y))
        .filter_map(|node| {
            let node = node.accesskit_node();
            node.label().or_else(|| node.value())
        })
        .collect();
    assert_eq!(
        line.last().map(String::as_str),
        Some("2 of 2 folders found")
    );
    for gone in [
        "need your decision",
        "needs your decision ·",
        "things are missing",
        "files are not changed",
        "Lab checks",
        "awaiting your decision",
    ] {
        assert!(!line.iter().any(|words| words.contains(gone)), "{line:?}");
    }
    let folders = h.get_by_label("2 of 2 folders found");
    let said = folders.accesskit_node().description().unwrap_or_default();
    assert!(said.contains("your files are not changed"), "{said}");
    assert!(said.contains("On this computer"), "{said}");
    let described = |name: &str| {
        h.get_by_label(name)
            .accesskit_node()
            .description()
            .unwrap_or_default()
    };
    let attention = described("Panel tab · Needs attention");
    assert!(attention.contains("decision"), "{attention}");
    let checks = described("Panel tab · Check results");
    assert!(checks.starts_with("Lab checks: "), "{checks}");
    assert_eq!(described("Checks panel"), checks);
}
