//! What one frame costs with each of the heavier views open on the demo lab. The printed numbers
//! are the result (run with `--nocapture`); the limit only catches a real regression.
use eframe::egui::{self, Key, Modifiers};
use egui_kittest::{kittest::Queryable, Harness};
use pulse_ui::PulseApp;
use std::{
    path::Path,
    time::{Duration, Instant},
};

type Window = Harness<'static, PulseApp>;

const FRAMES: usize = 60;
/// Generous for a debug build.
const LIMIT_MS: f64 = 50.0;

/// Panel title and a text that only its content shows.
const PANELS: [(&str, &str); 6] = [
    ("Decisions", "so assessments of checks are not listed"),
    ("To do", "so queued checks are not listed"),
    ("Log", "No time is shown unless one is recorded"),
    ("AI at work", "Compare the experiments"),
    ("Needs attention", "Point S013 is over the limit"),
    ("Check results", "Recomputed from the files"),
];

fn seed() -> Window {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let examples = root.join("docs/examples/experiments");
    let mut mapping: pulse::solution::Mapping =
        serde_json::from_slice(&std::fs::read(examples.join("local.json")).unwrap()).unwrap();
    for entry in mapping.values_mut() {
        entry.path = root.join(&entry.path);
    }
    let map = tempfile::NamedTempFile::new().unwrap();
    serde_json::to_writer(map.as_file(), &mapping).unwrap();
    let mut app = PulseApp::new(None);
    app.open_solution(&examples.join("history.solution.json"), map.path());
    let mut h = Harness::builder()
        .with_size(egui::vec2(1440., 960.))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(30)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    expect(&mut h, "Palette");
    h
}

fn expect(h: &mut Window, text: &str) {
    for _ in 0..400 {
        h.step();
        if h.query_all_by_label_contains(text).next().is_some() {
            h.run();
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("\"{text}\" did not appear");
}

fn palette(h: &mut Window, query: &str) {
    h.key_press_modifiers(Modifiers::COMMAND, Key::P);
    h.run();
    h.event(egui::Event::Text(query.into()));
    h.run();
    h.key_press(Key::Enter);
    h.run();
}

/// Median milliseconds per frame once the view has settled.
fn measure(h: &mut Window, view: &str) -> f64 {
    for _ in 0..30 {
        h.step();
    }
    let mut times: Vec<f64> = (0..FRAMES)
        .map(|_| {
            let start = Instant::now();
            h.step();
            start.elapsed().as_secs_f64() * 1000.0
        })
        .collect();
    times.sort_by(f64::total_cmp);
    let median = times[FRAMES / 2];
    let mean = times.iter().sum::<f64>() / FRAMES as f64;
    println!(
        "frame cost · {view:<16} median {median:7.2} ms · mean {mean:7.2} ms · max {:7.2} ms",
        times[FRAMES - 1]
    );
    median
}

#[test]
fn a_frame_stays_within_its_limit_on_every_heavy_view() {
    let mut measured = Vec::new();

    let mut h = seed();
    measured.push(("start page", measure(&mut h, "start page")));
    palette(&mut h, "C-017");
    expect(&mut h, "Claim tab · C-017@2");
    measured.push(("claim page", measure(&mut h, "claim page")));

    // A second window, so that the panels are not measured together with the claim page.
    let mut h = seed();
    for (panel, shown) in PANELS {
        palette(&mut h, &format!("> Show panel · {panel}"));
        expect(&mut h, shown);
        measured.push((panel, measure(&mut h, panel)));
    }

    let slow: Vec<_> = measured
        .iter()
        .filter(|(_, median)| *median > LIMIT_MS)
        .collect();
    assert!(slow.is_empty(), "over {LIMIT_MS} ms per frame: {slow:?}");
}
