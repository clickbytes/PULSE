//! Pictures of the mockup states that `snapshot.rs` does not draw: `--features snapshots`.
//! `UPDATE_SNAPSHOTS=1` writes new images; they land in `ui/tests/snapshots/`.
#![cfg(feature = "snapshots")]
use eframe::egui::{self, Key, Modifiers};
use egui_kittest::kittest::Queryable;
mod workbench_pictures;
use workbench_pictures::*;

/// The sizes the layout is measured at against the mockup (docs/PLAN-LAYOUT-WORKBENCH-PL.md).
const SMALL: egui::Vec2 = egui::vec2(1200., 760.);
const LARGE: egui::Vec2 = egui::vec2(1920., 1020.);

/// What a person sees right after the program starts.
fn first_view(size: egui::Vec2) {
    let mut h = open_lab("named.solution.json", &demo_mapping(), size, "Palette");
    capture_workbench(&mut h, &format!("workbench_first_view_{}", size.x));
}

#[test]
fn snapshot_workbench_first_view_small() {
    first_view(SMALL);
}

#[test]
fn snapshot_workbench_first_view() {
    first_view(WIDE);
}

#[test]
fn snapshot_workbench_first_view_large() {
    first_view(LARGE);
}

/// The claim page at the other two sizes; `snapshot_workbench_claim` draws it at 1440.
fn claim_at(size: egui::Vec2) {
    let mut h = open(&demo_mapping(), size, "Open lab overview");
    seed_claim(&h).focus();
    h.run();
    press(&mut h, Modifiers::NONE, Key::Enter);
    expect(&mut h, "Claim tab · C-017@2");
    capture_workbench(&mut h, &format!("workbench_claim_{}", size.x));
}

#[test]
fn snapshot_workbench_claim_small() {
    claim_at(SMALL);
}

#[test]
fn snapshot_workbench_claim_large() {
    claim_at(LARGE);
}

#[test]
fn snapshot_workbench_needs_attention() {
    let mut h = demo();
    press(&mut h, Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::M);
    expect(&mut h, "Needs your decision");
    activate(&mut h, OVER_LIMIT);
    expect(&mut h, "Tab · Measurements · S013");
    scroll_bottom_list_to_top(&mut h);
    capture_workbench(&mut h, "workbench_needs_attention_1440");
}

#[test]
fn snapshot_workbench_point_trust() {
    let mut h = demo();
    open_point_by_code(&mut h);
    // "About this item" starts open and "Can I rely on this?" folded; each head turns its part.
    toggle_in_details(&mut h, "About this item");
    toggle_in_details(&mut h, "Can I rely on this?");
    expect(&mut h, "How many measurements?");
    details_say(&h, "Point in SEED");
    capture_workbench(&mut h, "workbench_point_trust_1440");
}

#[test]
fn snapshot_workbench_point_actions() {
    let mut h = demo();
    open_point(&mut h);
    activate(&mut h, "What you can do");
    expect(&mut h, "Show where this came from");
    capture_workbench(&mut h, "workbench_point_actions_1440");
}

#[test]
fn snapshot_workbench_compare() {
    let mut h = demo();
    open_claim(&mut h);
    activate(&mut h, "Compare with version 1");
    expect(&mut h, "comparison of versions");
    capture_workbench(&mut h, "workbench_compare_1440");
}

#[test]
fn snapshot_workbench_narrow_impact() {
    let mut h = demo();
    open_claim(&mut h);
    activate(&mut h, "narrow the claim");
    expect(&mut h, "What changes if you narrow claim");
    capture_workbench(&mut h, "workbench_narrow_impact_1440");
}

#[test]
fn snapshot_workbench_review() {
    let p = proposal("review", false);
    let mut h = open(&p.mapping, WIDE, "Palette");
    open_claim(&mut h);
    open_review(&mut h, &p.database);
    pick_claim_beside_review(&mut h);
    details_say(&h, "Claim · SEED");
    capture_workbench(&mut h, "workbench_review_1440");
}

#[test]
fn snapshot_workbench_review_filled() {
    let p = proposal("review-filled", false);
    let mut h = open(&p.mapping, WIDE, "Palette");
    open_claim(&mut h);
    open_review(&mut h, &p.database);
    pick_claim_beside_review(&mut h);
    hide_bottom_panel(&mut h);
    for choice in [
        "the original data",
        "the calculation",
        "I checked it",
        "No mistake found",
    ] {
        activate(&mut h, choice);
    }
    type_into(
        &mut h,
        "Why? (required)",
        "Point S013 is above the declared limit.",
    );
    details_say(&h, "Claim · SEED");
    capture_workbench(&mut h, "workbench_review_filled_1440");
}

#[test]
fn snapshot_workbench_checks() {
    let mut h = demo();
    open_claim(&mut h);
    show_panel(&mut h, "Checks");
    show_panel(&mut h, "Check results");
    expect(&mut h, "Within the limit at the points checked");
    capture_workbench(&mut h, "workbench_checks_1440");
}

#[test]
fn snapshot_workbench_claim_history() {
    let mut h = demo();
    open_claim(&mut h);
    activate(&mut h, "History of this claim");
    expect(&mut h, "Steps in the order of the file");
    press(&mut h, Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::G);
    expect(&mut h, "What changed");
    capture_workbench(&mut h, "workbench_claim_history_1440");
}

#[test]
fn snapshot_workbench_decisions() {
    let mut h = demo();
    open_claim(&mut h);
    show_panel(&mut h, "Decisions");
    expect(&mut h, "No decision is written down");
    capture_workbench(&mut h, "workbench_decisions_1440");
}

#[test]
fn snapshot_workbench_log() {
    let mut h = demo();
    open_claim(&mut h);
    show_panel(&mut h, "Log");
    expect(&mut h, "seed.csv");
    capture_workbench(&mut h, "workbench_log_1440");
}

#[test]
fn snapshot_workbench_stale() {
    let p = proposal("stale", true);
    change_data(&p.data);
    let mut h = open(&p.mapping, WIDE, "Palette");
    load_tasks(&mut h, &p.database);
    show_panel(&mut h, "Checks");
    show_panel(&mut h, "Check results");
    expect(&mut h, "Out of date");
    capture_workbench(&mut h, "workbench_stale_1440");
}

/// The data changed and the history file still reads: the claim keeps what its history says.
#[test]
fn snapshot_workbench_state_stale() {
    let p = proposal("state-stale", true);
    let lab = change_data_keeping_history(&p.data);
    let mut h = open_file(&lab, &p.mapping, WIDE, "Palette");
    load_tasks(&mut h, &p.database);
    show_panel(&mut h, "Checks");
    show_panel(&mut h, "Check results");
    expect(&mut h, "Out of date");
    assert!(!has(&h, "The history file could not be read"));
    capture_workbench(&mut h, "workbench_state_stale_1440");
}

#[test]
fn snapshot_workbench_lab() {
    let mut h = demo();
    palette(&mut h, "Lab overview");
    expect(&mut h, "A lab is a set of projects that you open together.");
    capture_workbench(&mut h, "workbench_lab_1440");
}

#[test]
fn snapshot_workbench_project_seed() {
    let mut h = demo();
    open_project(&mut h, "SEED");
    hide_bottom_panel(&mut h);
    capture_workbench(&mut h, "workbench_project_seed_1440");
}

#[test]
fn snapshot_workbench_project_synapse() {
    let mut h = demo();
    open_project(&mut h, "SYNAPSE");
    click(&mut h, "Collapse SEED");
    if has(&h, "Expand SYNAPSE") {
        click(&mut h, "Expand SYNAPSE");
    }
    expect(&mut h, "Collapse SYNAPSE");
    hide_bottom_panel(&mut h);
    capture_workbench(&mut h, "workbench_project_synapse_1440");
}

#[test]
fn snapshot_workbench_state_missing() {
    let mut mapping = demo_mapping();
    assert!(mapping.remove("synapse-data").is_some());
    let mut h = open(&mapping, WIDE, "1 of 2 folders found");
    // With a folder unmapped the window opens on the setup page.
    click(&mut h, "Research");
    open_project(&mut h, "SYNAPSE");
    capture_workbench(&mut h, "workbench_state_missing_1440");
}

/// The folder of SYNAPSE is set and no longer there.
#[test]
fn snapshot_workbench_project_unmapped() {
    let mut mapping = demo_mapping();
    // Inside the checkout, so that the picture shows it without the folder of this computer.
    mapping.get_mut("synapse-data").unwrap().path = root().join("fixtures/synapse-moved-away");
    let mut h = open(&mapping, WIDE, "1 of 2 folders found");
    click(&mut h, "Research");
    open_project(&mut h, "SYNAPSE");
    click(&mut h, "Collapse SEED");
    if has(&h, "Expand SYNAPSE") {
        click(&mut h, "Expand SYNAPSE");
    }
    hide_bottom_panel(&mut h);
    focus_tree_row(&mut h, "synapse-data");
    expect(&mut h, "Find the folder…");
    capture_workbench(&mut h, "workbench_project_unmapped_1440");
}

#[test]
fn snapshot_workbench_followups() {
    let mut h = demo();
    palette(&mut h, "Follow-ups");
    expect(&mut h, "Example · simulated activity");
    show_panel(&mut h, "AI at work");
    expect(&mut h, "Compare the experiments");
    focus_tree_row(&mut h, "seed-grid");
    capture_workbench(&mut h, "workbench_followups_1440");
}

#[test]
fn snapshot_workbench_framework() {
    let mut h = demo();
    open_claim(&mut h);
    palette(&mut h, "How the window is built");
    expect(&mut h, "Contexts");
    hide_bottom_panel(&mut h);
    seed_claim(&h).focus();
    settle(&mut h);
    details_say(&h, "Claim · SEED");
    capture_workbench(&mut h, "workbench_framework_1440");
}

#[test]
fn snapshot_workbench_frames() {
    let mut h = demo();
    open_claim(&mut h);
    press(&mut h, Modifiers::ALT, Key::F);
    expect(&mut h, "Parts of the window");
    capture_workbench(&mut h, "workbench_frames_1440");
}

#[test]
fn snapshot_workbench_palette() {
    let mut h = demo();
    open_claim(&mut h);
    press(&mut h, Modifiers::COMMAND, Key::P);
    expect(&mut h, "Go to page");
    capture_workbench(&mut h, "workbench_palette_1440");
}

#[test]
fn snapshot_workbench_palette_commands() {
    let mut h = demo();
    open_claim(&mut h);
    press(&mut h, Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::P);
    expect(&mut h, "Split the page in two");
    capture_workbench(&mut h, "workbench_palette_commands_1440");
}

/// The palette after "@": the parts of the open claim.
#[test]
fn snapshot_workbench_palette_parts() {
    let mut h = demo();
    open_claim(&mut h);
    press(&mut h, Modifiers::COMMAND, Key::P);
    h.event(egui::Event::Text("@".into()));
    h.run();
    expect(&mut h, "Parts of this page");
    capture_workbench(&mut h, "workbench_palette_parts_1440");
}

#[test]
fn snapshot_workbench_help() {
    let mut h = demo();
    open_claim(&mut h);
    press(&mut h, Modifiers::NONE, Key::F1);
    expect(&mut h, "What do these words mean?");
    seed_claim(&h).focus();
    settle(&mut h);
    details_say(&h, "Claim · SEED");
    capture_workbench(&mut h, "workbench_help_1440");
}

#[test]
fn snapshot_workbench_what_changed() {
    let mut h = demo();
    press(&mut h, Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::G);
    expect(&mut h, "What changed");
    capture_workbench(&mut h, "workbench_history_1440");
}

#[test]
fn snapshot_workbench_state_hover() {
    let mut h = demo();
    open_claim(&mut h);
    expect(&mut h, "F-057");
    // The token stands low on the page: without the bottom panel nothing lies over it.
    click(&mut h, "Hide panel · Needs attention");
    // The card of the results stands below the first screen of the claim.
    result_token(&h, "F-057").scroll_to_me();
    h.run();
    let at = result_token(&h, "F-057").rect().center();
    rest_on(&mut h, at);
    assert!(
        has(&h, "Exact words"),
        "no card under the pointer at {at:?}"
    );
    h.snapshot("workbench_state_hover_1440");
}

/// The first screen of the claim with the bottom panel open and the card of the result that
/// disagrees, rested on in the tree: no reference to it stands on this screen of the page.
#[test]
fn snapshot_workbench_hover() {
    let mut h = demo();
    open_claim(&mut h);
    let at = tree_buttons(&h, "F-057")
        .next()
        .expect("F-057 tree row")
        .rect()
        .center();
    rest_on(&mut h, at);
    assert!(has(&h, "Exact words"), "no card under the pointer");
    h.snapshot("workbench_hover_1440");
}

#[test]
fn snapshot_workbench_tree_card() {
    let mut h = demo();
    open_claim(&mut h);
    let at = seed_claim(&h).rect().center();
    rest_on(&mut h, at);
    assert!(has(&h, "Exact words"), "no card under the pointer");
    h.snapshot("workbench_tree_card_1440");
}

#[test]
fn snapshot_workbench_claim_780() {
    let mut h = open(&demo_mapping(), egui::vec2(780., 900.), "Palette");
    open_claim(&mut h);
    capture_workbench(&mut h, "workbench_claim_780");
}

#[test]
fn snapshot_workbench_start() {
    let mut h = demo();
    click(&mut h, "Open start page");
    expect(&mut h, "Continue where you left off");
    press(&mut h, Modifiers::NONE, Key::Escape);
    expect(&mut h, "Continue where you left off");
    seed_claim(&h).focus();
    settle(&mut h);
    details_say(&h, "Claim · SEED");
    capture_workbench(&mut h, "workbench_start_1440");
}

/// The start page with the project SEED picked and what changed beside it.
#[test]
fn snapshot_workbench_morning() {
    let mut h = demo();
    click(&mut h, "Open start page");
    expect(&mut h, "Continue where you left off");
    press(&mut h, Modifiers::NONE, Key::Escape);
    focus_tree_row(&mut h, "SEED");
    press(&mut h, Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::G);
    expect(&mut h, "What changed");
    capture_workbench(&mut h, "workbench_morning_1440");
}

/// The data set, with what its description file says about the columns.
#[test]
fn snapshot_workbench_datatype() {
    let mapping = described_seed("datatype");
    let mut h = open(&mapping, WIDE, "Palette");
    focus_tree_row(&mut h, "D-031@1");
    press(&mut h, Modifiers::NONE, Key::Enter);
    activate(&mut h, "What is in this file?");
    expect(&mut h, "Declared data schema");
    hide_bottom_panel(&mut h);
    capture_workbench(&mut h, "workbench_datatype_1440");
}

#[test]
fn snapshot_workbench_peek() {
    let mut h = demo();
    open_point_by_code(&mut h);
    // From the card of the tree row: the point stays selected and in Details.
    let at = seed_claim(&h).rect().center();
    rest_on(&mut h, at);
    h.get_by_label("Quick look").click();
    h.run();
    expect(&mut h, "Close quick look");
    details_say(&h, "Point in SEED");
    capture_workbench(&mut h, "workbench_peek_1440");
}

/// The claim's map: the program opens it from "Where is this used?".
#[test]
fn snapshot_workbench_graph() {
    let mut h = demo();
    open_claim(&mut h);
    activate(&mut h, "Where is this used?");
    expect(&mut h, "Map of connections");
    capture_workbench(&mut h, "workbench_graph_1440");
}

#[test]
fn snapshot_workbench_records() {
    let mut h = demo();
    open_claim(&mut h);
    show_panel(&mut h, "Records");
    capture_workbench(&mut h, "workbench_records_1440");
}

/// The Find panel with the claim's code typed, beside the claim.
#[test]
fn snapshot_workbench_search() {
    let mut h = demo();
    open_claim(&mut h);
    show_panel(&mut h, "Find");
    type_into(&mut h, "Search", "C-017");
    settle(&mut h);
    capture_workbench(&mut h, "workbench_search_1440");
}

#[test]
fn snapshot_workbench_tasks() {
    let mut h = demo();
    open_claim(&mut h);
    show_panel(&mut h, "To do");
    capture_workbench(&mut h, "workbench_tasks_1440");
}

/// The reason is typed; what was looked at and the finding are not chosen.
#[test]
fn snapshot_workbench_review_reason() {
    let p = proposal("reason", false);
    let mut h = open(&p.mapping, WIDE, "Palette");
    open_claim(&mut h);
    open_review(&mut h, &p.database);
    pick_claim_beside_review(&mut h);
    hide_bottom_panel(&mut h);
    type_into(&mut h, "Why?", "Point S013 is above the declared limit.");
    details_say(&h, "Claim · SEED");
    capture_workbench(&mut h, "workbench_review_reason_1440");
}

#[test]
fn snapshot_workbench_review_raw() {
    let p = proposal("raw", false);
    let mut h = open(&p.mapping, WIDE, "Palette");
    open_claim(&mut h);
    open_review(&mut h, &p.database);
    pick_claim_beside_review(&mut h);
    activate(&mut h, "Original data");
    details_say(&h, "Claim · SEED");
    capture_workbench(&mut h, "workbench_review_raw_1440");
}

#[test]
fn snapshot_workbench_review_audit() {
    let p = proposal("audit", false);
    let mut h = open(&p.mapping, WIDE, "Palette");
    open_claim(&mut h);
    open_review(&mut h, &p.database);
    pick_claim_beside_review(&mut h);
    activate(&mut h, "Change log");
    details_say(&h, "Claim · SEED");
    capture_workbench(&mut h, "workbench_review_audit_1440");
}

#[test]
fn snapshot_workbench_independence() {
    let mut h = demo();
    open_claim(&mut h);
    expect(&mut h, "F-057");
    result_token(&h, "F-057").focus();
    settle(&mut h);
    press(&mut h, Modifiers::NONE, Key::Enter);
    expect(&mut h, "Result in the history file");
    toggle_in_details(&mut h, "Can I rely on this?");
    expect(&mut h, "from the records");
    capture_workbench(&mut h, "workbench_independence_1440");
}

#[test]
fn a_lab_file_with_lf_endings_is_opened_where_it_lies() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("lab.json");
    std::fs::write(&file, "{\n  \"labId\": \"demo\"\n}\n").unwrap();
    assert_eq!(with_lf(&file, "lab.json"), file);
}

#[test]
fn a_lab_file_with_crlf_endings_is_opened_from_a_copy_with_lf() {
    let lf = "{\n  \"labId\": \"demo\"\n}\n";
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("lab.json");
    std::fs::write(&file, lf.replace('\n', "\r\n")).unwrap();
    // The copies of all tests share one folder, so this name is used by no other.
    let copy = with_lf(&file, "copy-of-a-crlf-lab.json");
    assert_ne!(copy, file);
    assert_eq!(std::fs::read(&copy).unwrap(), lf.as_bytes());
    assert_eq!(with_lf(&file, "copy-of-a-crlf-lab.json"), copy);
    assert_eq!(std::fs::read(&copy).unwrap(), lf.as_bytes());
}

/// A folder picked in the tree: Details changes, the page does not.
#[test]
fn snapshot_workbench_folder() {
    let mut h = demo();
    open_claim(&mut h);
    focus_tree_row(&mut h, "seed-data");
    capture_workbench(&mut h, "workbench_folder_1440");
}

#[test]
fn snapshot_workbench_files() {
    let mut h = demo();
    open_claim(&mut h);
    click(&mut h, "Files");
    click(&mut h, "Expand SYNAPSE");
    focus_tree_row(&mut h, "seed.csv");
    capture_workbench(&mut h, "workbench_files_1440");
}

#[test]
fn snapshot_workbench_steer() {
    let mut h = demo();
    palette(&mut h, "Follow-ups");
    activate(&mut h, "Write to the AI");
    type_into(
        &mut h,
        "Steering note",
        "Measure the old baseline again first.",
    );
    activate(&mut h, "Save note and show proposal");
    expect(&mut h, "Your note");
    show_panel(&mut h, "AI at work");
    expect(&mut h, "Compare the experiments");
    focus_tree_row(&mut h, "seed-grid");
    capture_workbench(&mut h, "workbench_steer_1440");
}
