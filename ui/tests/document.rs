//! Full record document rendering and scrolling behavior.
mod support;

use eframe::egui::{self, Key};
use egui_kittest::kittest::Queryable;
use pulse_ui::{DockExt, PulseApp};
use support::{scratch_repo, window};

#[test]
fn document_shows_body_sections_support_titles_and_scrolls_to_the_end() {
    let mut w = window();
    w.h.state_mut().open_record_tab("C-0013");
    w.settle();
    w.h.run();

    for label in [
        "Statement",
        "Evidence",
        "Alternative explanation",
        "Pathway line (I-0002)",
        "What would end it",
        "Against the source",
        "Record fields",
        "S-0007",
        "Labidi et al. 2024, clumped isotope signatures of abiotic methane",
        "F¹⁴C",
        "δ¹³C",
        "Δ¹³CH₃D",
    ] {
        assert!(
            w.h.query_all_by_label_contains(label).next().is_some(),
            "document is missing {label:?}"
        );
    }
    let heading = w.h.get_by_label("Statement");
    let heading_rect = heading.rect();
    let history_rect =
        w.h.query_all_by_label("History")
            .last()
            .expect("History tab")
            .rect();
    let viewport = egui::Rect::from_min_max(
        egui::pos2(heading_rect.left() - 8.0, heading_rect.top() - 8.0),
        egui::pos2(history_rect.right() + 8.0, history_rect.top() - 8.0),
    );
    let ending = w.h.get_by_label_contains("Against the source");
    assert!(
        !viewport.intersects(ending.rect()),
        "ending starts below the viewport"
    );

    w.h.event(egui::Event::PointerMoved(heading_rect.center()));
    for _ in 0..24 {
        w.h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -180.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::NONE,
        });
        w.h.run();
        if viewport.intersects(w.h.get_by_label_contains("Against the source").rect()) {
            break;
        }
    }
    assert!(
        viewport.intersects(w.h.get_by_label_contains("Against the source").rect()),
        "incremental scrolling should bring the ending section into view"
    );
    assert!(w
        .h
        .query_all_by_label_contains("Document · C-0013")
        .next()
        .is_some());
}

#[test]
fn long_frontmatter_field_wraps_as_document_text_without_tooltip() {
    let long_value = "trace-segment-".repeat(180);
    let content = format!(
        "---\nid: C-0999\ntitle: Long field\nkind: claim\nstatus: proposed\ntrace: {long_value}\n---\n\n## Statement\n\nA short body.\n"
    );
    let (_tmp, repo) = scratch_repo(&[("claims/C-0999.md", &content)]);
    let state = repo.join("state.json");
    let app = pulse_ui::PulseApp::with_state(Some(&repo), Some(state.clone()));
    let mut h = egui_kittest::Harness::builder()
        .with_size(egui::vec2(800.0, 700.0))
        .with_max_steps(20)
        .with_accessibility_check(false)
        .build_ui_state(|ui, app: &mut PulseApp| app.draw(ui), app);
    h.run();
    h.state_mut().open_record_tab("C-0999");
    // By the clock, as `Win::settle` waits: a count of frames runs out on a busy machine.
    let started = std::time::Instant::now();
    loop {
        h.run();
        if !h.state().model.is_pending() {
            break;
        }
        assert!(
            started.elapsed().as_secs() < 20,
            "the worker did not answer"
        );
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    h.run();
    assert!(h.get_by_label("Record fields").rect().width() < 780.0);
    let field = h.get_by_label_contains("trace-segment");
    assert!(field.rect().width() < 780.0);
    assert!(field.rect().height() > 20.0);
    assert!(h.query_all_by_label("Open in tab").next().is_none());
}

#[test]
fn absent_document_has_an_explicit_state() {
    let mut w = window();
    w.h.state_mut().open_record_tab("Z-9999");
    w.settle();
    assert!(w
        .h
        .query_all_by_label_contains("Z-9999 is absent")
        .next()
        .is_some());
}

#[test]
fn malformed_document_has_an_explicit_error_state() {
    let mut w = window();
    w.h.state_mut().open_record_tab("C-0013");
    w.settle();
    let revision = w.h.state().model.records.get("C-0013").unwrap().0.clone();
    w.h.state_mut().model.records.insert(
        "C-0998".to_owned(),
        (revision, Err("fixture parse failure".to_owned())),
    );
    w.h.state_mut().open_record_tab("C-0998");
    w.h.run();
    assert!(w
        .h
        .query_all_by_label_contains("Error loading C-0998")
        .next()
        .is_some());
}

#[test]
fn same_revision_loading_keeps_document_visible_and_disables_actions() {
    let mut w = window();
    w.h.state_mut().open_record_tab("C-0013");
    w.settle();
    let revision = w.h.state().model.records.get("C-0013").unwrap().0.clone();
    w.h.state_mut().model.pending_record = Some((revision, "C-0013".to_owned()));
    w.h.run();

    assert!(w.h.query_all_by_label("Statement").next().is_some());
    assert!(w
        .h
        .query_all_by_label_contains("loading C-0013")
        .next()
        .is_some());
    let action = w.h.get_by_label("Show relations · C-0013");
    assert!(format!("{action:?}").contains("disabled: true"));
    assert!(w.h.state().model.graph_target.is_none());
}

#[test]
fn document_enter_opens_relations_and_escape_returns_with_focus_cue() {
    let mut w = window();
    w.h.state_mut().open_record_tab("C-0013");
    w.settle();
    assert!(w
        .h
        .query_all_by_label_contains("Document · C-0013")
        .next()
        .is_some());
    w.key(Key::Enter);
    assert!(w
        .h
        .query_all_by_label_contains("Relations · C-0013")
        .next()
        .is_some());
    w.key(Key::Escape);
    assert!(w
        .h
        .query_all_by_label_contains("Document · C-0013")
        .next()
        .is_some());
}

#[test]
fn help_overlay_consumes_enter_before_preview_and_document_routes() {
    let mut w = window();
    w.select("Q-0001");
    w.clear_filter();
    w.h.state_mut().focus_tab(pulse_ui::Tab::Inspector);
    w.h.run();
    w.key(Key::F1);
    assert!(w.h.state().model.help_open);
    w.h.key_press_modifiers(egui::Modifiers::SHIFT, Key::Enter);
    w.h.run();
    assert!(w.h.state().model.help_open);
    assert!(w.h.state().dock.find_record("Q-0001").is_none());
    assert!(w.h.state().model.graph_target.is_none());
    w.key(Key::Escape);
    assert!(!w.h.state().model.help_open);

    w.h.state_mut().open_record_tab("C-0013");
    w.settle();
    w.key(Key::F1);
    assert!(w.h.state().model.help_open);
    w.key(Key::Enter);
    assert!(w.h.state().model.help_open);
    assert!(w.h.state().model.graph_target.is_none());
    assert!(!w
        .h
        .query_all_by_label_contains("Relations · C-0013")
        .next()
        .is_some());
    w.key(Key::Escape);
    assert!(!w.h.state().model.help_open);
}

#[test]
fn escape_dismisses_revision_picker_before_document_navigation() {
    let mut w = window();
    w.h.state_mut().open_record_tab("C-0013");
    w.settle();
    w.ctrl(Key::R);
    assert!(w.h.state().model.picker_open);
    w.key(Key::Escape);
    assert!(!w.h.state().model.picker_open);
    assert!(w.h.state().model.graph_target.is_none());
    assert!(!w
        .h
        .query_all_by_label_contains("Relations · C-0013")
        .next()
        .is_some());
    w.key(Key::Enter);
    assert_eq!(w.h.state().model.graph_target.as_deref(), Some("C-0013"));
}

#[test]
fn a_cached_historical_correction_stays_with_its_record_during_the_next_load() {
    let mut w = window();
    w.ctrl(Key::R);
    w.type_enter("9444f6d^");
    w.select("C-0012");
    w.settle();

    let (c12_key, c12_answer) =
        w.h.state()
            .model
            .retro
            .clone()
            .expect("C-0012 historical correction answer");
    assert_eq!(c12_key.1, "C-0012");
    assert!(matches!(
        &c12_answer,
        Ok(retro) if retro.status_changed && retro.now.status.as_deref() == Some("withdrawn")
    ));

    w.select("C-0013");
    w.settle();
    let revision = c12_key.0.clone();
    let model = &mut w.h.state_mut().model;
    model.retro = Some((c12_key.clone(), c12_answer.clone()));
    model.pending_retro = Some((revision, "C-0013".to_owned()));
    w.h.run();

    assert!(w.has("S08 Lost City methane: its carbon is radiocarbon-dead"));
    assert!(w
        .h
        .query_all_by_label_contains("loading corrections")
        .next()
        .is_some());
    assert!(w
        .h
        .query_all_by_label_contains("later correction: withdrawn")
        .next()
        .is_none());
    let model = &w.h.state().model;
    assert_eq!(model.retro.as_ref().map(|(key, _)| key), Some(&c12_key));
    assert_eq!(
        model.pending_retro.as_ref().map(|(_, id)| id.as_str()),
        Some("C-0013")
    );
}

fn tabs_of(w: &support::Win, id: &str) -> usize {
    w.h.state()
        .dock
        .iter_all_tabs()
        .filter(|(_, t)| t.record.as_deref() == Some(id))
        .count()
}

/// The centre of the Queue's own cell for `id`: the label between the Explorer and the preview.
fn queue_cell(w: &support::Win, id: &str) -> egui::Pos2 {
    w.h.query_all_by_label(id)
        .map(|n| n.rect().center())
        .find(|p| p.x > 230.0 && p.x < 800.0 && p.y > 60.0)
        .unwrap_or_else(|| panic!("no Queue row for {id}"))
}

fn click_at(w: &mut support::Win, pos: egui::Pos2, times: usize) {
    w.h.event(egui::Event::PointerMoved(pos));
    w.h.run();
    // kittest advances the clock a quarter second per frame; widen the double-click delay.
    w.h.ctx
        .options_mut(|o| o.input_options.max_double_click_delay = 1.0);
    for _ in 0..times {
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
}

/// U02: one click on a Queue row shows the preview and opens no tab; a double click opens the
/// record tab, and Enter on the row keeps previewing.
#[test]
fn a_queue_row_previews_on_one_click_and_opens_a_tab_on_a_double_click() {
    let mut w = window();
    let pos = queue_cell(&w, "Q-0001");
    click_at(&mut w, pos, 1);
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("Q-0001"));
    assert_eq!(tabs_of(&w, "Q-0001"), 0, "one click opens no tab");

    // Enter on the Queue keeps today's behaviour: no tab.
    w.h.state_mut().focus_tab(pulse_ui::Tab::Queue);
    w.h.run();
    w.key(Key::Enter);
    assert_eq!(tabs_of(&w, "Q-0001"), 0, "Enter keeps the preview");

    let pos = queue_cell(&w, "Q-0002");
    click_at(&mut w, pos, 2);
    assert_eq!(tabs_of(&w, "Q-0002"), 1, "double click opens the tab");
    assert_eq!(w.h.state().model.focus, pulse_ui::Tab::Inspector);
}

/// U02: choosing a source (a row of the document, of Evidence, or Ctrl+K) leaves the open
/// document where it is.
#[test]
fn choosing_a_source_keeps_the_open_document() {
    let mut w = window();
    w.select("Q-0001");
    w.clear_filter();
    w.h.state_mut().open_record_tab("C-0013");
    w.settle();
    w.h.run();
    assert_eq!(tabs_of(&w, "C-0013"), 1);

    // A supporting row inside the document.
    let history_top =
        w.h.query_all_by_label("History")
            .last()
            .expect("History tab")
            .rect()
            .top();
    w.h.event(egui::Event::PointerMoved(egui::pos2(500.0, 300.0)));
    for _ in 0..30 {
        let row =
            w.h.query_all_by_label("S-0007")
                .map(|n| n.rect().center())
                .find(|p| p.x > 230.0 && p.x < 800.0);
        if row.is_some_and(|p| p.y < history_top - 20.0) {
            break;
        }
        w.h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -180.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::NONE,
        });
        w.h.run();
    }
    let row = queue_cell(&w, "S-0007");
    click_at(&mut w, row, 1);
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("S-0007"));
    assert_eq!(tabs_of(&w, "C-0013"), 1, "document row");

    // The same source from Ctrl+K.
    w.select("S-0006");
    assert_eq!(tabs_of(&w, "C-0013"), 1, "Ctrl+K");

    // A support row of the Evidence panel (it shows the selected record's sources).
    w.select("C-0013");
    w.clear_filter();
    w.h.state_mut().focus_tab(pulse_ui::Tab::Evidence);
    w.h.run();
    let rows: Vec<egui::Pos2> =
        w.h.query_all_by_label("S-0007")
            .map(|n| n.rect().center())
            .collect();
    assert!(
        rows.len() >= 2,
        "S-0007 appears in the document and in Evidence"
    );
    // Evidence is the right-hand column below the preview.
    let evidence = rows
        .iter()
        .copied()
        .filter(|p| p.x > 800.0 && p.y < 800.0)
        .max_by(|a, b| a.y.total_cmp(&b.y))
        .expect("a visible right-hand row");
    click_at(&mut w, evidence, 1);
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some("S-0007"));
    assert_eq!(tabs_of(&w, "C-0013"), 1, "Evidence row");
    assert!(w.has(C13_TITLE));
}

const C13_TITLE: &str = "S08 Lost City methane: its carbon is radiocarbon-dead";

/// A double click on the lowest visible Queue row opens that row. The first click selects it, which
/// used to scroll the table, so the second click landed on another row.
#[test]
fn a_double_click_on_the_lowest_visible_queue_row_opens_that_row() {
    // The lowest row is whole in some heights and cut by the edge in others.
    let mut cut = 0;
    for height in (440..=560).step_by(8) {
        cut += usize::from(double_click_the_lowest_queue_row(height as f32));
    }
    assert!(cut > 0, "some heights cut the lowest row");
}

/// Double-clicks the lowest row that shows at all; says whether the edge cut it.
fn double_click_the_lowest_queue_row(height: f32) -> bool {
    use pulse_ui::DockExt;
    let mut w = support::window_sized(egui::vec2(1280.0, height));
    let ids: Vec<String> =
        w.h.state()
            .model
            .queue_view()
            .unwrap()
            .as_ref()
            .unwrap()
            .rows
            .iter()
            .map(|r| r.id.clone())
            .collect();
    // The Queue's own area: rows are drawn below its tab bar and header, down to its bottom edge.
    let area = {
        let path = w.h.state().dock.find_kind(pulse_ui::Tab::Queue).unwrap();
        w.h.state().dock.main_surface()[path.node].rect().unwrap()
    };
    // A row is 31 px high; a row the edge cuts shows only its upper part.
    const ROW: f32 = 31.0;
    let visible: Vec<(String, egui::Pos2, bool)> = ids
        .iter()
        .filter_map(|id| {
            let c =
                w.h.query_all_by_label(id)
                    .map(|n| n.rect().center())
                    .find(|p| {
                        p.x > area.left() + 20.0 && p.x < area.right() && p.y > area.top() + 40.0
                    })?;
            let (top, bottom) = (c.y - ROW / 2.0, c.y + ROW / 2.0);
            if top >= area.bottom() - 4.0 {
                return None;
            }
            let shown_bottom = bottom.min(area.bottom() - 1.0);
            Some((
                id.clone(),
                egui::pos2(c.x, (top + shown_bottom) / 2.0),
                bottom > area.bottom(),
            ))
        })
        .collect();
    assert!(
        visible.len() < ids.len(),
        "the window is small enough for rows to lie below"
    );
    let (id, pos, was_cut) = visible
        .iter()
        .max_by(|a, b| a.1.y.total_cmp(&b.1.y))
        .cloned()
        .expect("a visible row");
    // As with a hand: the table has drawn the frames between the two clicks.
    w.h.event(egui::Event::PointerMoved(pos));
    w.h.run();
    w.h.ctx
        .options_mut(|o| o.input_options.max_double_click_delay = 2.0);
    for click in 0..2 {
        for pressed in [true, false] {
            w.h.event(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            });
        }
        w.h.step();
        if click == 0 {
            for _ in 0..3 {
                w.h.step();
            }
        }
    }
    w.settle();
    w.h.run();
    assert_eq!(
        tabs_of(&w, &id),
        1,
        "height {height}: the double-clicked row {id} opened"
    );
    let tabs =
        w.h.state()
            .dock
            .iter_all_tabs()
            .filter(|(_, t)| t.record.is_some())
            .count();
    assert_eq!(tabs, 1, "and no other record opened");
    assert_eq!(w.h.state().model.ui.selected.as_deref(), Some(id.as_str()));
    was_cut
}
