use pulse::solution::{digest, Mapping, Provider, Receipt, Workspace};
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
};

const RAW: &str = include_str!("../docs/examples/solution/research.solution.json");
const CLAIM: &str = "lab-01/latency/papers/claims/C-0013.md";
const OTHER: &str = "lab-01/replication/model/study/claims/C-0013.md";
const SERIES: &str = "series/a/latency.samples.json";
const MEASUREMENT: &[u8] =
    include_bytes!("../docs/examples/solution/measurements/series/a/latency.samples.json");

struct Demo {
    root: tempfile::TempDir,
    map: Mapping,
}

impl Demo {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/examples/solution");
        for path in [
            "papers/claims/C-0013.md",
            "papers/questions/Q-0001.md",
            "model/study/claims/C-0013.md",
            "measurements/series/a/latency.samples.json",
        ] {
            let target = root.path().join(path);
            fs::create_dir_all(target.parent().unwrap()).unwrap();
            fs::copy(fixtures.join(path), target).unwrap();
        }
        let mut map: Mapping =
            serde_json::from_str(include_str!("../docs/examples/solution/local.json")).unwrap();
        for (repo, local) in &mut map {
            local.path = root.path().join(repo);
        }
        Self { root, map }
    }

    fn load(&self) -> Workspace {
        Workspace::load(RAW.into(), &self.map).unwrap()
    }

    fn archive(&self, stamp: &str) -> PathBuf {
        self.root.path().join("old.json.files").join(stamp)
    }

    fn prior(&self) -> PathBuf {
        self.root.path().join("old.json")
    }

    fn same(&self, current: &Workspace, key: &str, sample: Option<&str>) -> Value {
        equivalent(current, &self.prior(), &self.map, key, sample).unwrap()
    }
}

fn equivalent(
    current: &Workspace,
    receipt: &Path,
    map: &Mapping,
    key: &str,
    sample: Option<&str>,
) -> Result<Value, String> {
    let before = Workspace::reopen(receipt, map);
    let full = before
        .as_ref()
        .map_err(ToString::to_string)
        .and_then(|before| {
            current
                .compare_document(before, key, sample)
                .map_err(|error| error.to_string())
        })
        .map(|report| serde_json::to_value(report).unwrap());
    let narrowed = current
        .compare_document_receipt_with(receipt, key, sample, |_| Ok(map))
        .map(|result| {
            assert_eq!(result.session, before.as_ref().unwrap().receipt.session);
            serde_json::to_value(result.diff).unwrap()
        })
        .map_err(|error| error.to_string());
    assert_eq!(narrowed, full);
    narrowed
}

#[test]
fn selected_retained_comparison_preserves_exact_scopes_fields_and_sample_states() {
    let demo = Demo::new();
    demo.load()
        .save_selection(&demo.prior(), true, Some(OTHER.into()), None)
        .unwrap();
    let claim = demo.map["papers"].path.join("claims/C-0013.md");
    let raw = fs::read_to_string(&claim).unwrap();
    fs::write(
        &claim,
        format!(
            "{}\nLater document wording.\n",
            raw.replace("status: proposed", "status: reviewed")
        ),
    )
    .unwrap();
    let series = demo.map["measurements"].path.join(SERIES);
    let mut changed: Value = serde_json::from_slice(MEASUREMENT).unwrap();
    changed["samples"]["A-02"] = json!(40.0);
    changed["samples"].as_object_mut().unwrap().remove("A-03");
    fs::write(series, changed.to_string()).unwrap();
    let current = demo.load();
    let value = demo.same(&current, CLAIM, Some("A-02"));
    assert_eq!(
        value["before"]["state"]["measurement"]["sample"]["value"],
        18.4
    );
    assert_eq!(
        value["after"]["state"]["measurement"]["sample"]["value"],
        40.0
    );
    assert_eq!(value["markdown"]["changed"], true);
    assert_eq!(value["fields"]["changed"], 1);
    let null = demo.same(&current, CLAIM, Some("A-03"));
    assert_eq!(
        null["before"]["state"]["measurement"]["sample"]["status"],
        "null"
    );
    assert_eq!(
        null["after"]["state"]["measurement"]["sample"]["status"],
        "absent"
    );
    let no_sample = demo.same(&current, CLAIM, None);
    assert_eq!(
        no_sample["before"]["state"]["measurement"]["threshold"],
        20.0
    );
    assert_eq!(no_sample["sample_comparison"], "not_requested");
    assert_eq!(
        demo.same(&current, OTHER, None)["markdown"]["changed"],
        false
    );
    fs::remove_file(claim).unwrap();
    let removed = demo.same(&demo.load(), CLAIM, None);
    assert_eq!(removed["after"]["state"]["reason"], "file_absent");
    assert_eq!(removed["markdown"]["changed"], true);
}

#[test]
fn archive_damage_never_turns_a_missing_preview_into_absence_or_new_bytes() {
    let demo = Demo::new();
    let current = demo.load();
    current.save(&demo.prior(), true).unwrap();
    let original = demo.same(&current, CLAIM, Some("A-02"));
    let receipt = Receipt::read(&demo.prior()).unwrap();
    let other_stamp = &receipt.versions["model"].files["study/claims/C-0013.md"];
    fs::remove_file(demo.archive(&other_stamp.hash)).unwrap();
    assert!(Workspace::reopen(&demo.prior(), &demo.map)
        .unwrap()
        .view
        .unavailable
        .contains_key("model"));
    assert_eq!(demo.same(&current, CLAIM, Some("A-02")), original);

    let other_file = demo.archive(&receipt.versions["papers"].files["questions/Q-0001.md"].hash);
    let original_content = fs::read(&other_file).unwrap();
    fs::write(
        &other_file,
        b"damaged unrelated file in requested repository",
    )
    .unwrap();
    let damaged_repo = demo.same(&current, CLAIM, Some("A-02"));
    assert_eq!(damaged_repo["before"]["state"]["status"], "unavailable");
    assert!(damaged_repo["markdown"].is_null());
    fs::write(other_file, original_content).unwrap();

    let archived_sample = demo.archive(&digest(MEASUREMENT));
    fs::remove_file(&archived_sample).unwrap();
    let mut newer: Value = serde_json::from_slice(MEASUREMENT).unwrap();
    newer["samples"]["A-02"] = json!(40.0);
    fs::write(
        demo.map["measurements"].path.join(SERIES),
        newer.to_string(),
    )
    .unwrap();
    let updated = demo.same(&demo.load(), CLAIM, Some("A-02"));
    assert_eq!(
        updated["before"]["state"]["measurement"]["status"],
        "unavailable"
    );
    assert_eq!(
        updated["before"]["state"]["measurement"]["source"]["hash"],
        digest(MEASUREMENT)
    );
    assert_eq!(
        updated["after"]["state"]["measurement"]["sample"]["value"],
        40.0
    );
    assert_eq!(updated["sample_comparison"], "unavailable");
}

#[test]
fn original_receipt_selection_and_full_fallback_are_still_validated() {
    let demo = Demo::new();
    let current = demo.load();
    current
        .save_selection(&demo.prior(), true, Some(CLAIM.into()), Some("A-02".into()))
        .unwrap();
    let mut receipt: Value = serde_json::from_slice(&fs::read(demo.prior()).unwrap()).unwrap();
    receipt["sample"] = json!("absent");
    fs::write(demo.prior(), serde_json::to_vec(&receipt).unwrap()).unwrap();
    assert!(equivalent(&current, &demo.prior(), &demo.map, OTHER, None)
        .unwrap_err()
        .contains("receipt sample not found"));
    receipt["versions"]["model"]["revision"] = json!(format!("sha256:{}", "0".repeat(64)));
    fs::write(demo.prior(), serde_json::to_vec(&receipt).unwrap()).unwrap();
    assert!(equivalent(&current, &demo.prior(), &demo.map, CLAIM, None)
        .unwrap_err()
        .contains("folder inventory digest mismatch"));

    let plain = demo.root.path().join("plain.json");
    current
        .save_selection(&plain, false, Some(CLAIM.into()), None)
        .unwrap();
    assert_eq!(
        equivalent(&current, &plain, &demo.map, CLAIM, None).unwrap()["before"]["state"]["status"],
        "present"
    );
    fs::write(
        demo.map["papers"].path.join("claims/C-0013.md"),
        b"newer file",
    )
    .unwrap();
    assert_eq!(
        equivalent(&demo.load(), &plain, &demo.map, CLAIM, None).unwrap()["before"]["state"]
            ["status"],
        "unavailable"
    );

    let experiments: Mapping =
        serde_json::from_str(include_str!("../docs/examples/experiments/local.json")).unwrap();
    let workspace = Workspace::load(
        include_str!("../docs/examples/experiments/research.solution.json").into(),
        &experiments,
    )
    .unwrap();
    let experiment_receipt = demo.root.path().join("experiment.json");
    workspace
        .save_experiment_selection(&experiment_receipt, true, "seed-grid", "fine", "S013")
        .unwrap();
    let comparison = equivalent(
        &workspace,
        &experiment_receipt,
        &Mapping::new(),
        "demo/seed/seed-data/claims/C-0013.md",
        None,
    )
    .unwrap();
    assert_eq!(comparison["before"]["state"]["reason"], "file_absent");
}

#[test]
fn retained_receipt_with_git_reads_the_pinned_commit_through_full_fallback() {
    let mut demo = Demo::new();
    demo.map.get_mut("papers").unwrap().provider = Provider::Git;
    let repo = &demo.map["papers"].path;
    let git = |args: &[&str]| {
        let output = std::process::Command::new("git")
            .current_dir(repo)
            .args([
                "-c",
                "core.hooksPath=.git/disabled-hooks",
                "-c",
                "core.autocrlf=false",
                "-c",
                "user.name=Compare fixture",
                "-c",
                "user.email=compare@example.invalid",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .env("GIT_ALLOW_PROTOCOL", "")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    };
    git(&["init", "-q"]);
    git(&["add", "--", "."]);
    git(&["commit", "-q", "-m", "original fixture"]);
    demo.load()
        .save_selection(&demo.prior(), true, Some(CLAIM.into()), Some("A-02".into()))
        .unwrap();
    let claim = repo.join("claims/C-0013.md");
    let prior = fs::read_to_string(&claim).unwrap();
    fs::write(&claim, format!("{prior}\nNew fixture wording.\n")).unwrap();
    git(&["add", "--", "claims/C-0013.md"]);
    git(&["commit", "-q", "-m", "updated fixture"]);
    let latest = demo.load();
    let compared = demo.same(&latest, CLAIM, Some("A-02"));
    assert_eq!(compared["markdown"]["changed"], true);
    assert_eq!(compared["before"]["location"]["provider"], "git");
    assert_ne!(
        compared["before"]["location"]["revision"],
        compared["after"]["location"]["revision"]
    );
    let unmounted = equivalent(&latest, &demo.prior(), &Mapping::new(), CLAIM, None).unwrap();
    assert_eq!(unmounted["before"]["state"]["status"], "unavailable");
}

#[test]
fn same_study_aliases_remain_scoped_by_root_and_overlapping_bindings_are_rejected() {
    let demo = Demo::new();
    let papers = &demo.map["papers"].path;
    for (root, label) in [
        ("primary", "Exact source"),
        ("backup", "Different alias occurrence"),
    ] {
        let claims = papers.join(root).join("claims");
        fs::create_dir_all(&claims).unwrap();
        fs::write(
            claims.join("C-0013.md"),
            format!("---\nid: C-0013\ntitle: {label}\n---\n\n## Statement\n\n{label}.\n"),
        )
        .unwrap();
    }
    let mut raw: Value = serde_json::from_str(RAW).unwrap();
    let bindings = raw["nodes"][1]["bindings"].as_array_mut().unwrap();
    bindings[0]["root"] = json!("primary");
    bindings.push(json!({"repo":"papers", "role":"records", "root":"backup"}));
    let current = Workspace::load(raw.to_string(), &demo.map).unwrap();
    let key = "lab-01/latency/papers/primary/claims/C-0013.md";
    let alias = "lab-01/latency/papers/backup/claims/C-0013.md";
    current
        .save_selection(&demo.prior(), true, Some(alias.into()), None)
        .unwrap();
    let result = demo.same(&current, key, None);
    assert_eq!(
        result["before"]["location"]["path"],
        "primary/claims/C-0013.md"
    );
    assert_eq!(result["before"]["state"]["alias"], "C-0013");
    assert_ne!(
        result["before"]["location"]["hash"],
        current.receipt.versions["papers"].files["backup/claims/C-0013.md"].hash
    );
    raw["nodes"][1]["bindings"][0]["root"] = json!(".");
    let raw = raw.to_string();
    let mut receipt: Value = serde_json::from_slice(&fs::read(demo.prior()).unwrap()).unwrap();
    receipt["manifest_hash"] = json!(digest(raw.as_bytes()));
    receipt["manifest"] = json!(raw);
    fs::write(demo.prior(), serde_json::to_vec(&receipt).unwrap()).unwrap();
    assert!(equivalent(&current, &demo.prior(), &demo.map, key, None)
        .unwrap_err()
        .contains("overlapping bindings"));
}

#[test]
#[ignore = "opt-in warm retained archive comparison timing"]
fn retained_compare_warm_timing() {
    let demo = Demo::new();
    let papers = demo.map["papers"].path.join("claims");
    let prose = "A synthetic observation is reviewed in relation to its exact recorded scope and the measured response-time series. Średnia i wariancja.\n".repeat(768);
    let mut bytes = 0;
    for index in 200..360 {
        let id = format!("C-{index:04}");
        let raw = format!("---\nid: {id}\ntitle: Generated {id}\n---\n\n## Statement\n\n{prose}");
        bytes += raw.len();
        fs::write(papers.join(format!("{id}.md")), raw).unwrap();
    }
    let captured = demo.load();
    captured
        .save_selection(&demo.prior(), true, Some(CLAIM.into()), Some("A-02".into()))
        .unwrap();
    drop(captured);
    let file = papers.join("C-0013.md");
    let text = fs::read_to_string(&file).unwrap();
    fs::write(file, format!("{text}\nCurrent wording.\n")).unwrap();
    let latest = demo.load();
    let expected = demo.same(&latest, CLAIM, Some("A-02"));
    let path = demo.prior();
    let full = || {
        let old = Workspace::reopen(&path, &demo.map).unwrap();
        latest.compare_document(&old, CLAIM, Some("A-02")).unwrap()
    };
    let narrow = || {
        latest
            .compare_document_receipt_with(&path, CLAIM, Some("A-02"), |_| Ok(&demo.map))
            .unwrap()
            .diff
    };
    let time = |run: &dyn Fn() -> pulse::solution::compare::DocumentComparison| {
        let start = std::time::Instant::now();
        let comparison = run();
        let elapsed = start.elapsed().as_secs_f64() * 1_000.;
        assert_eq!(serde_json::to_value(comparison).unwrap(), expected);
        elapsed
    };
    let (mut full_ms, mut narrow_ms) = (Vec::new(), Vec::new());
    for index in 0..7 {
        if index % 2 == 0 {
            full_ms.push(time(&full));
            narrow_ms.push(time(&narrow));
        } else {
            narrow_ms.push(time(&narrow));
            full_ms.push(time(&full));
        }
    }
    full_ms.sort_by(f64::total_cmp);
    narrow_ms.sort_by(f64::total_cmp);
    println!("generated_markdown_bytes={bytes} repeats=7 full_ms={full_ms:.2?} narrow_ms={narrow_ms:.2?}");
}
