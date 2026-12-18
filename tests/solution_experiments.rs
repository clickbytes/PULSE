use pulse::{
    rules::{Method, SampleInput},
    solution::{digest, Local, Manifest, Mapping, Provider, Workspace},
};
use serde_json::{json, Value};
use std::{fs, path::Path};

const SEED: &str = include_str!("../fixtures/seed/seed.csv");
const SYNAPSE: &str = include_str!("../fixtures/synapse/synapse.csv");
const SEED_CONTRACT: &str = include_str!("../fixtures/seed/manifest.json");
const SYNAPSE_CONTRACT: &str = include_str!("../fixtures/synapse/manifest.json");

fn declaration() -> Value {
    let node = |name| {
        json!({
            "id": name, "name": name, "kind": "research",
            "bindings": [
                {"repo": "bundles", "role": "main", "root": name},
                {"repo": "bundles", "role": "data", "root": name}
            ]
        })
    };
    json!({
        "formatVersion": 1, "framework": "research-boilerplate", "labId": "local",
        "solutionId": "bundle-display", "entry": "overview",
        "repositories": [{"id": "bundles", "name": "Captured experiments"}],
        "nodes": [
            {"id": "overview", "name": "Experiments", "kind": "group", "children": ["seed", "synapse"]},
            node("seed"), node("synapse")
        ],
        "experiments": [
            {"id": "seed-result", "node": "seed", "repo": "bundles", "manifest": "seed/manifest.json", "dataset": "seed/seed.csv"},
            {"id": "synapse-result", "node": "synapse", "repo": "bundles", "manifest": "synapse/manifest.json", "dataset": "synapse/synapse.csv"}
        ]
    })
}

fn folder(root: &Path) -> Mapping {
    for (name, csv, contract) in [
        ("seed", SEED, SEED_CONTRACT),
        ("synapse", SYNAPSE, SYNAPSE_CONTRACT),
    ] {
        let directory = root.join(name);
        fs::create_dir_all(&directory).unwrap();
        fs::write(directory.join(format!("{name}.csv")), csv).unwrap();
        fs::write(directory.join("manifest.json"), contract).unwrap();
        fs::write(directory.join("expected.json"), "not consulted").unwrap();
    }
    Mapping::from([(
        "bundles".into(),
        Local {
            provider: Provider::Folder,
            path: root.to_owned(),
        },
    )])
}

#[test]
fn captures_both_policies_with_signed_values_and_scoped_samples() {
    let temp = tempfile::tempdir().unwrap();
    let w = Workspace::load(declaration().to_string(), &folder(temp.path())).unwrap();
    assert!(w.view.experiment_problems.is_empty());
    assert!(
        w.view.series.is_empty(),
        "rule bundles must not become threshold-check series"
    );
    let seed = &w.view.experiments["seed-result"];
    let syn = &w.view.experiments["synapse-result"];
    assert_eq!((&seed.repo[..], &seed.node[..]), ("bundles", "seed"));
    assert_eq!(seed.manifest.hash, digest(SEED_CONTRACT.as_bytes()));
    assert_eq!(seed.dataset.hash, seed.evaluation.dataset.sha256);
    assert_eq!(seed.evaluation.dataset.alias, syn.evaluation.dataset.alias);
    assert_eq!(seed.evaluation.claim.alias, syn.evaluation.claim.alias);
    assert_eq!(seed.evaluation.claim.revision, 2);
    assert_eq!(seed.evaluation.method, Method::ExpV1);
    assert_eq!(seed.evaluation.method.unit(), "percent");
    assert_eq!(seed.evaluation.method.comparison(), "absolute");
    assert_eq!(seed.evaluation.threshold, 0.2);
    let coarse = &seed.evaluation.views["coarse"];
    let fine = &seed.evaluation.views["fine"];
    assert_eq!(coarse.coverage.samples, 9);
    assert_eq!(coarse.coverage.grid_points_declared, Some(17));
    assert_eq!(coarse.coverage.grid_points_in_view, Some(9));
    assert!((coarse.max_abs - 0.16).abs() < 1e-9);
    assert!(coarse.exceedances.is_empty());
    assert!(!coarse.ids.iter().any(|id| id == "S013"));
    assert_eq!(fine.coverage.samples, 17);
    assert_eq!(fine.exceedances, [13]);
    assert_eq!(fine.ids[13], "S013");
    let seed_row = &seed.evaluation.samples["S013"];
    assert!(matches!(seed_row.input, SampleInput::Exponential {s, ..} if s == 0.0125));
    assert!((seed_row.value - 0.34).abs() < 1e-9);
    assert_eq!(seed_row.identity, "physics/seed/D-031@1#S013");
    assert!(seed_row.exceeds);

    assert_eq!(syn.evaluation.method, Method::BudgetV1);
    assert_eq!(syn.evaluation.method.unit(), "ms");
    assert_eq!(syn.evaluation.method.comparison(), "upper");
    assert_eq!(syn.evaluation.threshold, 0.);
    assert_eq!(syn.evaluation.views["all"].exceedances, [2]);
    assert_eq!(syn.evaluation.views["all"].ids[2], "S002");
    assert_eq!(syn.evaluation.samples["S002"].value, 4.);
    let syn_row = &syn.evaluation.samples["S013"];
    assert!(matches!(
        syn_row.input,
        SampleInput::Budget {
            latency_ms: 4.,
            limit_ms: 5.
        }
    ));
    assert_eq!(syn_row.value, -1.);
    assert!(!syn_row.exceeds);
    assert_eq!(syn_row.identity, "systems/synapse/D-031@1#S013");
}

#[test]
fn retained_experiment_replays_the_old_anomaly_after_source_revision_changes() {
    let tmp = tempfile::tempdir().unwrap();
    let repository = tmp.path().join("source");
    let mapping = folder(&repository);
    let raw = declaration().to_string();
    let original = Workspace::load(raw.clone(), &mapping).unwrap();
    let receipt = tmp.path().join("recorded");
    original.save(&receipt, true).unwrap();

    let changed = SEED
        .lines()
        .map(|line| {
            let columns: Vec<_> = line.split(',').collect();
            let value = match columns[0] {
                "S013" => 0.0125_f64.exp(),
                "S003" => (-0.0125_f64).exp() * 1.0034,
                _ => return line.to_owned(),
            };
            format!("{},{},{},{}", columns[0], columns[1], value, columns[3])
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    let mut contract: Value = serde_json::from_str(SEED_CONTRACT).unwrap();
    contract["dataset"]["sha256"] = json!(digest(changed.as_bytes()));
    contract["dataset"]["revision"] = json!(2);
    fs::write(repository.join("seed/seed.csv"), &changed).unwrap();
    fs::write(repository.join("seed/manifest.json"), contract.to_string()).unwrap();

    let fresh = Workspace::load(raw, &mapping).unwrap();
    let fresh = &fresh.view.experiments["seed-result"];
    let replay = Workspace::reopen(&receipt, &Mapping::new()).unwrap();
    let historic = &replay.view.experiments["seed-result"];
    assert_eq!(fresh.evaluation.dataset.revision, 2);
    assert_eq!(fresh.evaluation.views["fine"].exceedances, [3]);
    assert!(!fresh.evaluation.samples["S013"].exceeds);
    assert_eq!(historic.evaluation.dataset.revision, 1);
    assert_eq!(historic.evaluation.views["fine"].exceedances, [13]);
    assert!(historic.evaluation.samples["S013"].exceeds);
    assert_ne!(fresh.dataset.hash, historic.dataset.hash);
    assert_ne!(fresh.manifest.hash, historic.manifest.hash);
    assert_eq!(
        serde_json::to_value(historic).unwrap(),
        serde_json::to_value(&original.view.experiments["seed-result"]).unwrap()
    );
}

#[test]
fn invalid_or_unmapped_rule_bundles_stay_unavailable() {
    let tmp = tempfile::tempdir().unwrap();
    let map = folder(tmp.path());
    let path = tmp.path().join("seed/manifest.json");

    let mut manifest = declaration();
    manifest["experiments"][0]["dataset"] = json!("synapse/synapse.csv");
    assert!(Manifest::parse(&manifest.to_string()).is_err());
    manifest = declaration();
    manifest["experiments"][0]["id"] = json!("synapse-result");
    assert!(Manifest::parse(&manifest.to_string()).is_err());
    manifest = declaration();
    manifest["experiments"][0]["manifest"] = json!("seed/../synapse/manifest.json");
    assert!(Manifest::parse(&manifest.to_string()).is_err());

    let raw = declaration().to_string();
    for bad_path in ["../synapse/synapse.csv", "different.csv"] {
        let mut contract: Value = serde_json::from_str(SEED_CONTRACT).unwrap();
        contract["dataset"]["file"] = json!(bad_path);
        fs::write(&path, contract.to_string()).unwrap();
        let workspace = Workspace::load(raw.clone(), &map).unwrap();
        assert!(!workspace.view.experiments.contains_key("seed-result"));
        assert!(workspace.view.experiment_problems["seed-result"].contains("dataset"));
        assert!(workspace.view.experiments.contains_key("synapse-result"));
    }
    fs::write(path, SEED_CONTRACT).unwrap();
    fs::write(tmp.path().join("seed/seed.csv"), format!("{SEED}\n")).unwrap();
    let changed = Workspace::load(raw.clone(), &map).unwrap();
    assert!(!changed.view.experiments.contains_key("seed-result"));
    assert!(changed.view.experiment_problems["seed-result"].contains("SHA-256"));

    let unmapped = Workspace::load(raw, &Mapping::new()).unwrap();
    assert!(unmapped.view.experiments.is_empty());
    assert_eq!(unmapped.view.experiment_problems["seed-result"], "unmapped");
}
