use eframe::egui::{self, Key, Modifiers};
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness, Node,
};
use pulse_ui::PulseApp;
use std::{fs, path::Path, time::Duration};

type Window = Harness<'static, PulseApp>;

const STATUS_LINE: f32 = 22.0;
const CLAIM: &str = "C-017@2";
const CLAIM_TAB: &str = "Claim tab · C-017@2";
const TREE_FILTER: &str = "Filter tree";

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn open(
    examples: &Path,
    manifest: &str,
    size: [f32; 2],
    customize: impl FnOnce(&mut pulse::solution::Mapping, &Path),
) -> Window {
    open_retained(examples, manifest, size, customize).1
}

fn open_retained(
    examples: &Path,
    manifest: &str,
    size: [f32; 2],
    customize: impl FnOnce(&mut pulse::solution::Mapping, &Path),
) -> (tempfile::TempDir, Window) {
    let temp = tempfile::tempdir().unwrap();
    let map = temp.path().join("local.json");
    let mut mapping: pulse::solution::Mapping =
        serde_json::from_slice(&fs::read(examples.join("local.json")).unwrap()).unwrap();
    for entry in mapping.values_mut() {
        entry.path = root().join(&entry.path);
    }
    customize(&mut mapping, temp.path());
    fs::write(&map, serde_json::to_vec(&mapping).unwrap()).unwrap();
    let mut app = PulseApp::new(None);
    app.open_solution(&examples.join(manifest), &map);
    let mut h = Harness::builder()
        .with_size(egui::vec2(size[0], size[1]))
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
            return (temp, h);
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("Workbench did not mount the solution");
}

fn wait_for_label(h: &mut Window, label: &str) {
    for _ in 0..400 {
        h.step();
        if present(h, label) {
            h.run();
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("{label} did not appear");
}

fn seed(
    manifest: &str,
    width: f32,
    customize: impl FnOnce(&mut pulse::solution::Mapping, &Path),
) -> Window {
    open(
        &root().join("docs/examples/experiments"),
        manifest,
        [width, 900.],
        customize,
    )
}

fn copy_seed_fixture(destination: &Path) {
    fs::create_dir(destination).unwrap();
    for file in ["manifest.json", "seed.csv", "history.json"] {
        fs::copy(
            root().join("fixtures/seed").join(file),
            destination.join(file),
        )
        .unwrap();
    }
}

fn button<'a>(h: &'a Window, label: &'a str) -> Node<'a> {
    h.query_all_by_label(label)
        .filter(|node| node.accesskit_node().role() == egui::accesskit::Role::Button)
        .min_by(|a, b| a.rect().left().total_cmp(&b.rect().left()))
        .unwrap_or_else(|| panic!("No button named {label}"))
}

/// The first tree row with this name below the row of one folder. Rows fill the panel, so their
/// left edge no longer tells two files of the same name apart.
fn under<'a>(h: &'a Window, folder: &str, name: &'a str) -> Node<'a> {
    let top = button(h, folder).rect().top();
    h.query_all_by_label(name)
        .filter(|node| node.accesskit_node().role() == egui::accesskit::Role::Button)
        .filter(|node| node.rect().top() > top)
        .min_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
        .unwrap_or_else(|| panic!("No {name} under {folder}"))
}

/// Matches above the status line, which repeats the name of what is selected.
fn above_status<'a>(h: &'a Window, label: &'a str) -> Vec<Node<'a>> {
    let foot = h.ctx.content_rect().bottom() - STATUS_LINE;
    h.query_all_by_label(label)
        .filter(|node| node.rect().center().y < foot)
        .collect()
}

/// The one place above the status line that says this.
fn said_once(h: &Window, label: &str) {
    assert_eq!(above_status(h, label).len(), 1, "{label}");
}

fn visible(h: &Window, node: &Node<'_>) {
    let viewport = h.ctx.content_rect();
    assert!(
        viewport.contains(node.rect().center()),
        "{node:?} outside {viewport:?}"
    );
}

fn click(h: &mut Window, label: &str) {
    button(h, label).scroll_to_me();
    h.run();
    let target = button(h, label);
    visible(h, &target);
    target.click();
    h.run();
}

fn click_named(h: &mut Window, label: &str) {
    h.get_by_label(label).scroll_to_me();
    h.run();
    let target = h.get_by_label(label);
    visible(h, &target);
    target.click();
    h.run();
}

fn key(h: &mut Window, key: Key) {
    h.key_press(key);
    h.run();
}

fn focus(h: &mut Window, label: &str) {
    button(h, label).focus();
    h.run();
    let target = button(h, label);
    visible(h, &target);
    assert!(target.is_focused(), "{label} lost focus");
}

fn history(h: &mut Window, forward: bool) {
    h.key_press_modifiers(
        Modifiers::ALT,
        if forward {
            Key::ArrowRight
        } else {
            Key::ArrowLeft
        },
    );
    h.run();
}

fn enter(h: &mut Window, label: &str) {
    focus(h, label);
    key(h, Key::Enter);
}

/// The tree filter is typed and read in Find; the Lab tree then shows the matching rows.
fn in_find<T>(h: &mut Window, act: impl FnOnce(&mut Window) -> T) -> T {
    let away = !present(h, TREE_FILTER);
    if away {
        click(h, "Find panel");
    }
    let out = act(h);
    if away {
        click(h, "Lab panel");
    }
    out
}

fn tree_filter(h: &mut Window) -> String {
    in_find(h, |h| {
        h.get_by_label(TREE_FILTER)
            .accesskit_node()
            .value()
            .unwrap_or_default()
    })
}

fn filter(h: &mut Window, value: &str) {
    in_find(h, |h| type_filter(h, value));
}

fn type_filter(h: &mut Window, value: &str) {
    h.get_by_label(TREE_FILTER).focus();
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    if value.is_empty() {
        h.key_press(Key::Backspace);
    } else {
        h.event(egui::Event::Text(value.into()));
    }
    h.run();
}

fn ensure_open(h: &mut Window, label: &str) {
    let toggle = format!("Expand {label}");
    if h.query_by_label(&toggle).is_some() {
        click(h, &toggle);
    }
    h.get_by_label(&format!("Collapse {label}"));
}

fn present(h: &Window, label: &str) -> bool {
    h.query_all_by_label(label).next().is_some()
}

/// The window opens with the claim in a tab; a test about opening it closes that tab first,
/// which leaves Start in front and nothing in Back.
fn close_first_claim(h: &mut Window) {
    h.get_by_label(CLAIM_TAB);
    h.key_press_modifiers(Modifiers::COMMAND, Key::W);
    h.run();
    assert!(!present(h, CLAIM_TAB));
}

#[test]
fn lab_projects_expand_independently_and_project_selection_does_not_open() {
    let mut h = seed("history.solution.json", 1440., |_, _| {});
    click(&mut h, "Collapse all");
    if present(&h, "Expand SEED + SYNAPSE") {
        ensure_open(&mut h, "SEED + SYNAPSE");
    }
    ensure_open(&mut h, "SEED");
    ensure_open(&mut h, "SYNAPSE");
    click(&mut h, "Collapse SEED");
    h.get_by_label("Collapse SYNAPSE");
    click(&mut h, "SEED");
    h.get_by_label("Open selected item");
    assert!(present(&h, "Does evaluating the intermediate grid points change the conclusion about the residual limit?"));
    assert!(button(&h, "Back").accesskit_node().is_disabled());
    click(&mut h, "Open selected item");
    assert!(!button(&h, "Back").accesskit_node().is_disabled());
    click(&mut h, "Open lab overview");
    h.get_by_label("Tab · Lab overview");
}

#[test]
fn tree_click_keyboard_peek_and_open_share_the_exact_claim() {
    let mut h = seed("history.solution.json", 1440., |_, _| {});
    close_first_claim(&mut h);
    filter(&mut h, "entire restricted interval");
    click(&mut h, CLAIM);
    assert!(!present(&h, CLAIM_TAB));
    assert!(button(&h, "Back").accesskit_node().is_disabled());
    h.get_by_label("Open selected item");

    key(&mut h, Key::ArrowLeft);
    assert!(button(&h, "Claims").is_focused());
    key(&mut h, Key::ArrowRight);
    assert!(button(&h, CLAIM).is_focused());
    key(&mut h, Key::Home);
    let first = if present(&h, "Collapse SEED + SYNAPSE") {
        "SEED + SYNAPSE"
    } else {
        "SEED"
    };
    assert!(button(&h, first).is_focused());
    key(&mut h, Key::End);
    assert!(button(&h, CLAIM).is_focused());
    key(&mut h, Key::ArrowUp);
    assert!(button(&h, "Claims").is_focused());
    key(&mut h, Key::ArrowDown);
    assert!(button(&h, CLAIM).is_focused());
    h.event(egui::Event::Text("seed".into()));
    h.run();
    assert!(button(&h, "SEED").is_focused());
    key(&mut h, Key::End);
    assert!(button(&h, CLAIM).is_focused());
    assert!(button(&h, "Back").accesskit_node().is_disabled());

    key(&mut h, Key::Space);
    h.get_by_label("Quick look");
    assert!(!present(&h, CLAIM_TAB));
    key(&mut h, Key::Escape);
    assert!(!present(&h, "Quick look"));
    assert!(button(&h, CLAIM).is_focused());

    h.run_steps(40);
    let row = button(&h, CLAIM);
    row.click();
    row.click();
    h.run();
    h.get_by_label(CLAIM_TAB);
    said_once(&h, "Claim C-017, version 2");
    history(&mut h, false);
    assert!(button(&h, CLAIM).is_focused());
    assert!(above_status(&h, "Claim C-017, version 2").is_empty());
    enter(&mut h, CLAIM);
    said_once(&h, "Claim C-017, version 2");
    assert_eq!(h.query_all_by_label(CLAIM_TAB).count(), 1);
    filter(&mut h, "no-matching-claim");
    h.get_by_label("No matching tree entries");
    h.get_by_label("Open selected item");
    click(&mut h, "Reveal active page");
    assert!(
        h.query_all_by_label(CLAIM).any(|node| node.is_focused()),
        "Reveal left focus on button {:?}, text input {:?}",
        h.query_all_by_role(egui::accesskit::Role::Button)
            .find(|node| node.is_focused())
            .map(|node| node.accesskit_node().label()),
        h.query_all_by_role(egui::accesskit::Role::TextInput)
            .find(|node| node.is_focused())
            .map(|node| node.accesskit_node().label())
    );
    assert!(tree_filter(&mut h).is_empty());
}

#[test]
fn files_and_topics_keep_independent_filters_and_restore_the_tree_on_back() {
    let mut h = seed("history.solution.json", 1440., |_, _| {});
    filter(&mut h, "F-057");
    enter(&mut h, "F-057");
    h.get_by_label("Open run · RUN-041");
    click(&mut h, "Files");
    filter(&mut h, "seed.csv");
    click(&mut h, "seed.csv");
    h.get_by_label("Open selected item");
    enter(&mut h, "seed.csv");
    assert!(!present(&h, "Open run · RUN-041"));
    history(&mut h, false);
    h.get_by_label("Open run · RUN-041");
    assert!(button(&h, "seed.csv").is_focused());
    assert_eq!(tree_filter(&mut h), "seed.csv");
    click(&mut h, "By topic");
    assert_eq!(tree_filter(&mut h), "F-057");
    assert!(!h
        .query_all_by_label("seed.csv")
        .any(|node| node.accesskit_node().role() == egui::accesskit::Role::Button));
    assert!(present(&h, "F-057"));
    h.get_by_label("Dataset");
    said_once(&h, "D-031@1");
    h.get_by_label("17 samples");
    click(&mut h, "Files");
    h.get_by_label("File");
    button(&h, "seed.csv");
    history(&mut h, true);
    assert!(!present(&h, "Open run · RUN-041"));
}

#[test]
fn by_topic_links_lead_to_the_exact_fine_sample() {
    let mut h = seed("history.solution.json", 1440., |_, _| {});
    filter(&mut h, "F-057");
    enter(&mut h, "F-057");
    click_named(&mut h, "Open run · RUN-041");
    click(&mut h, "Open sample · fine · S013");
    h.get_by_label("SEED · seed-grid · S013");
    h.get_by_label("Threshold · ±0.2%");
    h.get_by_label("Over limit · +0.34 %");
    click(&mut h, "coarse · 9");
    h.get_by_label("Grid coverage · 9 / 17");
    h.get_by_label("Absent from this view · S013");
    click(&mut h, "fine · 17");
    h.get_by_label("Grid coverage · 17 / 17");
    h.get_by_label("Over limit · +0.34 %");
}

#[test]
fn repeated_claim_aliases_open_distinct_project_cards() {
    let mut h = seed("history.solution.json", 1440., |_, _| {});
    close_first_claim(&mut h);
    filter(&mut h, "entire restricted interval");
    enter(&mut h, CLAIM);
    assert!(present(
        &h,
        "For |s| <= 0.02 absolute relative error against exp(s) is at most 0.2%."
    ));
    filter(&mut h, "Each workload stays");
    enter(&mut h, CLAIM);
    assert!(present(
        &h,
        "Each workload stays within its latency budget."
    ));
    assert_eq!(h.query_all_by_label(CLAIM_TAB).count(), 2);
    history(&mut h, false);
    assert!(present(
        &h,
        "For |s| <= 0.02 absolute relative error against exp(s) is at most 0.2%."
    ));
    history(&mut h, true);
    assert!(present(
        &h,
        "Each workload stays within its latency budget."
    ));
}

#[test]
fn files_open_scoped_record_and_back_reveals_its_own_occurrence() {
    let examples = root().join("docs/examples/solution");
    let mut h = open(
        &examples,
        "research.solution.json",
        [1440., 900.],
        |_, _| {},
    );
    click(&mut h, "Files");
    filter(&mut h, "C-0013.md");
    under(&h, "Publikacje", "C-0013.md").focus();
    h.run();
    let papers = under(&h, "Publikacje", "C-0013.md").accesskit_node().id();
    click(&mut h, "By topic");
    h.get_by_label("Research document");
    // The file's path stands in the fold about where the record comes from.
    click_named(&mut h, "Session, checksums and files");
    h.get_by_label("lab-01/latency/papers/claims/C-0013.md");
    click_named(&mut h, "Session, checksums and files");
    click(&mut h, "Files");
    h.get_by_label("File");
    under(&h, "Publikacje", "C-0013.md").focus();
    h.run();
    key(&mut h, Key::Enter);
    assert!(present(&h, "papers / claims/C-0013.md"));
    assert!(!present(&h, "model / study/claims/C-0013.md"));
    history(&mut h, false);
    assert!(under(&h, "Publikacje", "C-0013.md").is_focused());
    assert_eq!(
        under(&h, "Publikacje", "C-0013.md").accesskit_node().id(),
        papers
    );
    history(&mut h, true);
    assert!(present(&h, "papers / claims/C-0013.md"));
}

#[test]
fn claim_source_opens_the_exact_captured_contract_and_back_restores_the_tree() {
    let mut h = seed("history.solution.json", 1440., |_, _| {});
    filter(&mut h, "entire restricted interval");
    focus(&mut h, CLAIM);
    let row_id = button(&h, CLAIM).accesskit_node().id();
    click(&mut h, "Show source");
    h.get_by_label("Tab · manifest.json");
    assert!(present(&h, "seed · seed-data / manifest.json"));
    assert!(!present(&h, "synapse · synapse-data / manifest.json"));
    assert!(button(&h, "manifest.json").is_focused());

    history(&mut h, false);
    assert_eq!(button(&h, CLAIM).accesskit_node().id(), row_id);
    assert!(button(&h, CLAIM).is_focused());
    assert_eq!(tree_filter(&mut h), "entire restricted interval");
}

#[test]
fn history_file_connection_opens_the_existing_exact_history_page() {
    let mut h = seed("history.solution.json", 1440., |_, _| {});
    click(&mut h, "Files");
    filter(&mut h, "history.json");
    focus(&mut h, "history.json");
    let row_id = button(&h, "history.json").accesskit_node().id();
    click_named(&mut h, "Declared history · seed-grid");
    h.get_by_label("Tab · History of claim C-017");
    click(&mut h, "Show declared history");
    h.get_by_label("Synthetic history");
    assert!(present(&h, "Open sample · fine · S013"));
    history(&mut h, false);
    assert_eq!(button(&h, "history.json").accesskit_node().id(), row_id);
    assert!(button(&h, "history.json").is_focused());
}

#[test]
fn file_connection_in_split_keeps_its_own_page_and_return_focus() {
    let mut h = seed("history.solution.json", 1440., |_, _| {});
    click(&mut h, "Files");
    filter(&mut h, "history.json");
    enter(&mut h, "history.json");
    h.get_by_label("Tab · history.json");
    h.key_press_modifiers(Modifiers::COMMAND, Key::Backslash);
    h.run();
    let label = "Declared history · seed-grid";
    let mut links = h.query_all_by_label(label).collect::<Vec<_>>();
    links.sort_by(|a, b| a.rect().left().total_cmp(&b.rect().left()));
    assert_eq!(links.len(), 3, "primary, split, and inspector");
    let link = &links[1];
    let id = link.accesskit_node().id();
    visible(&h, link);
    link.click();
    h.run();
    h.get_by_label("Show declared history");
    h.get_by_label("Tab · history.json");
    assert!(!present(&h, "Tab · History of claim C-017"));
    click(&mut h, "Pane back");
    assert!(h
        .query_all_by_label(label)
        .any(|link| { link.accesskit_node().id() == id && link.is_focused() }));
}

#[test]
fn measurement_file_connection_opens_the_existing_series_for_its_consumer() {
    let examples = root().join("docs/examples/solution");
    let mut h = open(
        &examples,
        "research.solution.json",
        [1440., 900.],
        |_, _| {},
    );
    click(&mut h, "Files");
    filter(&mut h, "latency.samples.json");
    focus(&mut h, "latency.samples.json");
    click_named(&mut h, "Document data · Czas odpowiedzi w serii A");
    h.get_by_label("Tab · Measurements");
    assert!(present(&h, "measurements/series/a/latency.samples.json"));
    if !present(&h, "A-02  ·  18.4 ms") {
        click_named(&mut h, "Samples · absolute magnitude");
    }
    h.get_by_label("A-02  ·  18.4 ms");
}

#[test]
fn repeated_project_occurrences_keep_separate_branches_and_one_claim_tab() {
    let temp = tempfile::tempdir().unwrap();
    let manifest = temp.path().join("dag.solution.json");
    let examples = root().join("docs/examples/experiments");
    let mut raw: serde_json::Value =
        serde_json::from_slice(&fs::read(examples.join("history.solution.json")).unwrap()).unwrap();
    let nodes = raw["nodes"].as_array_mut().unwrap();
    nodes[0]["children"] = serde_json::json!(["first", "second", "synapse"]);
    nodes.extend([
        serde_json::json!({"id":"first", "name":"First group", "kind":"group", "children":["seed"]}),
        serde_json::json!({"id":"second", "name":"Second group", "kind":"group", "children":["seed"]}),
    ]);
    fs::write(&manifest, serde_json::to_vec(&raw).unwrap()).unwrap();

    let mut h = open(
        &examples,
        manifest.to_str().unwrap(),
        [1440., 900.],
        |_, _| {},
    );
    close_first_claim(&mut h);
    filter(&mut h, "entire restricted interval");
    assert_eq!(h.query_all_by_label(CLAIM).count(), 2);
    click(&mut h, "Collapse First group");
    assert_eq!(h.query_all_by_label(CLAIM).count(), 1);
    enter(&mut h, CLAIM);
    h.get_by_label(CLAIM_TAB);

    click(&mut h, "Expand First group");
    click(&mut h, "Collapse Second group");
    enter(&mut h, CLAIM);
    assert_eq!(h.query_all_by_label(CLAIM_TAB).count(), 1);
    said_once(&h, "Claim C-017, version 2");
}

#[test]
fn captured_files_show_aggregated_roles_and_unknown_uses() {
    let temp = tempfile::tempdir().unwrap();
    let local_seed = temp.path().join("seed");
    copy_seed_fixture(&local_seed);
    fs::write(local_seed.join("notes.bin"), [0_u8, 1, 2, 3]).unwrap();
    let mut h = seed("history.solution.json", 1440., |mapping, _| {
        mapping.get_mut("seed-data").unwrap().path = local_seed.clone();
    });
    fs::write(local_seed.join("notes.bin"), [7_u8; 100]).unwrap();
    click(&mut h, "Files");
    filter(&mut h, "notes.bin");
    click(&mut h, "notes.bin");
    h.get_by_label("No known use in this project");
    // The size and the roles stand in the closed part about where this comes from.
    click_named(&mut h, "Session, checksums and files");
    h.get_by_label("Folder · 4 B");
    assert!(!present(&h, "Folder · 100 B"));
    assert!(h.query_all_by_label_contains("notes.bin").count() >= 2);
    filter(&mut h, "seed-data");
    focus(&mut h, "seed-data");
    key(&mut h, Key::ArrowRight);
    h.get_by_label("Folder in SEED");
    h.get_by_label("Main · Data");
}

#[test]
fn refresh_reports_the_unavailable_pin_and_only_explicitly_opens_the_new_file() {
    let temp = tempfile::tempdir().unwrap();
    let local_seed = temp.path().join("seed");
    copy_seed_fixture(&local_seed);
    let notes = local_seed.join("notes.bin");
    fs::write(&notes, [0_u8; 4]).unwrap();
    let (_mapping, mut h) = open_retained(
        &root().join("docs/examples/experiments"),
        "history.solution.json",
        [1440., 900.],
        |mapping, _| mapping.get_mut("seed-data").unwrap().path = local_seed,
    );
    click(&mut h, "Files");
    filter(&mut h, "notes.bin");
    enter(&mut h, "notes.bin");
    h.get_by_label("Tab · notes.bin");
    assert!(present(&h, "Folder · 4 B"));

    fs::write(&notes, [7_u8; 100]).unwrap();
    key(&mut h, Key::F5);
    wait_for_label(&mut h, "Pinned version unavailable · notes.bin");
    assert!(!present(&h, "Tab · notes.bin"));
    assert!(!present(&h, "Folder · 4 B"));
    assert!(!present(&h, "Folder · 100 B"));

    click(&mut h, "Files");
    filter(&mut h, "notes.bin");
    enter(&mut h, "notes.bin");
    h.get_by_label("Tab · notes.bin");
    assert!(present(&h, "Folder · 100 B"));
    assert!(!present(&h, "Folder · 4 B"));
}

#[test]
fn files_stay_within_the_declared_binding_components() {
    let temp = tempfile::tempdir().unwrap();
    let source = temp.path().join("seed");
    fs::create_dir(&source).unwrap();
    copy_seed_fixture(&source.join("visible"));
    fs::create_dir(source.join("visible-adjacent")).unwrap();
    fs::write(source.join("visible-adjacent/outside.bin"), [0_u8]).unwrap();
    fs::write(source.join("visible/inside.bin"), [0_u8]).unwrap();

    let examples = root().join("docs/examples/experiments");
    let original = fs::read_to_string(examples.join("history.solution.json")).unwrap();
    let mut raw: serde_json::Value = serde_json::from_str(&original).unwrap();
    for binding in raw["nodes"][1]["bindings"].as_array_mut().unwrap() {
        binding["root"] = serde_json::json!("visible");
    }
    raw["experiments"][0]["manifest"] = serde_json::json!("visible/manifest.json");
    raw["experiments"][0]["dataset"] = serde_json::json!("visible/seed.csv");
    raw["experiments"][0]["history"]["path"] = serde_json::json!("visible/history.json");
    let scope_manifest = temp.path().join("scoped.solution.json");
    fs::write(&scope_manifest, serde_json::to_vec(&raw).unwrap()).unwrap();

    let mut h = open(
        &examples,
        scope_manifest.to_str().unwrap(),
        [1440., 900.],
        |mapping, _| mapping.get_mut("seed-data").unwrap().path = source,
    );
    click(&mut h, "Files");
    filter(&mut h, "inside.bin");
    h.get_by_label("inside.bin");
    filter(&mut h, "outside.bin");
    h.get_by_label("No matching tree entries");
    assert!(!present(&h, "outside.bin"));
}

#[test]
fn large_file_branch_builds_only_rows_in_view_and_keys_reach_both_ends() {
    let temp = tempfile::tempdir().unwrap();
    let local_seed = temp.path().join("seed");
    copy_seed_fixture(&local_seed);
    for n in 0..96 {
        fs::write(local_seed.join(format!("bulk-{n:03}.bin")), [n]).unwrap();
    }
    let mut h = seed("history.solution.json", 1440., |mapping, _| {
        mapping.get_mut("seed-data").unwrap().path = local_seed;
    });
    click(&mut h, "Files");
    filter(&mut h, "bulk-");
    let built = h
        .query_all_by_label_contains("bulk-")
        .filter(|node| node.accesskit_node().role() == egui::accesskit::Role::Button)
        .count();
    // Rows of the viewport + 2 neighbours + 1 held row: the window is 900 high and a row 24, so
    // no more than 37 rows and the two cut ones show.
    assert!((1..=42).contains(&built), "{built} file rows are built");
    assert!(!present(&h, "bulk-095.bin"));

    focus(&mut h, "bulk-000.bin");
    key(&mut h, Key::End);
    let last = button(&h, "bulk-095.bin");
    assert!(last.is_focused());
    visible(&h, &last);
    assert!(!present(&h, "bulk-000.bin"));

    key(&mut h, Key::Home);
    assert!(button(&h, "SEED").is_focused());
    h.get_by_label("bulk-000.bin");
}

/// The demo lab with a folder of more files than the panel shows, filtered to them.
fn long_tree() -> (tempfile::TempDir, Window) {
    let temp = tempfile::tempdir().unwrap();
    let local_seed = temp.path().join("seed");
    copy_seed_fixture(&local_seed);
    for n in 0..96 {
        fs::write(local_seed.join(format!("bulk-{n:03}.bin")), [n]).unwrap();
    }
    let mut h = seed("history.solution.json", 1440., |mapping, _| {
        mapping.get_mut("seed-data").unwrap().path = local_seed;
    });
    click(&mut h, "Files");
    filter(&mut h, "bulk-");
    (temp, h)
}

fn built_files(h: &Window) -> usize {
    h.query_all_by_label_contains("bulk-")
        .filter(|node| node.accesskit_node().role() == egui::accesskit::Role::Button)
        .count()
}

/// The scroll to a far row takes several frames; the row must keep the focus through them.
#[test]
fn a_far_row_keeps_the_focus_while_the_tree_scrolls_to_it() {
    let (_temp, mut h) = long_tree();
    focus(&mut h, "bulk-000.bin");
    h.key_press(Key::End);
    for _ in 0..3 {
        h.step();
        // Rows of the viewport (37 and two cut ones) + 2 neighbours + 1 held row.
        assert!(built_files(&h) <= 42, "{}", built_files(&h));
    }
    h.run();
    assert!(button(&h, "bulk-095.bin").is_focused());
    key(&mut h, Key::ArrowUp);
    assert!(button(&h, "bulk-094.bin").is_focused());
}

#[test]
fn the_focused_row_keeps_the_focus_when_the_wheel_scrolls_it_away() {
    let (_temp, mut h) = long_tree();
    focus(&mut h, "bulk-000.bin");
    let at = button(&h, "bulk-000.bin").rect().center();
    h.event(egui::Event::PointerMoved(at));
    for _ in 0..12 {
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0., -200.),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(4);
    }
    h.run();
    // Still built, above the window, and still the focused one.
    let row = button(&h, "bulk-000.bin");
    assert!(row.is_focused());
    assert!(!h.ctx.content_rect().contains(row.rect().center()));
    key(&mut h, Key::ArrowDown);
    let next = button(&h, "bulk-001.bin");
    assert!(next.is_focused());
    visible(&h, &next);
}

/// Presses until the named row has the focus; a row has few stops of its own.
fn tab_to(h: &mut Window, label: &str, back: bool) {
    let modifiers = if back {
        Modifiers::SHIFT
    } else {
        Modifiers::NONE
    };
    for _ in 0..3 {
        h.key_press_modifiers(modifiers, Key::Tab);
        h.run();
        if button(h, label).is_focused() {
            visible(h, &button(h, label));
            return;
        }
    }
    panic!("Tab left the tree before {label}");
}

/// Through more rows than the panel shows, past its foot and back past its head.
#[test]
fn tab_goes_from_row_to_row_past_both_edges_of_the_panel() {
    let (_temp, mut h) = long_tree();
    focus(&mut h, "bulk-000.bin");
    for n in 1..60 {
        tab_to(&mut h, &format!("bulk-{n:03}.bin"), false);
    }
    for n in (0..59).rev() {
        tab_to(&mut h, &format!("bulk-{n:03}.bin"), true);
    }
}

#[test]
fn a_chevron_keeps_the_focus_when_the_wheel_scrolls_its_row_away() {
    let (_temp, mut h) = long_tree();
    focus(&mut h, "Collapse SEED");
    let at = button(&h, "Collapse SEED").rect().center();
    h.event(egui::Event::PointerMoved(at));
    for _ in 0..12 {
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0., -200.),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(4);
    }
    h.run();
    assert!(button(&h, "Collapse SEED").is_focused());
    key(&mut h, Key::Space);
    h.get_by_label("Expand SEED");
}

#[test]
fn missing_source_keeps_manifest_declarations_and_shows_its_own_setup_action() {
    let mut h = seed("history.solution.json", 1440., |mapping, temp| {
        mapping.get_mut("synapse-data").unwrap().path = temp.join("absent-source");
    });
    filter(&mut h, "Q-budget");
    click(&mut h, "Q-budget");
    assert!(h
        .query_all_by_label_contains("Which recorded workloads exceed")
        .next()
        .is_some());
    click(&mut h, "Files");
    filter(&mut h, "synapse-data");
    focus(&mut h, "synapse-data");
    key(&mut h, Key::ArrowRight);
    assert!(
        h.query_all_by_label_contains("PULSE did not find the folder synapse-data")
            .next()
            .is_some(),
        "Unexpected binding details: {:?}",
        h.query_all_by_role(egui::accesskit::Role::Label)
            .filter_map(|node| node.accesskit_node().value())
            .take(100)
            .collect::<Vec<_>>(),
    );
    let binding = h
        .query_all_by_label("synapse-data")
        .find(|node| node.is_focused())
        .expect("unavailable binding in the tree")
        .accesskit_node()
        .id();
    click(&mut h, "Open source setup");
    h.get_by_label("Local copies");
    visible(&h, &h.get_by_label("Local path · synapse-data"));
    click(&mut h, "Research");
    assert!(h
        .query_all_by_label("synapse-data")
        .any(|node| { node.accesskit_node().id() == binding && node.is_focused() }));
    assert_eq!(tree_filter(&mut h), "synapse-data");
}

#[test]
fn compact_tree_returns_to_the_visible_claim_row() {
    for width in [560., 730.] {
        let mut h = seed("annotated.solution.json", width, |_, _| {});
        close_first_claim(&mut h);
        click(&mut h, "Browse");
        filter(&mut h, "C-017");
        enter(&mut h, CLAIM);
        h.get_by_label("Claim C-017, version 2");
        history(&mut h, false);
        assert!(button(&h, CLAIM).is_focused(), "Width {width}");
        visible(&h, &button(&h, CLAIM));
        assert_eq!(tree_filter(&mut h), "C-017");
    }
}

#[test]
fn find_shortcut_restores_the_lab_filter_and_focused_row_with_escape() {
    for width in [560., 730., 1440.] {
        let mut h = seed("history.solution.json", width, |_, _| {});
        if width < pulse_ui::NARROW_WIDTH {
            click(&mut h, "Browse");
        }
        filter(&mut h, "entire restricted interval");
        focus(&mut h, CLAIM);
        let row_id = button(&h, CLAIM).accesskit_node().id();

        h.key_press_modifiers(Modifiers::COMMAND, Key::K);
        h.run();
        assert!(
            h.get_by_label("Search research").is_focused(),
            "Width {width}"
        );
        // The tree filter lives in Find, beside the search field.
        assert!(h.query_by_label(TREE_FILTER).is_some());
        h.event(egui::Event::Text("seed-grid".into()));
        h.run();
        key(&mut h, Key::Escape);

        assert!(
            !h.query_all_by_label("Search research")
                .any(|node| node.is_focused()),
            "Width {width}"
        );
        assert_eq!(button(&h, CLAIM).accesskit_node().id(), row_id);
        assert!(button(&h, CLAIM).is_focused(), "Width {width}");
        assert_eq!(
            tree_filter(&mut h),
            "entire restricted interval",
            "Width {width}"
        );
    }
}
