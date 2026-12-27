//! Every rule both ways: a small broken layout is reported, a correct one is not. Then the rules on
//! the trial claim page and on the whole workbench.
use super::*;
use crate::egui::{vec2, Sense, Ui, UiBuilder, WidgetInfo};
use crate::{solution::testkit, PulseApp};
use egui_kittest::Harness;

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
    let controls = theme::Controls {
        compact: 28.0,
        control: 36.0,
        item: 44.0,
        target: 24.0,
        ..theme::Theme::default().controls
    };
    let judged = |h: &Harness<'_>| {
        let mut found = Vec::new();
        heights(&parts(h), controls, &mut found);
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

/// The theme D49 is written for. It is the theme of the whole process: only for ignored tests.
fn readable() {
    let file = crate::devtool::profiles_dir().join("readable.json");
    theme::set(theme::Theme::from_json(&std::fs::read_to_string(file).unwrap()).unwrap());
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
            trial::claim(&mut room, Style::default());
        });
    h.run();
    (h, Rect::from_min_size(pos2(0.0, 0.0), size))
}

#[test]
#[ignore = "sets the theme of the whole process, and the old claim page breaks rules of D49: \
            E:/Build/PULSE/readable-theme/uklad/kontrola/violations.md"]
fn the_trial_claim_page_keeps_the_rules_in_the_readable_theme() {
    readable();
    let mut all = Vec::new();
    // The room of a page in the mockup's windows of 1440 and 1920, and the narrow column.
    for width in [1076.0, 1556.0, 712.0] {
        let (mut h, page) = claim_page(width);
        let mut found = check(&h, page);
        found.extend(keyboard(&mut h));
        println!("\n## width {width}: {}", found.len());
        for violation in &found {
            println!("- {violation}");
        }
        all.extend(found);
    }
    assert!(all.is_empty(), "{} violations", all.len());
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
        .build_ui_state(|ui, app: &mut PulseApp| app.draw(ui), app);
    testkit::settle(&mut h);
    h
}

#[test]
#[ignore = "a list, not a gate: the workbench is not yet built from the parts of D49"]
fn list_what_the_whole_workbench_breaks() {
    readable();
    let mut h = workbench();
    let window = h.ctx.content_rect();
    let mut found = check(&h, window);
    found.extend(keyboard(&mut h));
    for violation in &found {
        println!("- {violation}");
    }
    println!("total {}", found.len());
}
