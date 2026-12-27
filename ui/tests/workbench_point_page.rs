//! The page of a point: its head, tools and table, the actions of "Needs attention" and the
//! quick look.
use eframe::egui::{self, accesskit::Role, Key, Modifiers};
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Node,
};

#[allow(dead_code)]
mod workbench_pictures;

use workbench_pictures::{
    activate, click, control, demo, demo_mapping, described_seed, expect, focus_tree_row, has,
    open, open_claim, open_lab, open_point, press, seed_claim, WorkbenchWindow as Window,
    OVER_LIMIT, WIDE,
};

const NARROW_SIZE: egui::Vec2 = egui::vec2(780., 900.);
/// The left edge of the page in a 1440 wide window: what stands further left is the Lab panel.
const PAGE_LEFT: f32 = 360.;
/// The line at the foot of the window that the actions stay above.
const ABOVE_STATUS: f32 = 30.;

const ACTIONS: &str = "What you can do";
const FIRST: [&str; 5] = [
    "Narrow the claim (as a draft)",
    "Open To review",
    "Ask for a check on separate data",
    "Mark as “not enough to decide” (needs a reason)",
    "Show where this came from",
];
const MORE: &str = "More actions · 5";
const REST: [&str; 5] = [
    "Open the claim",
    "Open result F-057",
    "Where is this used?",
    "Queue a local check of this point",
    "Start a claim draft with this point",
];
const CLOSE_LOOK: &str = "Close quick look";
const CLAIM_LOOK: &str = "Quick look: Claim C-017";

fn count(h: &Window, label: &str) -> usize {
    h.query_all_by_label(label).count()
}

/// The highest control of one role with this whole label on the page or in a panel under it.
fn on_page<'a>(h: &'a Window, role: Role, label: &'a str) -> Node<'a> {
    h.query_all_by_label(label)
        .filter(|node| node.accesskit_node().role() == role && node.rect().left() > PAGE_LEFT)
        .min_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
        .unwrap_or_else(|| panic!("No {role:?} \"{label}\" on the page"))
}

fn button<'a>(h: &'a Window, label: &'a str) -> Node<'a> {
    h.query_all_by_label(label)
        .find(|node| node.accesskit_node().role() == Role::Button)
        .unwrap_or_else(|| panic!("No button \"{label}\""))
}

/// The name of the button or link that holds the focus.
fn focused_name(h: &Window) -> Option<String> {
    h.root()
        .children_recursive()
        .find(|node| node.is_focused())
        .and_then(|node| node.accesskit_node().label())
}

/// Presses Tab and notes which of these entries take the focus, until the last one has it.
fn tab_through(h: &mut Window, entries: &[&str]) -> Vec<String> {
    let mut seen = Vec::new();
    for _ in 0..16 {
        press(h, Modifiers::NONE, Key::Tab);
        let Some(name) = focused_name(h) else {
            continue;
        };
        if entries.contains(&name.as_str()) {
            let window = h.ctx.content_rect().expand(0.5);
            assert!(window.contains_rect(button(h, &name).rect()), "{name}");
            let last = entries.last() == Some(&name.as_str());
            seen.push(name);
            if last {
                break;
            }
        }
    }
    seen
}

/// The entries that can be used, in the order given.
fn usable<'a>(h: &Window, entries: &[&'a str]) -> Vec<&'a str> {
    entries
        .iter()
        .copied()
        .filter(|name| !button(h, name).accesskit_node().is_disabled())
        .collect()
}

fn open_actions(h: &mut Window) {
    button(h, ACTIONS).focus();
    h.run();
    press(h, Modifiers::NONE, Key::Enter);
    expect(h, FIRST[0]);
}

/// The head and every entry of the closed list stand inside the window.
fn whole_menu_is_in_the_window(h: &Window) {
    let window = h.ctx.content_rect().expand(0.5);
    let head = h
        .query_all_by_label(ACTIONS)
        .find(|node| node.accesskit_node().role() == Role::Label)
        .expect("the head of the actions");
    assert!(window.contains_rect(head.rect()), "{:?}", head.rect());
    for name in FIRST.into_iter().chain([MORE]) {
        let rect = button(h, name).rect();
        assert!(window.contains_rect(rect), "{name}: {rect:?}");
        assert!(rect.top() >= head.rect().bottom() - 0.5, "{name}");
    }
    // The last entry is not scrolled out of the list.
    assert!(button(h, MORE).rect().bottom() <= window.bottom() - ABOVE_STATUS);
}

#[test]
fn the_data_page_shows_the_file_name_one_row_of_tools_and_the_points() {
    let mut h = demo();
    open_point(&mut h);

    let title = on_page(&h, Role::Label, "seed.csv").rect();
    assert_eq!(count(&h, "Measurements · seed.csv"), 0);
    let line = h
        .query_all_by_label_contains("17 points")
        .filter(|node| node.rect().left() > PAGE_LEFT && node.rect().top() > title.top())
        .map(|node| node.rect().top())
        .min_by(f32::total_cmp)
        .expect("the line under the title");
    assert!(line >= title.bottom() - 0.5);

    let chart = h.get_by_label("Signed values (%)").rect();
    let row = on_page(&h, Role::Button, "Difference").rect().center().y;
    for tool in ["Values", "coarse · 9", "fine · 17"] {
        let rect = on_page(&h, Role::Button, tool).rect();
        assert!((rect.center().y - row).abs() < 1.0, "{tool}");
        assert!(rect.bottom() <= chart.top(), "{tool}");
    }

    let first_row = h.get_by_label("Row S000").rect();
    for under in ["Grid coverage · 17 / 17", "First exceedance"] {
        let top = h.get_by_label(under).rect().top();
        assert!(top > first_row.bottom() && top > chart.bottom(), "{under}");
    }

    // The columns share the width of the page.
    let column = |name: &str| {
        h.query_all_by_label(name)
            .filter(|node| node.rect().left() > PAGE_LEFT && node.rect().top() > chart.bottom())
            .min_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
            .unwrap_or_else(|| panic!("No column \"{name}\""))
            .rect()
            .left()
    };
    assert!(column("s") - column("Point") >= chart.width() / 7.0);

    let differences = h
        .get_by_label("On this page · Differences from exp(s)")
        .rect();
    let points = h.get_by_label("On this page · Points S000–S016").rect();
    assert!(points.top() > differences.top());
}

#[test]
fn first_exceedance_under_the_table_still_chooses_that_point() {
    let mut h = demo();
    open_point(&mut h);
    activate(&mut h, "Row S000");
    expect(&mut h, "Tab · Measurements · S000");
    activate(&mut h, "First exceedance");
    expect(&mut h, "Tab · Measurements · S013");
}

#[test]
fn the_sign_of_the_chosen_row_stands_in_the_row_and_opens_the_actions() {
    let mut h = demo();
    open_point(&mut h);
    let row = control(&h, OVER_LIMIT).rect();
    let sign = button(&h, ACTIONS).rect();
    assert!(row.expand(0.5).contains_rect(sign), "{row:?} {sign:?}");
    button(&h, ACTIONS).focus();
    h.run();
    assert!(button(&h, ACTIONS).is_focused());
    press(&mut h, Modifiers::NONE, Key::Enter);
    expect(&mut h, FIRST[0]);
}

#[test]
fn the_actions_start_with_the_decisions_and_keep_the_rest_under_more() {
    let mut h = demo();
    open_point(&mut h);
    open_actions(&mut h);
    whole_menu_is_in_the_window(&h);
    let tops: Vec<f32> = FIRST
        .into_iter()
        .chain([MORE])
        .map(|name| button(&h, name).rect().top())
        .collect();
    assert!(tops.windows(2).all(|pair| pair[0] < pair[1]), "{tops:?}");
    for name in REST {
        assert_eq!(count(&h, name), 0, "{name}");
    }
    // An entry that cannot be used says what it waits for, not what it would do.
    assert!(has(&h, "PULSE cannot save this request yet"));
    assert!(!has(&h, "Would note that a new check is wanted"));
    assert!(has(&h, "Cannot be saved: the check database holds only"));
    assert!(!has(&h, "A result over the limit is not"));

    let mut first = usable(&h, &FIRST);
    first.push(MORE);
    assert_eq!(tab_through(&mut h, &first), first);

    press(&mut h, Modifiers::NONE, Key::Enter);
    expect(&mut h, REST[0]);
    let tops: Vec<f32> = REST
        .into_iter()
        .map(|name| button(&h, name).rect().top())
        .collect();
    assert!(tops[0] > button(&h, MORE).rect().top());
    assert!(tops.windows(2).all(|pair| pair[0] < pair[1]), "{tops:?}");
    let rest = usable(&h, &REST);
    assert!(rest.contains(&REST[4]), "{rest:?}");
    assert_eq!(tab_through(&mut h, &rest), rest);

    press(&mut h, Modifiers::NONE, Key::Escape);
    assert_eq!(count(&h, FIRST[0]), 0);
    assert!(button(&h, ACTIONS).is_focused());
    // A list opened again starts short.
    open_actions(&mut h);
    assert_eq!(count(&h, REST[0]), 0);
}

#[test]
fn an_entry_under_more_is_used_with_enter() {
    let mut h = demo();
    open_point(&mut h);
    open_actions(&mut h);
    click(&mut h, MORE);
    expect(&mut h, REST[2]);
    click(&mut h, REST[2]);
    expect(&mut h, "Map of connections");
}

#[test]
fn the_whole_list_of_actions_is_inside_a_narrow_window() {
    let mut h = open(&demo_mapping(), NARROW_SIZE, "Palette");
    press(&mut h, Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::M);
    expect(&mut h, OVER_LIMIT);
    control(&h, OVER_LIMIT).focus();
    h.run();
    // Space chooses the row without opening its page.
    press(&mut h, Modifiers::NONE, Key::Space);
    open_actions(&mut h);
    whole_menu_is_in_the_window(&h);
}

#[test]
fn the_quick_look_stands_in_the_page_and_pushes_it_down() {
    let mut h = demo();
    open_point(&mut h);
    let before = on_page(&h, Role::Label, "seed.csv").rect().top();
    focus_tree_row(&mut h, "C-017@2");
    press(&mut h, Modifiers::NONE, Key::Space);
    expect(&mut h, CLOSE_LOOK);

    assert_eq!(count(&h, CLAIM_LOOK), 1);
    let head = on_page(&h, Role::Label, "Quick look").rect();
    let foot = on_page(&h, Role::Button, "Close").rect().bottom();
    let second_head = h.query_all_by_label("C-017@2").any(|node| {
        let rect = node.rect();
        rect.left() > PAGE_LEFT && rect.top() > head.top() && rect.bottom() < foot
    });
    assert!(!second_head);
    let after = on_page(&h, Role::Label, "seed.csv").rect().top();
    assert!(after > before && after > foot, "{before} {after} {foot}");
    assert!(has(&h, "recorded at step "));
    assert!(has(&h, "needs your decision"));

    press(&mut h, Modifiers::NONE, Key::Escape);
    assert_eq!(count(&h, CLOSE_LOOK), 0);
    assert!(seed_claim(&h).is_focused());
    assert_eq!(on_page(&h, Role::Label, "seed.csv").rect().top(), before);
}

#[test]
fn open_on_the_quick_look_opens_the_page_of_the_claim() {
    let mut h = demo();
    open_point(&mut h);
    focus_tree_row(&mut h, "C-017@2");
    press(&mut h, Modifiers::NONE, Key::Space);
    expect(&mut h, CLOSE_LOOK);
    click(&mut h, "Open this page");
    expect(&mut h, "Claim tab · C-017@2");
    assert_eq!(count(&h, CLOSE_LOOK), 0);
    assert_eq!(count(&h, "seed.csv"), count_in_tree(&h, "seed.csv"));
}

/// How often a name stands left of the page.
fn count_in_tree(h: &Window, label: &str) -> usize {
    h.query_all_by_label(label)
        .filter(|node| node.rect().left() <= PAGE_LEFT)
        .count()
}

#[test]
fn a_widget_of_the_page_keeps_the_focus_while_the_quick_look_is_open() {
    let mut h = demo();
    open_point(&mut h);
    on_page(&h, Role::Button, "fine · 17").focus();
    h.run();
    press(&mut h, Modifiers::ALT, Key::F12);
    expect(&mut h, CLOSE_LOOK);
    assert!(on_page(&h, Role::Button, "fine · 17").is_focused());
    // The card in the page is not a dialog: the tree beside it stays usable.
    assert!(!seed_claim(&h).accesskit_node().is_disabled());
    press(&mut h, Modifiers::NONE, Key::Escape);
    assert_eq!(count(&h, CLOSE_LOOK), 0);
    assert!(on_page(&h, Role::Button, "fine · 17").is_focused());
}

#[test]
fn a_second_quick_look_takes_the_place_of_the_first() {
    let mut h = demo();
    open_point(&mut h);
    press(&mut h, Modifiers::ALT, Key::F12);
    expect(&mut h, CLOSE_LOOK);
    assert_eq!(count(&h, CLAIM_LOOK), 0);
    open_claim(&mut h);
    press(&mut h, Modifiers::ALT, Key::F12);
    expect(&mut h, CLAIM_LOOK);
    assert_eq!(count(&h, CLOSE_LOOK), 1);
}

#[test]
fn in_a_narrow_window_the_quick_look_lies_over_the_panel() {
    let mut h = open(&demo_mapping(), NARROW_SIZE, "Palette");
    open_claim(&mut h);
    press(&mut h, Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::M);
    expect(&mut h, OVER_LIMIT);
    let top = |h: &Window| control(h, OVER_LIMIT).rect().top();
    let before = top(&h);
    press(&mut h, Modifiers::ALT, Key::F12);
    expect(&mut h, CLOSE_LOOK);
    assert_eq!(count(&h, CLAIM_LOOK), 1);
    // The panel under the card does not move for it.
    assert_eq!(top(&h), before);
    press(&mut h, Modifiers::NONE, Key::Escape);
    assert_eq!(count(&h, CLOSE_LOOK), 0);
}

#[test]
fn what_is_in_the_file_is_a_table_with_heads_and_words() {
    let mut h = open(&described_seed("point-page-columns"), WIDE, "Palette");
    focus_tree_row(&mut h, "D-031@1");
    press(&mut h, Modifiers::NONE, Key::Enter);
    activate(&mut h, "What is in this file?");
    expect(&mut h, "Declared data schema");
    let column = h.get_by_label("Column").rect();
    for head in ["What it is", "Kind of value", "Unit", "May be empty"] {
        let rect = h.get_by_label(head).rect();
        assert!(
            (rect.center().y - column.center().y).abs() < 1.0 && rect.left() > column.left(),
            "{head}"
        );
    }
    for words in ["horizontal axis", "vertical axis", "groups the points"] {
        assert!(has(&h, words), "{words}");
    }
    assert!(has(&h, "plain number"));
    // None of the four columns is described as required.
    assert_eq!(count(&h, "yes"), 4);
    assert!(!has(&h, "Shape · series"));
    // The first eight rows stand open; the fold holds the rest.
    assert_eq!(count(&h, "S007"), 1);
    assert_eq!(count(&h, "S008"), 0);
    // A number is rounded to read, as in Details.
    assert_eq!(count(&h, "0.97863"), 1);
    h.get_by_label("Show all 17 rows").focus();
    h.run();
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(count(&h, "S008"), 1);
}

#[test]
fn a_claim_without_a_declared_history_names_no_step() {
    let mut h = open_lab("research.solution.json", &demo_mapping(), WIDE, "Palette");
    open_claim(&mut h);
    press(&mut h, Modifiers::ALT, Key::F12);
    expect(&mut h, CLOSE_LOOK);
    assert!(has(&h, "needs your decision"));
    assert!(!has(&h, "recorded at step"));
}
