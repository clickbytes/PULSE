mod menu_line;
use eframe::egui;
use egui_kittest::{kittest::Queryable, Harness};
use pulse::solution::Mapping;
use pulse_ui::PulseApp;
use std::{fs, path::Path, time::Duration};

const QUESTION: &str = "Q-0001 · Opóźnienia · papers";
const PAPER: &str = "C-0013 · Opóźnienia · papers";
const MODEL: &str = "C-0013 · Opóźnienia · model";
const SAMPLE: &str = "A-02  ·  18.4 ms";
const SELECTED: &str = "Selected sample  ·  A-02  ·  18.4 ms";
type Window = Harness<'static, PulseApp>;

fn press(h: &mut Window, caption: &str) {
    menu_line::reveal(h, caption);
    h.get_by_label(caption).focus();
    h.run();
    assert!(h.get_by_label(caption).is_focused());
    h.key_press(egui::Key::Enter);
    h.run();
}

fn back(h: &mut Window) {
    h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowLeft);
    h.run();
}

fn wait_for(h: &mut Window, caption: &str) {
    for _ in 0..800 {
        h.step();
        if h.query_by_label(caption).is_some() {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("Timed out waiting for {caption}");
}

const QUERY: &str = "lab-01/latency/papers/questions/Q-0001.md";

fn open_question(unmapped: Option<&str>) -> (tempfile::TempDir, Window) {
    let temp = tempfile::tempdir().unwrap();
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let manifest = repo.join("docs/examples/peers/research.solution.json");
    let map_file = temp.path().join("local.json");
    let mut mapping: Mapping =
        serde_json::from_str(include_str!("../../docs/examples/solution/local.json")).unwrap();
    if let Some(id) = unmapped {
        mapping.remove(id).unwrap();
    }
    for source in mapping.values_mut() {
        source.path = repo.join(&source.path);
    }
    fs::write(&map_file, serde_json::to_vec(&mapping).unwrap()).unwrap();

    let mut app = PulseApp::new(None);
    app.open_solution(&manifest, &map_file);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1440., 960.))
        .with_accessibility_check(true)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    wait_for(
        &mut h,
        if unmapped.is_some() {
            "2 of 3 folders found"
        } else {
            "3 of 3 folders found"
        },
    );

    if unmapped.is_some() {
        press(&mut h, "Research");
    }
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
    h.run();
    assert!(h.get_by_label("Search research").is_focused());
    h.event(egui::Event::Text(QUERY.into()));
    h.run();
    wait_for(&mut h, QUESTION);
    press(&mut h, QUESTION);
    (temp, h)
}

#[test]
fn keyboard_follows_both_ambiguous_peers_to_one_shared_sample() {
    let (_temp, mut h) = open_question(None);
    assert!(h
        .query_all_by_label("Jak szybko odpowiada model?")
        .next()
        .is_some());
    h.get_by_label("C-0013 · 2 candidates in Relationships");
    assert!(h.query_by_label(PAPER).is_none());
    assert!(h.query_by_label(MODEL).is_none());
    h.get_by_label_contains("Relationships · ").focus();
    h.run();
    assert!(h.get_by_label_contains("Relationships · ").is_focused());
    h.key_press(egui::Key::Enter);
    h.run();
    press(&mut h, "To · Ambiguous mention · 2");
    h.get_by_label(PAPER);
    h.get_by_label(MODEL);

    for (peer, title, source) in [
        (
            PAPER,
            "Czas odpowiedzi w serii A",
            "papers / claims/C-0013.md",
        ),
        (
            MODEL,
            "Ponowna analiza serii A",
            "model / study/claims/C-0013.md",
        ),
    ] {
        press(&mut h, peer);
        assert!(h.query_all_by_label(title).next().is_some());
        h.get_by_label(source);
        assert!(h
            .query_all_by_label("measurements/series/a/latency.samples.json")
            .next()
            .is_some());
        h.get_by_label("Shared measurement · not independent evidence");
        if h.query_by_label(SAMPLE).is_none() {
            press(&mut h, "Samples · absolute magnitude");
        }
        press(&mut h, SAMPLE);
        h.get_by_label(SELECTED);
        h.get_by_label(source);

        back(&mut h);
        h.get_by_label(source);
        assert!(h.query_by_label(SELECTED).is_none());
        back(&mut h);
        h.get_by_label("papers / questions/Q-0001.md");
        h.get_by_label("To · Ambiguous mention · 2");
        // Each visited claim also has a tab with the same label as its row.
        let occurrences = |id| h.query_all_by_label(id).count();
        assert_eq!(occurrences(PAPER), 2);
        assert_eq!(occurrences(MODEL), if peer == PAPER { 1 } else { 2 });
    }
    assert_eq!(
        h.get_by_label("Search research").value().as_deref(),
        Some(QUERY)
    );
}

#[test]
fn missing_record_source_qualifies_the_surviving_mention_but_missing_data_does_not() {
    let warning = "Other matches may exist · unavailable record source · model";
    let (_temp, mut h) = open_question(Some("model"));
    h.get_by_label(warning);
    assert!(h.query_by_label(MODEL).is_none());
    press(&mut h, PAPER);
    h.get_by_label("papers / claims/C-0013.md");
    back(&mut h);
    h.get_by_label(warning);
    press(&mut h, "PL / EN");
    h.get_by_label("Możliwe są inne dopasowania · niedostępne źródło rekordów · model");
    let (_data_temp, h) = open_question(Some("measurements"));
    h.get_by_label("C-0013 · 2 candidates in Relationships");
    assert!(h
        .query_by_label_contains("Other matches may exist")
        .is_none());
}
