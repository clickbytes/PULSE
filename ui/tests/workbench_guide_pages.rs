//! The follow-ups page, the counter of the AI example, Help, "How the window is built", the
//! overlay of parts and "On this page" (issue #66), in the window as the program draws it.
use eframe::egui::{self, accesskit::Role, Key, Modifiers, Rect};
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness,
};
use pulse_ui::PulseApp;
use std::{fs, path::Path, time::Duration};

type Window = Harness<'static, PulseApp>;

const WIDTH: f32 = 1440.;
const HEIGHT: f32 = 900.;
/// High enough that no page of these tests scrolls.
const TALL: f32 = 6000.;
const MARK: &str = "Example · simulated activity";
const PANE: &str = "On this page";
const NO_PARTS: &str = "No parts for this document.";
const WORK_TAB: &str = "Panel tab · AI at work";

/// Without the 8 px the test harness puts around a ui.
fn whole(ui: &mut egui::Ui, app: &mut PulseApp) {
    let rect = ui.ctx().content_rect();
    let mut window = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    window.set_clip_rect(rect);
    app.draw(&mut window);
}

fn window(height: f32) -> Window {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let examples = root.join("docs/examples/experiments");
    let temp = tempfile::tempdir().unwrap();
    let map_file = temp.path().join("local.json");
    let mut mapping: pulse::solution::Mapping =
        serde_json::from_slice(&fs::read(examples.join("local.json")).unwrap()).unwrap();
    for entry in mapping.values_mut() {
        entry.path = root.join(&entry.path);
    }
    fs::write(&map_file, serde_json::to_vec(&mapping).unwrap()).unwrap();
    let mut app = PulseApp::new(None);
    app.open_solution(&examples.join("history.solution.json"), &map_file);
    let mut h = Harness::builder()
        .with_size(egui::vec2(WIDTH, height))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(30)
        .with_accessibility_check(false)
        .build_ui_state(whole, app);
    expect(&mut h, "Palette");
    h
}

fn has(h: &Window, text: &str) -> bool {
    h.query_all_by_label_contains(text).next().is_some()
}

fn expect(h: &mut Window, text: &str) {
    for _ in 0..2000 {
        h.step();
        if has(h, text) {
            h.run();
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("\"{text}\" did not appear");
}

fn press(h: &mut Window, modifiers: Modifiers, key: Key) {
    h.key_press_modifiers(modifiers, key);
    // A spinner over a background read does not fail the test.
    for _ in 0..100 {
        if h.try_run().is_ok() {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("The window did not settle");
}

fn click(h: &mut Window, label: &str) {
    h.get_by_label(label).scroll_to_me();
    h.run();
    h.get_by_label(label).click();
    h.run();
}

fn palette(h: &mut Window, query: &str) {
    press(h, Modifiers::COMMAND, Key::P);
    h.event(egui::Event::Text(query.into()));
    h.run();
    press(h, Modifiers::NONE, Key::Enter);
}

fn open_claim(h: &mut Window) {
    palette(h, "C-017");
    expect(h, "Claim tab · C-017@2");
}

fn write_into(h: &mut Window, editor: &str, text: &str) {
    h.get_by_label(editor).focus();
    h.run();
    h.event(egui::Event::Text(text.into()));
    h.run();
}

fn rect(h: &Window, label: &str) -> Rect {
    h.get_by_label(label).rect()
}

fn count(h: &Window, label: &str) -> usize {
    h.query_all_by_label(label).count()
}

fn row(part: &str) -> String {
    format!("{PANE} · {part}")
}

/// Each of these stands under the one before it.
fn under_each_other(h: &Window, labels: &[&str]) {
    for pair in labels.windows(2) {
        let (first, next) = (rect(h, pair[0]), rect(h, pair[1]));
        assert!(
            first.bottom() <= next.top() + 0.5,
            "\"{}\" {first:?} is not above \"{}\" {next:?}",
            pair[0],
            pair[1]
        );
    }
}

/// The parts listed under "On this page", and those that are not.
fn listed(h: &Window, shown: &[&str], absent: &[&str]) {
    for part in shown {
        h.get_by_label(&row(part));
    }
    for part in absent {
        assert!(h.query_by_label(&row(part)).is_none(), "{part} is listed");
    }
}

// The follow-ups page.

const A: &str = "A · Measure S013 again";
const B: &str = "B · Measure the neighbouring points";
const C: &str = "C · Measure the baseline first";
const TITLE: &str = "Is point S013 really over the limit?";
const HEADLINE: &str = "A and B used the same reference baseline.";
const QUESTION: &str = "What should the AI change before it measures again?";
const PROPOSAL: &str = "Proposal for the next measurement";

fn followups() -> Window {
    let mut h = window(2000.);
    click(&mut h, WORK_TAB);
    // The panel of the example says what it is.
    assert!(count(&h, MARK) >= 1);
    click(&mut h, "Compare the experiments");
    h.get_by_label("Tab · Follow-ups");
    click(&mut h, "Hide panel · AI at work");
    h
}

#[test]
fn followups_without_a_note_ask_first_and_show_two_experiments() {
    let h = followups();
    under_each_other(&h, &[TITLE, HEADLINE, "Waits for you", QUESTION, A]);
    let (a, b) = (rect(&h, A), rect(&h, B));
    assert!((a.top() - b.top()).abs() <= 2.0, "{a:?} {b:?}");
    assert!(a.right() <= b.left(), "{a:?} {b:?}");
    assert!(h.query_by_label(C).is_none());
    assert!(h.query_by_label(PROPOSAL).is_none());
    assert_eq!(count(&h, MARK), 1, "the mark of the page");
    listed(
        &h,
        &["Waits for you", "Experiments"],
        &["Your note", "Review deferred"],
    );
}

#[test]
fn followups_with_a_note_put_it_above_three_columns() {
    let mut h = followups();
    click(&mut h, "Write to the AI");
    assert!(count(&h, MARK) >= 2, "the dialog is marked too");
    write_into(&mut h, "Steering note", "Measure the baseline again");
    click(&mut h, "Save note and show proposal");

    under_each_other(&h, &[TITLE, HEADLINE, "Your note", A]);
    let (a, b, c) = (rect(&h, A), rect(&h, B), rect(&h, C));
    assert!((a.top() - b.top()).abs() <= 2.0, "{a:?} {b:?}");
    assert!((a.top() - c.top()).abs() <= 2.0, "{a:?} {c:?}");
    assert!(
        a.right() <= b.left() && b.right() <= c.left(),
        "{a:?} {b:?} {c:?}"
    );
    assert!(rect(&h, "Your note").bottom() <= c.top());
    // The proposal stands in the third column.
    let proposal = rect(&h, PROPOSAL);
    assert!(
        proposal.left() >= b.right() && proposal.top() > c.bottom(),
        "{proposal:?}"
    );
    assert!(h.query_by_label(QUESTION).is_none());
    assert_eq!(count(&h, MARK), 1);
    listed(
        &h,
        &["Your note", "Experiments"],
        &["Waits for you", "Review deferred"],
    );
}

#[test]
fn a_deferred_review_stands_between_the_headline_and_the_note() {
    let mut h = followups();
    click(&mut h, "Write to the AI");
    write_into(&mut h, "Steering note", "Measure the baseline again");
    click(&mut h, "Save note and show proposal");
    click(&mut h, "Show example result for C");
    h.get_by_label("Example result");
    click(&mut h, "Defer review");
    write_into(&mut h, "Reason for deferring the review", "Keep both runs");
    click(&mut h, "Save reason and defer");

    under_each_other(
        &h,
        &[
            TITLE,
            HEADLINE,
            "Review deferred",
            "Keep both runs",
            "Your note",
            A,
        ],
    );
    h.get_by_label(C);
    assert_eq!(count(&h, MARK), 1);
    listed(
        &h,
        &["Review deferred", "Your note", "Experiments"],
        &["Waits for you"],
    );
}

/// The nodes with this label on the page in the middle, from left to right.
fn across(h: &Window, label: &str) -> Vec<Rect> {
    let mut found: Vec<Rect> = h
        .query_all_by_label(label)
        .map(|node| node.rect())
        .filter(|rect| rect.left() > 360.0 && rect.right() < 1125.0)
        .collect();
    found.sort_by(|a, b| a.left().total_cmp(&b.left()));
    found
}

/// One in each of the three columns, all on one line.
fn level(found: &[Rect], what: &str) {
    assert_eq!(found.len(), 3, "{what}: {found:?}");
    for pair in found.windows(2) {
        assert!(
            (pair[0].top() - pair[1].top()).abs() <= 1.0,
            "{what}: {found:?}"
        );
        assert!(pair[0].right() <= pair[1].left(), "{what}: {found:?}");
    }
}

#[test]
fn the_three_follow_ups_read_row_by_row_with_the_pill_on_top() {
    let mut h = followups();
    click(&mut h, "Write to the AI");
    write_into(&mut h, "Steering note", "Measure the baseline again");
    click(&mut h, "Save note and show proposal");

    let names = ["Points", "Baseline", "Limit", "Largest difference"];
    let rows = names.map(|name| {
        let found = across(&h, name);
        level(&found, name);
        found
    });
    let mut pills = across(&h, "Over the limit");
    pills.extend(across(&h, "Planned"));
    level(&pills, "pills");
    for (column, pill) in pills.iter().enumerate() {
        assert!(pill.bottom() <= rows[0][column].top(), "{pills:?}");
    }
    // The same order in every column, one close under the other.
    for pair in rows.windows(2) {
        for (above, below) in pair[0].iter().zip(&pair[1]) {
            assert!((above.left() - below.left()).abs() <= 1.0, "{rows:?}");
            let step = below.top() - above.top();
            assert!(step > 0.0 && step <= 75.0, "{step} {rows:?}");
        }
    }
    // A fact a follow-up does not have says so in its place.
    assert_eq!(across(&h, "Previous").len(), 2);
    assert_eq!(across(&h, "0.2%").len(), 3);
    let unwritten = across(&h, "not written down");
    assert_eq!(unwritten.len(), 2, "{unwritten:?}");
    for one in unwritten {
        assert!(one.left() >= rows[0][2].left() - 1.0, "{one:?}");
    }
}

// The counter on the tab "AI at work".

/// The words painted inside one tab; a reader of the screen does not hear the number.
fn painted_in(h: &Window, tab: &str) -> Vec<String> {
    fn texts(shape: &egui::Shape, inside: Rect, out: &mut Vec<String>) {
        match shape {
            egui::Shape::Text(text) if inside.contains(text.pos) => {
                out.push(text.galley.text().to_owned());
            }
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| texts(shape, inside, out)),
            _ => {}
        }
    }
    let inside = rect(h, tab);
    let mut all = Vec::new();
    for clipped in &h.output().shapes {
        texts(&clipped.shape, inside, &mut all);
    }
    all
}

/// How many more nodes say the mark once the pointer rests on the tab.
fn marks_said_on_hover(h: &mut Window) -> usize {
    h.event(egui::Event::PointerGone);
    h.run();
    let before = count(h, MARK);
    let at = rect(h, WORK_TAB).center();
    h.event(egui::Event::PointerMoved(at));
    for _ in 0..90 {
        h.step();
    }
    count(h, MARK) - before
}

#[test]
fn the_tab_of_the_ai_example_counts_what_waits_and_says_that_it_is_an_example() {
    let mut h = window(HEIGHT);
    assert!(
        painted_in(&h, WORK_TAB).iter().any(|words| words == "1"),
        "{:?}",
        painted_in(&h, WORK_TAB)
    );
    assert_eq!(marks_said_on_hover(&mut h), 1);

    click(&mut h, WORK_TAB);
    click(&mut h, "Compare the experiments");
    click(&mut h, "Write to the AI");
    write_into(&mut h, "Steering note", "Measure the baseline again");
    click(&mut h, "Save note and show proposal");
    click(&mut h, "Panel tab · Needs attention");
    let painted = painted_in(&h, WORK_TAB);
    assert!(
        painted
            .iter()
            .all(|words| !words.chars().any(|letter| letter.is_ascii_digit())),
        "{painted:?}"
    );
    assert_eq!(marks_said_on_hover(&mut h), 0, "nothing is counted");
}

// Help.

#[test]
fn help_has_a_head_and_its_sections_in_order() {
    let mut h = window(TALL);
    open_claim(&mut h);
    press(&mut h, Modifiers::NONE, Key::F1);
    under_each_other(
        &h,
        &[
            "Plain words for the screens of PULSE",
            "What do these words mean?",
            "First steps",
            "Where you were",
            "What each part of the window is for",
            "What the marks and states mean",
            "Keyboard shortcuts",
        ],
    );
    listed(
        &h,
        &[
            "What do these words mean?",
            "First steps",
            "Where you were",
            "Keyboard shortcuts",
        ],
        &[],
    );
}

/// The key that splits the page is written as on a keyboard, not by its name.
fn writes_the_backslash(h: &Window) {
    assert!(has(h, "+\\"), "no key with a backslash");
    assert!(!has(h, "Backslash"));
}

#[test]
fn help_and_the_guide_write_the_backslash_key_as_a_sign() {
    let mut h = window(TALL);
    press(&mut h, Modifiers::NONE, Key::F1);
    expect(&mut h, "Keyboard shortcuts");
    writes_the_backslash(&h);

    palette(&mut h, "How the window is built");
    expect(&mut h, "Show it on the window");
    writes_the_backslash(&h);
}

// How the window is built.

/// Is there one filled box that holds all of `inside` and does not reach `outside`?
fn has_a_card(h: &Window, inside: &[Rect], outside: Rect) -> bool {
    fn card(shape: &egui::Shape, inside: &[Rect], outside: Rect) -> bool {
        match shape {
            egui::Shape::Rect(drawn) => {
                drawn.fill.a() > 0
                    && inside.iter().all(|one| drawn.rect.contains_rect(*one))
                    && !drawn.rect.intersects(outside)
            }
            egui::Shape::Vec(shapes) => shapes.iter().any(|shape| card(shape, inside, outside)),
            _ => false,
        }
    }
    h.output()
        .shapes
        .iter()
        .any(|clipped| card(&clipped.shape, inside, outside))
}

#[test]
fn the_guide_begins_with_a_card_that_says_what_the_page_is_and_offers_the_window() {
    let mut h = window(TALL);
    palette(&mut h, "How the window is built");
    expect(&mut h, "Show it on the window");
    let caption = rect(&h, "For the people who design PULSE");
    // The tab and the path name the page too; the title is the one under the caption.
    let title = h
        .query_all_by_label("How the window is built")
        .map(|node| node.rect())
        .find(|title| {
            (title.left() - caption.left()).abs() <= 1.0
                && title.top() >= caption.bottom() - 0.5
                && title.top() - caption.bottom() <= 12.0
        })
        .expect("the title under its caption");
    let button = rect(&h, "Show it on the window");
    // The sentence goes on after these words.
    let first = h
        .get_by_label_contains("Each one lives inside the one above it.")
        .rect();
    assert!(title.bottom() <= first.top() && button.bottom() <= first.top());
    assert!(has_a_card(&h, &[caption, title, button], first));
}

/// The narrow filled bar at the left edge of the box that holds this pill.
fn has_an_accent_bar(h: &Window, pill: Rect) -> bool {
    fn bar(shape: &egui::Shape, pill: Rect) -> bool {
        match shape {
            egui::Shape::Rect(drawn) => {
                (drawn.rect.width() - 3.0).abs() <= 0.5
                    && drawn.rect.y_range().contains(pill.center().y)
                    && drawn.rect.right() <= pill.left()
                    && pill.left() - drawn.rect.left() <= 30.0
            }
            egui::Shape::Vec(shapes) => shapes.iter().any(|shape| bar(shape, pill)),
            _ => false,
        }
    }
    h.output()
        .shapes
        .iter()
        .any(|clipped| bar(&clipped.shape, pill))
}

#[test]
fn the_guide_draws_a_box_with_a_pill_for_each_context() {
    let mut h = window(TALL);
    palette(&mut h, "How the window is built");
    expect(&mut h, "Show it on the window");
    let contexts = [
        ("App", "The PULSE window itself."),
        ("Lab", "The projects you opened together."),
        ("Project", "One research project."),
        ("Page", "One open tab."),
        ("Selection", "The one thing you picked."),
    ];
    let mut before: Option<Rect> = None;
    for (name, what) in contexts {
        let what = rect(&h, what);
        let pill = h
            .query_all_by_label(name)
            .map(|node| node.rect())
            .find(|pill| {
                (pill.center().y - what.center().y).abs() <= 12.0
                    && pill.right() <= what.left()
                    && what.left() - pill.right() <= 20.0
            })
            .unwrap_or_else(|| panic!("no pill \"{name}\" before its sentence"));
        assert!(has_an_accent_bar(&h, pill), "{name}: {pill:?}");
        if let Some(above) = before {
            assert!(pill.top() > above.bottom(), "{name}");
            assert!(pill.left() > above.left() + 10.0, "{name} is not inside");
        }
        before = Some(pill);
    }
}

#[test]
fn the_guide_has_a_sign_before_each_heading_and_lists_them() {
    let mut h = window(TALL);
    palette(&mut h, "How the window is built");
    expect(&mut h, "Show it on the window");
    // Each heading with the sentence under it.
    for (title, note) in [
        ("Contexts", "Each one lives inside the one above it."),
        ("Places", "The fixed regions of the window."),
        ("Panels", "A panel says where it lives"),
        ("Pages", "The kind of a thing chooses its page."),
        ("Connections", "Each connection says how PULSE knows"),
        ("What you can do with a key", "PULSE runs no AI, so every"),
    ] {
        let note = h.get_by_label_contains(note).rect();
        let heading = h
            .query_all_by_label(title)
            .map(|node| node.rect())
            .filter(|rect| rect.bottom() <= note.top() + 0.5)
            .max_by(|a, b| a.bottom().total_cmp(&b.bottom()))
            .unwrap_or_else(|| panic!("no heading \"{title}\""));
        assert!(
            heading.left() >= note.left() + 16.0,
            "{title}: no room for a sign, {heading:?} {note:?}"
        );
        h.get_by_label(&row(title));
    }
}

// The overlay of parts.

const LEFT_STRIP: &str = "Left panel · Lab. ";
const RIGHT_STRIP: &str = "Right panel · Details. ";
const BOTTOM_STRIP: &str = "Bottom panel · Needs attention. ";
const PAGE_STRIP: &str = "Page · Claim. ";
const NOTE: &str = "Parts of the window";

/// The thing with this label on the page in the middle; Details may offer it too.
fn on_page(h: &Window, label: &str) -> Rect {
    h.query_all_by_label(label)
        .map(|node| node.rect())
        .find(|found| found.left() > 360.0 && found.left() < 1100.0)
        .unwrap_or_else(|| panic!("\"{label}\" is not on the page"))
}

fn strip(h: &Window, name: &str) -> Rect {
    h.get_by_label_contains(name).rect()
}

fn show_parts(h: &mut Window) {
    press(h, Modifiers::ALT, Key::F);
    expect(h, NOTE);
}

#[test]
fn each_strip_lies_beside_its_head_and_pushes_the_content_down() {
    let mut h = window(HEIGHT);
    open_claim(&mut h);
    let left_head = "Hide panel · Lab";
    let right_head = "Hide panel · Details";
    let claim_tab = "Claim tab · C-017@2";
    let bottom_tab = "Panel tab · Needs attention";
    let history = "History of this claim";
    let before = [left_head, right_head, claim_tab, bottom_tab].map(|name| rect(&h, name));
    let content = on_page(&h, history);
    show_parts(&mut h);

    for bar in ["Top bar", "Icon bar", "Status bar"] {
        assert!(!has(&h, bar), "{bar} has a strip");
    }
    // At the sides the strip stands above the head, which moves down and stays whole.
    for (name, head, was) in [
        (LEFT_STRIP, left_head, before[0]),
        (RIGHT_STRIP, right_head, before[1]),
    ] {
        let (strip, head) = (strip(&h, name), rect(&h, head));
        assert!(strip.bottom() <= head.top() + 0.5, "{strip:?} {head:?}");
        assert!(head.top() >= was.top() + strip.height() - 1.0, "{head:?}");
    }
    // The page and the bottom panel keep their tabs above the strip.
    for (name, tab, was) in [
        (PAGE_STRIP, claim_tab, before[2]),
        (BOTTOM_STRIP, bottom_tab, before[3]),
    ] {
        let (strip, tab) = (strip(&h, name), rect(&h, tab));
        assert!(tab.bottom() <= strip.top() + 0.5, "{strip:?} {tab:?}");
        assert!((tab.top() - was.top()).abs() <= 0.5, "{tab:?}");
    }
    // Content starts below its strip.
    let page = strip(&h, PAGE_STRIP);
    assert!(on_page(&h, history).top() >= content.top() + page.height() - 1.0);
    let bottom = strip(&h, BOTTOM_STRIP);
    // The first head of the list: the later ones may lie below the lower edge and are not drawn.
    let first = h
        .query_all_by_label_contains("Missing or broken information")
        .map(|node| node.rect())
        // A head of the list reaches from edge to edge of the panel, a point further than the strip.
        .filter(|found| found.left() >= bottom.left() - 2.0 && found.top() >= before[3].bottom())
        .map(|found| found.top())
        .fold(f32::INFINITY, f32::min);
    assert!(
        first >= bottom.bottom() - 0.5 && first.is_finite(),
        "{first} {bottom:?}"
    );
}

#[test]
fn the_note_of_the_overlay_is_one_line_beside_the_path_and_escape_gives_the_room_back() {
    let mut h = window(HEIGHT);
    open_claim(&mut h);
    let moved = ["Hide panel · Lab", "Hide panel · Details"];
    let before = moved.map(|name| rect(&h, name));
    let history = "History of this claim";
    let content = on_page(&h, history);
    show_parts(&mut h);

    let words = [NOTE, "Escape closes this.", "Close"].map(|name| rect(&h, name));
    let path = h.get_by_label_contains("› version 2").rect();
    let tab = rect(&h, "Claim tab · C-017@2");
    for one in words {
        assert!(
            (one.center().y - words[0].center().y).abs() <= 6.0,
            "{words:?}"
        );
        // Under the tabs, above the strip of the page, and right of the path.
        assert!(one.top() >= tab.bottom(), "{words:?} {tab:?}");
        assert!(one.bottom() <= strip(&h, PAGE_STRIP).top(), "{words:?}");
        // The node of the path is as wide as its row; its words end before the middle of it.
        assert!(one.left() >= path.center().x, "{words:?} {path:?}");
        assert!((one.center().y - path.center().y).abs() <= 6.0, "{words:?}");
    }
    assert!(words[0].right() <= words[1].left() && words[1].right() <= words[2].left());

    press(&mut h, Modifiers::NONE, Key::Escape);
    h.run();
    assert!(h.query_by_label(NOTE).is_none());
    assert!(!has(&h, PAGE_STRIP));
    assert_eq!(moved.map(|name| rect(&h, name)), before);
    assert_eq!(on_page(&h, history), content);
}

// "On this page".

/// Steps one frame at a time until well after `marker` is drawn. The pane is there in every one;
/// from the frame after the page appears it shows what that page holds.
fn switch(h: &mut Window, marker: &str, has_parts: bool) {
    let mut drawn = 0;
    for frame in 0..30 {
        h.step();
        assert_eq!(
            h.query_all_by_label(PANE).count(),
            1,
            "frame {frame} towards \"{marker}\" has no pane"
        );
        if drawn > 0 || has(h, marker) {
            drawn += 1;
        }
        if drawn >= 2 {
            let rows = h.query_all_by_label_contains(&row("")).count();
            assert_eq!(rows > 0, has_parts, "frame {frame} of \"{marker}\"");
            assert_eq!(
                h.query_by_label(NO_PARTS).is_none(),
                has_parts,
                "frame {frame} of \"{marker}\""
            );
        }
        if drawn == 6 {
            h.run();
            return;
        }
    }
    panic!("\"{marker}\" did not appear");
}

#[test]
fn the_pane_on_this_page_stays_while_pages_with_and_without_parts_change() {
    let mut h = window(HEIGHT);
    open_claim(&mut h);
    h.get_by_label(PANE);
    assert!(h.query_by_label(NO_PARTS).is_none());

    // The page of a result names no part.
    h.query_all_by_label("F-057")
        .find(|node| {
            matches!(node.accesskit_node().role(), Role::Button | Role::Link)
                && node.rect().left() > 360.
        })
        .expect("the token of the result on the claim page")
        .focus();
    h.run();
    h.key_press(Key::Enter);
    switch(&mut h, "How to repeat it", false);

    h.key_press(Key::F1);
    switch(&mut h, "What do these words mean?", true);

    // The one of the title bar: the list of keys on Help says "Back" too.
    h.query_all_by_label("Back")
        .find(|node| node.rect().center().y < 36.0)
        .expect("Back in the title bar")
        .click();
    switch(&mut h, "How to repeat it", false);
}
