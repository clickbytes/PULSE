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
    Harness::builder()
        .with_size(vec2(800., 600.))
        .with_context_setup(theme::apply)
        .build_ui_state(
            |ui, state: &mut State| {
                let opener = ui.button("Opener");
                if opener.clicked() {
                    opener.request_focus();
                    state.open = true;
                }
                if ui.button("Below").clicked() {
                    state.below += 1;
                }
                if state.open {
                    if show(ui, EN, &window()) {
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
