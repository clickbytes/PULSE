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

fn graph_center(w: &Win) -> String {
    let (_, answer) = w.h.state().model.graph.as_ref().expect("graph answer");
    answer.as_ref().expect("successful graph").center.clone()
}

fn show_relations_label(id: &str) -> String {
    format!("Show relations · {id}")
}

fn click_graph_node(w: &mut Win, id: &str) {
    let hops = w.h.get_by_label("2 hops").rect();
    let fit = w.h.get_by_label("Fit").rect();
    let history_tab =
        w.h.query_all_by_label("History")
            .next()
            .expect("History dock tab")
            .rect();
    let viewport = egui::Rect::from_min_max(
        egui::pos2(hops.left() - 12.0, hops.bottom()),
        egui::pos2(fit.right() + 12.0, history_tab.top()),
    );
    let node =
        w.h.query_all_by_label(id)
            .find(|node| viewport.contains(node.rect().center()))
            .expect("graph node inside the Relations canvas")
            .rect();
    let pos = node.center();
    w.h.event(egui::Event::PointerMoved(pos));
    w.h.run();
    for pressed in [true, false] {
        w.h.event(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        });
        w.h.step();
    }
    w.settle();
    w.h.run();
}

fn tab_is_beside(dock: &egui_dock::DockState<TabId>, left: TabId, right: TabId) -> bool {
    match (dock.find_tab(&left), dock.find_tab(&right)) {
        (Some(a), Some(b)) => a.node_path() == b.node_path(),
        _ => false,
    }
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
fn j_and_k_in_a_record_tab_do_not_move_the_queue_selection() {
    let mut w = window();
    w.select("Q-0001");
    w.h.state_mut().open_record_tab("C-0013");
    w.settle();
    assert_eq!(w.h.state().model.focus, Tab::Inspector);

    w.key(Key::J);
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("Q-0001"));
    w.key(Key::K);
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("Q-0001"));
    assert!(w.has(C13_TITLE));
}

#[test]
fn enter_from_a_record_document_shows_relations_for_that_document() {
    let mut w = window();
    w.h.state_mut().open_record_tab("C-0013");
    w.settle();
    w.key(Key::Enter);
    w.settle();
    assert_eq!(graph_center(&w), "C-0013");
    assert_eq!(w.h.state().model.focus, Tab::Relations);
}

#[test]
fn escape_from_document_relations_returns_to_the_origin_document() {
    let mut w = window();
    w.h.state_mut().open_record_tab("C-0013");
    w.settle();
    w.h.get_by_label(&show_relations_label("C-0013")).click();
    w.settle();
    assert_eq!(w.h.state().model.graph_return.as_deref(), Some("C-0013"));

    w.key(Key::Escape);
    assert_eq!(w.h.state().model.focus, Tab::Inspector);
    assert!(w.has("C-0013"), "origin document tab is visible again");
    assert!(w.has(C13_TITLE));
}

#[test]
fn shift_enter_from_queue_or_preview_opens_the_selected_record_in_the_center() {
    for focus in [Tab::Queue, Tab::Inspector] {
        let mut w = window();
        w.select("Q-0001");
        w.h.state_mut().focus_tab(focus);
        w.h.run();
        w.h.key_press_modifiers(egui::Modifiers::SHIFT, Key::Enter);
        w.settle();
        assert_eq!(tabs_of(&w, "Q-0001"), 1, "Shift+Enter from {focus:?}");
        assert!(tab_is_beside(
            &w.h.state().dock,
            TabId::from(Tab::Queue),
            TabId::record("Q-0001")
        ));
    }
}

#[test]
fn show_relations_from_record_tab_uses_tab_record_and_preserves_selection() {
    let mut w = window();
    w.select("Q-0001");
    w.clear_filter();
    w.h.state_mut().open_record_tab("C-0013");
    w.settle();
    w.h.run();
    assert!(tab_is_beside(
        &w.h.state().dock,
        TabId::from(Tab::Queue),
        TabId::record("C-0013")
    ));
    assert!(tab_is_beside(
        &w.h.state().dock_narrow,
        TabId::from(Tab::Queue),
        TabId::record("C-0013")
    ));

    assert!(
        w.h.query_by_label(&show_relations_label("C-0013"))
            .is_some(),
        "the active record tab exposes its relations action"
    );
    w.h.get_by_label(&show_relations_label("C-0013")).click();
    w.settle();

    let m = &w.h.state().model;
    assert_eq!(
        m.ui.selected.as_deref(),
        Some("Q-0001"),
        "selection stays on queue record"
    );
    let ((_, selected_id), selected_answer) = m.inspector.as_ref().expect("queue Inspector answer");
    assert_eq!(
        selected_id, "Q-0001",
        "Inspector remains backed by the queue selection"
    );
    assert!(
        selected_answer.is_ok(),
        "Evidence remains available for the queue selection"
    );
    assert_eq!(graph_center(&w), "C-0013", "graph is for the record tab");
    assert_eq!(m.focus, Tab::Relations);
    assert!(w.has("S-0007"), "the tab's graph contains its source");
    w.h.get_by_label("1 hop").click();
    w.settle();
    assert_eq!(
        graph_center(&w),
        "C-0013",
        "changing graph depth keeps the record tab as centre"
    );
    w.h.get_by_label("2 hops").click();
    w.settle();
    w.h.run();
    let graph_source =
        w.h.query_all_by_label("S-0007")
            .next()
            .expect("C-0013 source in the graph")
            .rect()
            .center();
    w.h.event(egui::Event::PointerMoved(graph_source));
    w.h.run();
    for pressed in [true, false] {
        w.h.event(egui::Event::PointerButton {
            pos: graph_source,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        });
        w.h.step();
    }
    w.settle();
    w.h.run();
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("S-0007"));
    assert_eq!(
        graph_center(&w),
        "S-0007",
        "clicking the source moves graph centre"
    );
    w.h.get_by_label("Back to document").click();
    w.settle();
    w.h.run();
    assert_eq!(w.h.state().model.focus, Tab::Inspector);
    assert!(w.has(C13_TITLE), "return restores the record document");
}

#[test]
fn show_relations_from_record_tab_works_without_a_queue_selection() {
    let mut w = window();
    assert!(w.h.state().model.ui.selected.is_none());
    w.h.state_mut().open_record_tab("C-0013");
    w.settle();
    w.h.run();

    assert!(
        w.h.query_by_label(&show_relations_label("C-0013"))
            .is_some(),
        "the record tab action does not depend on a queue selection"
    );
    w.h.get_by_label(&show_relations_label("C-0013")).click();
    w.settle();

    let m = &w.h.state().model;
    assert_eq!(m.ui.selected, None);
    assert_eq!(graph_center(&w), "C-0013");

    w.key(Key::A);
    assert_eq!(w.h.state().model.ui.selected, None);
    assert_eq!(w.h.state().model.graph_target.as_deref(), Some("C-0013"));
    assert_eq!(
        graph_center(&w),
        "C-0013",
        "filter changes keep the document graph"
    );
}

#[test]
fn selecting_the_current_list_record_from_its_document_graph_changes_the_center() {
    let mut w = window();
    w.select("S-0007");
    w.clear_filter();
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("S-0007"));

    w.h.state_mut().open_record_tab("C-0013");
    w.settle();
    w.h.get_by_label(&show_relations_label("C-0013")).click();
    w.settle();
    assert_eq!(graph_center(&w), "C-0013");
    assert_eq!(w.h.state().model.graph_return.as_deref(), Some("C-0013"));

    click_graph_node(&mut w, "S-0007");
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("S-0007"));
    assert_eq!(graph_center(&w), "S-0007");
    assert_eq!(w.h.state().model.graph_return.as_deref(), Some("C-0013"));
    assert!(w.has("Back to document"));

    w.h.get_by_label("Back to document").click();
    w.settle();
    assert_eq!(w.h.state().model.focus, Tab::Inspector);
    assert!(w.has(C13_TITLE));
}

#[test]
fn show_relations_from_record_tab_uses_the_non_head_revision() {
    let mut w = window();
    w.ctrl(Key::R);
    w.type_enter("9444f6d^");
    w.settle();
    let revision = w.h.state().model.ui.revision.clone();
    assert_ne!(revision, pulse::view::RevSpec::Head);
    w.h.state_mut().open_record_tab("C-0013");
    w.settle();
    w.h.run();
    assert!(w
        .h
        .query_by_label(&show_relations_label("C-0013"))
        .is_some());

    w.h.get_by_label(&show_relations_label("C-0013")).click();
    w.settle();

    let m = &w.h.state().model;
    let ((graph_revision, graph_id), answer) = m.graph.as_ref().expect("graph answer");
    assert_eq!(graph_revision, &revision);
    assert_eq!(graph_id, "C-0013");
    assert_eq!(answer.as_ref().expect("successful graph").center, "C-0013");
}

#[test]
fn a_late_graph_answer_for_a_document_does_not_replace_the_current_selection_graph() {
    let mut w = window();
    w.select("Q-0001");
    w.h.state_mut().open_record_tab("C-0013");
    w.settle();
    w.h.state_mut().model.graph = None;
    w.h.state_mut().model.inject_worker_sleep(1200);

    w.h.get_by_label(&show_relations_label("C-0013")).click();
    w.h.run();
    assert_eq!(
        w.h.state()
            .model
            .pending_graph
            .as_ref()
            .map(|(_, id)| id.as_str()),
        Some("C-0013")
    );
    w.h.get_by_label("Back to document").click();
    w.h.run();
    assert_eq!(
        w.h.state()
            .model
            .pending_graph
            .as_ref()
            .map(|(_, id)| id.as_str()),
        Some("Q-0001"),
        "the current selection replaces the pending document graph"
    );
    w.settle();

    let m = &w.h.state().model;
    let ((_, id), answer) = m.graph.as_ref().expect("current graph answer");
    assert_eq!(id, "Q-0001");
    assert_eq!(answer.as_ref().expect("successful graph").center, "Q-0001");
}

#[test]
fn single_click_previews_and_open_in_tab_is_explicit() {
    let mut w = window();
    let pos =
        w.h.query_all_by_label("Q-0001")
            .min_by(|a, b| a.rect().left().total_cmp(&b.rect().left()))
            .expect("Q-0001 Explorer row")
            .rect()
            .center();
    w.h.event(egui::Event::PointerMoved(pos));
    w.h.run();
    for pressed in [true, false] {
        w.h.event(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        });
        w.h.step();
    }
    w.settle();
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("Q-0001"));
    assert_eq!(
        w.h.state()
            .model
            .inspector
            .as_ref()
            .map(|((_, id), _)| id.as_str()),
        Some("Q-0001"),
        "single click previews the selected record"
    );
    assert_eq!(tabs_of(&w, "Q-0001"), 0, "preview does not open a tab");

    w.h.get_by_label("Open in tab").click();
    w.settle();
    assert_eq!(tabs_of(&w, "Q-0001"), 1);
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("Q-0001"));
    w.h.state_mut().focus_tab(Tab::Inspector);
    w.h.run();
    w.h.get_by_label("Open in tab").click();
    w.settle();
    assert_eq!(
        tabs_of(&w, "Q-0001"),
        1,
        "reopening focuses the existing tab"
    );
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
    assert!(tab_is_beside(
        &w.h.state().dock,
        TabId::from(Tab::Queue),
        TabId::record("C-0013")
    ));
    assert!(matches!(
        w.h.state().model.records.get("C-0013"),
        Some((_, Ok(_)))
    ));
}

#[test]
fn a_saved_record_tab_restores_across_resize_and_closes_without_stale_state() {
    let (tmp, repo) = clone_bundle("half-life-3");
    let state = tmp.path().join("state.json");
    let mut app = PulseApp::with_state(Some(&repo), Some(state.clone()));
    app.open_record_tab("C-0013");
    app.save_now();
    drop(app);

    let mut w = window_at(tmp, repo, state, egui::vec2(800.0, 700.0));
    assert!(w.h.state().dock.find_record("C-0013").is_some());
    assert!(w.h.state().dock_narrow.find_record("C-0013").is_some());
    assert_eq!(tabs_of(&w, "C-0013"), 1);
    assert!(w
        .h
        .query_all_by_label_contains("Document · C-0013")
        .next()
        .is_some());

    // Reopening focuses the saved tab without inserting a duplicate in either dock.
    w.h.state_mut().open_record_tab("C-0013");
    w.h.run();
    assert_eq!(tabs_of(&w, "C-0013"), 1);
    assert_eq!(
        w.h.state()
            .dock_narrow
            .iter_all_tabs()
            .filter(|(_, tab)| tab.record.as_deref() == Some("C-0013"))
            .count(),
        1
    );

    w.h.state_mut().focus_tab(Tab::Queue);
    w.h.run();
    assert!(w
        .h
        .query_all_by_label_contains("Queue · Tab")
        .next()
        .is_some());
    w.h.set_size(egui::vec2(1280.0, 800.0));
    w.settle();
    w.h.run();
    assert!(
        w.h.query_all_by_label_contains("Queue · Tab")
            .next()
            .is_some(),
        "focus survives narrowing and widening"
    );

    w.h.state_mut().open_record_tab("C-0013");
    w.h.run();
    w.ctrl(Key::W);
    w.h.run();
    assert_eq!(tabs_of(&w, "C-0013"), 0);
    assert!(w.h.state().dock_narrow.find_record("C-0013").is_none());
    assert!(w.h.state().model.records.is_empty());
    assert!(w.h.state().model.graph_return.is_none());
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
    let original = w.repo.display().to_string();
    w.h.state_mut().model.open_repo(&original);
    w.settle();
    let m = &w.h.state().model;
    assert!(m.is_settled());
    assert!(
        matches!(m.records.get("C-0013"), Some((_, Ok(_)))),
        "answer returns for original project"
    );
}

#[test]
fn switching_projects_clears_the_record_graph_target_and_reloads_the_tab_on_return() {
    let (_other_tmp, other) = clone_bundle("time-matters-paradox-studies");
    let mut w = window();
    w.h.state_mut().open_record_tab("C-0013");
    w.settle();
    w.h.run();
    w.h.get_by_label(&show_relations_label("C-0013")).click();
    w.settle();
    assert_eq!(w.h.state().model.graph_target.as_deref(), Some("C-0013"));

    w.h.state_mut()
        .model
        .open_repo(&other.display().to_string());
    assert!(w.h.state().model.records.is_empty());
    assert!(w.h.state().model.graph.is_none());
    assert!(w.h.state().model.graph_target.is_none());
    w.settle();
    assert!(w.h.state().model.is_settled());

    let original = w.repo.display().to_string();
    w.h.state_mut().model.open_repo(&original);
    w.settle();
    let m = &w.h.state().model;
    assert!(m.is_settled());
    assert!(matches!(m.records.get("C-0013"), Some((_, Ok(_)))));
    assert!(m.graph_target.is_none());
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

/// In the compact layout, Explorer is a bottom tab controlled by Ctrl+B.
#[test]
fn ctrl_b_toggles_the_narrow_explorer_bottom_tab_without_losing_document() {
    let mut w = support::window_sized(egui::vec2(800.0, 700.0));
    w.h.state_mut().open_record_tab("C-0013");
    w.settle();
    assert!(w.h.state().dock_narrow.find_record("C-0013").is_some());

    w.ctrl(Key::B);
    assert!(w.h.state().dock_narrow.find_kind(Tab::Explorer).is_some());
    assert!(w.h.state().dock_narrow.find_kind(Tab::Queue).is_some());
    assert!(w.h.state().dock_narrow.find_record("C-0013").is_some());

    w.ctrl(Key::B);
    assert!(w.h.state().dock_narrow.find_kind(Tab::Explorer).is_none());
    assert!(w.h.state().dock_narrow.find_record("C-0013").is_some());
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

/// U01: keyboard focus, the selected Queue row and the active record tab are three things.
/// With Q-0001 selected and the tab C-0013 active, the document's actions act on C-0013 and
/// J/K move only inside the list that has focus.
///
/// The tab C-0013 is open and active when this starts; the helper never opens it.
fn acts_on_the_active_tab_not_the_selection(w: &mut Win) {
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("Q-0001"));
    assert_eq!(tabs_of(w, "C-0013"), 1);
    assert_eq!(w.h.state().model.focus, Tab::Inspector);

    // J/K with the document focused move nothing.
    w.key(Key::J);
    w.key(Key::K);
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("Q-0001"));

    // The button names the active record and shows its relations.
    w.h.get_by_label(&show_relations_label("C-0013")).click();
    w.settle();
    assert_eq!(graph_center(w), "C-0013", "button");
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("Q-0001"));

    // Back in the document, Enter does the same for the document, not for Q-0001.
    w.h.get_by_label("Back to document").click();
    w.settle();
    w.h.run();
    assert!(w.h.state().model.graph_target.is_none());
    assert_eq!(w.h.state().model.focus, Tab::Inspector);
    w.key(Key::Enter);
    w.settle();
    assert_eq!(graph_center(w), "C-0013", "Enter");
    assert_eq!(w.h.state().model.graph_target.as_deref(), Some("C-0013"));
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("Q-0001"));

    // Esc returns to the document; "Select record" selects C-0013 and nothing else.
    w.key(Key::Escape);
    assert_eq!(w.h.state().model.focus, Tab::Inspector);
    w.h.get_by_label("Select record").click();
    w.settle();
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("C-0013"));
}

#[test]
fn document_actions_follow_the_active_tab_not_the_selected_row() {
    let mut w = window();
    w.select("Q-0001");
    w.clear_filter();
    w.h.state_mut().open_record_tab("C-0013");
    w.settle();
    w.h.run();
    acts_on_the_active_tab_not_the_selection(&mut w);
}

#[test]
fn jk_move_only_inside_the_list_that_has_focus() {
    let mut w = window();
    w.select("Q-0001");
    w.clear_filter();
    w.h.state_mut().open_record_tab("C-0013");
    w.settle();
    // Focus on the Queue: J moves the selection, the document tab stays.
    w.h.state_mut().focus_tab(Tab::Queue);
    w.h.run();
    w.key(Key::J);
    let moved = w.h.state().model.ui.selected.clone();
    assert_ne!(moved.as_deref(), Some("Q-0001"), "J moved in the Queue");
    assert_eq!(tabs_of(&w, "C-0013"), 1);
    w.key(Key::K);
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("Q-0001"));
    // Focus on the document: J and K leave the selection alone.
    w.h.state_mut().open_record_tab("C-0013");
    w.h.run();
    w.key(Key::J);
    w.key(Key::J);
    w.key(Key::K);
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("Q-0001"));
    // Focus on Evidence: J moves the evidence cursor, not the selection.
    // (Q-0001 rests on nothing, so the cursor is walked on C-0013, which has sources.)
    w.select("C-0013");
    w.clear_filter();
    w.h.state_mut().focus_tab(Tab::Evidence);
    w.h.run();
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("C-0013"));
    let before = w.h.state().model.ev_cursor;
    w.key(Key::J);
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("C-0013"));
    assert_ne!(
        w.h.state().model.ev_cursor,
        before,
        "J moved the evidence cursor"
    );
}

#[test]
fn document_actions_still_follow_the_tab_after_switching_projects_and_back() {
    let (_other_tmp, other) = clone_bundle("time-matters-paradox-studies");
    let mut w = window();
    w.h.state_mut().open_record_tab("C-0013");
    w.settle();
    w.h.state_mut()
        .model
        .open_repo(&other.display().to_string());
    w.settle();
    let original = w.repo.display().to_string();
    w.h.state_mut().model.open_repo(&original);
    w.settle();
    w.h.run();
    // The tab came through the round trip by itself; nothing reopens it.
    assert_eq!(tabs_of(&w, "C-0013"), 1, "the record tab survived");
    assert!(
        matches!(
            w.h.state().model.records.get("C-0013"),
            Some((_, Ok(i))) if i.id == "C-0013"
        ),
        "and its record loaded again"
    );
    assert!(w.has(C13_TITLE));
    w.select("Q-0001");
    w.clear_filter();
    // Back on the tab, as a click on it does.
    w.h.get_by_role_and_label(egui::accesskit::Role::Tab, "C-0013")
        .click();
    w.settle();
    w.h.run();
    acts_on_the_active_tab_not_the_selection(&mut w);
}
