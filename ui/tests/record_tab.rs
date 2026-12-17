//! Record tabs (docs/SHELL.md S4): the Inspector of one record in a tab of its own, whatever the
//! selection is.
mod support;
use eframe::egui::{self, Key};
use egui_kittest::kittest::Queryable;
use pulse_ui::{DockExt, PulseApp, Tab, TabId};
use support::{clone_bundle, window, window_at, Win};

const C13_TITLE: &str = "S08 Lost City methane: its carbon is radiocarbon-dead";

fn tabs_of(w: &Win, id: &str) -> usize {
    w.h.state()
        .dock
        .iter_all_tabs()
        .filter(|(_, t)| t.record.as_deref() == Some(id))
        .count()
}

#[test]
fn a_record_tab_shows_its_record_while_the_selection_is_another() {
    let mut w = window();
    w.select("Q-0001");
    w.clear_filter();
    assert!(!w.has(C13_TITLE));
    w.h.state_mut().open_record_tab("C-0013");
    w.settle();
    w.h.run();
    assert!(w.has(C13_TITLE), "the record tab shows C-0013's title");
    let m = &w.h.state().model;
    assert_eq!(
        m.ui.selected.as_deref(),
        Some("Q-0001"),
        "selection unchanged"
    );
    assert!(matches!(m.records.get("C-0013"), Some((_, Ok(_)))));
    assert!(m.is_settled());
}

#[test]
fn double_click_on_an_explorer_row_opens_the_tab_and_reopening_focuses_it() {
    let mut w = window();
    // The Explorer's row is the leftmost node with the id (the Queue repeats the id further right).
    let row = |w: &Win| {
        w.h.query_all_by_label("Q-0003")
            .min_by(|a, b| a.rect().left().total_cmp(&b.rect().left()))
            .unwrap()
            .rect()
            .center()
    };
    for _ in 0..2 {
        let pos = row(&w);
        w.h.event(egui::Event::PointerMoved(pos));
        w.h.run();
        // kittest advances the clock a quarter second per frame, so the delay that makes two
        // clicks a double click is widened.
        w.h.ctx
            .options_mut(|o| o.input_options.max_double_click_delay = 1.0);
        for _ in 0..2 {
            for pressed in [true, false] {
                w.h.event(egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                });
            }
            w.h.step();
        }
        w.settle();
        w.h.run();
        assert_eq!(
            tabs_of(&w, "Q-0003"),
            1,
            "one tab, however often it is opened"
        );
    }
    assert_eq!(w.h.state().model.focus, Tab::Inspector);
    assert!(w.h.state().dock.find_record("Q-0003").is_some());
}

#[test]
fn a_record_tab_closes() {
    let mut w = window();
    w.h.state_mut().open_record_tab("C-0013");
    w.settle();
    assert_eq!(tabs_of(&w, "C-0013"), 1);
    w.ctrl(Key::W);
    w.h.run();
    assert_eq!(tabs_of(&w, "C-0013"), 0);
    assert!(
        w.h.state().dock.find_kind(Tab::Inspector).is_some(),
        "the Inspector panel stays"
    );
    w.settle();
    assert!(
        w.h.state().model.records.is_empty(),
        "its answer is dropped"
    );
}

#[test]
fn a_layout_with_a_record_tab_round_trips() {
    let (tmp, repo) = clone_bundle("half-life-3");
    let state = tmp.path().join("state.json");
    let mut app = PulseApp::with_state(Some(&repo), Some(state.clone()));
    app.open_record_tab("C-0013");
    app.save_now();
    let written = std::fs::read_to_string(&state).unwrap();
    assert!(written.contains("\"record\""), "{written}");
    let w = window_at(tmp, repo, state, egui::vec2(1280.0, 800.0));
    assert!(w.h.state().dock.find_record("C-0013").is_some());
    assert!(w
        .h
        .state()
        .dock
        .find_tab(&TabId::record("C-0013"))
        .is_some());
    assert!(matches!(
        w.h.state().model.records.get("C-0013"),
        Some((_, Ok(_)))
    ));
}

/// Shift+Enter on a record suggestion opens its tab; the selection stays.
#[test]
fn shift_enter_on_a_suggestion_opens_a_record_tab() {
    let mut w = window();
    w.select("Q-0001");
    w.clear_filter();
    w.ctrl(Key::K);
    w.h.event(egui::Event::Text("C-0013".to_string()));
    w.settle();
    w.key(Key::ArrowDown);
    w.h.key_press_modifiers(egui::Modifiers::SHIFT, Key::Enter);
    w.settle();
    w.h.run();
    assert_eq!(tabs_of(&w, "C-0013"), 1);
    assert_eq!(
        w.h.state().model.ui.selected.as_deref(),
        Some("Q-0001"),
        "the selection stays"
    );
    assert!(w.has(C13_TITLE));
}
