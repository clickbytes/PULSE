#![cfg(windows)]

//! Opt-in Windows process measurements for the headless solution window.
mod menu_line;
use eframe::egui;
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness,
};
use pulse::{
    solution::{digest, relations::EvidenceRole, Mapping, Workspace},
    verification::{
        editorial::{challenges::EditorialCut, EditorialAction, EditorialScope},
        inbox::Inbox,
        Action, Decision, FrozenSample, Outcome, VerificationStore,
    },
};
use pulse_ui::PulseApp;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{
    fmt::Write,
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const ROOT: &str = "PULSE_WINDOW_WORKLOAD_ROOT";
const WORKSPACE: &str = "research.solution.json";
const MAPPING: &str = "local.json";
const CLAIM: &str = "workload/study/papers/claims/C-0159.md";
const CLAIM_LABEL: &str = "C-0159 · Workload study · papers";
const NEEDLE: &str = "Only this authored record has violet latency";
const DOCUMENTS: usize = 160;
const SAMPLES: usize = 6_000;
const VIEWS: usize = 24;
const QUEUED: usize = 160;
const REVIEW: usize = 80;
const ACCEPTED: usize = 80;
const EDITORIAL: usize = 40;
type Window = Harness<'static, PulseApp>;

fn fixture(root: &Path) {
    let papers = root.join("papers/claims");
    let data = root.join("measurements");
    let experiment = root.join("experiment");
    for path in [&papers, &data, &experiment] {
        fs::create_dir_all(path).unwrap();
    }
    let prose = "A synthetic observation is reviewed in relation to its exact recorded scope and the measured response-time series. Średnia i wariancja.\n".repeat(768);
    for id in 0..DOCUMENTS {
        let body = if id + 1 == DOCUMENTS {
            format!("\n{NEEDLE}.\nPrior wording for the designated observation.\n")
        } else {
            String::new()
        };
        let binding = if id + 1 == DOCUMENTS {
            "measurement: measurements/response.samples.json\n"
        } else {
            ""
        };
        fs::write(
            papers.join(format!("C-{id:04}.md")),
            format!("---\nid: C-{id:04}\nkind: claim\ntitle: Generated claim {id:04}\n{binding}---\n\n## Statement\n\n{prose}{body}"),
        ).unwrap();
    }
    fs::write(
        data.join("response.samples.json"),
        br#"{"unit":"ms","threshold":20,"samples":{"A-01":5.2,"A-02":18.4,"A-03":null}}"#,
    )
    .unwrap();
    let mut csv = String::from("id,workload,latency_ms,limit_ms\n");
    let ids = (0..SAMPLES)
        .map(|id| format!("S{id:05}"))
        .collect::<Vec<_>>();
    for (index, id) in ids.iter().enumerate() {
        writeln!(csv, "{id},synthetic,{},7", index % 20).unwrap();
    }
    let views = (0..VIEWS)
        .map(|view| {
            let mut order = ids.clone();
            order.rotate_left(view * 157);
            (format!("scope-{view:02}"), order)
        })
        .collect::<std::collections::BTreeMap<_, _>>();
    let contract = json!({
        "contract":1,"synthetic":true,
        "scope":{"lab":"workload","project":"study"},
        "claim":{"alias":"C-0200","revision":1,"text":"The chosen workloads are within budget."},
        "dataset":{"alias":"D-030","revision":1,"file":"sample.csv","key":"id",
            "sha256":digest(csv.as_bytes()),"required_ids":ids},
        "rule":"budget-v1","unit":"ms","threshold":0,"comparison":"upper",
        "views":views
    });
    fs::write(experiment.join("sample.csv"), csv).unwrap();
    fs::write(experiment.join("manifest.json"), contract.to_string()).unwrap();

    let manifest = json!({
        "formatVersion":1,"framework":"research-boilerplate",
        "labId":"workload","solutionId":"mixed","entry":"study",
        "repositories":[{"id":"papers","name":"Authored claims"},{"id":"measurements","name":"Measurements"},{"id":"experiment","name":"Experiment"}],
        "nodes":[{"id":"study","name":"Workload study","kind":"research","bindings":[
            {"repo":"papers","role":"main","root":"."},
            {"repo":"measurements","role":"data","root":"."},
            {"repo":"experiment","role":"data","root":"."}
        ]}],
        "experiments":[{"id":"budget","node":"study","repo":"experiment","manifest":"manifest.json","dataset":"sample.csv"}],
        "widgets":["overview"]
    }).to_string();
    let mapping: Mapping = serde_json::from_value(json!({
        "papers":{"provider":"folder","path":root.join("papers")},
        "measurements":{"provider":"folder","path":data},
        "experiment":{"provider":"folder","path":experiment}
    }))
    .unwrap();
    fs::write(root.join(WORKSPACE), &manifest).unwrap();
    fs::write(root.join(MAPPING), serde_json::to_vec(&mapping).unwrap()).unwrap();
    let before = Workspace::load(manifest.clone(), &mapping).unwrap();
    assert!(
        before.view.problems.is_empty(),
        "{:?}",
        before.view.problems
    );
    before
        .save_selection(
            &root.join("before.json"),
            true,
            Some(CLAIM.into()),
            Some("A-02".into()),
        )
        .unwrap();
    drop(before);
    let target = papers.join("C-0159.md");
    let body = fs::read_to_string(&target)
        .unwrap()
        .replace("Prior wording", "Current wording");
    fs::write(&target, body).unwrap();
    let after = Workspace::load(manifest, &mapping).unwrap();
    seed_local_work(root, &after);
}

fn seed_local_work(root: &Path, w: &Workspace) {
    let mut store = VerificationStore::open(&root.join("local.sqlite")).unwrap();
    let target = FrozenSample::from_workspace(w, CLAIM, "A-02").unwrap();
    let scope = EditorialScope::from_workspace(w);
    for index in 0..QUEUED + REVIEW + ACCEPTED {
        let Outcome::Queued { task, attempt } = store
            .execute(
                &format!("queue-{index:04}"),
                &Action::Queue {
                    target: Box::new(target.clone()),
                    requested_by: "Fixture operator".into(),
                },
            )
            .unwrap()
        else {
            panic!("expected queued attempt")
        };
        if index < QUEUED {
            continue;
        }
        store
            .execute(
                &format!("run-{index:04}"),
                &Action::Run {
                    task: task.clone(),
                    attempt: attempt.clone(),
                },
            )
            .unwrap();
        let Outcome::Proposed { finding } = store
            .execute(
                &format!("proposal-{index:04}"),
                &Action::Propose {
                    task: task.clone(),
                    attempt: attempt.clone(),
                    author: "Fixture operator".into(),
                },
            )
            .unwrap()
        else {
            panic!("expected a proposed finding")
        };
        if index < QUEUED + REVIEW {
            continue;
        }
        store
            .execute(
                &format!("accept-{index:04}"),
                &Action::Assess {
                    task: task.clone(),
                    attempt: attempt.clone(),
                    finding: finding.id,
                    decision: Decision::Accept,
                    reviewer: "Fixture reviewer".into(),
                    reason: "Synthetic evidence matches the frozen input".into(),
                    record: Default::default(),
                },
            )
            .unwrap();
        if index < QUEUED + REVIEW + ACCEPTED - EDITORIAL {
            continue;
        }
        let finding = store.editorial_candidate(&scope, &task, &attempt).unwrap();
        store
            .execute_editorial(
                &format!("link-{index:04}"),
                &scope,
                Some(w),
                &EditorialAction::Link {
                    finding,
                    role: EvidenceRole::Inconclusive,
                    editor: "Fixture editor".into(),
                    reason: "Synthetic observation has limited scope".into(),
                    occurred_at: None,
                },
            )
            .unwrap();
    }
}

#[test]
#[ignore = "opt-in Windows measurement of local Inbox cut cost"]
fn measure_inbox_cut_cost() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fixture(root);
    let mapping = serde_json::from_slice(&fs::read(root.join(MAPPING)).unwrap()).unwrap();
    let manifest = fs::read_to_string(root.join(WORKSPACE)).unwrap();
    let workspace = Workspace::load(manifest, &mapping).unwrap();
    let store = VerificationStore::open_read_only(&root.join("local.sqlite")).unwrap();
    let warmup = store.inbox_snapshot(&workspace).unwrap();
    let previous = EditorialCut::from_projection(warmup.editorial.as_ref().unwrap()).unwrap();
    assert_eq!(previous.through(), EDITORIAL as u64);

    let mut measurements = Vec::new();
    for _ in 0..7 {
        let started = Instant::now();
        let records = std::hint::black_box(store.inbox_snapshot(&workspace).unwrap());
        let read = started.elapsed();
        let started = Instant::now();
        std::hint::black_box(Inbox::project(&workspace, &records).unwrap());
        let project = started.elapsed();
        let editorial = records.editorial.as_ref().unwrap();
        let started = Instant::now();
        let cut = std::hint::black_box(EditorialCut::from_projection(editorial).unwrap());
        let latest_cut = started.elapsed();
        assert_eq!(cut, previous);

        let started = Instant::now();
        let changes = std::hint::black_box(editorial.challenge_changes(&previous).unwrap());
        let compare = started.elapsed();
        assert_eq!(changes.after, changes.through);
        assert!(changes.rows.is_empty());
        measurements.push([read, project, latest_cut, compare]);
    }
    for (column, stage) in [
        "read local snapshot",
        "project inbox",
        "create latest cut",
        "validate and compare full prefix",
    ]
    .into_iter()
    .enumerate()
    {
        let mut times: Vec<_> = measurements.iter().map(|row| row[column]).collect();
        times.sort_unstable();
        println!(
            "{stage}: min={:.2}ms median={:.2}ms max={:.2}ms",
            millis(times[0]),
            millis(times[times.len() / 2]),
            millis(times[times.len() - 1]),
        );
    }
}

fn epoch_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}

fn millis(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1_000.0
}

#[derive(Debug, Deserialize, Serialize)]
struct Phase {
    name: String,
    started_ms: u64,
    idle_ms: u64,
    ended_ms: u64,
    visible_ms: f64,
    active_steps: usize,
    max_active_step_ms: f64,
    idle_median_step_ms: f64,
    idle_max_step_ms: f64,
}

fn measure(
    h: &mut Window,
    name: &str,
    action: impl FnOnce(&mut Window),
    ready: impl Fn(&Window) -> bool,
) -> Phase {
    let started_ms = epoch_ms();
    let start = Instant::now();
    action(h);
    let mut active_steps = 0;
    let mut max = Duration::ZERO;
    loop {
        let start = Instant::now();
        h.step();
        max = max.max(start.elapsed());
        active_steps += 1;
        if ready(h) {
            break;
        }
        assert!(
            active_steps < 1_000,
            "{name} did not reach its expected UI state"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    let visible_ms = millis(start.elapsed());
    let idle_ms = epoch_ms();
    let mut idle = [Duration::ZERO; 16];
    for step in &mut idle {
        std::thread::sleep(Duration::from_millis(16));
        let start = Instant::now();
        h.step();
        *step = start.elapsed();
    }
    idle.sort_unstable();
    Phase {
        name: name.into(),
        started_ms,
        idle_ms,
        ended_ms: epoch_ms(),
        visible_ms,
        active_steps,
        max_active_step_ms: millis(max),
        idle_median_step_ms: millis(idle[idle.len() / 2]),
        idle_max_step_ms: millis(idle[idle.len() - 1]),
    }
}

fn focus(h: &mut Window, caption: &str, role: Option<egui::accesskit::Role>) {
    h.query_all_by_label(caption)
        .find(|node| role.is_none_or(|role| node.accesskit_node().role() == role))
        .unwrap_or_else(|| panic!("missing {caption}"))
        .focus();
    h.run();
    assert!(
        h.query_all_by_label(caption).any(|node| node.is_focused()),
        "{caption} did not take focus"
    );
}

fn press(h: &mut Window, caption: &str) {
    menu_line::reveal(h, caption);
    focus(h, caption, None);
    h.key_press(egui::Key::Enter);
    h.run();
}

fn text(h: &mut Window, value: &str) {
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.event(egui::Event::Text(value.into()));
}

fn field(h: &mut Window, caption: &str, value: &str) {
    focus(h, caption, Some(egui::accesskit::Role::TextInput));
    text(h, value);
    h.run();
}

#[test]
#[ignore = "child of the isolated Windows window workload test"]
fn window_workload_worker() {
    let Some(root) = std::env::var_os(ROOT).map(PathBuf::from) else {
        return;
    };
    let marker = root.join("observer-ready");
    for _ in 0..1_000 {
        if marker.is_file() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(marker.is_file(), "memory observer never became ready");
    let mut h = Harness::builder()
        .with_size(egui::vec2(1440., 960.))
        .with_max_steps(45)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), PulseApp::new(None));
    let mut phases = vec![
        measure(&mut h, "unmounted window", |_| {}, |_| true),
        measure(
            &mut h,
            "load workspace",
            |h| {
                h.state_mut()
                    .open_solution(&root.join(WORKSPACE), &root.join(MAPPING))
            },
            |h| h.query_by_label("3 of 3 folders found").is_some(),
        ),
    ];
    focus(
        &mut h,
        "Search research",
        Some(egui::accesskit::Role::TextInput),
    );
    phases.push(measure(
        &mut h,
        "first body query",
        |h| text(h, NEEDLE),
        |h| {
            h.query_by_label("Documents · 1").is_some()
                && h.query_all_by_label(CLAIM_LABEL).next().is_some()
        },
    ));
    phases.push(measure(
        &mut h,
        "first exact sample query",
        |h| text(h, "S05999"),
        |h| {
            h.query_by_label("Experiment results · 24").is_some()
                && h.query_by_label("budget · scope-00 · S05999").is_some()
        },
    ));
    phases.push(measure(
        &mut h,
        "second exact sample query",
        |h| text(h, "S00000"),
        |h| h.query_by_label("budget · scope-00 · S00000").is_some(),
    ));
    text(&mut h, NEEDLE);
    for _ in 0..800 {
        h.step();
        if h.query_all_by_label(CLAIM_LABEL).next().is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    phases.push(measure(
        &mut h,
        "open long document",
        |h| {
            h.query_all_by_label(CLAIM_LABEL)
                .next()
                .unwrap()
                .click_accesskit();
        },
        |h| h.query_by_label("papers / claims/C-0159.md").is_some(),
    ));

    press(&mut h, "Setup");
    field(
        &mut h,
        "Snapshot file",
        root.join("before.json").to_str().unwrap(),
    );
    focus(&mut h, "Compare selected document", None);
    phases.push(measure(
        &mut h,
        "compare retained revision",
        |h| h.key_press(egui::Key::Enter),
        |h| {
            h.query_by_label("Document comparison").is_some()
                && h.query_all_by_label_contains("Markdown ·").next().is_some()
        },
    ));

    press(&mut h, "Checks");
    field(
        &mut h,
        "Local SQLite file",
        root.join("local.sqlite").to_str().unwrap(),
    );
    focus(&mut h, "Load tasks", None);
    phases.push(measure(
        &mut h,
        "load check tasks",
        |h| h.key_press(egui::Key::Enter),
        |h| h.query_by_label("task:queue-0000").is_some(),
    ));
    press(&mut h, "Editorial decisions");
    focus(&mut h, "Load editorial history", None);
    phases.push(measure(
        &mut h,
        "load editorial history",
        |h| h.key_press(egui::Key::Enter),
        |h| {
            h.query_by_label("Recorded through · 40 · 40 active")
                .is_some()
        },
    ));
    focus(&mut h, "Load research inbox", None);
    phases.push(measure(
        &mut h,
        "load research inbox",
        |h| h.key_press(egui::Key::Enter),
        |h| {
            h.query_by_label("Decisions · 80").is_some()
                && h.query_by_label("Recorded context · 120").is_some()
        },
    ));
    fs::write(
        root.join("phases.json"),
        serde_json::to_vec(&phases).unwrap(),
    )
    .unwrap();
}

struct MemorySample {
    epoch_ms: u64,
    working: u64,
    private: u64,
    peak_working: u64,
}

fn report(phases: &[Phase], samples: &[MemorySample]) {
    let mib = |bytes| bytes as f64 / (1024.0 * 1024.0);
    for phase in phases {
        let window: Vec<_> = samples
            .iter()
            .filter(|sample| (phase.started_ms..phase.ended_ms).contains(&sample.epoch_ms))
            .collect();
        let mut retained: Vec<_> = window
            .iter()
            .rev()
            .filter(|sample| sample.epoch_ms >= phase.idle_ms)
            .take(5)
            .collect();
        retained.sort_by_key(|sample| sample.private);
        let retained = retained
            .get(retained.len() / 2)
            .unwrap_or_else(|| panic!("insufficient memory samples during {}", phase.name));
        let peak_private = window.iter().map(|sample| sample.private).max().unwrap();
        let peak_working = window.iter().map(|sample| sample.working).max().unwrap();
        let lifetime_peak = window
            .iter()
            .map(|sample| sample.peak_working)
            .max()
            .unwrap();
        eprintln!(
            "{}: visible={:.2}ms frames={} max_step={:.2}ms idle_median={:.2}ms idle_max={:.2}ms samples={} retained_working={:.2}MiB retained_private={:.2}MiB sampled_working_peak={:.2}MiB sampled_private_peak={:.2}MiB os_working_peak={:.2}MiB",
            phase.name, phase.visible_ms, phase.active_steps, phase.max_active_step_ms,
            phase.idle_median_step_ms, phase.idle_max_step_ms, window.len(), mib(retained.working), mib(retained.private),
            mib(peak_working), mib(peak_private), mib(lifetime_peak),
        );
    }
}

#[test]
#[ignore = "opt-in Windows process and headless-frame workload"]
fn measure_mixed_research_window_workload() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fixture(root);
    let child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--ignored",
            "--exact",
            "window_workload_worker",
            "--nocapture",
        ])
        .env(ROOT, root)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let observer = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", r#"
            $ErrorActionPreference = 'Stop'
            $child = [Diagnostics.Process]::GetProcessById([int]$env:PULSE_WORKLOAD_PID)
            $output = [IO.StreamWriter]::new($env:PULSE_WORKLOAD_MEMORY)
            $output.AutoFlush = $true
            try {
                [IO.File]::WriteAllText($env:PULSE_WORKLOAD_READY, '')
                while (!$child.HasExited) {
                    $child.Refresh()
                    try {
                        $row = '{0},{1},{2},{3}' -f [DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds(), $child.WorkingSet64, $child.PrivateMemorySize64, $child.PeakWorkingSet64
                        $output.WriteLine($row)
                    } catch {
                        if ($child.HasExited) { break }
                        throw
                    }
                    [Threading.Thread]::Sleep(12)
                }
            } finally { $output.Dispose() }
        "#])
        .env("PULSE_WORKLOAD_PID", child.id().to_string())
        .env("PULSE_WORKLOAD_MEMORY", root.join("memory.csv"))
        .env("PULSE_WORKLOAD_READY", root.join("observer-ready"))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn().unwrap();
    let output = child.wait_with_output().unwrap();
    let observer = observer.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "benchmark child: {}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        observer.status.success(),
        "observer: {}",
        String::from_utf8_lossy(&observer.stderr)
    );
    let phases: Vec<Phase> =
        serde_json::from_slice(&fs::read(root.join("phases.json")).unwrap()).unwrap();
    let raw = fs::read_to_string(root.join("memory.csv")).unwrap();
    let samples: Vec<_> = raw
        .lines()
        .map(|row| {
            let mut cells = row.split(',').map(|value| value.parse::<u64>().unwrap());
            MemorySample {
                epoch_ms: cells.next().unwrap(),
                working: cells.next().unwrap(),
                private: cells.next().unwrap(),
                peak_working: cells.next().unwrap(),
            }
        })
        .collect();
    assert!(samples
        .iter()
        .all(|sample| sample.working > 0 && sample.private > 0));
    eprintln!(
        "documents={DOCUMENTS} body_bytes={} samples={SAMPLES} views={VIEWS} tasks={} editorial_events={EDITORIAL}",
        (0..DOCUMENTS).map(|id| fs::metadata(root.join(format!("papers/claims/C-{id:04}.md"))).unwrap().len()).sum::<u64>(),
        QUEUED + REVIEW + ACCEPTED,
    );
    report(&phases, &samples);
}
