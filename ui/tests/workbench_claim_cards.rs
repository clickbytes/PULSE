//! The claim page, the cards of a claim and of a result, the list of versions and the history of a
//! claim.
use eframe::egui::{self, accesskit::Role, accesskit::Toggled, Key, Modifiers, Rect};
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness, Node,
};
use pulse_ui::PulseApp;
use serde_json::Value;
use std::{fs, path::Path, path::PathBuf, time::Duration};

type Window = Harness<'static, PulseApp>;

const HEIGHT: f32 = 900.0;
const STATUS_LINE: f32 = 22.0;
/// Right of this stand the pages: the rail and the left panel end before it.
const LEFT_PANEL_END: f32 = 380.0;
/// Right of this stands Details.
const DETAILS_LEFT: f32 = 1440.0 - 320.0;
const CLAIM: &str = "C-017@2";
const CLAIM_TAB: &str = "Claim tab · C-017@2";
const HISTORY_TAB: &str = "Tab · History of claim C-017";
const STEPS: &str = "Pick a step to compare it with the one before.";
const STATEMENT: &str = "For |s| <= 0.02 absolute relative error against exp(s) is at most 0.2%.";
const COMPARE: &str = "Compare with version 1";
const COMPARISON: &str = "comparison of versions";
const CHANGED: &str = "Changed after a challenged step: R-019";
const DECIDE: &str = "needs your decision";
const DISAGREES_DECIDE: &str = "A result disagrees: needs your decision";

/// The test lab, or a temporary copy of it with another history.
struct Lab {
    _temp: tempfile::TempDir,
    manifest: PathBuf,
    mapping: PathBuf,
    state: PathBuf,
}

/// `history` changes a copy of the history file of SEED; `None` takes the history away.
fn lab(history: Option<&dyn Fn(&mut Value)>) -> Lab {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let examples = root.join("docs/examples/experiments");
    let temp = tempfile::tempdir().unwrap();
    let seed = temp.path().join("seed");
    fs::create_dir(&seed).unwrap();
    for file in ["manifest.json", "seed.csv", "history.json"] {
        fs::copy(root.join("fixtures/seed").join(file), seed.join(file)).unwrap();
    }
    let mut mapping: pulse::solution::Mapping =
        serde_json::from_slice(&fs::read(examples.join("local.json")).unwrap()).unwrap();
    for entry in mapping.values_mut() {
        entry.path = root.join(&entry.path);
    }
    mapping.get_mut("seed-data").unwrap().path = seed.clone();
    let mut manifest: Value =
        serde_json::from_slice(&fs::read(examples.join("history.solution.json")).unwrap()).unwrap();
    assert_eq!(manifest["experiments"][0]["id"], "seed-grid");
    match history {
        Some(change) => {
            let file = seed.join("history.json");
            let mut record: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
            let before = record.clone();
            change(&mut record);
            if record != before {
                let bytes = serde_json::to_vec(&record).unwrap();
                fs::write(&file, &bytes).unwrap();
                manifest["experiments"][0]["history"]["sha256"] =
                    pulse::solution::digest(&bytes).into();
            }
        }
        None => {
            manifest["experiments"][0]
                .as_object_mut()
                .unwrap()
                .remove("history");
        }
    }
    let paths = (
        temp.path().join("research.solution.json"),
        temp.path().join("local.json"),
        temp.path().join("window.json"),
    );
    fs::write(&paths.0, serde_json::to_vec(&manifest).unwrap()).unwrap();
    fs::write(&paths.1, serde_json::to_vec(&mapping).unwrap()).unwrap();
    Lab {
        _temp: temp,
        manifest: paths.0,
        mapping: paths.1,
        state: paths.2,
    }
}

fn unchanged() -> Lab {
    lab(Some(&|_| {}))
}

fn draw(app: PulseApp) -> Window {
    let mut h = Harness::builder()
        .with_size(egui::vec2(1440., HEIGHT))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(30)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    expect(&mut h, "Palette");
    h
}

/// The window on the claim page.
fn on_claim(lab: &Lab) -> Window {
    let mut app =
        PulseApp::with_mapped_solution_state(&lab.manifest, &lab.mapping, Some(lab.state.clone()));
    app.autosave = false;
    let mut h = draw(app);
    press(&mut h, Modifiers::COMMAND, Key::P);
    h.event(egui::Event::Text("C-017".into()));
    h.run();
    press(&mut h, Modifiers::NONE, Key::Enter);
    expect(&mut h, CLAIM_TAB);
    h
}

fn on_history(lab: &Lab) -> Window {
    let mut h = on_claim(lab);
    activate(&mut h, "History of this claim");
    expect(&mut h, STEPS);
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
    let shown: Vec<_> = h
        .root()
        .children_recursive()
        .filter_map(|node| node.accesskit_node().label())
        .collect();
    panic!("\"{text}\" did not appear; shown: {shown:#?}");
}

fn press(h: &mut Window, modifiers: Modifiers, key: Key) {
    h.key_press_modifiers(modifiers, key);
    h.run();
}

/// Focus and Enter, so the route also holds for a person without a mouse.
fn activate(h: &mut Window, label: &str) {
    h.get_by_label(label).focus();
    h.run();
    press(h, Modifiers::NONE, Key::Enter);
}

fn count(h: &Window, label: &str) -> usize {
    h.query_all_by_label(label).count()
}

/// How often the words stand left of Details: on the page or on a card over it. Details follows
/// the selected row and words the same things.
fn beside_details(h: &Window, label: &str) -> usize {
    h.query_all_by_label(label)
        .filter(|node| node.rect().center().x < DETAILS_LEFT)
        .count()
}

/// What stands on the page itself: right of the left panel, left of Details, above the status line.
fn on_page<'a>(h: &'a Window, label: &'a str) -> Vec<Rect> {
    h.query_all_by_label(label)
        .map(|node| node.rect())
        .filter(|rect| rect.left() >= LEFT_PANEL_END && rect.left() < DETAILS_LEFT)
        .filter(|rect| rect.center().y < HEIGHT - STATUS_LINE)
        .collect()
}

fn in_left_panel(h: &Window, label: &str) -> usize {
    h.query_all_by_label(label)
        .filter(|node| node.rect().center().x < LEFT_PANEL_END)
        .count()
}

/// The titles "On this page" lists, from the top.
fn parts(h: &Window) -> Vec<String> {
    let mut rows: Vec<_> = h
        .query_all_by_label_contains("On this page · ")
        .map(|node| (node.rect().top(), node.accesskit_node().label().unwrap()))
        .collect();
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    rows.into_iter()
        .map(|(_, label)| label.trim_start_matches("On this page · ").to_owned())
        .collect()
}

fn tree_row<'a>(h: &'a Window, label: &'a str) -> Node<'a> {
    h.query_all_by_label(label)
        .filter(|node| node.accesskit_node().role() == Role::Button)
        .min_by(|a, b| a.rect().left().total_cmp(&b.rect().left()))
        .unwrap_or_else(|| panic!("no tree row {label}"))
}

fn chosen(node: &Node<'_>) -> bool {
    node.accesskit_node().toggled() == Some(Toggled::True)
}

/// Keyboard focus rests on a row of the tree until its card has opened.
fn open_card(h: &mut Window, row: &str) {
    assert!(h.query_by_label("Exact words").is_none());
    tree_row(h, row).focus();
    h.run_steps(90);
    h.get_by_label("Exact words");
}

#[test]
fn the_code_stands_above_the_title_under_the_states() {
    let lab = unchanged();
    let h = on_claim(&lab);
    let lead = on_page(&h, "Claim C-017, version 2");
    let [lead] = lead.as_slice() else {
        panic!("one start of the strip, got {lead:?}");
    };
    let left = |rect: &Rect| (rect.left() - lead.left()).abs() < 4.0;
    let title = on_page(&h, STATEMENT)
        .into_iter()
        .find(|rect| left(rect) && rect.top() > lead.bottom())
        .expect("the title under the strip");
    let codes: Vec<_> = on_page(&h, "C-017")
        .into_iter()
        .filter(|rect| rect.top() >= lead.bottom() - 1.0 && rect.bottom() <= title.top() + 1.0)
        .collect();
    let [code] = codes.as_slice() else {
        panic!("one code between the strip and the title, got {codes:?}");
    };
    assert!(left(code), "{code:?} is not left-aligned with {lead:?}");
}

#[test]
fn on_this_page_lists_six_parts_and_the_other_cards_stay() {
    let lab = unchanged();
    let h = on_claim(&lab);
    assert_eq!(
        parts(&h),
        [
            "What it says",
            "Where it applies",
            "How it is tested",
            "Assumptions",
            "For and against",
            "Versions",
        ]
    );
    for card in [
        "Why it says “Challenged”",
        "What it rests on",
        "Where it is used",
        "For and against · declared findings",
    ] {
        // The later cards start below the first screen, so their height is not asked for.
        let drawn = h.query_all_by_label(card).any(|node| {
            let left = node.rect().left();
            (LEFT_PANEL_END..DETAILS_LEFT).contains(&left)
        });
        assert!(drawn, "{card}");
    }
}

#[test]
fn a_claim_whose_history_lists_no_versions_has_no_versions_part() {
    let lab = lab(None);
    let h = on_claim(&lab);
    assert_eq!(
        parts(&h),
        [
            "What it says",
            "Where it applies",
            "How it is tested",
            "Assumptions",
            "For and against",
        ]
    );
}

/// The mark in front of a row is a drawing with no name; the words are what tell the sides apart.
#[test]
fn every_reason_says_in_words_which_side_it_is_on() {
    let lab = unchanged();
    let h = on_claim(&lab);
    for words in [
        "The history file says at step R-041",
        "Result F-057 disagrees",
        "PULSE calculates point S013",
        "over the limit of",
        "use the same input data",
    ] {
        assert!(has(&h, words), "{words}");
    }
    assert!(has(&h, "calculated"), "PULSE's own row keeps its badge");
    assert!(has(&h, "only described"));
}

#[test]
fn a_claim_card_with_a_disagreeing_result_says_so_in_one_row() {
    let lab = unchanged();
    let mut h = on_claim(&lab);
    let before = [count(&h, "Version"), count(&h, "Status")];
    open_card(&mut h, CLAIM);
    h.get_by_label("C-017 v2");
    assert_eq!(count(&h, DISAGREES_DECIDE), 1);
    assert_eq!(count(&h, DECIDE), 0);
    assert_eq!([count(&h, "Version"), count(&h, "Status")], before);
    assert!(h.query_by_label("Connected to").is_none());
    assert!(!has(&h, "No summary in plain words"));
    for link in ["Open this page", "Quick look", "Close"] {
        h.get_by_role_and_label(Role::Link, link);
    }
}

#[test]
fn a_claim_waiting_only_for_a_point_keeps_its_status() {
    let lab = lab(None);
    let mut h = on_claim(&lab);
    let status = count(&h, "Status");
    open_card(&mut h, CLAIM);
    assert_eq!(count(&h, "Status"), status + 1);
    h.get_by_label("none is written down");
    assert_eq!(count(&h, DECIDE), 1);
    assert_eq!(count(&h, DISAGREES_DECIDE), 0);
}

#[test]
fn a_result_card_keeps_its_rows_and_draws_its_whole_title() {
    let lab = unchanged();
    let mut h = on_claim(&lab);
    let rows = [
        "Version",
        "Status",
        "no version",
        "Disagrees with claim C-017, version 2",
    ];
    let before = rows.map(|row| beside_details(&h, row));
    open_card(&mut h, "F-057");
    assert_eq!(
        rows.map(|row| beside_details(&h, row)),
        before.map(|n| n + 1)
    );
    assert!(h.query_by_label("Connected to").is_none());
    assert_eq!(count(&h, DECIDE), 0);
    let title = h
        .query_all_by_label_contains("Point S013, view fine: ")
        .find(|node| {
            node.accesskit_node().role() == Role::Label && node.rect().center().x < DETAILS_LEFT
        })
        .expect("the title of the card");
    // A text's words are its value; only a control has them as its label.
    let words = title.accesskit_node().value().expect("the words");
    assert!(words.ends_with("over the limit"), "{words}");
    // A cut title keeps its words for a screen reader, so only its height shows that all is drawn.
    assert!(title.rect().height() > 24.0, "one line: {:?}", title.rect());
    for link in ["Open this page", "Quick look", "Close"] {
        h.get_by_role_and_label(Role::Link, link);
    }
}

/// The window on the claim page with the list of versions beside it.
fn versions_panel(lab: &Lab) -> Window {
    let mut h = on_claim(lab);
    press(&mut h, Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::G);
    expect(&mut h, "Versions of claim C-017");
    h
}

#[test]
fn the_button_of_the_versions_list_opens_the_comparison() {
    let lab = unchanged();
    let mut h = versions_panel(&lab);
    assert!(!has(&h, COMPARISON));
    h.query_all_by_role_and_label(Role::Button, COMPARE)
        .find(|node| node.rect().center().x < LEFT_PANEL_END)
        .expect("the button in the panel")
        .click();
    h.run();
    expect(&mut h, COMPARISON);
}

#[test]
fn a_challenged_step_between_the_versions_is_listed_with_where_the_claim_applies() {
    let lab = unchanged();
    let h = versions_panel(&lab);
    assert_eq!(in_left_panel(&h, CHANGED), 1);
    assert_eq!(in_left_panel(&h, "where it applies, version 2"), 1);
}

#[test]
fn versions_that_write_the_same_scope_do_not_name_where_the_claim_applies() {
    let lab = lab(Some(&|record| {
        let scope = record["revision_history"][1]["scope"].clone();
        record["revision_history"][0]["scope"] = scope;
    }));
    let h = versions_panel(&lab);
    assert_eq!(in_left_panel(&h, CHANGED), 1);
    assert_eq!(in_left_panel(&h, "where it applies, version 2"), 0);
    // The token of the current version and the line of the block.
    assert_eq!(in_left_panel(&h, "version 2"), 2);
}

#[test]
fn without_a_challenged_step_between_the_versions_no_change_is_listed() {
    let lab = lab(Some(&|record| {
        assert_eq!(record["milestones"][4][0], "R-019");
        record["milestones"][4][1] = "Preliminary".into();
    }));
    let h = versions_panel(&lab);
    assert_eq!(in_left_panel(&h, CHANGED), 0);
    assert_eq!(in_left_panel(&h, "where it applies, version 2"), 0);
    assert_eq!(in_left_panel(&h, "version 2"), 1);
}

#[test]
fn a_history_page_is_named_for_its_claim_and_chooses_it_in_the_tree() {
    let lab = unchanged();
    let h = on_history(&lab);
    h.get_by_label(HISTORY_TAB);
    assert!(chosen(&tree_row(&h, CLAIM)));
    assert!(!chosen(&tree_row(&h, "seed-grid")));
}

#[test]
fn a_saved_history_page_is_restored_after_a_restart() {
    let lab = unchanged();
    let mut h = on_history(&lab);
    h.state_mut().save_now();
    drop(h);
    let mut h = draw(PulseApp::with_state(None, Some(lab.state.clone())));
    expect(&mut h, STEPS);
    h.get_by_label(HISTORY_TAB);
    assert!(!has(&h, "unavailable revision"));
    assert!(!has(&h, "Pinned version unavailable"));
}

#[test]
fn the_last_step_is_chosen_and_on_the_first_screen() {
    let lab = unchanged();
    let h = on_history(&lab);
    let step = h
        .query_all_by_label_contains("Step R-041 · ")
        .find(|node| node.accesskit_node().role() == Role::Button)
        .expect("the last step");
    assert!(chosen(&step));
    let panel = h.get_by_label("Hide panel · Needs attention").rect();
    let rect = step.rect();
    assert!(
        rect.top() >= 0.0 && rect.bottom() <= panel.top(),
        "{rect:?} is not above the bottom panel {panel:?}"
    );
}

#[test]
fn the_keyboard_reaches_the_way_back_to_the_claim() {
    let lab = unchanged();
    let mut h = on_history(&lab);
    let back = "Back to the claim";
    for _ in 0..400 {
        if h.get_by_label(back).is_focused() {
            break;
        }
        press(&mut h, Modifiers::NONE, Key::Tab);
    }
    assert!(h.get_by_label(back).is_focused(), "Tab never reached it");
    press(&mut h, Modifiers::NONE, Key::Enter);
    expect(&mut h, "History of this claim");
}
