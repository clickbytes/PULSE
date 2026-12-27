//! Scenario S-C: from a claim to the comparison of its versions, the effects of narrowing, and back.
use eframe::egui::{self, accesskit::Role, Key, Modifiers};
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness, Node,
};
use pulse_ui::PulseApp;
use std::{path::Path, time::Duration};

type Window = Harness<'static, PulseApp>;

const CLAIM_TAB: &str = "Claim tab · C-017@2";
const STATEMENT: &str = "For |s| <= 0.02 absolute relative error against exp(s) is at most 0.2%.";
const COMPARE: &str = "Compare with version 1";
const COMPARISON: &str = "comparison of versions";
const SIDE_1: &str = "Version 1";
const SIDE_2: &str = "Version 2";
/// The control on the comparison page; the claim page words it "What if I narrow the claim?".
const IMPACT: &str = "What if the claim is narrowed?";
const IMPACT_PAGE: &str = "What changes if you narrow claim C-017?";
const DRAFT: &str = "Start a claim draft";
/// Wording the mockup invented for version 1; the history file records none.
const INVENTED_V1: &str = "Relative deviation is at most 0.2%";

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
    let mut app = PulseApp::new(None);
    app.open_solution(&examples.join("history.solution.json"), map.path());
    let mut h = Harness::builder()
        .with_size(egui::vec2(width, 960.))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(30)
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
    let shown: Vec<_> = h
        .root()
        .children_recursive()
        .filter_map(|node| node.accesskit_node().label())
        .collect();
    panic!("\"{text}\" did not appear; shown: {shown:#?}");
}

fn control<'a>(h: &'a Window, text: &'a str) -> Node<'a> {
    h.query_all_by_label_contains(text)
        .find(|node| matches!(node.accesskit_node().role(), Role::Button | Role::Link))
        .unwrap_or_else(|| panic!("No button or link with \"{text}\""))
}

/// Focus and Enter, so the route also holds for a person without a mouse.
fn activate(h: &mut Window, text: &str) {
    expect(h, text);
    control(h, text).focus();
    h.run();
    h.key_press(Key::Enter);
    h.run();
}

/// A button found by its whole label.
fn click(h: &mut Window, label: &str) {
    h.get_by_label(label).focus();
    h.run();
    h.key_press(Key::Enter);
    h.run();
}

fn press(h: &mut Window, modifiers: Modifiers, key: Key) {
    h.key_press_modifiers(modifiers, key);
    h.run();
}

fn palette(h: &mut Window, query: &str) {
    press(h, Modifiers::COMMAND, Key::P);
    assert!(h.get_by_label("Search pages and commands").is_focused());
    h.event(egui::Event::Text(query.into()));
    h.run();
    press(h, Modifiers::NONE, Key::Enter);
    assert!(h.query_by_label("Search pages and commands").is_none());
}

fn open_claim(h: &mut Window) {
    palette(h, "C-017");
    expect(h, CLAIM_TAB);
}

fn open_comparison(h: &mut Window) {
    open_claim(h);
    activate(h, COMPARE);
    expect(h, COMPARISON);
}

#[test]
fn the_claim_page_says_why_it_is_challenged() {
    let mut h = seed(1440.);
    open_claim(&mut h);
    for text in [
        STATEMENT,
        "Claim C-017",
        "Claim C-017, version 2",
        "Challenged: a result disagrees",
        "Changed after a challenged step",
        "No separate confirmation yet",
        "F-057",
        "S013",
    ] {
        assert!(has(&h, text), "{text}");
    }
    assert!(
        !has(&h, "In plain words"),
        "the mockup's paraphrase is not data"
    );
}

/// The demo files record no review, so the page says what they do record: the support is older
/// than the result that disagrees.
#[test]
fn the_claim_page_says_that_the_support_is_older_than_the_disagreeing_result() {
    let mut h = seed(1440.);
    open_claim(&mut h);
    assert!(has(
        &h,
        "\u{201c}Supported\u{201d} at step R-031 is older than result F-057"
    ));
    assert!(!has(&h, "review is out of date"));
}

#[test]
fn the_comparison_shows_both_versions_and_what_is_not_written_down() {
    let mut h = seed(1440.);
    open_comparison(&mut h);
    for text in [
        SIDE_1,
        SIDE_2,
        "sampled points",
        "R-014",
        "R-023",
        "written down",
    ] {
        assert!(has(&h, text), "{text}");
    }
    assert!(has(&h, "entire restricted interval") || has(&h, "the whole range"));
    assert!(!has(&h, INVENTED_V1));
}

#[test]
fn back_from_the_comparison_returns_focus_to_its_button() {
    let mut h = seed(1440.);
    open_comparison(&mut h);
    click(&mut h, "Back");
    assert!(control(&h, COMPARE).is_focused());
    assert!(!has(&h, SIDE_1));

    press(&mut h, Modifiers::ALT, Key::ArrowRight);
    expect(&mut h, SIDE_1);
    press(&mut h, Modifiers::ALT, Key::ArrowLeft);
    assert!(control(&h, COMPARE).is_focused());
    assert_eq!(h.query_all_by_label(CLAIM_TAB).count(), 1);
}

#[test]
fn the_narrowing_preview_names_the_links_of_version_2_and_back_returns() {
    let mut h = seed(1440.);
    open_comparison(&mut h);
    activate(&mut h, IMPACT);
    expect(&mut h, IMPACT_PAGE);
    for text in [
        "F-042",
        "F-057",
        "H-03",
        "Version 3",
        "Nothing is saved from this page",
        DRAFT,
        "Cancel",
    ] {
        assert!(has(&h, text), "{text}");
    }
    click(&mut h, "Back");
    assert!(!has(&h, IMPACT_PAGE));
    assert!(control(&h, IMPACT).is_focused());
}

/// FINDING (lead, palette): the comparison's row is "Compare · C-017@2" and no alias holds the
/// word "version", so these words find nothing.
#[test]
fn the_palette_reaches_the_same_comparison() {
    let mut h = seed(1440.);
    palette(&mut h, "Compare version 1");
    expect(&mut h, SIDE_1);
    assert!(has(&h, SIDE_2));
    assert!(has(&h, "sampled points"));
}

#[test]
fn a_narrow_window_keeps_the_route_to_the_comparison_and_back() {
    let mut h = seed(780.);
    open_comparison(&mut h);
    click(&mut h, "Back");
    assert!(control(&h, COMPARE).is_focused());
}

/// The search box of the Find panel, which also answers "Where is this used?".
const SEARCH: &str = "Search research";
/// Right of this stand the pages: the rail and the left panel end before it.
const LEFT_PANEL_END: f32 = 380.0;

fn find_panel(h: &mut Window) {
    palette(h, "Show panel · Find");
    expect(h, SEARCH);
}

/// Replaces what the search box holds and waits until the search is over.
fn search(h: &mut Window, typed: &str) {
    h.get_by_label(SEARCH).focus();
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    h.event(egui::Event::Text(typed.into()));
    h.run_steps(3);
    for _ in 0..400 {
        h.step();
        if !has(h, "Searching research…") {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    h.run();
    let held = h.get_by_label(SEARCH).accesskit_node().value();
    assert_eq!(held.as_deref(), Some(typed));
}

/// Is this inside the left panel and inside the window?
fn in_left_panel(node: &Node<'_>) -> bool {
    let rect = node.rect();
    rect.center().x < LEFT_PANEL_END && rect.top() >= 0.0 && rect.bottom() <= 960.0
}

/// The one thing of the left panel with this role and these words; a page may say them too.
fn found<'a>(h: &'a Window, role: Role, words: &'a str) -> Node<'a> {
    let mut all = h
        .query_all_by_label(words)
        .filter(|node| node.accesskit_node().role() == role && in_left_panel(node));
    let first = all
        .next()
        .unwrap_or_else(|| panic!("\"{words}\" is not on screen in the left panel"));
    assert!(all.next().is_none(), "\"{words}\" stands twice");
    first
}

fn is_front(h: &Window, tab: &str) -> bool {
    h.get_by_label(tab).accesskit_node().toggled() == Some(egui::accesskit::Toggled::True)
}

#[test]
fn a_hypothesis_or_question_id_typed_into_find_shows_where_it_is_used() {
    let mut h = seed(1440.);
    find_panel(&mut h);
    for typed in ["H-03", "h-03"] {
        search(&mut h, typed);
        found(
            &h,
            Role::Label,
            "Where H-03 is used in SEED · 3 references in 3 groups",
        );
        found(&h, Role::Link, "Hypothesis H-03");
        found(&h, Role::Link, "Claim C-017 tests H-03");
    }
    search(&mut h, "Q-grid");
    found(
        &h,
        Role::Label,
        "Where Q-grid is used in SEED · 3 references in 2 groups",
    );
    for words in ["Question Q-grid", "Experiment seed-grid", "Claim C-017"] {
        found(&h, Role::Link, words);
    }
}

#[test]
fn a_listed_item_of_where_used_opens_its_page_in_front() {
    let mut h = seed(1440.);
    // The first view holds the claim already; without it the click has to open it.
    expect(&mut h, CLAIM_TAB);
    press(&mut h, Modifiers::COMMAND, Key::W);
    assert!(h.query_by_label(CLAIM_TAB).is_none());
    find_panel(&mut h);

    search(&mut h, "H-03");
    found(&h, Role::Link, "Claim C-017 tests H-03").click();
    h.run();
    expect(&mut h, STATEMENT);
    assert!(is_front(&h, CLAIM_TAB));

    search(&mut h, "Q-grid");
    assert!(h.query_by_label("Tab · seed-grid").is_none());
    found(&h, Role::Link, "Experiment seed-grid").click();
    h.run();
    expect(&mut h, "Tab · seed-grid");
    assert!(is_front(&h, "Tab · seed-grid"));
    assert!(!is_front(&h, CLAIM_TAB));
}

#[test]
fn an_id_that_names_nothing_draws_no_group_of_where_used() {
    let mut h = seed(1440.);
    find_panel(&mut h);
    let summaries = |h: &Window| {
        ["reference in", "references in"]
            .iter()
            .flat_map(|words| h.query_all_by_label_contains(words))
            .filter(in_left_panel)
            .count()
    };
    let links = |h: &Window| {
        h.query_all_by_role(Role::Link)
            .filter(in_left_panel)
            .count()
    };
    // A known id first, so that the queries below are shown to see a result.
    search(&mut h, "H-03");
    assert_eq!(summaries(&h), 1);
    assert!(links(&h) >= 2);

    search(&mut h, "H-99");
    assert_eq!(summaries(&h), 0);
    assert_eq!(links(&h), 0);
}
