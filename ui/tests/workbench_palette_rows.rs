//! What the rows of the search box and of "Where is this used?" say (#65). The second lines and
//! signs of the search box are only painted, so these tests read them from what was drawn.
use eframe::egui::{self, accesskit::Role, Key, Modifiers, Pos2, Rect};
use egui_kittest::kittest::{NodeT, Queryable};
use std::{fs, path::Path};

#[allow(dead_code)]
mod workbench_pictures;

use workbench_pictures::{
    demo, demo_mapping, expect, has, lab_file, open_claim, open_file, palette, press, root, settle,
    show_panel, type_into, WorkbenchWindow as Window, WIDE,
};

const FIELD: &str = "Search pages and commands";
const CHIPS: [&str; 4] = [
    "Palette · Go to page",
    "Palette · Commands",
    "Palette · Parts of this page",
    "Palette · Points",
];
const OVERVIEW: &str = "A lab is a set of projects that you open together.";
/// The claim of SEED as its files write it: an anchor to see that the page scrolled.
const STATEMENT: &str = "For |s| <= 0.02 absolute relative error against exp(s) is at most 0.2%.";
/// Right of this stand the pages: the rail and the left panel end before it.
const LEFT_PANEL_END: f32 = 364.;

fn ctrl_shift() -> Modifiers {
    Modifiers::COMMAND.plus(Modifiers::SHIFT)
}

fn type_text(h: &mut Window, text: &str) {
    h.event(egui::Event::Text(text.into()));
    h.run();
}

/// The box as Ctrl+P opens it, with `typed` in it.
fn search_box(h: &mut Window, typed: &str) {
    press(h, Modifiers::COMMAND, Key::P);
    if !typed.is_empty() {
        type_text(h, typed);
    }
}

fn commands(h: &mut Window) {
    press(h, ctrl_shift(), Key::P);
}

/// The rows of the box from the top, by name.
fn rows(h: &Window) -> Vec<(String, Rect)> {
    let mut rows: Vec<_> = h
        .query_all_by_label_contains("Palette · ")
        .filter(|node| node.accesskit_node().role() == Role::Button)
        .filter_map(|node| Some((node.accesskit_node().label()?, node.rect())))
        .filter(|(name, _)| !CHIPS.contains(&name.as_str()))
        .collect();
    rows.sort_by(|a, b| a.1.top().total_cmp(&b.1.top()));
    rows
}

/// The rows whose name is `name` or goes on with " · ".
fn named(h: &Window, name: &str) -> Vec<Rect> {
    let start = format!("{name} · ");
    rows(h)
        .into_iter()
        .filter(|(label, _)| label == name || label.starts_with(&start))
        .map(|(_, rect)| rect)
        .collect()
}

fn row(h: &Window, name: &str) -> Rect {
    let found = named(h, name);
    assert_eq!(found.len(), 1, "{name}: {:?}", rows(h));
    found[0]
}

fn shapes(h: &Window) -> Vec<egui::Shape> {
    fn walk(shape: &egui::Shape, out: &mut Vec<egui::Shape>) {
        match shape {
            egui::Shape::Vec(inner) => inner.iter().for_each(|shape| walk(shape, out)),
            other => out.push(other.clone()),
        }
    }
    let mut out = Vec::new();
    for clipped in &h.output().shapes {
        walk(&clipped.shape, &mut out);
    }
    out
}

/// Words as painted: the whole text, where, on how many lines and whether it was cut.
fn painted(h: &Window) -> Vec<(String, Pos2, usize, bool)> {
    shapes(h)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Text(text) => Some((
                text.galley.text().to_owned(),
                text.pos,
                text.galley.rows.len(),
                text.galley.elided,
            )),
            _ => None,
        })
        .collect()
}

/// The words painted in a row of the box. What lies under the box was painted before its chips.
fn words(h: &Window, row: Rect) -> Vec<String> {
    let all = painted(h);
    let from = all
        .iter()
        .rposition(|(text, ..)| text == "Go to page")
        .expect("the chips of the box");
    all[from..]
        .iter()
        .filter(|(_, at, ..)| row.contains(*at))
        .map(|(text, ..)| text.clone())
        .collect()
}

fn says(h: &Window, row: Rect, start: &str) -> bool {
    words(h, row).iter().any(|text| text.starts_with(start))
}

/// The picture at the head of a row, as the texture it was painted with.
fn sign(h: &Window, row: Rect) -> egui::TextureId {
    shapes(h)
        .iter()
        .rev()
        .find(|shape| {
            let at = shape.visual_bounding_rect().center();
            shape.texture_id() != egui::TextureId::default()
                && row.contains(at)
                && at.x < row.left() + 32.
        })
        .expect("a sign")
        .texture_id()
}

fn field(h: &Window) -> String {
    h.get_by_label(FIELD)
        .accesskit_node()
        .value()
        .unwrap_or_default()
}

fn mode(h: &Window, chip: &str) -> bool {
    h.get_by_label(chip).accesskit_node().toggled() == Some(egui::accesskit::Toggled::True)
}

fn overview(h: &mut Window) {
    palette(h, "Lab overview");
    expect(h, OVERVIEW);
}

fn history_lab() -> serde_json::Value {
    let path = lab_file("history.solution.json");
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

/// The demo lab with SYNAPSE's claim or data set changed, in a folder of its own.
fn synapse_changed(change: impl FnOnce(&mut serde_json::Value)) -> (tempfile::TempDir, Window) {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("synapse");
    fs::create_dir(&data).unwrap();
    for entry in fs::read_dir(root().join("fixtures/synapse")).unwrap() {
        let entry = entry.unwrap();
        fs::copy(entry.path(), data.join(entry.file_name())).unwrap();
    }
    let rules = data.join("manifest.json");
    let mut value: serde_json::Value = serde_json::from_slice(&fs::read(&rules).unwrap()).unwrap();
    change(&mut value);
    fs::write(&rules, value.to_string()).unwrap();
    let mut mapping = demo_mapping();
    mapping.get_mut("synapse-data").unwrap().path = data;
    let h = open_file(
        &lab_file("history.solution.json"),
        &mapping,
        WIDE,
        "Palette",
    );
    (dir, h)
}

/// The demo lab without SYNAPSE.
fn seed_alone() -> (tempfile::TempDir, Window) {
    let mut lab = history_lab();
    lab["repositories"].as_array_mut().unwrap().truncate(1);
    lab["experiments"].as_array_mut().unwrap().truncate(1);
    let nodes = lab["nodes"].as_array_mut().unwrap();
    nodes.truncate(2);
    nodes[0]["children"] = serde_json::json!(["seed"]);
    let dir = tempfile::tempdir().unwrap();
    let manifest = dir.path().join("one.solution.json");
    fs::write(&manifest, lab.to_string()).unwrap();
    let mut mapping = demo_mapping();
    mapping.retain(|name, _| name == "seed-data");
    let h = open_file(Path::new(&manifest), &mapping, WIDE, "Palette");
    (dir, h)
}

#[test]
fn twin_rows_of_two_projects_each_name_their_project() {
    let mut h = demo();
    open_claim(&mut h);
    search_box(&mut h, "");
    for name in ["Palette · C-017@2", "Palette · Data set D-031"] {
        let twins = named(&h, name);
        assert_eq!(twins.len(), 2, "{name}: {:?}", rows(&h));
        for project in ["SEED · ", "SYNAPSE · "] {
            let found = twins.iter().filter(|row| says(&h, **row, project)).count();
            assert_eq!(found, 1, "{name} {project}");
        }
    }
    // A result only SEED has needs no project.
    let result = row(&h, "Palette · F-042");
    assert!(!says(&h, result, "SEED · "), "{:?}", words(&h, result));
}

#[test]
fn a_lab_of_one_project_names_it_on_no_row() {
    let (_dir, mut h) = seed_alone();
    search_box(&mut h, "");
    let listed = rows(&h);
    assert!(!named(&h, "Palette · C-017@2").is_empty(), "{listed:?}");
    for (name, rect) in listed {
        assert!(!says(&h, rect, "SEED · "), "{name}: {:?}", words(&h, rect));
    }
}

#[test]
fn rows_of_different_kinds_with_one_code_are_not_twins() {
    let (_dir, mut h) = synapse_changed(|rules| {
        rules["claim"]["alias"] = "C-018".into();
        rules["dataset"]["alias"] = "C-017".into();
    });
    overview(&mut h);
    search_box(&mut h, "");
    for name in ["Palette · C-017@2", "Palette · Data set C-017"] {
        let rect = row(&h, name);
        for project in ["SEED · ", "SYNAPSE · "] {
            assert!(!says(&h, rect, project), "{name}: {:?}", words(&h, rect));
        }
    }
}

#[test]
fn with_nothing_typed_the_things_stand_first_and_then_the_pages_in_their_order() {
    let mut h = demo();
    open_claim(&mut h);
    search_box(&mut h, "");
    let top = |name: &str| {
        named(&h, name)
            .first()
            .unwrap_or_else(|| panic!("{name}: {:?}", rows(&h)))
            .top()
    };
    let start = top("Palette · Start");
    for thing in [
        "Palette · C-017@2",
        "Palette · F-042",
        "Palette · RUN-041",
        "Palette · Data set D-031",
        "Palette · Experiment seed-grid",
        "Palette · Hypothesis H-03",
    ] {
        assert!(top(thing) < start, "{thing}");
    }
    let pages = [
        "Palette · Start",
        "Palette · Map of connections",
        "Palette · History",
        "Palette · Compare · C-017@2",
        "Palette · To review",
        "Palette · Lab overview",
        "Palette · SEED · Project",
    ];
    for pair in pages.windows(2) {
        assert!(top(pair[0]) < top(pair[1]), "{pair:?}: {:?}", rows(&h));
    }
    assert!(says(&h, row(&h, "Palette · Start"), "start page"));
    let lab = row(&h, "Palette · Lab overview");
    assert!(
        words(&h, lab)
            .iter()
            .any(|text| text.ends_with("projects: 2")),
        "{:?}",
        words(&h, lab)
    );
}

#[test]
fn a_command_has_its_name_its_second_line_and_its_sign() {
    let mut h = demo();
    open_claim(&mut h);
    commands(&mut h);
    let changes = row(&h, "Palette · Show what changed");
    assert!(says(&h, changes, "Changes since you last looked"));
    assert!(says(
        &h,
        row(&h, "Palette · Check again"),
        "Reads the lab's files again"
    ));
    let compare = row(&h, "Palette · Compare · C-017@2");
    // SYNAPSE's row, which would read the same, is not listed: no project to tell apart.
    assert!(says(&h, compare, "Opens the comparison page"));
    assert!(!says(&h, compare, "SEED · "), "{:?}", words(&h, compare));

    let panels = [
        "Palette · Show the lab",
        "Palette · Show Find",
        "Palette · Show what changed",
        "Palette · Show the checks",
        "Palette · Show what is waiting for your judgement",
        "Palette · Show the records",
        "Palette · Show what needs attention",
    ];
    let signs: Vec<_> = panels.iter().map(|name| sign(&h, row(&h, name))).collect();
    for (index, one) in signs.iter().enumerate() {
        assert!(!signs[..index].contains(one), "{}", panels[index]);
    }
    // The comparison is what is done here, so it has the branch, as what changed does.
    assert_eq!(sign(&h, compare), signs[2]);

    // Typed, both are listed, and each names its project.
    type_text(&mut h, "compare");
    let twins = named(&h, "Palette · Compare · C-017@2");
    assert_eq!(twins.len(), 2, "{:?}", rows(&h));
    for project in ["SEED", "SYNAPSE"] {
        let line = format!("{project} · Opens the comparison page");
        let found = twins.iter().filter(|row| says(&h, **row, &line)).count();
        assert_eq!(found, 1, "{line}");
    }
}

#[test]
fn a_key_with_a_backslash_is_worded_as_the_keyboard_shows_it() {
    let mut h = demo();
    open_claim(&mut h);
    commands(&mut h);
    h.get_by_label("Palette · Split the page in two · Ctrl+\\");
    assert!(!has(&h, "Backslash"));
    let words = painted(&h);
    assert!(words.iter().any(|(text, ..)| text == "\\"));
    assert!(!words.iter().any(|(text, ..)| text.contains("Backslash")));
}

#[test]
fn the_old_name_show_panel_find_still_shows_find() {
    let mut h = demo();
    open_claim(&mut h);
    assert!(h.query_by_label("Search research").is_none());
    palette(&mut h, "Show panel · Find");
    expect(&mut h, "Search research");
}

#[test]
fn the_old_name_split_editor_still_splits_the_page() {
    let mut h = demo();
    open_claim(&mut h);
    palette(&mut h, "Split editor");
    h.get_by_label("Close split");
}

#[test]
fn the_old_name_toggle_left_panel_still_hides_it() {
    let mut h = demo();
    open_claim(&mut h);
    h.get_by_label("By topic");
    palette(&mut h, "Toggle left panel");
    assert!(h.query_by_label("By topic").is_none());
}

#[test]
fn a_typed_mark_names_the_mode_and_leaves_the_caret_after_the_letters() {
    let mut h = demo();
    open_claim(&mut h);
    search_box(&mut h, "@ab");
    assert!(mode(&h, "Palette · Parts of this page"));
    assert_eq!(field(&h), "ab");
    type_text(&mut h, "c");
    assert_eq!(field(&h), "abc");
}

#[test]
fn backspace_on_the_empty_field_leaves_the_mode() {
    let mut h = demo();
    open_claim(&mut h);
    search_box(&mut h, ">");
    assert!(mode(&h, "Palette · Commands"));
    assert_eq!(field(&h), "");
    press(&mut h, Modifiers::NONE, Key::Backspace);
    assert!(mode(&h, "Palette · Go to page"));
}

#[test]
fn a_pasted_mark_behaves_as_a_typed_one() {
    let mut h = demo();
    open_claim(&mut h);
    search_box(&mut h, "");
    h.event(egui::Event::Paste(":12".into()));
    h.run();
    assert!(mode(&h, "Palette · Points"));
    assert_eq!(field(&h), "12");
    type_text(&mut h, "3");
    assert_eq!(field(&h), "123");
}

#[test]
fn a_mark_in_the_middle_is_part_of_what_is_searched() {
    let mut h = demo();
    open_claim(&mut h);
    search_box(&mut h, "a@b");
    assert!(mode(&h, "Palette · Go to page"));
    assert_eq!(field(&h), "a@b");
}

#[test]
fn the_parts_are_those_of_on_this_page_and_each_says_its_page() {
    let mut h = demo();
    open_claim(&mut h);
    let mut on_page: Vec<_> = h
        .query_all_by_label_contains("On this page · ")
        .filter_map(|node| Some((node.accesskit_node().label()?, node.rect().top())))
        .collect();
    on_page.sort_by(|a, b| a.1.total_cmp(&b.1));
    let sections: Vec<_> = on_page
        .iter()
        .map(|(name, _)| name.replacen("On this page · ", "Palette · ", 1))
        .collect();
    assert!(!sections.is_empty());

    search_box(&mut h, "@");
    let listed = rows(&h);
    let names: Vec<_> = listed.iter().map(|(name, _)| name.clone()).collect();
    assert_eq!(names, sections);
    for (name, rect) in listed {
        assert!(
            words(&h, rect)
                .iter()
                .any(|text| text == "part of Claim C-017"),
            "{name}: {:?}",
            words(&h, rect)
        );
    }
}

#[test]
fn enter_on_a_part_moves_the_page_to_it() {
    let mut h = demo();
    open_claim(&mut h);
    let statement = |h: &Window| {
        h.query_all_by_label(STATEMENT)
            .map(|node| node.rect())
            .find(|rect| rect.left() > LEFT_PANEL_END && rect.left() < 1000.)
            .expect("the statement on the claim page")
            .top()
    };
    let before = statement(&h);
    palette(&mut h, "@Versions");
    settle(&mut h);
    assert!(h.query_by_label(FIELD).is_none());
    assert!(statement(&h) < before);
}

#[test]
fn a_page_without_parts_says_that_there_are_none() {
    let mut h = demo();
    palette(&mut h, "Formula seed-grid");
    expect(&mut h, "Tab · Formula · seed-grid");
    search_box(&mut h, "@");
    h.get_by_label("No matches");
    assert!(rows(&h).is_empty());
}

#[test]
fn with_a_project_in_front_only_its_claim_is_offered_until_the_other_is_typed() {
    let mut h = demo();
    open_claim(&mut h);
    commands(&mut h);
    for name in [
        "Palette · Compare · C-017@2",
        "Palette · Narrowing the claim · C-017@2",
    ] {
        assert!(row_names(&h, name).iter().all(|row| row.contains("SEED")));
        assert_eq!(named(&h, name).len(), 1, "{name}: {:?}", rows(&h));
    }
    type_text(&mut h, "compare synapse");
    let found = row_names(&h, "Palette · Compare · C-017@2");
    assert_eq!(found.len(), 1, "{:?}", rows(&h));
    assert!(found[0].contains("SYNAPSE"), "{found:?}");
    let other = row(&h, "Palette · Compare · C-017@2");
    assert!(says(&h, other, "SYNAPSE · "), "{:?}", words(&h, other));
}

/// The whole names of the rows of this name.
fn row_names(h: &Window, name: &str) -> Vec<String> {
    let start = format!("{name} · ");
    rows(h)
        .into_iter()
        .map(|(label, _)| label)
        .filter(|label| label == name || label.starts_with(&start))
        .collect()
}

#[test]
fn with_no_project_in_front_every_comparison_names_its_project() {
    let mut h = demo();
    overview(&mut h);
    commands(&mut h);
    for name in [
        "Palette · Compare · C-017@2",
        "Palette · Narrowing the claim · C-017@2",
    ] {
        let listed = named(&h, name);
        assert_eq!(listed.len(), 2, "{name}: {:?}", rows(&h));
        for project in ["SEED · ", "SYNAPSE · "] {
            let found = listed.iter().filter(|row| says(&h, **row, project)).count();
            assert_eq!(found, 1, "{name} {project}");
        }
    }
}

#[test]
fn a_first_version_has_no_comparison_row() {
    let (_dir, mut h) = synapse_changed(|rules| rules["claim"]["revision"] = 1.into());
    overview(&mut h);
    commands(&mut h);
    let listed = row_names(&h, "Palette · Compare · C-017@2");
    assert_eq!(listed.len(), 1, "{:?}", rows(&h));
    assert!(listed[0].contains("SEED"));
    assert!(named(&h, "Palette · Compare · C-017@1").is_empty());
    // Narrowing needs no earlier version.
    assert!(!named(&h, "Palette · Narrowing the claim · C-017@1").is_empty());
}

#[test]
fn help_is_found_by_the_words_its_row_shows() {
    let mut h = demo();
    open_claim(&mut h);
    commands(&mut h);
    type_text(&mut h, "What do these words mean");
    let help = row(&h, "Palette · Help");
    assert!(says(&h, help, "What do these words mean? (Help)"));
    press(&mut h, Modifiers::NONE, Key::Enter);
    expect(&mut h, "Keyboard shortcuts");
}

fn find_c017() -> Window {
    let mut h = demo();
    open_claim(&mut h);
    show_panel(&mut h, "Find");
    type_into(&mut h, "Search research", "C-017");
    expect(&mut h, "references in");
    settle(&mut h);
    h
}

#[test]
fn a_long_second_line_of_find_is_one_line_and_whole_in_name_and_hover() {
    let mut h = find_c017();
    let in_left = |at: Pos2| at.x < LEFT_PANEL_END;
    let (text, lines) = painted(&h)
        .into_iter()
        .filter(|(text, at, _, cut)| *cut && in_left(*at) && h.query_all_by_label(text).count() > 0)
        .min_by(|a, b| a.1.y.total_cmp(&b.1.y))
        .map(|(text, _, lines, _)| (text, lines))
        .expect("a cut line in the Find panel");
    assert_eq!(lines, 1, "{text}");
    h.get_all_by_label(&text)
        .find(|node| node.accesskit_node().role() == Role::Label)
        .expect("the whole line is the name")
        .hover();
    h.run_steps(90);
    let shown = painted(&h).iter().filter(|(t, ..)| *t == text).count();
    assert!(shown >= 2, "no hover with the whole line: {text}");
}

#[test]
fn the_head_of_where_used_folds_the_results_and_keeps_its_count() {
    const HEAD: &str = "Find · Where is this used?";
    let mut h = find_c017();
    let summary = h
        .query_all_by_label_contains("references in")
        // A plain line of words holds them as its value.
        .find_map(|node| {
            let node = node.accesskit_node();
            node.label().or_else(|| node.value())
        })
        .expect("the summary");
    let count = summary
        .split(" references")
        .next()
        .and_then(|before| before.rsplit(' ').next())
        .expect("a number before \"references\"")
        .to_owned();
    let counted = |h: &Window| {
        let head = h.get_by_label(HEAD).rect();
        painted(h)
            .iter()
            .any(|(text, at, ..)| *text == count && head.contains(*at))
    };
    assert!(counted(&h));
    // The link of the claim page keeps its own name.
    assert_eq!(h.query_all_by_label("Where is this used?").count(), 1);

    h.get_by_label(HEAD).click();
    h.run();
    assert!(!has(&h, "references in"));
    h.get_by_label("Search research");
    assert!(counted(&h));

    h.get_by_label(HEAD).click();
    h.run();
    assert!(has(&h, "references in"));
}

#[test]
fn the_parts_mode_shows_its_hint_and_a_sign_for_each_part() {
    const HINT: &str =
        "Type to search. Start with > for commands, @ for parts of this page, : for points.";
    let mut h = demo();
    open_claim(&mut h);
    search_box(&mut h, "@");
    assert_eq!(field(&h), "");
    assert!(painted(&h).iter().any(|(text, ..)| text == HINT));

    let listed = rows(&h);
    assert!(listed.len() > 1, "{listed:?}");
    let signs: Vec<_> = listed.iter().map(|(_, rect)| sign(&h, *rect)).collect();
    for (index, one) in signs.iter().enumerate() {
        assert!(!signs[..index].contains(one), "{}", listed[index].0);
    }
}

#[test]
fn the_checks_of_where_used_are_on_screen_without_scrolling() {
    let h = find_c017();
    let in_left = |rect: Rect| rect.left() > 60. && rect.right() < LEFT_PANEL_END;
    // The line at the foot of the window: nothing under its top is on screen.
    let foot = h
        .query_all_by_label_contains("folders found")
        .map(|node| node.rect().top())
        .fold(0., f32::max);
    let head = h
        .query_all_by_label("Checks")
        .find(|node| node.accesskit_node().role() == Role::Label && in_left(node.rect()))
        .expect("the group of checks")
        .rect();
    assert!(head.bottom() <= foot, "{head:?} under {foot}");
    let first = h
        .query_all_by_role(Role::Link)
        .map(|node| node.rect())
        .filter(|rect| in_left(*rect) && rect.top() >= head.bottom())
        .min_by(|a, b| a.top().total_cmp(&b.top()))
        .expect("a check under the head");
    assert!(first.bottom() <= foot, "{first:?} under {foot}");
}
