//! The comparison of two versions, the page of a narrowed claim and the map of a claim (#62).
use eframe::egui::{self, accesskit::Role, Key, Modifiers, Pos2, Rect};
use egui_kittest::{
    kittest::{By, NodeT, Queryable},
    Harness, Node,
};
use pulse::solution::{digest, Mapping};
use pulse_ui::PulseApp;
use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

type Window = Harness<'static, PulseApp>;

/// The left panel ends before this; Details takes this much at the right.
const LEFT: f32 = 364.0;
const DETAILS: f32 = 315.0;

const CLAIM_TAB: &str = "Claim tab · C-017@2";
const SYNAPSE_CLAIM: &str = "Claim C-017, version 2";
const NARROW: &str = "What if I narrow the claim?";
const COMPARE: &str = "Compare with version 1";
const IMPACT_TITLE: &str = "What changes if you narrow claim C-017?";
const DRAFT: &str = "Start a claim draft";
const DRAFT_ONLY: &str = "This opens a draft only. No link to a result is removed.";
const UNWRITTEN: &str = "Not written down: the history only names it, so there is no page to open.";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn mapping() -> Mapping {
    let examples = root().join("docs/examples/experiments");
    let mut mapping: Mapping =
        serde_json::from_slice(&fs::read(examples.join("local.json")).unwrap()).unwrap();
    for entry in mapping.values_mut() {
        entry.path = root().join(&entry.path);
    }
    mapping
}

fn open(manifest: &Path, mapping: &Mapping, width: f32, height: f32) -> Window {
    let map = tempfile::NamedTempFile::new().unwrap();
    serde_json::to_writer(map.as_file(), mapping).unwrap();
    let mut app = PulseApp::new(None);
    app.open_solution(manifest, map.path());
    let mut h = Harness::builder()
        .with_size(egui::vec2(width, height))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(30)
        .with_accessibility_check(false)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    expect(&mut h, "Palette");
    h
}

fn example_manifest() -> PathBuf {
    root().join("docs/examples/experiments/history.solution.json")
}

fn demo(width: f32, height: f32) -> Window {
    open(&example_manifest(), &mapping(), width, height)
}

/// The example lab over a copy of the SEED folder that `change` has edited.
fn changed_lab(change: impl FnOnce(&Path)) -> Window {
    let temp = tempfile::tempdir().unwrap();
    let data = temp.path().join("seed");
    fs::create_dir(&data).unwrap();
    for entry in fs::read_dir(root().join("fixtures/seed")).unwrap() {
        let entry = entry.unwrap();
        fs::copy(entry.path(), data.join(entry.file_name())).unwrap();
    }
    let history = data.join("history.json");
    let bare = |path: &Path| {
        let full = digest(&fs::read(path).unwrap());
        full.rsplit(':').next().unwrap().to_owned()
    };
    let before = bare(&history);
    change(&data);
    let manifest = temp.path().join("solution.json");
    let lab = fs::read_to_string(example_manifest()).unwrap();
    fs::write(&manifest, lab.replace(&before, &bare(&history))).unwrap();
    let mut mapping = mapping();
    mapping.get_mut("seed-data").unwrap().path = data;
    open(&manifest, &mapping, 1440.0, 1200.0)
}

fn edit_history(data: &Path, change: impl FnOnce(&mut serde_json::Value)) {
    let path = data.join("history.json");
    let mut history: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    change(&mut history);
    fs::write(path, serde_json::to_vec_pretty(&history).unwrap()).unwrap();
}

fn name(node: &Node<'_>) -> String {
    let node = node.accesskit_node();
    if node.role() == Role::Label {
        node.value().unwrap_or_default()
    } else {
        node.label().unwrap_or_default()
    }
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
    panic!("\"{text}\" did not appear");
}

/// Focus and Enter on the first button or link with exactly this name.
fn activate(h: &mut Window, label: &str) {
    expect(h, label);
    h.query_all_by_label(label)
        .find(|node| matches!(node.accesskit_node().role(), Role::Button | Role::Link))
        .unwrap_or_else(|| panic!("No button or link \"{label}\""))
        .focus();
    h.run();
    h.key_press(Key::Enter);
    h.run();
}

fn palette(h: &mut Window, query: &str) {
    h.key_press_modifiers(Modifiers::COMMAND, Key::P);
    h.run();
    h.event(egui::Event::Text(query.into()));
    h.run();
    h.key_press(Key::Enter);
    h.run();
}

fn back(h: &mut Window) {
    h.key_press_modifiers(Modifiers::ALT, Key::ArrowLeft);
    h.run();
}

fn open_claim(h: &mut Window) {
    palette(h, "C-017");
    expect(h, CLAIM_TAB);
}

/// The other project's claim of the same name, reached through its project page.
fn open_synapse_claim(h: &mut Window) {
    palette(h, "SYNAPSE");
    activate(h, SYNAPSE_CLAIM);
}

/// Where the bottom panel starts; the foot of the window without one.
fn panel_top(h: &Window) -> f32 {
    h.query_all_by_label_contains("Panel tab · ")
        .map(|node| node.rect().top())
        .fold(h.ctx.content_rect().bottom(), f32::min)
}

/// Where the page itself has exactly these words: not the side panels, not the bottom panel.
fn on_page(h: &Window, label: &str) -> Vec<Rect> {
    let right = h.ctx.content_rect().right() - DETAILS;
    let foot = panel_top(h);
    h.query_all_by_label(label)
        .map(|node| node.rect())
        .filter(|rect| rect.left() > LEFT && rect.right() <= right && rect.top() < foot)
        .collect()
}

fn one(h: &Window, label: &str) -> Rect {
    let found = on_page(h, label);
    assert_eq!(found.len(), 1, "{label}: {found:?}");
    found[0]
}

/// Focus and Enter on a link of the page itself: Details names the same codes.
fn press_link(h: &mut Window, code: &str) {
    let right = h.ctx.content_rect().right() - DETAILS;
    h.query_all_by_role(Role::Link)
        .find(|node| {
            let rect = node.rect();
            name(node) == code && rect.left() > LEFT && rect.right() <= right
        })
        .unwrap_or_else(|| panic!("no link {code} on the page"))
        .focus();
    h.run();
    h.key_press(Key::Enter);
    h.run();
}

/// Whether one of the places of `other` stands on the line of `at`, to its right.
fn follows(h: &Window, at: Rect, other: &str) -> bool {
    on_page(h, other)
        .iter()
        .any(|rect| (rect.center().y - at.center().y).abs() < 8.0 && rect.left() > at.left())
}

/// The words the window paints. A tab's name for a screen reader keeps the code, so what the tab
/// reads is only painted.
fn painted(h: &Window, words: &str) -> usize {
    fn walk(shape: &egui::Shape, words: &str) -> usize {
        match shape {
            egui::Shape::Vec(shapes) => shapes.iter().map(|shape| walk(shape, words)).sum(),
            egui::Shape::Text(text) => usize::from(text.galley.job.text == words),
            _ => 0,
        }
    }
    h.output()
        .shapes
        .iter()
        .map(|clipped| walk(&clipped.shape, words))
        .sum()
}

/// The names of the open tabs other than claim pages.
fn tabs(h: &Window) -> Vec<String> {
    h.query_all_by_label_contains("Tab · ")
        .map(|node| name(&node))
        .filter(|name| name.starts_with("Tab · "))
        .collect()
}

#[test]
fn a_column_of_the_comparison_has_a_head_rows_of_label_and_value_and_badges() {
    let mut h = demo(1920.0, 2200.0);
    open_claim(&mut h);
    activate(&mut h, COMPARE);
    expect(&mut h, "comparison of versions");

    // The title of each column with its pill at the right of the same line.
    for (title, pill) in [
        ("Claim C-017, version 1", "Version 1"),
        ("Claim C-017, version 2", "Version 2"),
    ] {
        let title = one(&h, title);
        assert!(follows(&h, title, pill), "{pill}");
    }
    // A label and its value on one line, and after a value of the history file its mark.
    for (label, value) in [
        ("Step", "since step R-014"),
        ("Step", "since step R-023"),
        ("Where it applies", "sampled points"),
        ("Where it applies", "entire restricted interval"),
    ] {
        let beside = on_page(&h, value).into_iter().any(|value| {
            let line = |other: &Rect| (other.center().y - value.center().y).abs() < 4.0;
            let named = on_page(&h, label)
                .iter()
                .any(|label| line(label) && value.left() > label.right());
            // Right after its value, so the mark of the other column does not count.
            let marked = on_page(&h, "only described")
                .iter()
                .any(|mark| line(mark) && (mark.left() - value.right()).abs() < 20.0);
            named && marked
        });
        assert!(beside, "{label}: {value}");
    }
    // The history records no wording and no limit for version 1, and all else is there.
    one(&h, "The wording of this version is not written down.");
    assert_eq!(on_page(&h, "missing").len(), 2);
}

#[test]
fn a_version_with_nothing_written_down_says_missing_four_times() {
    let mut h = demo(1920.0, 2200.0);
    open_synapse_claim(&mut h);
    activate(&mut h, COMPARE);
    expect(&mut h, "comparison of versions");
    // Version 1: step, scope, statement and criteria. Version 2 has no history: step and scope.
    assert_eq!(on_page(&h, "missing").len(), 6);
    assert!(on_page(&h, "only described").is_empty());
    // No history lists the earlier version of this claim, so its tab keeps the code.
    assert_eq!(painted(&h, "Compare version 1 and 2"), 0);
    assert_eq!(painted(&h, "Compare · C-017@2"), 1);
    h.get_by_label("SEED + SYNAPSE › SYNAPSE › Claim C-017 › compare version 1 and 2");
}

#[test]
fn on_this_page_lists_the_four_parts_of_the_comparison() {
    let mut h = demo(1440.0, 900.0);
    open_claim(&mut h);
    activate(&mut h, COMPARE);
    expect(&mut h, "comparison of versions");
    let rows: Vec<f32> = [
        "Where it applies",
        "What it says",
        "How it is tested",
        "Results that differ",
    ]
    .iter()
    .map(|part| {
        let row = format!("On this page · {part}");
        h.get_by_label(&row).rect().top()
    })
    .collect();
    assert!(rows.windows(2).all(|pair| pair[0] < pair[1]), "{rows:?}");
    assert!(h.query_by_label("On this page · What changed").is_none());
}

#[test]
fn the_tab_and_the_path_name_the_pair_the_page_compares() {
    let mut h = demo(1440.0, 900.0);
    open_claim(&mut h);
    activate(&mut h, COMPARE);
    expect(&mut h, "comparison of versions");
    one(&h, "Claim C-017 · Version 1 ↔ Version 2");
    assert_eq!(painted(&h, "Compare version 1 and 2"), 1);
    h.get_by_label("SEED + SYNAPSE › SEED › Claim C-017 › compare version 1 and 2");
}

#[test]
fn two_open_comparisons_keep_the_codes_that_tell_them_apart() {
    let mut h = demo(1440.0, 900.0);
    open_claim(&mut h);
    activate(&mut h, COMPARE);
    expect(&mut h, "comparison of versions");
    assert_eq!(painted(&h, "Compare version 1 and 2"), 1);

    open_synapse_claim(&mut h);
    activate(&mut h, COMPARE);
    expect(&mut h, "comparison of versions");
    assert_eq!(painted(&h, "Compare version 1 and 2"), 0);
    assert_eq!(painted(&h, "Compare · C-017@2"), 2);
}

#[test]
fn narrowing_is_a_page_with_a_tab_opened_from_the_claim() {
    let mut h = demo(1440.0, 900.0);
    open_claim(&mut h);
    let before = tabs(&h).len();
    activate(&mut h, NARROW);
    expect(&mut h, IMPACT_TITLE);
    assert_eq!(tabs(&h).len(), before + 1);
    // Nothing covers the window: the claim's tab still answers.
    activate(&mut h, CLAIM_TAB);
    assert!(!has(&h, IMPACT_TITLE));
}

#[test]
fn each_consequence_has_one_row_with_its_words_in_full_and_its_mark() {
    let mut h = demo(1440.0, 2000.0);
    open_claim(&mut h);
    activate(&mut h, NARROW);
    expect(&mut h, IMPACT_TITLE);

    for (words, mark) in [
        ("supports claim C-017", "only described"),
        ("disagrees with claim C-017", "only described"),
        ("Claim C-017 tests", "only described"),
        (
            "“Challenged: a result disagrees” at step R-041 stays with version 2",
            "only described",
        ),
        (
            "No claim of another project is known to depend on it.",
            "missing",
        ),
    ] {
        assert!(follows(&h, one(&h, words), mark), "{words}: {mark}");
    }
    // Each sentence as a whole: none is cut.
    for words in [
        "“sampled subset only” · stays with version 2",
        "“S013” · stays with version 2",
        "one observable only",
        "No record of it",
        "Version 3 would start with no results behind it.",
        "It is not carried over to a new version.",
        "No local check database is open, so saved checks are not shown.",
        "PULSE holds no “depends on” link from this claim to another project, so none can be listed.",
        "SYNAPSE has its own claim C-017",
        "“Each workload stays within its latency budget.” Same name, another project: not a dependent.",
    ] {
        one(&h, words);
    }
}

#[test]
fn the_draft_button_and_its_line_are_on_screen() {
    let mut h = demo(1440.0, 900.0);
    open_claim(&mut h);
    activate(&mut h, NARROW);
    expect(&mut h, IMPACT_TITLE);
    let foot = panel_top(&h);
    for words in [DRAFT, DRAFT_ONLY] {
        let at = one(&h, words);
        assert!(at.bottom() <= foot, "{words}: {at:?} below {foot}");
    }
}

#[test]
fn the_code_on_a_row_opens_that_result() {
    let mut h = demo(1440.0, 2000.0);
    open_claim(&mut h);
    activate(&mut h, NARROW);
    expect(&mut h, IMPACT_TITLE);
    for code in ["F-042", "F-057"] {
        press_link(&mut h, code);
        h.get_by_label(&format!("Tab · {code}"));
        h.get_by_label("Result in the history file");
        back(&mut h);
        expect(&mut h, IMPACT_TITLE);
    }
}

#[test]
fn the_tested_hypothesis_opens_what_the_map_opens() {
    // A record file is named by a letter and four digits, so the history tests such a name here.
    let mut h = changed_lab(|data| {
        edit_history(data, |history| history["relations"][2][2] = "H-0001".into());
        fs::create_dir(data.join("questions")).unwrap();
        fs::write(
            data.join("questions/H-0001.md"),
            "---\nid: H-0001\n---\n\n## Statement\n\nOne parameter.\n",
        )
        .unwrap();
    });
    open_claim(&mut h);
    activate(&mut h, NARROW);
    expect(&mut h, IMPACT_TITLE);
    let before = tabs(&h);
    press_link(&mut h, "H-0001");
    let from_row: Vec<_> = tabs(&h)
        .into_iter()
        .filter(|tab| !before.contains(tab))
        .collect();
    assert_eq!(from_row.len(), 1, "{from_row:?}");

    activate(&mut h, CLAIM_TAB);
    activate(&mut h, "Where is this used?");
    expect(&mut h, "Results and data");
    press_thing(&mut h, "H-0001");
    // The same page: its tab is chosen again and no other is added.
    assert_eq!(tabs(&h).len(), before.len() + 2);
    let chosen = h.get_by_label(&from_row[0]).accesskit_node().toggled();
    assert_eq!(chosen, Some(egui::accesskit::Toggled::True));
}

#[test]
fn the_range_fields_say_under_each_row_what_a_chosen_range_does() {
    let mut h = demo(1440.0, 2000.0);
    open_claim(&mut h);
    activate(&mut h, NARROW);
    expect(&mut h, IMPACT_TITLE);
    one(&h, "The new range is not chosen yet.");
    h.get_by_role_and_label(Role::TextInput, "Narrower range to s =")
        .focus();
    h.run();
    h.event(egui::Event::Text("0.01".into()));
    h.run();

    let top = |words: &str| one(&h, words).top();
    let effects: Vec<f32> = h
        .query_all_by_label_contains("Points it used that fall outside:")
        .map(|node| node.rect().top())
        .collect();
    assert_eq!(effects.len(), 2, "{effects:?}");
    let first = top("supports claim C-017");
    let second = top("disagrees with claim C-017");
    let tested = top("Claim C-017 tests");
    assert!(first < effects[0] && effects[0] < second);
    assert!(second < effects[1] && effects[1] < tested);
    assert!(has(&h, "The points that disagree fall outside (S013)."));
    assert!(tested < top("Cannot be told from points what a narrower range does to this link."));
    one(&h, "Start a claim draft with this range");
}

/// The map of the claim of SEED.
fn open_map(h: &mut Window) {
    open_claim(h);
    activate(h, "Where is this used?");
    expect(h, "F-057 → C-017 · disagrees");
}

/// The things on the map with this code: the area of one is a square, unlike a row's.
fn things<'a>(h: &'a Window, code: &str) -> Vec<Node<'a>> {
    let start = format!("{code} ");
    h.query_all(By::new())
        .filter(|node| node.accesskit_node().bounding_box().is_some())
        .filter(|node| {
            let name = name(node);
            name == code || name.starts_with(&start)
        })
        .filter(|node| {
            let rect = node.rect();
            rect.width() > 30.0 && (rect.width() - rect.height()).abs() < 0.5
        })
        .collect()
}

/// The centre of the one thing on the map with this code.
fn thing(h: &Window, code: &str) -> Pos2 {
    let found = things(h, code);
    assert_eq!(found.len(), 1, "{code} on the map");
    found[0].rect().center()
}

fn press_thing(h: &mut Window, code: &str) {
    things(h, code)
        .first()
        .unwrap_or_else(|| panic!("{code} is not on the map"))
        .focus();
    h.run();
    h.key_press(Key::Enter);
    h.run();
}

/// The names of the lines: "from → to · word".
fn lines(h: &Window) -> Vec<String> {
    let right = h.ctx.content_rect().right() - DETAILS;
    let foot = panel_top(h);
    let mut lines: Vec<_> = h
        .query_all_by_label_contains(" → ")
        .filter(|node| {
            let rect = node.rect();
            rect.left() > LEFT && rect.right() <= right && rect.top() < foot
        })
        .map(|node| name(&node))
        .filter(|name| name.contains(" · "))
        .collect();
    lines.sort();
    lines
}

/// Whether two straight lines with no common end pass through each other.
fn cross(a: (Pos2, Pos2), b: (Pos2, Pos2)) -> bool {
    let side = |from: Pos2, to: Pos2, point: Pos2| {
        let (along, off) = (to - from, point - from);
        along.x * off.y - along.y * off.x
    };
    side(a.0, a.1, b.0) * side(a.0, a.1, b.1) < 0.0
        && side(b.0, b.1, a.0) * side(b.0, b.1, a.1) < 0.0
}

#[test]
fn the_two_maps_the_switch_and_the_history_stand_in_one_row() {
    let mut h = demo(1440.0, 900.0);
    open_map(&mut h);
    let row = one(&h, "Results and data").center().y;
    for words in [
        "What affects what",
        "Direct neighbours only",
        "History of this claim",
    ] {
        assert!((one(&h, words).center().y - row).abs() < 3.0, "{words}");
    }
    let chosen = |words: &str| h.get_by_label(words).accesskit_node().toggled();
    assert_eq!(
        chosen("Results and data"),
        Some(egui::accesskit::Toggled::True)
    );
    assert_eq!(
        chosen("What affects what"),
        Some(egui::accesskit::Toggled::False)
    );
}

#[test]
fn what_affects_what_joins_the_data_to_each_result_through_its_run() {
    let mut h = demo(1440.0, 1200.0);
    open_map(&mut h);
    let all = lines(&h);
    assert_eq!(
        all,
        [
            "C-017 → H-03 · tests",
            "D-031 → RUN-031 · read by",
            "D-031 → RUN-041 · read by",
            "EXP-03 → RUN-031 · describes",
            "EXP-03 → RUN-041 · describes",
            "F-042 → C-017 · supports",
            "F-057 → C-017 · disagrees",
            "RUN-031 → F-042 · gave",
            "RUN-041 → F-057 · gave",
        ]
    );
    let places: Vec<_> = ["D-031", "EXP-03", "RUN-031", "F-042", "C-017"]
        .iter()
        .map(|code| thing(&h, code))
        .collect();

    activate(&mut h, "What affects what");
    assert_eq!(
        lines(&h),
        [
            "C-017 → H-03 · tests",
            "D-031 → F-042 · through RUN-031",
            "D-031 → F-057 · through RUN-041",
            "F-042 → C-017 · supports",
            "F-057 → C-017 · disagrees",
        ]
    );
    for code in ["EXP-03", "RUN-031", "RUN-041"] {
        assert!(things(&h, code).is_empty(), "{code} is still on the map");
    }

    // Back to the map that hides nothing: the same lines, the same places.
    activate(&mut h, "Results and data");
    assert_eq!(lines(&h), all);
    let again: Vec<_> = ["D-031", "EXP-03", "RUN-031", "F-042", "C-017"]
        .iter()
        .map(|code| thing(&h, code))
        .collect();
    assert_eq!(again, places);

    activate(&mut h, "What affects what");
    let through = "D-031 → F-042 · through RUN-031";
    h.get_by_label(through).hover();
    h.run_steps(60);
    h.get_by_label("Result F-042 comes from data set D-031 through run RUN-031");
    activate(&mut h, through);
    h.get_by_label("Tab · RUN-031");
    h.get_by_label("Declared run");
}

#[test]
fn a_result_that_disagrees_is_said_so_on_the_map_and_below_it() {
    let mut h = demo(1440.0, 2000.0);
    open_map(&mut h);
    one(&h, "disagrees");
    assert!(on_page(&h, "challenges").is_empty());
    assert!(lines(&h).iter().all(|line| !line.ends_with("· challenges")));
}

#[test]
fn with_two_runs_of_one_result_each_no_line_crosses_another() {
    let mut h = demo(1440.0, 1200.0);
    open_map(&mut h);
    let ends: Vec<_> = lines(&h)
        .iter()
        .map(|line| {
            let (from, rest) = line.split_once(" → ").unwrap();
            let (to, _) = rest.split_once(" · ").unwrap();
            (from.to_owned(), to.to_owned())
        })
        .collect();
    assert_eq!(ends.len(), 9);
    let at = |code: &str| thing(&h, code);
    for (index, first) in ends.iter().enumerate() {
        for second in &ends[index + 1..] {
            let shared = [&second.0, &second.1]
                .iter()
                .any(|code| **code == first.0 || **code == first.1);
            if !shared {
                let crossed = cross((at(&first.0), at(&first.1)), (at(&second.0), at(&second.1)));
                assert!(!crossed, "{first:?} crosses {second:?}");
            }
        }
    }
    // The experiment stands level with the data, between the runs and the results.
    let (experiment, data) = (at("EXP-03"), at("D-031"));
    assert!((experiment.y - data.y).abs() < 1.0);
    assert!(at("RUN-031").x < experiment.x && experiment.x < at("F-042").x);
}

/// The places of a map that keeps the experiment above the data, in one column.
fn usual_places(h: &Window) {
    let (experiment, data) = (thing(h, "EXP-03"), thing(h, "D-031"));
    assert!((experiment.x - data.x).abs() < 1.0);
    assert!(experiment.y < data.y);
}

#[test]
fn a_map_with_one_run_keeps_the_usual_places() {
    let mut h = changed_lab(|data| {
        edit_history(data, |history| {
            history["runs"].as_array_mut().unwrap().remove(0);
            history["runs"][0]
                .as_object_mut()
                .unwrap()
                .remove("shared_inputs");
            history["relations"].as_array_mut().unwrap().remove(0);
        });
    });
    open_map(&mut h);
    usual_places(&h);
    assert!((thing(&h, "RUN-041").y - thing(&h, "D-031").y).abs() < 1.0);
}

#[test]
fn a_map_with_three_runs_keeps_the_usual_places() {
    let mut h = changed_lab(|data| {
        edit_history(data, |history| {
            history["runs"]
                .as_array_mut()
                .unwrap()
                .push(serde_json::json!(
                    {"id": "RUN-050", "at": "R-041", "view": "coarse", "finding": "F-060"}
                ));
            history["relations"].as_array_mut().unwrap().insert(
                2,
                serde_json::json!(["F-060", "supports", "C-017@2", "a second look"]),
            );
        });
    });
    open_map(&mut h);
    usual_places(&h);
    // Three rows, evenly: the middle run level with the data.
    let rows: Vec<f32> = ["RUN-031", "RUN-041", "RUN-050"]
        .iter()
        .map(|run| thing(&h, run).y)
        .collect();
    assert!((rows[1] - thing(&h, "D-031").y).abs() < 1.0);
    assert!(((rows[1] - rows[0]) - (rows[2] - rows[1])).abs() < 1.0);
}

/// Issue #39: what opens nothing says why, and what has a page opens it.
#[test]
fn a_closed_thing_says_why_and_the_others_still_open() {
    let mut h = demo(1440.0, 1200.0);
    open_map(&mut h);
    assert!(h.query_by_label(UNWRITTEN).is_none());
    h.get_by_label("H-03 not written down").hover();
    h.run_steps(60);
    h.get_by_label(UNWRITTEN);
    let before = tabs(&h);
    h.get_by_label("H-03 not written down").click();
    h.run();
    assert_eq!(tabs(&h), before);

    press_thing(&mut h, "EXP-03");
    assert_eq!(tabs(&h).len(), before.len() + 1);
}
