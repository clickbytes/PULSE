//! What a frame of the claim page costs, at rest and while it scrolls, on the sample project and
//! on a larger one. A measurement, run on an optimized build and read by a person:
//! `cargo test -p pulse-ui --release --test claim_page_cost -- --ignored --nocapture`.
//! `PULSE_COST_THEME=<profile.json>` measures in another theme. A time includes the tessellation,
//! which the harness does not do by itself.
use eframe::egui::{self, Key, Modifiers};
use egui_kittest::{kittest::Queryable, Harness};
use pulse_ui::PulseApp;
use std::{
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

type Window = Harness<'static, PulseApp>;

const FRAMES: usize = 120;
/// Several thousand samples, and records that name the claim.
const SAMPLES: usize = 4001;
const RECORDS: usize = 200;

/// A size of the large project, which a person can set to see what a cost grows with.
fn size(name: &str, usual: usize) -> usize {
    std::env::var(name).map_or(usual, |set| set.parse().unwrap())
}

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// The sample project with `SAMPLES` points in its seed experiment, `RECORDS` records that name
/// the claim and a long statement. Returns the solution and the map of its folders.
fn larger(root: &Path, to: &Path) -> (PathBuf, PathBuf) {
    let samples = size("PULSE_COST_SAMPLES", SAMPLES);
    let records = size("PULSE_COST_RECORDS", RECORDS);
    let sha = |text: &str| pulse::pins::sha256_hex(text.as_bytes());
    let seed = to.join("seed");
    copy(&root.join("fixtures/seed"), &seed);
    copy(&root.join("fixtures/synapse"), &to.join("synapse"));
    let mut csv = String::from("id,s,observed,grid\n");
    let step = 0.04 / (samples - 1) as f64;
    let ids: Vec<String> = (0..samples).map(|i| format!("S{i:03}")).collect();
    for (i, id) in ids.iter().enumerate() {
        let s = -0.02 + step * i as f64;
        // One point in fifty is over the limit of 0.2%.
        let residual = if i % 50 == 13 {
            0.0034
        } else {
            0.001 * (s * 300.0).sin()
        };
        let observed = s.exp() * (1.0 + residual);
        // Every other point is also in the coarse view.
        let grid = if i % 2 == 0 { "both" } else { "fine" };
        csv.push_str(&format!("{id},{s},{observed},{grid}\n"));
    }
    fs::write(seed.join("seed.csv"), &csv).unwrap();
    let manifest = fs::read_to_string(seed.join("manifest.json")).unwrap();
    let mut manifest: serde_json::Value = serde_json::from_str(&manifest).unwrap();
    manifest["claim"]["text"] = "For every s of the restricted interval the absolute relative \
        error against exp(s) is at most 0.2%, whatever the order of the evaluation. "
        .repeat(12)
        .into();
    manifest["dataset"]["sha256"] = sha(&csv).into();
    manifest["dataset"]["required_ids"] = ids.clone().into();
    manifest["views"]["coarse"] = ids.iter().step_by(2).cloned().collect::<Vec<_>>().into();
    manifest["views"]["fine"] = ids.clone().into();
    manifest["grid"]["step"] = step.into();
    let manifest = serde_json::to_string(&manifest).unwrap();
    fs::write(seed.join("manifest.json"), &manifest).unwrap();
    fs::create_dir_all(seed.join("notes")).unwrap();
    for i in 0..records {
        let text = format!(
            "# Note {i}\n\nThis record names claim C-017@2.\n\n{}",
            "Words of an ordinary record about the measurement. ".repeat(20)
        );
        fs::write(seed.join(format!("notes/note-{i:03}.md")), text).unwrap();
    }
    let examples = root.join("docs/examples/experiments");
    let solution = fs::read_to_string(examples.join("history.solution.json")).unwrap();
    let mut solution: serde_json::Value = serde_json::from_str(&solution).unwrap();
    let history = &mut solution["experiments"][0]["history"];
    history["contract_sha256"] = sha(&manifest).into();
    history["dataset_sha256"] = sha(&csv).into();
    let file = to.join("large.solution.json");
    fs::write(&file, serde_json::to_vec(&solution).unwrap()).unwrap();
    let map = to.join("local.json");
    let mapping = serde_json::json!({
        "seed-data": {"provider": "folder", "path": seed},
        "synapse-data": {"provider": "folder", "path": to.join("synapse")},
    });
    fs::write(&map, serde_json::to_vec(&mapping).unwrap()).unwrap();
    (file, map)
}

fn sample(root: &Path, to: &Path) -> (PathBuf, PathBuf) {
    let examples = root.join("docs/examples/experiments");
    let mut mapping: pulse::solution::Mapping =
        serde_json::from_slice(&fs::read(examples.join("local.json")).unwrap()).unwrap();
    for entry in mapping.values_mut() {
        entry.path = root.join(&entry.path);
    }
    let map = to.join("sample.json");
    fs::write(&map, serde_json::to_vec(&mapping).unwrap()).unwrap();
    (examples.join("history.solution.json"), map)
}

fn expect(h: &mut Window, text: &str) {
    for _ in 0..4000 {
        h.step();
        if h.query_all_by_label_contains(text).next().is_some() {
            h.run();
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("\"{text}\" did not appear");
}

fn claim_page(solution: &Path, map: &Path) -> Window {
    let mut app = PulseApp::new(None);
    app.open_solution(solution, map);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1440., 900.))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(30)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    expect(&mut h, "Palette");
    h.key_press_modifiers(Modifiers::COMMAND, Key::P);
    h.run();
    h.event(egui::Event::Text("C-017".into()));
    h.run();
    h.key_press(Key::Enter);
    h.run();
    expect(&mut h, "Claim tab · C-017@2");
    // The claim of SEED: a data set that was refused would leave the one of SYNAPSE.
    expect(&mut h, "SEED › Claim C-017");
    h
}

/// Median and 90th percentile of the frames, in milliseconds, and the passes a frame took.
fn measure(h: &mut Window, scrolling: bool) -> (f64, f64, f64) {
    h.hover_at(egui::pos2(700.0, 400.0));
    for _ in 0..30 {
        h.step();
    }
    let passes = h.ctx.cumulative_pass_nr();
    let mut times: Vec<f64> = (0..FRAMES)
        .map(|frame| {
            if scrolling {
                // Down and up again, so the page never stands at its end.
                let way = if (frame / 20) % 2 == 0 { -1.0 } else { 1.0 };
                h.event(egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0.0, way * 60.0),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Unknown,
                    modifiers: Modifiers::NONE,
                });
            }
            let start = Instant::now();
            h.step();
            let shapes = h.output().shapes.clone();
            std::hint::black_box(h.ctx.tessellate(shapes, 1.0));
            start.elapsed().as_secs_f64() * 1000.0
        })
        .collect();
    let passes = (h.ctx.cumulative_pass_nr() - passes) as f64 / FRAMES as f64;
    times.sort_by(f64::total_cmp);
    (times[FRAMES / 2], times[FRAMES * 9 / 10], passes)
}

#[test]
#[ignore = "a measurement for a person to read, on an optimized build"]
fn what_a_frame_of_the_claim_page_costs() {
    if let Ok(profile) = std::env::var("PULSE_COST_THEME") {
        let text = fs::read_to_string(profile).unwrap();
        pulse_ui::theme::set(pulse_ui::theme::Theme::from_json(&text).unwrap());
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let temp = tempfile::tempdir().unwrap();
    for (project, (solution, map)) in [
        ("sample", sample(&root, temp.path())),
        ("large", larger(&root, temp.path())),
    ] {
        let mut h = claim_page(&solution, &map);
        for (state, scrolling) in [("rest", false), ("scroll", true)] {
            let (median, high, passes) = measure(&mut h, scrolling);
            println!("cost {project} {state} median {median:.3} p90 {high:.3} passes {passes:.2}");
        }
        let chrome = pulse_ui::theme::CHROME();
        let shapes = h.output().shapes.len();
        println!("about {project} shapes {shapes} chrome {chrome:?}");
    }
}
