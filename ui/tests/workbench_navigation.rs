mod menu_line;
use eframe::egui::{self, Key, Modifiers};
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness,
};
use pulse_ui::PulseApp;
use std::{path::Path, time::Duration};

mod support;

type Window = Harness<'static, PulseApp>;

fn open(manifest: &Path, map: &Path, width: f32) -> Window {
    let mut app = PulseApp::new(None);
    app.open_solution(manifest, map);
    Harness::builder()
        .with_size(egui::vec2(width, 960.))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(30)
        .with_accessibility_check(false)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app)
}

fn wait(h: &mut Window, label: &str) {
    wait_for(h, |h| h.query_all_by_label(label).next().is_some(), label);
}

fn wait_for(h: &mut Window, ready: impl Fn(&Window) -> bool, description: &str) {
    for _ in 0..400 {
        h.step();
        if ready(h) {
            h.run();
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("{description} did not appear");
}

/// Where the pages say this in their own words: a link to it and the status bar at the foot of the
/// window do not count.
fn on_pages(h: &Window, label: &str) -> Vec<egui::Rect> {
    let foot = h.get_by_label("2 of 2 folders found").rect().top();
    h.query_all_by_label(label)
        .filter(|node| node.accesskit_node().role() != egui::accesskit::Role::Link)
        .map(|node| node.rect())
        .filter(|rect| rect.center().y < foot)
        .collect()
}

/// The one place on the pages that says this.
fn on_page(h: &Window, label: &str) -> egui::Rect {
    let places = on_pages(h, label);
    assert_eq!(places.len(), 1, "{label}");
    places[0]
}

/// The head of a result's page names its claim beside its caption; Details says the same words
/// on a line of its own.
fn on_result_head(h: &Window, words: &str) {
    let head = h.get_by_label("Result in the history file").rect();
    let beside = h
        .query_all_by_label(words)
        .filter(|node| (node.rect().center().y - head.center().y).abs() < 6.)
        .count();
    assert_eq!(beside, 1, "{words}");
}

fn click(h: &mut Window, label: &str) {
    menu_line::reveal(h, label);
    h.get_by_label(label).scroll_to_me();
    h.run();
    h.get_by_label(label).click();
    h.run();
}

fn tree_open(h: &mut Window, label: &str) {
    tree_open_occurrence(h, label, 0);
}

fn tree_open_occurrence(h: &mut Window, label: &str, occurrence: usize) {
    h.query_all_by_label(label)
        .filter(|node| node.accesskit_node().role() == egui::accesskit::Role::Button)
        .nth(occurrence)
        .unwrap()
        .focus();
    h.run();
    h.key_press(Key::Enter);
    h.run();
}

fn palette(h: &mut Window, modifiers: Modifiers, query: &str) {
    h.key_press_modifiers(modifiers, Key::P);
    h.run();
    assert!(h.get_by_label("Search pages and commands").is_focused());
    h.event(egui::Event::Text(query.into()));
    h.run();
    h.key_press(Key::Enter);
    h.run();
    assert!(h.query_by_label("Search pages and commands").is_none());
}

fn seed(width: f32) -> Window {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let examples = root.join("docs/examples/experiments");
    let mut mapping: pulse::solution::Mapping =
        serde_json::from_slice(&std::fs::read(examples.join("local.json")).unwrap()).unwrap();
    for entry in mapping.values_mut() {
        entry.path = root.join(&entry.path);
    }
    let map = tempfile::NamedTempFile::new().unwrap();
    serde_json::to_writer(map.as_file(), &mapping).unwrap();
    let mut h = open(&examples.join("history.solution.json"), map.path(), width);
    wait(&mut h, "Palette");
    h
}

#[test]
fn start_lab_and_project_reach_the_exact_finding_and_run() {
    let mut h = seed(1440.);
    click(&mut h, "Open start page");
    click(&mut h, "Lab overview");
    h.get_by_label("2 projects · 2 folders found");
    h.query_all_by_label("Open project").next().unwrap().click();
    h.run();
    use egui::accesskit::Role;
    assert!(h
        .query_all_by_label("Question Q-grid")
        .any(|node| node.accesskit_node().role() == Role::Link));
    h.query_all_by_label("F-057")
        .find(|node| node.accesskit_node().role() == Role::Link)
        .unwrap()
        .scroll_to_me();
    h.run();
    h.query_all_by_label("F-057")
        .find(|node| node.accesskit_node().role() == Role::Link)
        .unwrap()
        .click();
    h.run();
    h.get_by_label("Tab · F-057");
    click(&mut h, "Open run · RUN-041");
    h.get_by_label("Tab · RUN-041");
    click(&mut h, "Open sample · fine · S013");
    h.get_by_label("Tab · S013");
    click(&mut h, "Back");
    click(&mut h, "Back");
    h.get_by_label("Tab · F-057");
    assert!(h.get_by_label("Open run · RUN-041").is_focused());
}

#[test]
fn formula_pages_keep_the_scoped_rule_and_link_to_its_measurements() {
    let mut h = seed(1440.);
    palette(&mut h, Modifiers::COMMAND, "Formula seed-grid");
    h.get_by_label("Tab · Formula · seed-grid");
    h.get_by_label("Δ = 100 × (observed / exp(s) − 1)");
    h.get_by_label("Threshold · |Δ| ≤ 0.2 %");
    h.get_by_label("Rule contract · seed-data / manifest.json");
    click(&mut h, "Measurements · fine");
    h.get_by_label("Tab · Measurements · fine");
    click(&mut h, "Back");
    assert!(h.get_by_label("Measurements · fine").is_focused());

    palette(&mut h, Modifiers::COMMAND, "Formula synapse-budget");
    h.get_by_label("Tab · Formula · synapse-budget");
    h.get_by_label("Δ = latency_ms − limit_ms");
    h.get_by_label("Rule contract · synapse-data / manifest.json");
    h.get_by_label("Tab · Formula · seed-grid");
}

#[test]
fn declared_schema_opens_from_the_tree_and_explains_mismatches() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path();
    let repository = path.join("data");
    std::fs::create_dir(&repository).unwrap();
    let map = path.join("local.json");
    let manifest = path.join("schema.solution.json");
    let write = |path: &Path, value: serde_json::Value| {
        std::fs::write(path, value.to_string()).unwrap();
    };
    write(
        &map,
        serde_json::json!({"repo":{"provider":"folder","path":repository}}),
    );
    write(
        &manifest,
        serde_json::json!({
            "formatVersion": 1, "framework": "research-boilerplate",
            "labId": "schema-lab", "solutionId": "schema", "entry": "lab",
            "repositories": [{"id":"repo","name":"Repo"}],
            "nodes": [
                {"id":"lab","kind":"group","name":"Lab","children":["north","south"]},
                {"id":"north","kind":"research","name":"North","bindings":[
                    {"repo":"repo","role":"main","root":"."},{"repo":"repo","role":"data","root":"."}
                ]},
                {"id":"south","kind":"research","name":"South","bindings":[
                    {"repo":"repo","role":"main","root":"."},{"repo":"repo","role":"data","root":"."}
                ]}
            ]
        }),
    );
    for (name, title, value) in [
        ("valid", "Temperature scan", "23.5"),
        ("invalid", "Invalid temperature scan", "wrong"),
    ] {
        let filename = format!("{name}.csv");
        std::fs::write(
            repository.join(&filename),
            format!("time,reading\n1,{value}\n"),
        )
        .unwrap();
        write(
            &repository.join(format!("{filename}.data.json")),
            serde_json::json!({
                "pulse":"data-v1","name":name,"title":title,"path":filename,"format":"csv",
                "schema":{"fields":[{"name":"time","type":"integer","unit":"s"},
                    {"name":"reading","type":"number","unit":"K"}]},
                "shape":{"kind":"series","x":"time","y":"reading"}
            }),
        );
    }

    let mut h = open(&manifest, &map, 1440.);
    wait(&mut h, "Palette");
    tree_open(&mut h, "Temperature scan");
    h.get_by_label("Tab · Temperature scan · North");
    h.get_by_label("Declared data schema");
    assert!(h
        .query_all_by_label("Points along one axis")
        .next()
        .is_some());
    h.get_by_label("K");
    h.get_by_label("23.5");
    assert!(h
        .query_by_label("Data unavailable for this schema")
        .is_none());
    // Only the project of the open page starts unfolded; the other one is unfolded by hand.
    click(&mut h, "Expand South");
    tree_open_occurrence(&mut h, "Temperature scan", 1);
    h.get_by_label("Tab · Temperature scan · South");
    h.get_by_label("Tab · Temperature scan · North");
    tree_open(&mut h, "Invalid temperature scan");
    h.get_by_label("Data unavailable for this schema");
    assert!(h
        .query_all_by_label_contains("declared type")
        .next()
        .is_some());

    click(&mut h, "Files");
    click(&mut h, "Find panel");
    h.get_by_label("Filter tree").focus();
    h.run();
    h.event(egui::Event::Text("valid.csv".into()));
    h.run();
    click(&mut h, "Lab panel");
    h.query_all_by_label("valid.csv").next().unwrap().focus();
    h.run();
    click(&mut h, "Declared data schema · Temperature scan");
    h.get_by_label("23.5");
}

#[test]
fn committed_record_uses_a_workbench_tab_and_the_same_navigation_history() {
    let (tmp, repo) = support::clone_bundle("half-life-3");
    let map = tmp.path().join("local.json");
    std::fs::write(
        &map,
        serde_json::json!({"notebook":{"provider":"git","path":repo}}).to_string(),
    )
    .unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut h = open(
        &root.join("docs/examples/solution/single.solution.json"),
        &map,
        1440.,
    );
    wait(&mut h, "Palette");
    h.key_press_modifiers(Modifiers::COMMAND, Key::K);
    h.run();
    h.event(egui::Event::Text("C-0001".into()));
    wait_for(
        &mut h,
        |h| {
            h.query_all_by_label_contains("C-0001 · Obserwacje")
                .next()
                .is_some()
        },
        "C-0001 in search results",
    );
    let document = h
        .query_all_by_label_contains("C-0001 · Obserwacje")
        .find(|node| node.accesskit_node().role() == egui::accesskit::Role::Button)
        .unwrap();
    document.click();
    h.run();
    click(&mut h, "Open in Records");
    h.get_by_label("File stamp");
    h.get_by_label("Palette");
    assert!(h.query_by_label("Back to Research").is_none());
    click(&mut h, "Back");
    assert!(h.get_by_label("Open in Records").is_focused());
    click(&mut h, "Forward");
    h.get_by_label("File stamp");
    h.key_press_modifiers(Modifiers::COMMAND, Key::W);
    h.run();
    assert!(h.query_by_label("File stamp").is_none());
    h.get_by_label("Open in Records");
}

#[test]
fn project_return_restores_the_claim_and_selection() {
    let mut h = seed(1440.);
    tree_open(&mut h, "C-017@2");
    on_page(&h, "Claim C-017, version 2");
    h.get_by_label("Claim · SEED");
    tree_open(&mut h, "SYNAPSE");
    assert!(h.query_by_label("Claim C-017, version 2").is_none());
    tree_open(&mut h, "SEED");
    on_page(&h, "Claim C-017, version 2");
    h.get_by_label("Claim · SEED");
    assert_eq!(h.query_all_by_label("Claim tab · C-017@2").count(), 1);
    // A project's page links to its own claim by the same words, and the status bar keeps naming
    // what is selected in the tree; neither is the claim page.
    palette(&mut h, Modifiers::COMMAND, "SYNAPSE");
    assert!(on_pages(&h, "Claim C-017, version 2").is_empty());
    // The palette row "SEED · Project" opens the project page, not the claim left behind.
    palette(&mut h, Modifiers::COMMAND, "SEED");
    assert!(on_pages(&h, "Claim C-017, version 2").is_empty());
    // Each of the two projects asked for has its own tab, named with the project.
    h.get_by_label("Tab · Project SEED");
    h.get_by_label("Tab · Project SYNAPSE");
}

#[test]
fn palette_finds_the_exact_claim_from_the_lab() {
    let mut h = seed(1440.);
    palette(&mut h, Modifiers::COMMAND, "C-017");
    h.get_by_label("Claim C-017, version 2");
    palette(&mut h, Modifiers::COMMAND, "F-057");
    h.get_by_label("Result in the history file");
    on_result_head(&h, "disagrees with claim C-017, version 2");
    palette(&mut h, Modifiers::COMMAND, "RUN-041");
    h.get_by_label("Declared run");
    click(&mut h, "Open sample · fine · S013");
    h.get_by_label("Tab · S013");
    click(&mut h, "coarse · 9");
    h.get_by_label("Absent from this view · S013");
    assert_eq!(h.query_all_by_label("Tab · S013").count(), 1);
    click(&mut h, "fine · 17");
    h.get_by_label("Over limit · +0.34 %");
    assert_eq!(h.query_all_by_label("Tab · S013").count(), 1);
}

#[test]
fn command_palette_controls_split_and_panels() {
    let mut h = seed(1440.);
    tree_open(&mut h, "C-017@2");
    palette(
        &mut h,
        Modifiers::COMMAND.plus(Modifiers::SHIFT),
        "Split editor",
    );
    h.get_by_label("Close split");
    h.get_by_label("Activate pane");
    h.get_by_label("Claim tab · C-017@2");
    click(&mut h, "Close split");
    assert!(h.query_by_label("Activate pane").is_none());

    // The panel is open from the start; its head hides it and the reset brings it back.
    h.get_by_label("Missing or broken information · 5");
    click(&mut h, "Hide panel · Needs attention");
    assert!(h
        .query_by_label("Missing or broken information · 5")
        .is_none());
    click(&mut h, "More");
    click(&mut h, "Reset layout");
    h.get_by_label("Missing or broken information · 5");
    h.get_by_label("By topic");
    h.get_by_label("2 of 2 folders found");
    // The lab's checks are said by the tab of their results, not by the status bar.
    let checks = h.get_by_label("Panel tab · Check results");
    let said = checks.accesskit_node().description().unwrap_or_default();
    assert!(said.contains("Lab checks:"), "{said}");
}

#[test]
fn split_follows_links_and_keeps_its_own_back_and_forward_trail() {
    let mut h = seed(1440.);
    tree_open(&mut h, "C-017@2");
    h.key_press_modifiers(Modifiers::COMMAND, Key::Backslash);
    h.run();
    assert_eq!(on_pages(&h, "Claim C-017, version 2").len(), 2);

    // The results stand below the reasons, so the link may be under the edge of the pane.
    h.query_all_by_label("F-057")
        .max_by(|a, b| a.rect().left().total_cmp(&b.rect().left()))
        .unwrap()
        .scroll_to_me();
    h.run();
    h.query_all_by_label("F-057")
        .max_by(|a, b| a.rect().left().total_cmp(&b.rect().left()))
        .unwrap()
        .click();
    h.run();
    assert!(
        on_page(&h, "Claim C-017, version 2").left()
            < h.get_by_label("Result in the history file").rect().left()
    );
    h.get_by_label("Open run · RUN-041");

    click(&mut h, "Pane back");
    assert_eq!(on_pages(&h, "Claim C-017, version 2").len(), 2);
    assert!(h.query_by_label("Result in the history file").is_none());
    assert!(h
        .query_all_by_label("F-057")
        .max_by(|a, b| a.rect().left().total_cmp(&b.rect().left()))
        .unwrap()
        .is_focused());
    click(&mut h, "Pane forward");
    h.get_by_label("Result in the history file");
    click(&mut h, "Activate pane");
    assert!(
        h.get_by_label("Result in the history file").rect().left()
            < on_page(&h, "Claim C-017, version 2").left()
    );
}

#[test]
fn claim_uses_show_the_relations_of_the_exact_revision() {
    let mut h = seed(1440.);
    tree_open(&mut h, "C-017@2");
    h.key_press_modifiers(Modifiers::SHIFT, Key::F12);
    h.run();
    h.get_by_label("Map of connections");
    let graph_left = h.get_by_label("Map of connections").rect().left();
    h.get_by_label("disagrees");
    h.get_by_label("S013");
    h.query_all_by_label("F-057")
        .find(|node| node.rect().left() >= graph_left)
        .expect("finding in graph")
        .focus();
    h.run();
    h.key_press(Key::Enter);
    h.run();
    on_result_head(&h, "disagrees with claim C-017, version 2");
    click(&mut h, "Back");
    h.get_by_label("Map of connections");
    assert!(h
        .query_all_by_label("F-057")
        .any(|node| { node.rect().left() >= graph_left && node.is_focused() }));
}

#[test]
fn compact_workbench_explains_split_and_keeps_the_claim_open() {
    let mut h = seed(780.);
    h.key_press_modifiers(Modifiers::COMMAND, Key::B);
    h.run();
    h.get_by_label("By topic");
    tree_open(&mut h, "C-017@2");
    h.get_by_label("Claim C-017, version 2");
    h.key_press_modifiers(Modifiers::COMMAND, Key::Backslash);
    h.run();
    h.get_by_label("Splitting needs a wider window.");
    h.get_by_label("Claim C-017, version 2");
    assert!(h.query_by_label("Activate pane").is_none());
}

#[test]
fn the_frame_says_the_data_are_made_up_and_offers_search_and_help() {
    let mut h = seed(1440.);
    h.get_by_label("Made-up test data");
    h.get_by_label("Palette");
    click(&mut h, "Help");
    h.get_by_label("Tab · Help");
}

#[test]
fn a_fresh_lab_opens_start_and_the_first_claim() {
    let h = seed(1440.);
    h.get_by_label("Tab · Start");
    h.get_by_label("Claim tab · C-017@2");
    assert_eq!(h.query_all_by_label_contains("Tab · ").count(), 1);
    assert_eq!(h.query_all_by_label_contains("Claim tab · ").count(), 1);
    on_page(&h, "Claim C-017, version 2");
    assert!(h.get_by_label("Back").accesskit_node().is_disabled());
    // Details says what it is about: the claim in front, not the lab.
    h.get_by_label("Claim · SEED");
}

#[test]
fn closing_the_first_tabs_shows_start_and_then_the_old_view() {
    let mut h = seed(1440.);
    h.key_press_modifiers(Modifiers::COMMAND, Key::W);
    h.run();
    assert!(h.query_by_label("Claim tab · C-017@2").is_none());
    h.get_by_label("Tab · Start");
    assert!(on_pages(&h, "Claim C-017, version 2").is_empty());
    assert!(h.query_all_by_label("Where you left off").next().is_some());
    assert!(h.get_by_label("Back").accesskit_node().is_disabled());

    h.key_press_modifiers(Modifiers::COMMAND, Key::W);
    h.run();
    assert_eq!(h.query_all_by_label_contains("Tab · ").count(), 0);
    assert_eq!(h.query_all_by_label_contains("Claim tab · ").count(), 0);
    assert!(h.query_all_by_label("Where you left off").next().is_none());
    assert!(on_pages(&h, "Claim C-017, version 2").is_empty());
    assert!(h.get_by_label("Back").accesskit_node().is_disabled());
}
