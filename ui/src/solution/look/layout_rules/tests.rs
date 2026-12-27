//! Every rule both ways: a small broken layout is reported, a correct one is not. Then the rules on
//! the trial claim page and on the whole workbench.
use super::super::document::{page::claim, Style};
use super::*;
use crate::egui::{vec2, Sense, Ui, UiBuilder, WidgetInfo};
use crate::{solution::testkit, PulseApp};
use egui_kittest::Harness;
use std::collections::BTreeMap;

fn drawn(add: impl FnMut(&mut Ui) + 'static) -> Harness<'static> {
    let mut h = Harness::builder()
        .with_size(vec2(600.0, 500.0))
        .with_context_setup(theme::apply)
        .with_accessibility_check(false)
        .build_ui(add);
    h.run();
    h
}

fn rules(h: &Harness<'_>) -> Vec<Rule> {
    let mut rules: Vec<Rule> = check(h, h.ctx.content_rect())
        .iter()
        .map(|violation| violation.rule)
        .collect();
    rules.dedup();
    rules
}

fn at(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}

/// A part of `kind` named `name` that stands at `rect`.
fn put(ui: &mut Ui, rect: Rect, kind: Role, name: &str) {
    let sense = match kind {
        Role::Label => Sense::hover(),
        _ => Sense::click(),
    };
    let id = ui
        .scope_id()
        .with((name, rect.min.x as i32, rect.min.y as i32));
    ui.interact(rect, id, sense)
        .widget_info(|| WidgetInfo::labeled(kind, true, name));
}

fn button_at(ui: &mut Ui, x: f32, y: f32, w: f32, h: f32, name: &str) {
    put(ui, at(x, y, w, h), Role::Button, name);
}

fn control() -> f32 {
    theme::with(|theme| theme.controls.control)
}

fn least() -> f32 {
    theme::with(|theme| theme.controls.target)
}

#[test]
fn a_small_target_is_reported_and_a_link_in_a_sentence_is_not() {
    let small = drawn(|ui| {
        let side = least() - 2.0;
        put(ui, at(20.0, 20.0, side, side), Role::CheckBox, "Tick");
    });
    assert_eq!(rules(&small), [Rule::Target]);
    let enough = drawn(|ui| {
        let side = least();
        put(ui, at(20.0, 20.0, side, side), Role::CheckBox, "Tick");
    });
    assert_eq!(rules(&enough), []);
    let sentence = drawn(|ui| {
        let text = at(20.0, 20.0, 300.0, 18.0);
        put(ui, text, Role::Label, "Result F-057 came later.");
        put(ui, at(70.0, 20.0, 40.0, 18.0), Role::Link, "F-057");
    });
    assert_eq!(rules(&sentence), []);
    let alone = drawn(|ui| put(ui, at(70.0, 20.0, 40.0, 18.0), Role::Link, "F-057"));
    assert_eq!(rules(&alone), [Rule::Target]);
}

#[test]
fn a_button_of_another_height_is_reported() {
    let wrong = drawn(|ui| button_at(ui, 20.0, 20.0, 80.0, control() - 4.0, "Judge"));
    assert_eq!(rules(&wrong), [Rule::Height]);
    let right = drawn(|ui| {
        let compact = theme::with(|theme| theme.controls.compact);
        button_at(ui, 20.0, 20.0, 80.0, control(), "Judge");
        button_at(ui, 120.0, 20.0, 80.0, compact, "More");
    });
    assert_eq!(rules(&right), []);
}

#[test]
fn a_tall_button_passes_only_as_a_row_where_the_theme_has_rows() {
    let controls = theme::readable().controls;
    let judged = |h: &Harness<'_>| {
        let mut found = Vec::new();
        heights(&parts(h), controls, h.ctx.content_rect(), &mut found);
        found.len()
    };
    let rows = drawn(|ui| {
        button_at(ui, 20.0, 20.0, 200.0, 60.0, "First row");
        button_at(ui, 20.0, 80.0, 200.0, 60.0, "Second row");
    });
    assert_eq!(judged(&rows), 0);
    let alone = drawn(|ui| button_at(ui, 20.0, 20.0, 200.0, 60.0, "Big"));
    assert_eq!(judged(&alone), 1);
}

#[test]
fn an_item_of_the_status_line_needs_only_the_least_target() {
    let at_the_foot = |high: f32| {
        drawn(move |ui| {
            let foot = ui.ctx().content_rect().bottom();
            button_at(ui, 20.0, foot - high, 120.0, high, "1 needs your decision");
        })
    };
    assert_eq!(rules(&at_the_foot(least())), []);
    assert_eq!(rules(&at_the_foot(least() - 2.0)), [Rule::Target]);
    let above = drawn(|ui| button_at(ui, 20.0, 200.0, 120.0, least(), "Elsewhere"));
    assert_eq!(rules(&above), [Rule::Height]);
}

#[test]
fn the_arrow_that_folds_a_row_may_stand_in_it() {
    let row = |salt: &'static str| {
        drawn(move |ui| {
            let id = ui.scope_id().with("row");
            let whole = at(20.0, 20.0, 200.0, control());
            ui.interact(whole, id, Sense::click())
                .widget_info(|| WidgetInfo::labeled(Role::Button, true, "Claims"));
            let arrow = at(30.0, 20.0, least(), control());
            ui.interact(arrow, id.with(salt), Sense::click())
                .widget_info(|| WidgetInfo::labeled(Role::Button, true, "Collapse Claims"));
        })
    };
    assert_eq!(rules(&row("fold")), []);
    assert_eq!(rules(&row("another tool")), [Rule::Overlap]);
}

#[test]
fn a_second_filled_button_is_reported() {
    let filled = |ui: &mut Ui, x: f32, name: &str, accent: bool| {
        let rect = at(x, 20.0, 80.0, control());
        let fill = match accent {
            true => theme::ACCENT(),
            false => theme::PANEL(),
        };
        ui.painter().rect_filled(rect, 4.0, fill);
        put(ui, rect, Role::Button, name);
    };
    let two = drawn(move |ui| {
        filled(ui, 20.0, "Judge", true);
        filled(ui, 120.0, "Add", true);
    });
    assert_eq!(rules(&two), [Rule::Primary]);
    let one = drawn(move |ui| {
        filled(ui, 20.0, "Judge", true);
        filled(ui, 120.0, "Add", false);
    });
    assert_eq!(rules(&one), []);
}

/// How wide the column of `page_of` is: the theme's, or what the 600 wide page leaves of it.
fn room() -> f32 {
    let (column, margin) = theme::with(|theme| (theme.page.column, theme.page.margin));
    (column * scale()).min(600.0 - margin * scale() - 40.0)
}

/// A document of two headings and a part at `indent` from its column.
fn page_of(indent: f32, width: f32) -> Harness<'static> {
    drawn(move |ui| {
        let column = at(40.0, 20.0, 400.0, 400.0);
        ui.scope_builder(UiBuilder::new().max_rect(column), |ui| {
            put(ui, at(40.0, 20.0, 200.0, 24.0), Role::Label, "Title");
            let head = at(40.0, 60.0, 200.0, 24.0);
            put(ui, head, Role::Label, "Section");
            for name in ["Title", "Section"] {
                let y = if name == "Title" { 20 } else { 60 };
                let id = ui.scope_id().with((name, 40, y));
                ui.ctx()
                    .accesskit_node_builder(id, |node| node.set_role(Role::Heading));
            }
            let part = at(40.0 + indent, 100.0, width, 20.0);
            put(ui, part, Role::Label, "Words of the page");
        });
    })
}

#[test]
fn a_part_off_the_left_edge_is_reported() {
    assert_eq!(rules(&page_of(12.0, 200.0)), [Rule::Edge]);
    assert_eq!(rules(&page_of(0.0, 200.0)), []);
    // In the middle of the column, as a formula stands.
    assert_eq!(rules(&page_of((room() - 200.0) / 2.0, 200.0)), []);
}

#[test]
fn a_row_that_starts_with_a_painted_sign_is_on_the_edge() {
    let signed = drawn(|ui| {
        put(ui, at(40.0, 20.0, 200.0, 24.0), Role::Label, "Title");
        put(ui, at(40.0, 60.0, 200.0, 24.0), Role::Label, "Section");
        for (name, y) in [("Title", 20), ("Section", 60)] {
            let id = ui.scope_id().with((name, 40, y));
            ui.ctx()
                .accesskit_node_builder(id, |node| node.set_role(Role::Heading));
        }
        let sign = at(40.0, 104.0, 12.0, 12.0);
        ui.painter().rect_filled(sign, 0.0, theme::TEXT());
        put(ui, at(64.0, 100.0, 200.0, 20.0), Role::Label, "Challenged");
    });
    assert_eq!(rules(&signed), []);
    assert_eq!(rules(&page_of(24.0, 200.0)), [Rule::Edge]);
}

#[test]
fn a_part_that_leaves_the_column_or_the_page_is_reported() {
    assert_eq!(rules(&page_of(0.0, room() + 8.0)), [Rule::Outside]);
    assert_eq!(rules(&page_of(0.0, room())), []);
    let off = drawn(|ui| put(ui, at(560.0, 20.0, 80.0, 20.0), Role::Label, "Far"));
    assert_eq!(rules(&off), [Rule::Outside]);
}

/// A wide page: a title, a heading beside the text and `words` at `x` under it.
fn wide_page(x: f32, width: f32) -> Harness<'static> {
    let mut h = Harness::builder()
        .with_size(vec2(1500.0, 300.0))
        .with_context_setup(theme::apply)
        .with_accessibility_check(false)
        .build_ui(move |ui| {
            for (name, place) in [("Title", at(40.0, 20.0, 200.0, 24.0)), ("End", beside())] {
                put(ui, place, Role::Label, name);
                let id = ui
                    .scope_id()
                    .with((name, place.min.x as i32, place.min.y as i32));
                ui.ctx()
                    .accesskit_node_builder(id, |node| node.set_role(Role::Heading));
            }
            put(ui, at(x, 100.0, width, 20.0), Role::Label, "Words");
        });
    h.run();
    h
}

/// Where the heading of the end part stands on a page whose title is at 40.
fn beside() -> Rect {
    let of = theme::with(|theme| theme.page);
    let left = 40.0 + (of.column + of.beside_gap + theme::space::XL()) * scale() + 1.0;
    at(left, 60.0, 100.0, 24.0)
}

#[test]
fn the_end_part_beside_the_text_has_an_edge_and_a_width_of_its_own() {
    let left = beside().left();
    assert_eq!(rules(&wide_page(left, 100.0)), []);
    assert_eq!(rules(&wide_page(left + 12.0, 100.0)), [Rule::Edge]);
    let of = theme::with(|theme| theme.page);
    let room = (of.beside - theme::space::XL()) * scale() - 1.0;
    assert_eq!(rules(&wide_page(left, room + 8.0)), [Rule::Outside]);
}

#[test]
fn parts_that_cover_each_other_are_reported() {
    let covered = drawn(|ui| {
        button_at(ui, 20.0, 20.0, 80.0, control(), "Judge");
        button_at(ui, 60.0, 20.0, 80.0, control(), "More");
    });
    assert_eq!(rules(&covered), [Rule::Overlap]);
    let apart = drawn(|ui| {
        button_at(ui, 20.0, 20.0, 80.0, control(), "Judge");
        button_at(ui, 100.0, 20.0, 80.0, control(), "More");
    });
    assert_eq!(rules(&apart), []);
    // A row that takes the click over its own words is one thing.
    let row = drawn(|ui| {
        button_at(ui, 20.0, 20.0, 200.0, control(), "Row");
        put(ui, at(30.0, 24.0, 60.0, 18.0), Role::Label, "Words");
    });
    assert_eq!(rules(&row), []);
}

/// A button below the clip of its place, where `top` of the room outside it has a button too.
fn under_a_clip(top: f32) -> Harness<'static> {
    drawn(move |ui| {
        let shown = at(20.0, 20.0, 200.0, 100.0);
        let mut place = ui.new_child(UiBuilder::new().max_rect(shown));
        place.set_clip_rect(shown);
        button_at(&mut place, 20.0, top, 80.0, control(), "Scrolled");
        button_at(ui, 20.0, 130.0, 80.0, control(), "Below");
    })
}

#[test]
fn what_a_clip_cuts_off_covers_nothing() {
    assert_eq!(rules(&under_a_clip(130.0)), []);
    // Ten points of it are still shown, over the button that reaches into the place.
    let part = drawn(|ui| {
        let shown = at(20.0, 20.0, 200.0, 100.0);
        let mut place = ui.new_child(UiBuilder::new().max_rect(shown));
        place.set_clip_rect(shown);
        button_at(&mut place, 20.0, 110.0, 80.0, control(), "Scrolled");
        button_at(ui, 20.0, 100.0, 80.0, control(), "Above");
    });
    assert_eq!(rules(&part), [Rule::Overlap]);
}

#[test]
fn a_click_without_a_name_is_reported() {
    let nameless = drawn(|ui| button_at(ui, 20.0, 20.0, 80.0, control(), ""));
    assert_eq!(rules(&nameless), [Rule::Name]);
    let named = drawn(|ui| button_at(ui, 20.0, 20.0, 80.0, control(), "Judge"));
    assert_eq!(rules(&named), []);
}

#[test]
fn a_keyboard_that_goes_back_is_reported() {
    let order = |places: [(f32, f32); 2]| {
        let mut h = drawn(move |ui| {
            for (name, (x, y)) in ["One", "Two"].into_iter().zip(places) {
                button_at(ui, x, y, 80.0, control(), name);
            }
        });
        let found = keyboard(&mut h);
        found.iter().map(|v| v.rule).collect::<Vec<_>>()
    };
    assert_eq!(order([(20.0, 100.0), (20.0, 20.0)]), [Rule::Order]);
    assert_eq!(order([(200.0, 20.0), (20.0, 20.0)]), [Rule::Order]);
    assert_eq!(order([(20.0, 20.0), (20.0, 100.0)]), []);
    assert_eq!(order([(20.0, 20.0), (200.0, 20.0)]), []);
}

/// The trial claim page in a room of `width`, high enough that nothing is cut off.
fn claim_page(width: f32) -> (Harness<'static>, Rect) {
    let size = vec2(width, 2600.0);
    let mut h = Harness::builder()
        .with_size(size)
        .with_context_setup(theme::apply)
        .build_ui(|ui| {
            // The harness alone puts 8 px around a ui; the page has the whole room.
            let screen = ui.ctx().content_rect();
            ui.painter().rect_filled(screen, 0.0, theme::PANEL());
            let mut room = ui.new_child(UiBuilder::new().max_rect(screen));
            claim(&mut room, Style::default());
        });
    h.run();
    (h, Rect::from_min_size(pos2(0.0, 0.0), size))
}

type Limits = [(&'static str, Rule, usize)];

/// The places and rules that are broken more often than `limits` says, each with its violations.
/// A place and rule that `limits` does not name may not be broken at all.
fn more_than(limits: &Limits, found: &[(&'static str, Violation)]) -> Vec<String> {
    let mut count: BTreeMap<(&str, Rule), Vec<String>> = BTreeMap::new();
    for (at, violation) in found {
        let said = count.entry((*at, violation.rule)).or_default();
        said.push(format!("  {violation}"));
    }
    let mut more = Vec::new();
    for ((at, rule), said) in count {
        let limit = limits
            .iter()
            .find(|(place, of, _)| *place == at && *of == rule)
            .map_or(0, |limit| limit.2);
        println!("(\"{at}\", Rule::{rule:?}, {}),", said.len());
        if said.len() > limit {
            more.push(format!("{at}: {rule:?} {}, at most {limit}", said.len()));
            more.extend(said);
        }
    }
    more
}

/// What the trial claim page still breaks: the four codes in the list of references are links of
/// 20 points that stand in no sentence (`document/lists.rs`).
const CLAIM_LIMITS: &Limits = &[("page", Rule::Target, 4)];

#[test]
fn the_trial_claim_page_breaks_no_more_than_it_did_in_the_readable_theme() {
    theme::with_local(theme::readable(), || {
        // The room of a page in the mockup's windows of 1440 and 1920, and the narrow column.
        for width in [1076.0, 1556.0, 712.0] {
            let (mut h, page) = claim_page(width);
            let mut found = check(&h, page);
            found.extend(keyboard(&mut h));
            let found: Vec<_> = found.into_iter().map(|v| ("page", v)).collect();
            let more = more_than(CLAIM_LIMITS, &found);
            assert!(more.is_empty(), "width {width}\n{}", more.join("\n"));
        }
    });
}

/// The window as the program draws it: the harness alone puts 8 px around a ui.
fn whole(ui: &mut Ui, app: &mut PulseApp) {
    let rect = ui.ctx().content_rect();
    let mut window = ui.new_child(UiBuilder::new().max_rect(rect));
    window.set_clip_rect(rect);
    app.draw(&mut window);
}

/// The workbench of the tests at 1440x900, as `board/workbench/tests.rs` opens it.
fn workbench() -> Harness<'static, PulseApp> {
    let mut app = PulseApp::new(None);
    let studio = &mut app.model.solution;
    studio.active = true;
    studio.install(Box::new(testkit::workspace()), false);
    let mut h = Harness::builder()
        .with_size(vec2(1440.0, 900.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(20)
        .with_accessibility_check(false)
        .build_ui_state(whole, app);
    testkit::settle(&mut h);
    h
}

/// Where in the window a part stands, told from its corner: the icons at the left, the two sides
/// and the bottom panel around the pages. A part scrolled out of sight stands in the column it
/// scrolls in, not in the panel its corner happens to lie under.
fn place(violation: &Violation) -> &'static str {
    let (x, y) = (violation.rect.left(), violation.rect.top());
    let y = if violation.shown { y } else { 100.0 };
    match () {
        () if y >= 900.0 - 32.0 => "status",
        () if y < 44.0 => "top",
        () if x < 64.0 => "rail",
        () if x < 364.0 => "left",
        () if x >= 1120.0 => "right",
        () if y >= 640.0 => "bottom",
        () => "pages",
    }
}

/// How many parts of each place break each rule today. Lower a number when a part is fixed; never
/// raise one to let a change through.
const LIMITS: &Limits = &[
    ("bottom", Rule::Height, 5),
    ("left", Rule::Height, 1),
    ("left", Rule::Overlap, 1),
    ("top", Rule::Height, 1),
];

#[test]
fn the_whole_workbench_breaks_no_more_than_it_did() {
    theme::with_local(theme::readable(), || {
        let mut h = workbench();
        let window = h.ctx.content_rect();
        let mut found = check(&h, window);
        found.extend(keyboard(&mut h));
        let found: Vec<_> = found.into_iter().map(|v| (place(&v), v)).collect();
        for (at, violation) in &found {
            println!("- {at} | {violation}");
        }
        let more = more_than(LIMITS, &found);
        assert!(more.is_empty(), "{}", more.join("\n"));
    });
}

/// The workbench as a picture, to judge what the rules say of it.
#[cfg(feature = "snapshots")]
#[test]
#[ignore = "writes a picture for a person to look at"]
fn picture_of_the_workbench() {
    let Ok(folder) = std::env::var("PULSE_PICTURES") else {
        return;
    };
    theme::with_local(theme::readable(), || {
        let mut h = workbench();
        h.render()
            .unwrap()
            .save(format!("{folder}/workbench-1440.png"))
            .unwrap();
    });
}
