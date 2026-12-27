//! Scenario S-B: from "Needs attention" to point S013, what can be done about it, and back.
use eframe::egui::{self, accesskit::Role, Key, Modifiers};
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness, Node,
};
use pulse_ui::PulseApp;
use std::{path::Path, time::Duration};

type Window = Harness<'static, PulseApp>;

const DECIDE: &str = "Needs your decision";
const MISSING: &str = "Missing or broken information";
const OVER_LIMIT: &str = "Point S013 is over the limit";
const SHARED_DATA: &str = "Two results use the same 9 points";
const HYPOTHESIS: &str = "Hypothesis H-03 is mentioned but not written down";
const POINT_TAB: &str = "Tab · Measurements · S013";
const RUN_TAB: &str = "Tab · RUN-041";
const RELY: &str = "Can I rely on this?";
const ACTIONS: &str = "What you can do";
const NARROW: &str = "Narrow the claim";
const SEPARATE: &str = "Ask for a check on separate data";
const UNDECIDED: &str = "not enough to decide";
const SOURCE: &str = "Show where this came from";
const IMPACT: &str = "What changes if you narrow claim C-017?";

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
        .filter_map(|node| {
            let node = node.accesskit_node();
            node.label().or_else(|| node.value())
        })
        .collect();
    panic!("\"{text}\" did not appear; shown: {shown:#?}");
}

/// What holds the focus, for the message of a focus assertion.
fn focused(h: &Window) -> String {
    h.root()
        .children_recursive()
        .filter(|node| node.is_focused())
        .map(|node| {
            let node = node.accesskit_node();
            format!("{:?} {:?} {:?}", node.role(), node.label(), node.value())
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// The lowest button or link with this text: a panel row when a page says the same sentence.
fn control<'a>(h: &'a Window, text: &'a str) -> Node<'a> {
    h.query_all_by_label_contains(text)
        .filter(|node| matches!(node.accesskit_node().role(), Role::Button | Role::Link))
        .max_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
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

/// Opens or folds "Can I rely on this?" in the Details panel: the rightmost head of that name,
/// because the page of a point has the part too, with its answers shown.
fn toggle_rely(h: &mut Window) {
    expect(h, RELY);
    h.query_all_by_label(RELY)
        .max_by(|a, b| a.rect().left().total_cmp(&b.rect().left()))
        .unwrap()
        .focus();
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

fn needs_attention(h: &mut Window) {
    press(h, Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::M);
    expect(h, OVER_LIMIT);
}

fn open_point(h: &mut Window) {
    needs_attention(h);
    activate(h, OVER_LIMIT);
    expect(h, POINT_TAB);
}

/// The family heading closest above the row.
fn family(h: &Window, row: &str) -> &'static str {
    let top = control(h, row).rect().top();
    [DECIDE, MISSING]
        .into_iter()
        .flat_map(|name| {
            h.query_all_by_label_contains(name)
                .map(move |node| (node.rect().top(), name))
        })
        .filter(|(heading, _)| *heading < top)
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .unwrap_or_else(|| panic!("No family heading above \"{row}\""))
        .1
}

#[test]
fn needs_attention_separates_decisions_from_missing_information() {
    let mut h = seed(1440.);
    needs_attention(&mut h);
    assert_eq!(family(&h, OVER_LIMIT), DECIDE);
    assert!(has(&h, MISSING));
    let row = control(&h, OVER_LIMIT).accesskit_node().label().unwrap();
    assert!(row.contains("0.34") && row.contains("0.2"), "{row}");
    assert!(has(&h, "in the history file"));
    assert!(!has(&h, "all green") && !has(&h, "All green"));
}

/// FINDING (S1): there is no row for two results that rest on the same points.
#[test]
fn needs_attention_lists_the_two_results_on_the_same_points() {
    let mut h = seed(1440.);
    needs_attention(&mut h);
    assert!(has(&h, SHARED_DATA));
    assert_eq!(family(&h, SHARED_DATA), DECIDE);
}

/// FINDING (S1): H-03 is tested by the claim and has no record, and no row says so.
#[test]
fn needs_attention_lists_the_hypothesis_that_is_not_written_down() {
    let mut h = seed(1440.);
    needs_attention(&mut h);
    assert!(has(&h, HYPOTHESIS));
    assert_eq!(family(&h, HYPOTHESIS), MISSING);
}

/// FINDING (S1): Back puts the focus on "Open the exact place" under the chosen row, not on the row:
/// `restore_utility` takes the first link of the panel that leads to the same page.
#[test]
fn a_problem_row_opens_point_s013_and_back_returns_focus_to_the_row() {
    let mut h = seed(1440.);
    open_point(&mut h);
    assert!(has(&h, "0.34"));
    click(&mut h, "Back");
    assert!(control(&h, OVER_LIMIT).is_focused(), "{}", focused(&h));
}

/// FINDING (S1/S4): for a point opened from Needs attention, Details holds only Provenance.
#[test]
fn the_point_page_answers_can_i_rely_on_this_from_the_record() {
    let mut h = seed(1440.);
    open_point(&mut h);
    expect(&mut h, RELY);
    for question in [
        "How many measurements?",
        "Was it repeated?",
        "Was the test decided before seeing the results?",
    ] {
        assert!(has(&h, question), "{question}");
    }
    assert!(has(&h, "not written down"));
}

/// In the Details panel the part is folded until its head is clicked, and folds again with it.
/// The page shows its own answers all the time, so the test counts how often a question stands
/// in the window.
#[test]
fn can_i_rely_on_this_opens_and_folds_with_its_head_in_details() {
    let mut h = seed(1440.);
    open_point(&mut h);
    expect(&mut h, RELY);
    let question = "How many measurements?";
    let shown = |h: &Window| h.query_all_by_label_contains(question).count();
    let on_the_page = shown(&h);
    assert_eq!(
        on_the_page, 1,
        "the page shows the answers, Details folds them"
    );
    toggle_rely(&mut h);
    assert_eq!(shown(&h), 2, "the head does not open the answers");
    toggle_rely(&mut h);
    assert_eq!(shown(&h), 1, "the head does not fold the answers");
}

#[test]
fn what_you_can_do_lists_each_action_and_escape_closes_it() {
    let mut h = seed(1440.);
    open_point(&mut h);
    activate(&mut h, ACTIONS);
    for action in [NARROW, SOURCE] {
        assert!(has(&h, action), "{action}");
    }
    activate(&mut h, ACTIONS);
    assert!(!has(&h, SOURCE), "the button does not close the actions");
    press(&mut h, Modifiers::COMMAND, Key::Period);
    assert!(has(&h, SOURCE), "Ctrl+. does not open the actions");
}

/// FINDING (S1): Escape is read only while the row itself holds the focus, so it does nothing
/// after the actions were opened with their button.
#[test]
fn escape_closes_the_actions() {
    let mut h = seed(1440.);
    open_point(&mut h);
    activate(&mut h, ACTIONS);
    press(&mut h, Modifiers::NONE, Key::Escape);
    assert!(!has(&h, SOURCE), "Escape does not close the actions");
    assert!(control(&h, ACTIONS).is_focused(), "{}", focused(&h));
}

/// FINDING (S1): neither action is offered, and no action says that it needs a reason.
#[test]
fn what_you_can_do_offers_separate_data_and_not_enough_to_decide() {
    let mut h = seed(1440.);
    open_point(&mut h);
    activate(&mut h, ACTIONS);
    for action in [SEPARATE, UNDECIDED] {
        assert!(has(&h, action), "{action}");
    }
    assert!(has(&h, "reason"), "no action says that it needs a reason");
}

/// FINDING (S1): "Narrow the claim" opens the draft form at once; the page that says what would
/// change is never shown.
#[test]
fn narrowing_from_a_problem_shows_the_effects_before_anything_is_saved() {
    let mut h = seed(1440.);
    open_point(&mut h);
    activate(&mut h, ACTIONS);
    activate(&mut h, NARROW);
    expect(&mut h, IMPACT);
    for link in ["F-042", "F-057", "H-03", "Version 3", "Start a claim draft"] {
        assert!(has(&h, link), "{link}");
    }
}

#[test]
fn the_source_action_opens_the_run_and_back_returns_to_the_point() {
    let mut h = seed(1440.);
    open_point(&mut h);
    activate(&mut h, ACTIONS);
    activate(&mut h, SOURCE);
    expect(&mut h, RUN_TAB);
    press(&mut h, Modifiers::ALT, Key::ArrowLeft);
    expect(&mut h, "Open formula");
}

/// FINDING (S1): the same focus finding as at full width.
#[test]
fn a_narrow_window_keeps_the_route_to_the_point_and_back() {
    let mut h = seed(780.);
    open_point(&mut h);
    click(&mut h, "Back");
    assert!(control(&h, OVER_LIMIT).is_focused(), "{}", focused(&h));
}

#[test]
fn a_chosen_row_is_scrolled_into_view_with_its_explanation() {
    let mut h = seed(1440.);
    needs_attention(&mut h);
    control(&h, "Runs RUN-031 and RUN-041").focus();
    h.run();
    // Down past the edge of the panel: every choice keeps what it says above the status bar.
    for step in 1..=8 {
        h.key_press(Key::ArrowDown);
        h.run();
        h.run();
        let link = h.get_by_label("Open the exact place").rect();
        let status = h.get_by_label("2 of 2 folders found").rect();
        assert!(link.bottom() <= status.top(), "step {step}: {link:?}");
    }
}

/// That something is only described is said once for a list, on the chosen row and to a screen
/// reader, and never as a mark on every line.
#[test]
fn only_described_is_said_once_and_on_the_row_it_holds_for() {
    const ONE: &str = "From the history file: PULSE has not run or checked it.";
    let mut h = seed(1440.);
    needs_attention(&mut h);
    assert!(has(&h, "Some lines rest on what a history file says"));
    let described = |h: &Window, row: &str| {
        let node = control(h, row);
        let said = node.accesskit_node().description();
        said.as_deref() == Some(ONE)
    };
    assert!(described(&h, HYPOTHESIS));
    assert!(!described(
        &h,
        "has one value; repeats are not written down"
    ));
    // The row stands under the decisions, so it is chosen with the keyboard.
    activate(&mut h, HYPOTHESIS);
    assert!(h.query_by_label(ONE).is_some());
}

/// The links of a claim read from the claim: results stand towards it, and it tests the hypothesis.
#[test]
fn the_links_of_a_claim_say_which_way_each_relation_goes() {
    let mut h = seed(1440.);
    needs_attention(&mut h);
    activate(&mut h, HYPOTHESIS);
    expect(&mut h, "tests →");
    // The arrow stands right before its words, on the same line.
    let arrows: Vec<_> = h.query_all_by_label("←").map(|node| node.rect()).collect();
    for words in ["supported by", "disagrees with"] {
        let led = h.query_all_by_label(words).any(|node| {
            let at = node.rect();
            arrows.iter().any(|arrow| {
                (arrow.center().y - at.center().y).abs() < 2.0
                    && (0.0..12.0).contains(&(at.left() - arrow.right()))
            })
        });
        assert!(led, "{words} {arrows:?}");
    }
    assert!(!has(&h, "is tested by"));
}

/// The decisions are the first thing in the panel, for the eye and for the arrow keys.
#[test]
fn what_needs_a_decision_stands_first() {
    let mut h = seed(1440.);
    needs_attention(&mut h);
    let top = |h: &Window, text: &str| {
        h.query_all_by_label_contains(text)
            .next()
            .unwrap()
            .rect()
            .top()
    };
    assert!(top(&h, DECIDE) < top(&h, MISSING));
    assert!(control(&h, OVER_LIMIT).rect().top() < control(&h, HYPOTHESIS).rect().top());
    let once = h.query_all_by_label_contains("Some lines rest on what a history file says");
    assert_eq!(once.count(), 1);
}
