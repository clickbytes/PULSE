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

fn fractions(dock: &egui_dock::DockState<pulse_ui::TabId>) -> Vec<f32> {
    dock.main_surface()
        .iter()
        .filter_map(|n| match n {
            egui_dock::Node::Horizontal(s) | egui_dock::Node::Vertical(s) => Some(s.fraction),
            _ => None,
        })
        .collect()
}

/// U06: in a narrow window the Explorer is not drawn until it is asked for (Ctrl+B), and after the
/// window is widened again the side panels come back with the proportions they had.
#[test]
fn a_narrow_window_opens_the_side_panel_on_demand_and_widening_restores_the_proportions() {
    use pulse_ui::{DockExt, Tab};
    let mut w = support::window();
    // Let the wide layout settle and keep its proportions.
    for _ in 0..3 {
        w.h.run();
    }
    let before = fractions(&w.h.state().dock);
    assert!(!before.is_empty());
    assert!(w.h.state().dock.find_kind(Tab::Explorer).is_some());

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
    let after = fractions(&w.h.state().dock);
    assert_eq!(before.len(), after.len());
    for (a, b) in before.iter().zip(&after) {
        assert!(
            (a - b).abs() < 0.01,
            "proportions {before:?} then {after:?}"
        );
    }
}

/// U06: Esc closes an overlay and the keyboard focus is where it was before it.
#[test]
fn escape_returns_the_focus_to_where_it_was_before_an_overlay() {
    use pulse_ui::Tab;
    let mut w = support::window();
    w.select("Q-0001");
    w.clear_filter();
    for focus in [Tab::Queue, Tab::Evidence, Tab::History] {
        w.h.state_mut().focus_tab(focus);
        w.h.run();
        // Ctrl+K, Ctrl+R, F1 and Ctrl+O each open something that takes the keys.
        w.ctrl(Key::K);
        w.key(Key::Escape);
        assert_eq!(
            w.h.state().model.focus,
            focus,
            "Ctrl+K then Esc from {focus:?}"
        );
        w.ctrl(Key::R);
        assert!(w.h.state().model.picker_open);
        w.key(Key::Escape);
        assert!(!w.h.state().model.picker_open);
        assert_eq!(
            w.h.state().model.focus,
            focus,
            "Ctrl+R then Esc from {focus:?}"
        );
        w.key(Key::F1);
        assert!(w.h.state().model.help_open);
        w.key(Key::Escape);
        assert!(!w.h.state().model.help_open);
        assert_eq!(w.h.state().model.focus, focus, "F1 then Esc from {focus:?}");
        w.ctrl(Key::O);
        assert!(w.h.state().model.open_dialog);
        w.key(Key::Escape);
        assert!(!w.h.state().model.open_dialog);
        assert_eq!(
            w.h.state().model.focus,
            focus,
            "Ctrl+O then Esc from {focus:?}"
        );
    }
    // A document tab keeps being the keyboard target too.
    w.h.state_mut().open_record_tab("C-0013");
    w.settle();
    w.ctrl(Key::K);
    w.key(Key::Escape);
    assert_eq!(w.h.state().model.focus, Tab::Inspector);
    w.key(Key::Enter);
    w.settle();
    assert_eq!(
        w.h.state().model.graph_target.as_deref(),
        Some("C-0013"),
        "Enter after Esc still acts on the document"
    );
}

/// U06: status is words, not colour alone: every Queue row has its status as text.
#[test]
fn queue_rows_say_their_status_in_words() {
    let w = support::window();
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
    for (id, status) in rows {
        assert!(
            w.has(&status),
            "{id}: the status word {status:?} is in the window"
        );
    }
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
    // Four rows of the body line height are 84 px; the whole text needs more.
    assert!(
        longest.1 > 84.0,
        "the statement is cut at four rows ({} px)",
        longest.1
    );
}
