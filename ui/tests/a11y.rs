//! kittest's accessibility check ON for our own widgets. egui_dock 0.23 draws its splitters
//! without an accessible name and offers no way to set one (its `Style` has no label or id
//! option), so the dock windows in the other tests turn the check off; here the bars and the four
//! panels are drawn without the dock.
mod support;
use eframe::egui::{self, Key};

#[test]
fn our_widgets_have_accessible_names() {
    let mut w = support::flat_window();
    w.select("C-0013");
    w.h.run();
    assert!(w.has("Rests on (4)"));
    // The harness panics in `run` when a widget lacks an accessible name.
    w.key(Key::Tab);
    w.ctrl(Key::R);
    w.h.run();
}

/// The Queue tab's count is read as words, not run into the name ("Queue 11").
#[test]
fn the_queue_tab_name_reads_its_count_as_words() {
    use egui_kittest::kittest::{NodeT, Queryable};
    let w = support::window();
    let rows = {
        let q = w.h.state().model.queue_view().unwrap().as_ref().unwrap();
        q.rows.len()
    };
    assert_eq!(rows, 11, "the fixture's Queue");
    let tab = w.h.get_by_label("Queue, 11 records");
    assert_eq!(tab.accesskit_node().role(), egui::accesskit::Role::Tab);
    assert!(w.h.query_all_by_label("Queue 11").next().is_none());
    // The other tabs keep their plain names.
    assert!(w.h.query_all_by_label("Inspector").next().is_some());
}

/// The active tab of each region is marked selected in the accessibility tree, the others not.
#[test]
fn the_active_tab_is_marked_selected() {
    use egui_kittest::kittest::{NodeT, Queryable};
    use pulse_ui::Tab;
    let mut w = support::window();
    let selected = |w: &support::Win, name: &str| {
        w.h.get_by_role_and_label(egui::accesskit::Role::Tab, name)
            .accesskit_node()
            .is_selected()
    };
    // The Queue and the Relations tab share a region; the Queue is the one shown.
    assert_eq!(selected(&w, "Queue, 11 records"), Some(true));
    assert_eq!(selected(&w, "Relations"), Some(false));
    w.h.state_mut().focus_tab(Tab::Relations);
    w.h.run();
    assert_eq!(selected(&w, "Relations"), Some(true));
    assert_eq!(selected(&w, "Queue, 11 records"), Some(false));
}

/// The share of the left (or top) child of the split that holds `kind`.
fn split_of(dock: &egui_dock::DockState<pulse_ui::TabId>, kind: pulse_ui::Tab) -> f32 {
    use pulse_ui::DockExt;
    let node = dock.find_kind(kind).expect("the tab is docked").node;
    let parent = node.parent().expect("it sits in a split");
    match &dock.main_surface()[parent] {
        egui_dock::Node::Horizontal(s) | egui_dock::Node::Vertical(s) => s.fraction,
        _ => panic!("the parent is not a split"),
    }
}

fn set_split_of(dock: &mut egui_dock::DockState<pulse_ui::TabId>, kind: pulse_ui::Tab, f: f32) {
    use pulse_ui::DockExt;
    let node = dock.find_kind(kind).expect("the tab is docked").node;
    let parent = node.parent().expect("it sits in a split");
    match &mut dock.main_surface_mut()[parent] {
        egui_dock::Node::Horizontal(s) | egui_dock::Node::Vertical(s) => s.fraction = f,
        _ => panic!("the parent is not a split"),
    }
}

/// U06: in a narrow window the Explorer is not drawn until it is asked for (Ctrl+B), and after the
/// window is widened again the side panels come back with the proportions the user had set.
#[test]
fn a_narrow_window_opens_the_side_panel_on_demand_and_widening_restores_the_proportions() {
    use pulse_ui::{DockExt, Tab};
    let mut w = support::window();
    for _ in 0..3 {
        w.h.run();
    }
    // Proportions that are not the defaults (0.17 and 0.8), inside the side tree's 200-320 px.
    set_split_of(&mut w.h.state_mut().dock, Tab::Explorer, 0.22);
    set_split_of(&mut w.h.state_mut().dock, Tab::History, 0.7);
    for _ in 0..3 {
        w.h.run();
    }
    let (explorer, history) = (
        split_of(&w.h.state().dock, Tab::Explorer),
        split_of(&w.h.state().dock, Tab::History),
    );
    assert!(
        (explorer - 0.22).abs() < 0.01 && (history - 0.7).abs() < 0.01,
        "the set proportions hold in the wide window: {explorer} {history}"
    );

    w.h.set_size(egui::vec2(800.0, 700.0));
    w.settle();
    w.h.run();
    assert!(
        w.h.state().dock_narrow.find_kind(Tab::Explorer).is_none(),
        "the Explorer is not drawn in a narrow window"
    );
    w.ctrl(Key::B);
    assert!(
        w.h.state().dock_narrow.find_kind(Tab::Explorer).is_some(),
        "Ctrl+B opens it on demand"
    );
    w.ctrl(Key::B);
    assert!(w.h.state().dock_narrow.find_kind(Tab::Explorer).is_none());

    w.h.set_size(egui::vec2(1280.0, 800.0));
    w.settle();
    for _ in 0..3 {
        w.h.run();
    }
    assert!(w.h.state().dock.find_kind(Tab::Explorer).is_some());
    let (explorer, history) = (
        split_of(&w.h.state().dock, Tab::Explorer),
        split_of(&w.h.state().dock, Tab::History),
    );
    assert!(
        (explorer - 0.22).abs() < 0.01 && (history - 0.7).abs() < 0.01,
        "the set proportions are back: Explorer {explorer} (0.22), History {history} (0.7)"
    );
}

/// What an overlay is called, how it is opened and how to tell it is open.
type Overlay = (
    &'static str,
    fn(&mut support::Win),
    fn(&support::Win) -> bool,
);

/// U06: Esc closes an overlay, no widget keeps the keyboard, and the keys act where they did
/// before it: J moves the Queue (or the evidence cursor) again.
#[test]
fn escape_returns_the_focus_to_where_it_was_before_an_overlay() {
    use pulse_ui::Tab;
    let mut w = support::window();
    w.select("Q-0001");
    w.clear_filter();
    let no_widget_has_focus = |w: &support::Win| w.h.ctx.memory(|m| m.focused()).is_none();
    // Each opens something that takes the keys: a text field, or a list of its own.
    let overlays: [Overlay; 4] = [
        (
            "Ctrl+K",
            |w| w.ctrl(Key::K),
            |w| w.h.ctx.memory(|m| m.focused()).is_some(),
        ),
        (
            "Ctrl+R",
            |w| w.ctrl(Key::R),
            |w| w.h.state().model.picker_open,
        ),
        ("F1", |w| w.key(Key::F1), |w| w.h.state().model.help_open),
        (
            "Ctrl+O",
            |w| w.ctrl(Key::O),
            |w| w.h.state().model.open_dialog,
        ),
    ];
    for focus in [Tab::Queue, Tab::Evidence] {
        if focus == Tab::Evidence {
            // Q-0001 rests on nothing; C-0013 has sources to walk.
            w.select("C-0013");
            w.clear_filter();
        }
        for (name, open, is_open) in overlays {
            w.h.state_mut().focus_tab(focus);
            w.h.run();
            open(&mut w);
            assert!(is_open(&w), "{name} opened its overlay from {focus:?}");
            w.key(Key::Escape);
            let m = &w.h.state().model;
            assert!(
                !m.picker_open && !m.help_open && !m.open_dialog,
                "{name}: Esc closed the overlay"
            );
            assert!(
                no_widget_has_focus(&w),
                "{name}: no widget keeps the keyboard after Esc"
            );
            assert_eq!(m.focus, focus, "{name} then Esc from {focus:?}");
            // The keys work where they did.
            let (selected, cursor) = (m.ui.selected.clone(), m.ev_cursor);
            w.key(Key::J);
            let m = &w.h.state().model;
            match focus {
                Tab::Queue => {
                    assert_ne!(m.ui.selected, selected, "{name}: J moves the Queue");
                    w.key(Key::K);
                    assert_eq!(w.h.state().model.ui.selected, selected);
                }
                _ => {
                    assert_eq!(m.ui.selected, selected, "{name}: J leaves the selection");
                    assert!(m.ev_cursor.is_some(), "{name}: J moves the evidence cursor");
                    let _ = cursor;
                }
            }
        }
    }
    // A document tab keeps being the keyboard target too.
    w.h.state_mut().open_record_tab("C-0013");
    w.settle();
    w.ctrl(Key::K);
    w.key(Key::Escape);
    assert!(no_widget_has_focus(&w));
    assert_eq!(w.h.state().model.focus, Tab::Inspector);
    w.key(Key::Enter);
    w.settle();
    assert_eq!(
        w.h.state().model.graph_target.as_deref(),
        Some("C-0013"),
        "Enter after Esc still acts on the document"
    );
}

/// U06: status is words, not colour alone: each Queue row's own line carries its status word.
#[test]
fn queue_rows_say_their_status_in_words() {
    use egui_kittest::kittest::Queryable;
    use pulse_ui::DockExt;
    let w = support::window();
    let area = {
        let path = w.h.state().dock.find_kind(pulse_ui::Tab::Queue).unwrap();
        w.h.state().dock.main_surface()[path.node].rect().unwrap()
    };
    let rows: Vec<(String, String)> =
        w.h.state()
            .model
            .queue_view()
            .unwrap()
            .as_ref()
            .unwrap()
            .rows
            .iter()
            .map(|r| (r.id.clone(), r.status.clone()))
            .collect();
    assert!(!rows.is_empty());
    let mut checked = 0;
    for (id, status) in rows {
        let Some(id_at) =
            w.h.query_all_by_label(&id)
                .map(|n| n.rect())
                .find(|r| area.contains(r.center()))
        else {
            continue; // below the visible part of the Queue
        };
        // The status word sits on the row's own line, to the right of its id.
        let own =
            w.h.query_all_by_role(egui::accesskit::Role::Label)
                .any(|n| {
                    n.value().as_deref() == Some(status.as_str())
                        && (n.rect().center().y - id_at.center().y).abs() < 8.0
                        && n.rect().left() > id_at.right()
                });
        assert!(own, "{id}: its own line carries the status word {status:?}");
        checked += 1;
    }
    assert!(checked >= 3, "some rows are visible ({checked})");
}

/// U05: the preview shows the whole statement and title; only list rows are cut.
#[test]
fn the_preview_shows_the_whole_statement_without_hover() {
    use egui_kittest::kittest::Queryable;
    let mut w = support::window();
    w.select("T-0004");
    w.clear_filter();
    w.h.run();
    let longest =
        w.h.query_all_by_role(egui::accesskit::Role::Label)
            .filter(|n| n.rect().left() > 850.0 && n.rect().top() < 560.0)
            .filter_map(|n| n.value().map(|v| (v.chars().count(), n.rect().height())))
            .max_by_key(|(n, _)| *n)
            .expect("a statement in the preview");
    assert!(longest.0 > 400, "the fixture's T-0004 statement is long");
    // The body line height is the theme's; the whole text needs well over four rows of it.
    let line = pulse_ui::theme::size::BODY() * 1.6;
    assert!(
        longest.1 > 5.0 * line,
        "the statement is cut at four rows: {} px is {:.1} rows of {line} px",
        longest.1,
        longest.1 / line
    );
}
