use super::*;
use crate::theme;
use eframe::egui::{vec2, Modifiers};
use egui_kittest::{kittest::Queryable, Harness};

/// Eight tabs in a strip that has room for about two; the one in front is chosen by the state.
fn strip(front: usize) -> Harness<'static, usize> {
    let mut h = Harness::builder()
        .with_size(vec2(320., 80.))
        .with_context_setup(theme::apply)
        .build_ui_state(
            |ui, front: &mut usize| {
                editor_group::top(
                    ui,
                    "editor",
                    |ui| {
                        for index in 0..8 {
                            let name = format!("Page number {index}");
                            let id = egui::Id::unique(("editor-tab", index));
                            let on = index == *front;
                            let look = kind_look(PageKind::Claim);
                            tab(ui, Lang(false), id, look, &name, &name, on);
                        }
                    },
                    |_| {},
                );
            },
            front,
        );
    h.run();
    h
}

fn in_view(h: &Harness<'static, usize>, name: &str) -> bool {
    let rect = h.get_by_label(name).rect();
    rect.left() >= -0.5 && rect.right() <= 320.5
}

#[test]
fn the_tab_in_front_is_brought_into_view_and_the_wheel_moves_the_strip() {
    let mut h = strip(7);
    assert!(in_view(&h, "Page number 7"));
    assert!(!in_view(&h, "Page number 0"));

    *h.state_mut() = 0;
    h.run();
    assert!(in_view(&h, "Page number 0"));

    let before = h.get_by_label("Page number 1").rect().left();
    h.hover_at(h.get_by_label("Page number 0").rect().center());
    h.run();
    h.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: vec2(0., -120.),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: Modifiers::NONE,
    });
    h.run();
    assert!(h.get_by_label("Page number 1").rect().left() < before - 50.);
}
