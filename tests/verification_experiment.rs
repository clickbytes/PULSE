use pulse::{
    rules::{Method, SampleInput},
    solution::{digest, Local, Mapping, Provider, Workspace},
    verification::{
        handoff::HandoffAction, Action, CheckResult, Decision, FrozenSample, Outcome,
        VerificationStore,
    },
};
use serde_json::{json, Value};
use std::{fs, path::Path, process::Command};

const SOLUTION: &str = include_str!("../docs/examples/experiments/research.solution.json");
const SEED: &str = include_str!("../fixtures/seed/seed.csv");
const SYNAPSE: &str = include_str!("../fixtures/synapse/synapse.csv");
const SEED_CONTRACT: &str = include_str!("../fixtures/seed/manifest.json");
const SYNAPSE_CONTRACT: &str = include_str!("../fixtures/synapse/manifest.json");

fn copies(root: &Path) -> Mapping {
    let mut mapping = Mapping::new();
    for (name, data, manifest) in [
        ("seed", SEED, SEED_CONTRACT),
        ("synapse", SYNAPSE, SYNAPSE_CONTRACT),
    ] {
        let path = root.join(name);
        fs::create_dir_all(&path).unwrap();
        fs::write(path.join(format!("{name}.csv")), data).unwrap();
        fs::write(path.join("manifest.json"), manifest).unwrap();
        mapping.insert(
            format!("{name}-data"),
            Local {
                provider: Provider::Folder,
                path,
            },
        );
    }
    mapping
}

fn queue(store: &mut VerificationStore, id: &str, target: FrozenSample) -> (String, String) {
    match store
        .execute(
            id,
            &Action::Queue {
                target: Box::new(target),
                requested_by: "Requested".into(),
            },
        )
        .unwrap()
    {
        Outcome::Queued { task, attempt } => (task, attempt),
        other => panic!("unexpected queue outcome {other:?}"),
    }
}

fn revise(mapping: &Mapping, name: &str, csv: &str, threshold: f64) {
    let root = &mapping[&format!("{name}-data")].path;
    let file = root.join("manifest.json");
    let mut contract: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    contract["dataset"]["sha256"] = json!(digest(csv.as_bytes()));
    contract["dataset"]["revision"] = json!(2);
    contract["threshold"] = json!(threshold);
    fs::write(root.join(format!("{name}.csv")), csv).unwrap();
    fs::write(file, contract.to_string()).unwrap();
}

fn seed_values_at(s013: f64, s003: f64) -> String {
    SEED.lines()
        .map(|line| {
            if line.starts_with("S013,") || line.starts_with("S003,") {
                let columns: Vec<_> = line.split(',').collect();
                let observed = if columns[0] == "S013" { s013 } else { s003 };
                format!("{},{},{observed},{}", columns[0], columns[1], columns[3])
            } else {
                line.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

#[test]
fn cli_queue_and_repeat_use_retained_experiment_inputs_after_anomaly_moves() {
    let temp = tempfile::tempdir().unwrap();
    let map = copies(temp.path());
    let original = Workspace::load(SOLUTION.into(), &map).unwrap();
    let receipt = temp.path().join("seed-captured.json");
    let db = temp.path().join("checks.sqlite");
    let frozen = FrozenSample::from_experiment(&original, "seed-grid", "fine", "S013").unwrap();
    let evidence = frozen.experiment().unwrap();
    assert_eq!(evidence.selection.identity, "physics/seed/D-031@1#S013");
    assert_eq!(evidence.selection.claim.alias, "C-017");
    assert_eq!(evidence.selection.claim.revision, 2);
    assert_eq!(evidence.coverage.samples, 17);
    assert_eq!(evidence.coverage.grid_points_declared, Some(17));
    assert_eq!(
        evidence.dataset_input.revision,
        evidence.selection.source_revision
    );
    assert_eq!(evidence.dataset_input.hash, digest(SEED.as_bytes()));
    assert!(matches!(evidence.input(), SampleInput::Exponential { s, .. } if s == 0.0125));
    assert!(frozen.document_key().is_none());
    assert!(FrozenSample::from_experiment(&original, "seed-grid", "coarse", "S013").is_err());
    original
        .save_experiment_selection(&receipt, true, "seed-grid", "fine", "S013")
        .unwrap();
    revise(
        &map,
        "seed",
        &seed_values_at(0.0125_f64.exp(), (-0.0125_f64).exp() * 1.0034),
        0.2,
    );
    let newer = Workspace::load(SOLUTION.into(), &map).unwrap();
    assert!(!frozen.matches_workspace(&newer));
    assert_eq!(
        newer.view.experiments["seed-grid"].evaluation.views["fine"].exceedances,
        [3]
    );
    let replay = Workspace::reopen(&receipt, &Mapping::new()).unwrap();
    assert!(frozen.matches_workspace(&replay));
    assert_eq!(FrozenSample::from_receipt(&replay).unwrap(), frozen);

    let args = [
        "verify",
        "queue",
        db.to_str().unwrap(),
        "--id",
        "queue-1",
        "--receipt",
        receipt.to_str().unwrap(),
        "--actor",
        "Requester",
    ];
    let output = Command::new(env!("CARGO_BIN_EXE_pulse"))
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let queued: Value = serde_json::from_slice(&output.stdout).unwrap();
    let task = queued["task"].as_str().unwrap().to_owned();
    let attempt = queued["attempt"].as_str().unwrap().to_owned();
    let mut store = VerificationStore::open(&db).unwrap();
    assert_eq!(store.task(&task).unwrap().unwrap().target, frozen);
    let run = Action::Run {
        task: task.clone(),
        attempt: attempt.clone(),
    };
    let finished = store.execute("run-1", &run).unwrap();
    let Outcome::Finished { observation } = &finished else {
        panic!("expected observation")
    };
    assert_eq!(observation.method, Some(Method::ExpV1));
    assert_eq!(observation.result, CheckResult::AboveThreshold);
    assert_eq!(observation.threshold, 0.2);
    assert_eq!(observation.unit, "percent");
    assert!((observation.value.unwrap() - 0.34).abs() < 1e-9);
    assert_eq!(store.execute("run-1", &run).unwrap(), finished);
    let Outcome::Proposed { finding } = store
        .execute(
            "propose",
            &Action::Propose {
                task: task.clone(),
                attempt: attempt.clone(),
                author: "Analyst".into(),
            },
        )
        .unwrap()
    else {
        panic!("expected proposal")
    };
    store
        .execute(
            "accept",
            &Action::Assess {
                task: task.clone(),
                attempt: attempt.clone(),
                finding: finding.id,
                decision: Decision::Accept,
                reviewer: "Reviewer".into(),
                reason: "Examined the original residual.".into(),
                record: Default::default(),
            },
        )
        .unwrap();
    store
        .execute_handoff(
            "enable",
            &original,
            &HandoffAction::SetEnabled {
                enabled: true,
                actor: "Operator".into(),
            },
        )
        .unwrap();
    let error = store
        .execute_handoff(
            "send",
            &original,
            &HandoffAction::Propose {
                task: task.clone(),
                attempt: attempt.clone(),
                recipient: "synapse".into(),
                purpose: "Independent check".into(),
                author: "Operator".into(),
                forward_from: None,
            },
        )
        .unwrap_err();
    assert!(error.0.contains("unavailable for experiment checks"));
    assert!(store.exchange(&original).unwrap().records.is_empty());

    drop(store);
    let mut store = VerificationStore::open(&db).unwrap();
    let Outcome::Queued { attempt: retry, .. } = store
        .execute(
            "retry",
            &Action::Retry {
                task: task.clone(),
                attempt,
                requested_by: "Requester".into(),
            },
        )
        .unwrap()
    else {
        panic!("expected a new attempt")
    };
    let rechecked = store
        .execute(
            "run-2",
            &Action::Run {
                task: task.clone(),
                attempt: retry,
            },
        )
        .unwrap();
    assert_eq!(finished, rechecked);
    assert_eq!(store.task(&task).unwrap().unwrap().attempts.len(), 2);

    let archive_blob = temp
        .path()
        .join("seed-captured.json.files")
        .join(&evidence.dataset_input.hash);
    fs::remove_file(archive_blob).unwrap();
    let unavailable = Workspace::reopen(&receipt, &map).unwrap();
    assert!(FrozenSample::from_receipt(&unavailable)
        .unwrap_err()
        .0
        .contains("unavailable"));
    let rejected = Command::new(env!("CARGO_BIN_EXE_pulse"))
        .args(args)
        .output()
        .unwrap();
    assert!(!rejected.status.success());
    assert!(rejected.stdout.is_empty());
}

#[test]
fn negative_observations_follow_the_method_not_the_magnitude_alone() {
    let temp = tempfile::tempdir().unwrap();
    let map = copies(temp.path());
    revise(
        &map,
        "seed",
        &seed_values_at(0.0125_f64.exp() * 0.9966, (-0.0125_f64).exp()),
        0.2,
    );
    let under_budget = SYNAPSE.replace("S013,small,4,5", "S013,small,4,25");
    revise(&map, "synapse", &under_budget, 2.);
    let workspace = Workspace::load(SOLUTION.into(), &map).unwrap();
    let mut store = VerificationStore::open(&temp.path().join("policy.sqlite")).unwrap();
    for (id, method, view, expected, result) in [
        (
            "seed-grid",
            Method::ExpV1,
            "fine",
            -0.34,
            CheckResult::AboveThreshold,
        ),
        (
            "synapse-budget",
            Method::BudgetV1,
            "all",
            -21.,
            CheckResult::AtOrBelowThreshold,
        ),
    ] {
        let target = FrozenSample::from_experiment(&workspace, id, view, "S013").unwrap();
        let (task, attempt) = queue(&mut store, id, target);
        let Outcome::Finished { observation } = store
            .execute(&format!("run-{id}"), &Action::Run { task, attempt })
            .unwrap()
        else {
            panic!("expected observation")
        };
        assert_eq!(observation.method, Some(method));
        assert_eq!(observation.result, result);
        let signed = observation.value.unwrap();
        assert!((signed - expected).abs() < 1e-9);
        assert!(signed < 0.);
        assert!(signed.abs() > observation.threshold);
    }
}

#[test]
fn legacy_measurement_receipt_reuses_the_original_sqlite_command_identity() {
    let temp = tempfile::tempdir().unwrap();
    let manifest = include_str!("../docs/examples/solution/research.solution.json");
    let map: Mapping =
        serde_json::from_str(include_str!("../docs/examples/solution/local.json")).unwrap();
    let workspace = Workspace::load(manifest.into(), &map).unwrap();
    let document = "lab-01/latency/papers/claims/C-0013.md";
    let receipt_path = temp.path().join("legacy.json");
    workspace
        .save_selection(
            &receipt_path,
            true,
            Some(document.into()),
            Some("A-02".into()),
        )
        .unwrap();
    let receipt: Value = serde_json::from_slice(&fs::read(&receipt_path).unwrap()).unwrap();
    assert!(receipt.get("experiment_selection").is_none());
    let reopened = Workspace::reopen(&receipt_path, &Mapping::new()).unwrap();
    let legacy_target = FrozenSample::from_receipt(&reopened).unwrap();
    assert_eq!(legacy_target.document_key(), Some(document));
    assert!(legacy_target.method().is_none());

    // Encode the field order and shape used by the original untagged measurement payload.
    let prior_input = |repo: &str, path: &str| {
        let version = &workspace.receipt.versions[repo];
        let stamp = &version.files[path];
        format!(
            r#"{{"repository":{},"path":{},"revision":{},"hash":{},"bytes":{}}}"#,
            json!(repo),
            json!(path),
            json!(version.revision),
            json!(stamp.hash),
            stamp.bytes
        )
    };
    let inputs = format!(
        r#"{{"lab":"lab-01","solution":"sol-01","manifest_hash":{},"document":{},"document_input":{},"measurement":{},"sample":"A-02","value_bits":{},"threshold_bits":{},"unit":"ms","policy":"sample-threshold/1"}}"#,
        json!(workspace.receipt.manifest_hash),
        json!(document),
        prior_input("papers", "claims/C-0013.md"),
        prior_input("measurements", "series/a/latency.samples.json"),
        18.4_f64.to_bits(),
        20_f64.to_bits(),
    );
    let hash = digest(inputs.as_bytes());
    assert_eq!(legacy_target.hash(), hash);
    let target = format!(r#"{{"inputs":{inputs},"hash":"{hash}"}}"#);
    let old_task = format!(
        r#"{{"id":"task:older","target":{target},"attempts":[{{"id":"attempt:older","requested_by":"Requested","observation":null,"finding":null,"assessment":null}}]}}"#
    );
    let old_request = format!(r#"{{"kind":"queue","target":{target},"requested_by":"Requested"}}"#);
    let db = temp.path().join("legacy.sqlite");
    drop(VerificationStore::open(&db).unwrap());
    let raw = rusqlite::Connection::open(&db).unwrap();
    raw.execute(
        "INSERT INTO verification_tasks (id, state) VALUES ('task:older', ?)",
        [&old_task],
    )
    .unwrap();
    raw.execute(
        "INSERT INTO verification_commands (id, request, outcome) VALUES ('older', ?, ?)",
        [
            old_request.as_str(),
            r#"{"kind":"queued","task":"task:older","attempt":"attempt:older"}"#,
        ],
    )
    .unwrap();
    drop(raw);
    let mut store = VerificationStore::open(&db).unwrap();
    let (task, attempt) = queue(&mut store, "older", legacy_target);
    assert_eq!(store.tasks().unwrap().len(), 1);
    let Outcome::Finished { observation } = store
        .execute("legacy-run", &Action::Run { task, attempt })
        .unwrap()
    else {
        panic!("expected legacy observation")
    };
    assert_eq!(observation.value, Some(18.4));
    assert_eq!(observation.result, CheckResult::AtOrBelowThreshold);
    assert!(serde_json::to_value(observation)
        .unwrap()
        .get("method")
        .is_none());
}
