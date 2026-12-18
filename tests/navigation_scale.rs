use pulse::{
    command::{ExperimentFocus, Navigate, Navigation},
    solution::{digest, Mapping, Workspace},
};
use serde_json::json;
use std::{
    fmt::Write,
    fs,
    hint::black_box,
    mem::size_of,
    path::Path,
    time::{Duration, Instant},
};

const ROWS: usize = 50_000;
const STEPS: usize = 50_000;
const TRIALS: usize = 200;

fn fixture(root: &Path, rows: usize) -> (String, Mapping, usize, usize) {
    let mut csv = String::from("id,workload,latency_ms,limit_ms\n");
    let ids = (0..rows)
        .map(|row| format!("S{row:05}"))
        .collect::<Vec<_>>();
    for (row, id) in ids.iter().enumerate() {
        writeln!(csv, "{id},synthetic,{},5", row % 12).unwrap();
    }
    let manifest = json!({
        "contract": 1,
        "synthetic": true,
        "scope": {"lab":"scale","project":"study"},
        "claim": {"alias":"C-017","revision":1,"text":"Workloads stay within their latency budget."},
        "dataset": {"alias":"D-031","revision":1,"file":"sample.csv","key":"id",
                    "sha256":digest(csv.as_bytes()),"required_ids":ids},
        "rule":"budget-v1","unit":"ms","threshold":0,"comparison":"upper",
        "views":{"all":ids,"prefix":&ids[..rows/2]}
    }).to_string();
    fs::write(root.join("manifest.json"), &manifest).unwrap();
    fs::write(root.join("sample.csv"), &csv).unwrap();
    let solution = json!({
        "formatVersion":1,"framework":"research-boilerplate",
        "labId":"scale","solutionId":"navigation","entry":"study",
        "repositories":[{"id":"data","name":"Synthetic data"}],
        "nodes":[{"id":"study","name":"Study","kind":"research",
            "bindings":[{"repo":"data","role":"main","root":"."},{"repo":"data","role":"data","root":"."}]}],
        "experiments":[{"id":"budget","node":"study","repo":"data",
                        "manifest":"manifest.json","dataset":"sample.csv"}]
    }).to_string();
    let mapping =
        serde_json::from_value(json!({"data":{"provider":"folder","path":root}})).unwrap();
    (solution, mapping, manifest.len(), csv.len())
}

fn select(view: &str, sample: &str) -> Navigate {
    Navigate::Experiment {
        node: "study".into(),
        focus: ExperimentFocus {
            id: "budget".into(),
            view: view.into(),
            sample: Some(sample.into()),
            rank: None,
        },
    }
}

fn lookup(w: &Workspace, view: &str, sample: &str, rank: Option<usize>) -> (Duration, Duration) {
    let mut nav = Navigation::default();
    let mut elapsed = Vec::with_capacity(TRIALS);
    for _ in 0..TRIALS {
        let command = select(view, sample);
        let start = Instant::now();
        nav.apply(w, command).unwrap();
        elapsed.push(start.elapsed());
        assert_eq!(
            black_box(&nav.current.experiment).as_ref().unwrap().rank,
            rank
        );
    }
    elapsed.sort_unstable();
    (
        elapsed[TRIALS / 2],
        elapsed[(TRIALS * 95).div_ceil(100) - 1],
    )
}

fn history_lower_bound(nav: &Navigation) -> usize {
    let entries = [&nav.history, &nav.forward];
    let slots = entries.iter().map(|list| list.capacity()).sum::<usize>();
    let strings = entries
        .into_iter()
        .flatten()
        .map(|location| {
            let optional = |text: &Option<String>| text.as_ref().map_or(0, String::capacity);
            location.node.capacity()
                + optional(&location.document)
                + optional(&location.sample)
                + location.experiment.as_ref().map_or(0, |exp| {
                    exp.id.capacity() + exp.view.capacity() + optional(&exp.sample)
                })
        })
        .sum::<usize>();
    slots * size_of::<pulse::command::Location>() + strings
}

#[test]
#[ignore = "opt-in 50k-row navigation workload"]
fn full_and_hidden_experiment_navigation_on_fifty_thousand_rows() {
    let temp = tempfile::tempdir().unwrap();
    let (manifest, mapping, contract_bytes, csv_bytes) = fixture(temp.path(), ROWS);
    let start = Instant::now();
    let workspace = Workspace::load(manifest.clone(), &mapping).unwrap();
    let cold_load = start.elapsed();
    assert_eq!(
        workspace.view.experiments["budget"].evaluation.views["all"]
            .ids
            .len(),
        ROWS
    );
    eprintln!(
        "rows={ROWS} contract_bytes={contract_bytes} csv_bytes={csv_bytes} workspace_load={cold_load:?}"
    );
    for (view, sample, rank) in [
        ("all", "S00000", Some(0)),
        ("all", "S25000", Some(25_000)),
        ("all", "S49999", Some(49_999)),
        ("prefix", "S49999", None),
    ] {
        let (median, p95) = lookup(&workspace, view, sample, rank);
        eprintln!("lookup view={view} sample={sample} rank={rank:?} median={median:?} p95={p95:?}");
    }

    let mut nav = Navigation::default();
    nav.apply(&workspace, Navigate::Node("study".into()))
        .unwrap();
    let initial = nav.current.clone();
    let start = Instant::now();
    for i in 0..STEPS - 2 {
        let sample = if i.is_multiple_of(2) {
            "S00000"
        } else {
            "S00001"
        };
        nav.apply(&workspace, select("all", sample)).unwrap();
    }
    nav.apply(&workspace, select("all", "S49999")).unwrap();
    let visible = nav.current.clone();
    assert_eq!(visible.experiment.as_ref().unwrap().rank, Some(49_999));
    nav.apply(&workspace, select("prefix", "S49999")).unwrap();
    let hidden = nav.current.clone();
    let focus = hidden.experiment.as_ref().unwrap();
    assert_eq!(focus.sample.as_deref(), Some("S49999"));
    assert_eq!(focus.visible_sample(), None);
    assert_eq!(nav.history.len(), STEPS);
    let build = start.elapsed();

    nav.apply(&workspace, Navigate::Back).unwrap();
    assert_eq!(nav.current, visible);
    nav.apply(&workspace, Navigate::Forward).unwrap();
    assert_eq!(nav.current, hidden);
    let start = Instant::now();
    for _ in 0..STEPS {
        nav.apply(&workspace, Navigate::Back).unwrap();
    }
    let back = start.elapsed();
    assert_eq!(nav.current, initial);
    assert_eq!(nav.forward.len(), STEPS);
    let start = Instant::now();
    for _ in 0..STEPS {
        nav.apply(&workspace, Navigate::Forward).unwrap();
    }
    let forward = start.elapsed();
    assert_eq!(nav.current, hidden);
    assert_eq!(nav.history.len(), STEPS);
    let lower_bound = history_lower_bound(&nav);
    let reloaded = Workspace::load(manifest.clone(), &mapping).unwrap();
    let start = Instant::now();
    assert!(nav.reconcile(&workspace, &reloaded).is_empty());
    let refresh = start.elapsed();
    assert_eq!(nav.current, hidden);

    fs::write(
        temp.path().join("unrelated.md"),
        "new captured source revision",
    )
    .unwrap();
    let changed = Workspace::load(manifest, &mapping).unwrap();
    let start = Instant::now();
    let missing = nav.reconcile(&reloaded, &changed);
    let invalidation = start.elapsed();
    assert!(missing
        .iter()
        .any(|message| message.contains("Experiment revision unavailable")));
    assert!(nav.current.experiment.is_none());
    assert!(nav.history.is_empty());
    assert!(nav.forward.is_empty());
    assert_eq!(nav.history.capacity(), 0);
    assert_eq!(nav.forward.capacity(), 0);
    eprintln!(
        "history_steps={STEPS} build={build:?} back={back:?} forward={forward:?} unchanged_refresh={refresh:?} changed_refresh={invalidation:?} pre_refresh_memory_lower_bytes={lower_bound} history_slots_after_clear={} forward_slots_after_clear={}",
        nav.history.capacity(), nav.forward.capacity(),
    );
}

#[test]
fn navigation_reclaims_only_discarded_capacity() {
    let temp = tempfile::tempdir().unwrap();
    let (manifest, mapping, _, _) = fixture(temp.path(), 4);
    fs::write(temp.path().join("notes.md"), "A separate document").unwrap();
    let workspace = Workspace::load(manifest.clone(), &mapping).unwrap();
    let mut nav = Navigation::default();
    nav.apply(&workspace, Navigate::Node("study".into()))
        .unwrap();
    let study = nav.current.clone();
    nav.apply(&workspace, select("all", "S00000")).unwrap();
    nav.apply(&workspace, select("all", "S00003")).unwrap();
    let second = nav.current.clone();
    nav.history.reserve(200);
    nav.forward.reserve(200);
    let reserved = (nav.history.capacity(), nav.forward.capacity());
    nav.apply(&workspace, Navigate::Back).unwrap();
    let first = nav.current.clone();
    nav.apply(&workspace, Navigate::Forward).unwrap();
    assert_eq!(nav.current, second);
    nav.apply(&workspace, Navigate::Back).unwrap();
    assert_eq!(nav.current, first);
    assert_eq!((nav.history.capacity(), nav.forward.capacity()), reserved);
    nav.apply(&workspace, select("all", "S00000")).unwrap();
    assert_eq!(nav.forward.as_slice(), [second]);
    assert_eq!(nav.forward.capacity(), reserved.1);
    assert!(nav.reconcile(&workspace, &workspace).is_empty());
    assert_eq!((nav.history.capacity(), nav.forward.capacity()), reserved);

    nav.apply(&workspace, select("prefix", "S00003")).unwrap();
    assert!(nav.forward.is_empty());
    assert_eq!(nav.forward.capacity(), 0);
    assert_eq!(nav.history.capacity(), reserved.0);
    nav.apply(&workspace, Navigate::Back).unwrap();
    assert_eq!(nav.current, first);
    assert!(!nav.forward.is_empty());
    let scratch = nav.forward.capacity();
    nav.apply(&workspace, select("all", "S00002")).unwrap();
    assert!(nav.forward.is_empty());
    assert_eq!(nav.forward.capacity(), scratch);

    nav.apply(
        &workspace,
        Navigate::Document("scale/study/data/notes.md".into()),
    )
    .unwrap();
    let document = nav.current.clone();
    fs::write(temp.path().join("unrelated.md"), "changed source revision").unwrap();
    let updated = Workspace::load(manifest, &mapping).unwrap();
    assert!(!nav.reconcile(&workspace, &updated).is_empty());
    assert_eq!(nav.history.as_slice(), std::slice::from_ref(&study));
    assert!(nav.history.capacity() < reserved.0);
    assert_eq!(nav.current, document);
    nav.apply(&updated, Navigate::Back).unwrap();
    assert_eq!(nav.current, study);
    nav.apply(&updated, Navigate::Forward).unwrap();
    assert_eq!(nav.current, document);
}
