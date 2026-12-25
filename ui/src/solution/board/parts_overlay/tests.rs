use super::*;
use egui_kittest::{kittest::Queryable, Harness};

const EN: Lang = Lang(false);

fn rect(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(width, height))
}

fn window() -> [(PartId, Rect); 6] {
    [
        (PartId::TopBar, rect(0., 0., 800., 30.)),
        (PartId::Rail, rect(0., 30., 28., 540.)),
        (PartId::Panel(Panel::Lab), rect(36., 30., 200., 400.)),
        (PartId::Page(PageKind::Claim), rect(244., 30., 320., 400.)),
        (PartId::Panel(Panel::Details), rect(572., 30., 228., 400.)),
        (PartId::Status, rect(0., 575., 800., 25.)),
    ]
}

#[test]
fn labels_stay_on_screen_and_cover_no_other_label() {
    let screen = rect(0., 0., 800., 600.);
    let mut taken = Vec::new();
    for (_, part) in window() {
        let at = place(screen, &taken, part.min + vec2(6., 6.), vec2(220., 80.));
        assert!(screen.contains_rect(at), "{at:?}");
        assert!(taken.iter().all(|other| !at.intersects(*other)), "{at:?}");
        taken.push(at);
    }
    assert_eq!(taken[0].min, pos2(6., 6.));
}

#[test]
fn every_part_is_described_in_both_languages() {
    let parts = Panel::all()
        .map(PartId::Panel)
        .chain(PageKind::all().map(PartId::Page))
        .chain([PartId::TopBar, PartId::Rail, PartId::Status]);
    for part in parts {
        for l in [EN, Lang(true)] {
            assert!(!part.name(l).is_empty());
            assert!(!part.about(l).is_empty(), "{part:?}");
        }
        assert!(!part.follows().is_empty(), "{part:?}");
    }
}

#[derive(Default)]
struct State {
    open: bool,
    below: usize,
}

fn harness() -> Harness<'static, State> {
    harness_over(vec2(800., 600.), window().to_vec())
}

fn harness_over(size: Vec2, parts: Vec<(PartId, Rect)>) -> Harness<'static, State> {
    Harness::builder()
        .with_size(size)
        .with_context_setup(theme::apply)
        .build_ui_state(
            move |ui, state: &mut State| {
                let opener = ui.button("Opener");
                if opener.clicked() {
                    opener.request_focus();
                    state.open = true;
                }
                if ui.button("Below").clicked() {
                    state.below += 1;
                }
                if state.open {
                    if show(ui, EN, &parts) {
                        state.open = false;
                    }
                } else {
                    closed(ui.ctx());
                }
            },
            State::default(),
        )
}

#[test]
fn the_overlay_names_the_parts_and_keeps_clicks_to_itself() {
    let mut h = harness();
    h.get_by_label("Opener").click();
    h.run();
    h.get_by_label_contains("Left panel · Lab");
    h.get_by_label_contains("Page · Claim");
    h.get_by_label_contains("Status bar");
    h.get_by_label("Below").click();
    h.run();
    assert_eq!(h.state().below, 0);
    assert!(h.state().open);
}

#[test]
fn escape_and_the_button_close_it_and_return_the_focus() {
    for escape in [true, false] {
        let mut h = harness();
        h.get_by_label("Opener").click();
        h.run();
        if escape {
            h.key_press(Key::Escape);
        } else {
            h.get_by_label("Close").click();
        }
        h.run();
        h.run();
        assert!(!h.state().open);
        assert!(h.get_by_label("Opener").is_focused());
    }
}

/// Regions that touch each other, as in the window, with every side open.
fn full_window(width: f32, height: f32, rail: f32, left: f32, right: f32) -> Vec<(PartId, Rect)> {
    let (top, foot, bottom) = (36., 22., 230.);
    let middle = width - rail - left - right;
    let body = height - top - foot;
    vec![
        (PartId::TopBar, rect(0., 0., width, top)),
        (PartId::Rail, rect(0., top, rail, body)),
        (PartId::Panel(Panel::Lab), rect(rail, top, left, body)),
        (
            PartId::Page(PageKind::Claim),
            rect(rail + left, top, middle, body - bottom),
        ),
        (
            PartId::Panel(Panel::Details),
            rect(width - right, top, right, body),
        ),
        (
            PartId::Panel(Panel::Problems),
            rect(rail + left, height - foot - bottom, middle, bottom),
        ),
        (PartId::Status, rect(0., height - foot, width, foot)),
    ]
}

#[test]
fn strips_and_the_note_cover_no_strip_and_stay_inside_the_window() {
    for (size, parts) in [
        (vec2(1440., 900.), full_window(1440., 900., 64., 300., 320.)),
        (vec2(780., 600.), full_window(780., 600., 56., 200., 220.)),
    ] {
        let screen = Rect::from_min_size(Pos2::ZERO, size);
        let mut h = harness_over(size, parts.clone());
        h.get_by_label("Opener").click();
        h.run();
        let mut shown: Vec<Rect> = Vec::new();
        for (part, _) in &parts {
            let strip = h.get_by_label_contains(&part.name(EN)).rect();
            assert!(screen.contains_rect(strip), "{part:?} {strip:?}");
            assert!(
                shown.iter().all(|other| !strip.intersects(*other)),
                "{part:?} {strip:?}"
            );
            shown.push(strip);
        }
        let note = [
            h.get_by_label("Parts of the window").rect(),
            h.get_by_label("Escape closes this.").rect(),
            h.get_by_label("Close").rect(),
        ];
        for words in note {
            assert!(screen.contains_rect(words), "{words:?}");
            assert!(
                shown.iter().all(|strip| !words.intersects(*strip)),
                "{words:?}"
            );
        }
    }
}

#[test]
fn a_strip_tells_the_full_description_when_it_has_the_focus() {
    let mut h = harness();
    h.get_by_label("Opener").click();
    h.run();
    let about = PartId::Page(PageKind::Claim).about(EN);
    assert_eq!(h.query_all_by_label_contains(about).count(), 1);
    h.get_by_label_contains("Page · Claim").focus();
    h.run();
    h.run();
    assert_eq!(h.query_all_by_label_contains(about).count(), 2);
}
