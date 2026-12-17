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

/// Both ways to open a record in a tab (a double click on its Explorer row, Shift+Enter in the
/// Ctrl+K list) are one `PanelAction::OpenRecord`: one tab however it was asked for, focused.
#[test]
fn the_explorer_and_ctrl_k_open_the_same_record_by_one_route() {
    let mut w = window();
    w.ctrl(Key::K);
    w.h.event(egui::Event::Text("Q-0003".to_string()));
    w.settle();
    w.key(Key::ArrowDown);
    w.h.key_press_modifiers(egui::Modifiers::SHIFT, Key::Enter);
    w.settle();
    w.h.run();
    assert_eq!(tabs_of(&w, "Q-0003"), 1, "Ctrl+K opens the tab");
    assert_eq!(w.h.state().model.focus, Tab::Inspector);
    // Leave the tab, then ask for the same record from the Explorer.
    w.h.state_mut().focus_tab(Tab::Queue);
    w.h.run();
    assert_eq!(w.h.state().model.focus, Tab::Queue);
    let pos =
        w.h.query_all_by_label("Q-0003")
            .min_by(|a, b| a.rect().left().total_cmp(&b.rect().left()))
            .unwrap()
            .rect()
            .center();
    w.h.event(egui::Event::PointerMoved(pos));
    w.h.run();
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
    assert_eq!(tabs_of(&w, "Q-0003"), 1, "still one tab");
    assert_eq!(
        w.h.state().model.focus,
        Tab::Inspector,
        "the Explorer's request focuses the tab Ctrl+K opened"
    );
}

/// Another repository: the record tab stays in the layout but the old answer and request go, and
/// the window settles (it used to wait for ever on a request of the old worker).
#[test]
fn opening_another_repository_drops_the_record_answers() {
    // Declared before the window, so that it is dropped after it (the window's worker reads it).
    let (_tmp2, repo2) = clone_bundle("half-life-3");
    let mut w = window();
    w.h.state_mut().open_record_tab("C-0013");
    w.settle();
    assert!(matches!(
        w.h.state().model.records.get("C-0013"),
        Some((_, Ok(_)))
    ));
    w.h.state_mut()
        .model
        .open_repo(&repo2.display().to_string());
    {
        let m = &w.h.state().model;
        assert!(m.records.is_empty());
        assert!(m.pending_record.is_none());
    }
    w.settle();
    let m = &w.h.state().model;
    assert!(m.is_settled());
    assert!(
        w.h.state().dock.find_record("C-0013").is_some(),
        "the tab stays"
    );
    assert!(
        matches!(m.records.get("C-0013"), Some((_, Ok(_)))),
        "loaded again"
    );
}

/// A revision change and F5 leave no answer of the previous revision in a record tab.
#[test]
fn a_record_tab_follows_the_revision_and_f5() {
    let mut w = window();
    w.h.state_mut().open_record_tab("C-0012");
    w.settle();
    w.ctrl(Key::R);
    w.type_enter("9444f6d^");
    w.settle();
    w.h.run();
    {
        let m = &w.h.state().model;
        let (rev, ans) = m.records.get("C-0012").expect("answer");
        assert_eq!(*rev, m.ui.revision, "the answer is for the revision shown");
        assert!(ans.is_ok());
        assert!(m.pending_record.is_none());
    }
    w.key(Key::F5);
    w.settle();
    let m = &w.h.state().model;
    assert!(m.is_settled());
    assert_eq!(
        m.records.get("C-0012").map(|(r, _)| r),
        Some(&m.ui.revision)
    );
}

/// The narrow dock: a tab opened there is loaded, closing it closes it in the wide dock too, and
/// widening the window does not bring it back.
#[test]
fn a_record_tab_in_the_narrow_dock_opens_and_closes_in_both() {
    let mut w = support::window_sized(egui::vec2(800.0, 700.0));
    w.h.state_mut().open_record_tab("C-0013");
    w.settle();
    assert!(w.h.state().dock_narrow.find_record("C-0013").is_some());
    assert!(matches!(
        w.h.state().model.records.get("C-0013"),
        Some((_, Ok(_)))
    ));
    w.ctrl(Key::W);
    w.h.run();
    assert!(w.h.state().dock_narrow.find_record("C-0013").is_none());
    assert!(w.h.state().dock.find_record("C-0013").is_none());
    w.h.set_size(egui::vec2(1280.0, 800.0));
    w.settle();
    w.h.run();
    assert_eq!(tabs_of(&w, "C-0013"), 0, "not back after widening");
    assert!(w.h.state().model.records.is_empty());
}

/// An id that is no record: the tab says so, and nothing loops.
#[test]
fn a_record_tab_for_an_unknown_id_says_it_is_absent() {
    let mut w = window();
    w.h.state_mut().open_record_tab("Z-9999");
    w.settle();
    w.h.run();
    let m = &w.h.state().model;
    assert!(m.is_settled());
    assert!(matches!(m.records.get("Z-9999"), Some((_, Ok(_)))));
    assert!(w
        .h
        .query_all_by_label_contains("Z-9999 is absent")
        .next()
        .is_some());
}
