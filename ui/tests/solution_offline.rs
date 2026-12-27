//! A13 local window exercise in isolated child processes.
mod menu_line;
use eframe::egui::{self, accesskit::Role};
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness,
};
use pulse::{
    record,
    solution::{digest, Receipt},
    verification::{Decision, VerificationStore},
};
use pulse_ui::PulseApp;
use serde_json::json;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant},
};

const ROOT: &str = "PULSE_A13_WINDOW_ROOT";
const PHASE: &str = "PULSE_A13_WINDOW_PHASE";
const CLAIM: &str = "offline/study/papers/claims/C-0001.md";
const CLAIM_ROW: &str = "C-0001 · Offline study · papers";
const SERIES: &str = "data/latency.samples.json";
const ORIGINAL: &[u8] = br#"{"unit":"ms","threshold":20,"samples":{"A-02":18.4,"A-03":null}}"#;
const EDITED: &[u8] = br#"{"unit":"ms","threshold":20,"samples":{"A-02":24.7,"A-03":null}}"#;
type Window = Harness<'static, PulseApp>;

fn fixture(root: &Path) {
    for folder in [
        "empty",
        "profile",
        "scratch",
        "papers/claims",
        "measurements/data",
    ] {
        fs::create_dir_all(root.join(folder)).unwrap();
    }
    fs::write(
        root.join("papers/claims/C-0001.md"),
        format!("---\nid: C-0001\ntitle: Offline claim\nmeasurement: measurements/{SERIES}\n---\n\n## Statement\n\nThe copied series describes response time.\n"),
    ).unwrap();
    fs::write(root.join("measurements").join(SERIES), ORIGINAL).unwrap();
    let manifest = json!({
        "formatVersion": 1, "framework":"research-boilerplate",
        "labId":"offline", "solutionId":"window", "entry":"study",
        "repositories":[{"id":"papers","name":"Folder records"},{"id":"measurements","name":"Folder data"}],
        "nodes":[{"id":"study","name":"Offline study","kind":"research",
            "bindings":[{"repo":"papers","role":"main","root":"."},
                        {"repo":"measurements","role":"data","root":"data"}]
        }]
    });
    let mapping = json!({
        "papers":{"provider":"folder","path":root.join("papers")},
        "measurements":{"provider":"folder","path":root.join("measurements")}
    });
    fs::write(root.join("solution.json"), manifest.to_string()).unwrap();
    fs::write(root.join("mapping.json"), mapping.to_string()).unwrap();
}

fn run_child(root: &Path, phase: &str, marker: &str) {
    let empty = root.join("empty");
    let profile = root.join("profile");
    let scratch = root.join("scratch");
    let mut child = Command::new(std::env::current_exe().unwrap());
    child
        .args([
            "--ignored",
            "--exact",
            "offline_window_worker",
            "--nocapture",
        ])
        .env_clear()
        .current_dir(&empty)
        .env(ROOT, root)
        .env(PHASE, phase)
        .env("PATH", &empty)
        .env("HOME", &profile)
        .env("USERPROFILE", &profile)
        .env("APPDATA", &profile)
        .env("LOCALAPPDATA", &profile)
        .env("XDG_CONFIG_HOME", &profile)
        .env("TEMP", &scratch)
        .env("TMP", &scratch)
        .env("TMPDIR", &scratch);
    #[cfg(windows)]
    if let Some(system_root) = std::env::var_os("SystemRoot") {
        child.env("SystemRoot", system_root);
    }
    let start = Instant::now();
    let output = child.output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    if !output.status.success() || !stdout.contains(marker) {
        let stderr = String::from_utf8_lossy(&output.stderr);
        panic!(
            "{phase} child failed ({}):\n{}\n{}",
            output.status,
            stdout.chars().take(2400).collect::<String>(),
            stderr.chars().take(2400).collect::<String>()
        );
    }
    eprintln!("{phase} isolated child completed in {:?}", start.elapsed());
}

fn build(app: PulseApp) -> Window {
    let mut h = Harness::builder()
        .with_size(egui::vec2(1366., 900.))
        .with_max_steps(45)
        .with_accessibility_check(true)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    settle(&mut h);
    h
}

fn settle(h: &mut Window) {
    h.run_steps(3);
    for _ in 0..800 {
        h.step();
        if h.query_by_label("Reading…").is_none() {
            h.run();
            if h.query_by_label("Reading…").is_none() {
                return;
            }
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("worker did not finish")
}

fn press(h: &mut Window, caption: &str) {
    menu_line::reveal(h, caption);
    h.query_all_by_label(caption)
        .find(|node| node.accesskit_node().role() != Role::Label)
        .unwrap_or_else(|| panic!("action unavailable: {caption}"))
        .focus();
    h.run();
    assert!(
        h.query_all_by_label(caption).any(|node| node.is_focused()),
        "{caption} did not receive focus"
    );
    h.key_press(egui::Key::Enter);
    settle(h);
}

fn input(h: &mut Window, name: &str, text: &str) {
    h.query_all_by_label(name)
        .find(|node| {
            matches!(
                node.accesskit_node().role(),
                Role::TextInput | Role::MultilineTextInput
            )
        })
        .unwrap_or_else(|| panic!("editor unavailable: {name}"))
        .focus();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.event(egui::Event::Text(text.into()));
    h.run();
}

fn pin_label(h: &Window, prefix: &str) -> String {
    h.query_all_by_label_contains(prefix)
        .find(|node| node.accesskit_node().role() != Role::Label)
        .and_then(|node| node.accesskit_node().label())
        .unwrap_or_else(|| panic!("missing action containing {prefix}"))
}

/// A fresh window opens on its Start tab; the research records are the view behind it.
fn close_start(h: &mut Window) {
    assert!(h.query_by_label("Tab · Start").is_some());
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::W);
    settle(h);
    assert!(h.query_by_label("Tab · Start").is_none());
}

fn original_sample(h: &Window) {
    assert!(h
        .query_by_label("Selected sample  ·  A-02  ·  18.4 ms")
        .is_some());
}

fn live(root: &Path, git_negative: bool) {
    let mut app = PulseApp::with_state(None, Some(root.join("window-state.json")));
    app.open_solution(&root.join("solution.json"), &root.join("mapping.json"));
    let mut h = build(app);
    if git_negative {
        assert!(h.query_by_label("2 of 3 folders found").is_some());
        assert!(h
            .query_all_by_label_contains("Git executable unavailable")
            .next()
            .is_some());
        press(&mut h, "Research");
    }
    close_start(&mut h);
    press(&mut h, CLAIM_ROW);
    press(&mut h, "Samples · absolute magnitude");
    assert!(h.query_all_by_label_contains("A-03").any(|row| row
        .accesskit_node()
        .label()
        .is_some_and(|label| label.contains("missing"))));
    press(&mut h, "A-02  ·  18.4 ms");
    original_sample(&h);
    if git_negative {
        println!("optional Git explicitly unavailable; local sample readable");
        return;
    }

    press(&mut h, "Draft claim");
    press(&mut h, "Attach sample · A-02");
    for (field, value) in [
        ("Claim ID · C-0000", "C-0002"),
        ("Title", "A scoped draft"),
        ("Statement", "Review latency on the sampled workload."),
        ("Quantifier", "The captured point"),
        ("Scope", "Offline copied measurement"),
        ("Criterion", "Compare latency with 20 ms"),
    ] {
        input(&mut h, field, value);
    }
    press(&mut h, "Preview claim");
    assert!(h.query_by_label("Markdown preview").is_some());
    let draft = root.join("C-0002.md");
    input(
        &mut h,
        "External file path · C-0002.md",
        draft.to_str().unwrap(),
    );
    press(&mut h, "Confirm export");
    let exported = fs::read_to_string(&draft).unwrap();
    assert_eq!(
        record::parse("claims", "C-0002", &exported)
            .unwrap()
            .status(),
        Some("draft")
    );
    assert!(exported.contains(CLAIM));
    assert!(!root.join("papers/claims/C-0002.md").exists());
    press(&mut h, "Setup");
    let receipt = root.join("confirmed.json");
    input(&mut h, "Snapshot file", receipt.to_str().unwrap());
    let keep = pin_label(&h, "Keep folder bytes");
    press(&mut h, &keep);
    press(&mut h, "Confirm visit on save");
    press(&mut h, "Save new snapshot");
    let pinned = Receipt::read(&receipt).unwrap();
    assert!(pinned.retained);
    assert_eq!(pinned.selected.as_deref(), Some(CLAIM));
    assert_eq!(pinned.sample.as_deref(), Some("A-02"));
    assert_eq!(
        pinned.versions["measurements"].files[SERIES].hash,
        digest(ORIGINAL)
    );

    press(&mut h, "Checks");
    let db = root.join("checks.sqlite");
    input(&mut h, "Local SQLite file", db.to_str().unwrap());
    input(&mut h, "Your name", "Local reviewer");
    for action in [
        "Queue sample check",
        "Run check",
        "Propose finding",
        "Load research inbox",
    ] {
        press(&mut h, action);
    }
    assert!(h.query_by_label("Decisions · 1").is_some());
    let review = pin_label(&h, "Review finding · task:");
    press(&mut h, &review);
    assert!(h.query_by_label("Verification attempt").is_some());
    press(&mut h, "Open in checks");
    input(&mut h, "Review reason", "Checked the frozen value and unit");
    press(&mut h, "Accept finding");
    assert!(h
        .query_by_label("Accepted · Local reviewer · Checked the frozen value and unit")
        .is_some());
    h.state_mut().save_now();

    fs::write(root.join("measurements").join(SERIES), EDITED).unwrap();
    press(&mut h, "Research");
    press(&mut h, "Refresh · F5");
    press(&mut h, "Offline study");
    assert!(h.query_by_label("Since confirmed visit").is_some());
    assert_eq!(Receipt::read(&receipt).unwrap(), pinned);
    println!("offline live draft, confirmed visit, measurement and inbox review complete");
}

fn retained(root: &Path) {
    let mut h = build(PulseApp::with_state(
        None,
        Some(root.join("fresh-state.json")),
    ));
    press(&mut h, "Research solution…");
    input(
        &mut h,
        "Snapshot file",
        root.join("confirmed.json").to_str().unwrap(),
    );
    press(&mut h, "Reopen snapshot");
    assert!(h.query_by_label("Historical snapshot").is_some());
    // The menu is where a draft would be offered.
    h.get_by_label("More").click();
    h.run();
    h.get_by_label("Projects");
    assert!(h.query_by_label("Draft claim").is_none());
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(h.query_by_label("2 of 2 folders found").is_some());
    if h.query_by_label("Selected sample  ·  A-02  ·  18.4 ms")
        .is_none()
    {
        press(&mut h, "Samples · absolute magnitude");
    }
    original_sample(&h);
    press(&mut h, "Checks");
    assert!(h.query_by_label("Load research inbox").is_none());
    input(
        &mut h,
        "Local SQLite file",
        root.join("checks.sqlite").to_str().unwrap(),
    );
    press(&mut h, "Load tasks");
    assert!(h
        .query_by_label("Accepted · Local reviewer · Checked the frozen value and unit")
        .is_some());
    press(&mut h, "Show pinned sample");
    original_sample(&h);
    println!("offline retained sample and acceptance restored in fresh profile");
}

#[test]
#[ignore = "child of the isolated A13 window tests"]
fn offline_window_worker() {
    let root = PathBuf::from(std::env::var_os(ROOT).expect("isolated child root"));
    assert_eq!(
        PathBuf::from(std::env::var_os("PATH").unwrap()),
        root.join("empty")
    );
    assert_eq!(
        std::env::current_dir().unwrap().canonicalize().unwrap(),
        root.join("empty").canonicalize().unwrap()
    );
    assert!(fs::read_dir(root.join("empty")).unwrap().next().is_none());
    for credential in [
        "OPENAI_API_KEY",
        "ANTHROPIC_API_KEY",
        "GH_TOKEN",
        "GITHUB_TOKEN",
        "SSH_AUTH_SOCK",
    ] {
        assert!(std::env::var_os(credential).is_none());
    }
    match std::env::var(PHASE).unwrap().as_str() {
        "live" => live(&root, false),
        "retained" => retained(&root),
        "git" => live(&root, true),
        other => panic!("unrecognized test phase {other}"),
    }
}

#[test]
fn local_window_edits_and_reviews_then_reopens_without_live_sources() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    fixture(root);
    run_child(
        root,
        "live",
        "offline live draft, confirmed visit, measurement and inbox review complete",
    );
    let saved = fs::read_to_string(root.join("window-state.json")).unwrap();
    assert!(!saved.contains("checks.sqlite"));
    assert!(saved.contains("confirmed.json"));
    let database = root.join("checks.sqlite");
    let history = || {
        VerificationStore::open_read_only(&database)
            .unwrap()
            .tasks()
            .unwrap()
    };
    let before = history();
    assert_eq!(before.len(), 1);
    assert_eq!(before[0].target.sample(), "A-02");
    assert_eq!(
        before[0].attempts[0].observation.as_ref().unwrap().value,
        Some(18.4)
    );
    assert_eq!(
        before[0].attempts[0].assessment.as_ref().unwrap().decision,
        Decision::Accept
    );
    for source in [
        "papers/claims/C-0001.md",
        "measurements/data/latency.samples.json",
        "mapping.json",
        "solution.json",
    ] {
        fs::remove_file(root.join(source)).unwrap();
    }
    run_child(
        root,
        "retained",
        "offline retained sample and acceptance restored in fresh profile",
    );
    assert_eq!(before, history());
}

#[cfg(windows)]
fn git_from_pre_path_directory() -> bool {
    let app = std::env::current_exe().unwrap();
    let Some(windows) = std::env::var_os("SystemRoot").map(PathBuf::from) else {
        return true;
    };
    [
        app.parent().unwrap().to_owned(),
        windows.join("System32"),
        windows.join("System"),
        windows,
    ]
    .iter()
    .any(|dir| dir.join("git.exe").is_file())
}

#[test]
fn optional_git_unavailable_leaves_folder_measurement_operable() {
    #[cfg(windows)]
    if git_from_pre_path_directory() {
        eprintln!("optional Git negative case skipped: a Windows search fallback contains Git");
        return;
    }
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    fixture(root);
    let manifest = root.join("solution.json");
    let mut definition: serde_json::Value =
        serde_json::from_slice(&fs::read(&manifest).unwrap()).unwrap();
    definition["repositories"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id":"optional","name":"Optional Git source"}));
    definition["nodes"][0]["bindings"]
        .as_array_mut()
        .unwrap()
        .push(json!({"repo":"optional","role":"reference","root":"."}));
    fs::write(&manifest, definition.to_string()).unwrap();
    let mapping = root.join("mapping.json");
    let mut local: serde_json::Value =
        serde_json::from_slice(&fs::read(&mapping).unwrap()).unwrap();
    local["optional"] = json!({"provider":"git","path":root.join("empty")});
    fs::write(&mapping, local.to_string()).unwrap();
    run_child(
        root,
        "git",
        "optional Git explicitly unavailable; local sample readable",
    );
}
