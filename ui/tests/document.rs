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
    for _ in 0..100 {
        h.run();
        if !h.state().model.is_pending() {
            break;
        }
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
