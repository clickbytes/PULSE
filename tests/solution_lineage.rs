use pulse::solution::{digest, Mapping, Workspace};
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
};

const SOLUTION: &str = include_str!("../docs/examples/experiments/research.solution.json");
const SEED: &[u8] = include_bytes!("../fixtures/seed/seed.csv");
const SEED_MANIFEST: &[u8] = include_bytes!("../fixtures/seed/manifest.json");
const SYNAPSE: &[u8] = include_bytes!("../fixtures/synapse/synapse.csv");
const SYNAPSE_MANIFEST: &[u8] = include_bytes!("../fixtures/synapse/manifest.json");

struct Demo {
    manifest: Value,
    map: Mapping,
    seed: PathBuf,
    synapse: PathBuf,
}

impl Demo {
    fn new(root: &Path) -> Self {
        let seed = root.join("seed");
        let synapse = root.join("synapse");
        for (source, name, contract, csv) in [
            (&seed, "seed.csv", SEED_MANIFEST, SEED),
            (&synapse, "synapse.csv", SYNAPSE_MANIFEST, SYNAPSE),
        ] {
            fs::create_dir(source).unwrap();
            fs::write(source.join("manifest.json"), contract).unwrap();
            fs::write(source.join(name), csv).unwrap();
        }
        let map = serde_json::from_value(json!({
            "seed-data": {"provider":"folder","path":seed},
            "synapse-data": {"provider":"folder","path":synapse}
        }))
        .unwrap();
        let mut manifest: Value = serde_json::from_str(SOLUTION).unwrap();
        for declaration in manifest["experiments"].as_array_mut().unwrap() {
            declaration.as_object_mut().unwrap().remove("lineage");
        }
        Self {
            manifest,
            map,
            seed,
            synapse,
        }
    }

    fn load(&self) -> Workspace {
        Workspace::load(self.manifest.to_string(), &self.map).unwrap()
    }
}

#[test]
fn legacy_summary_keeps_all_pins_and_exact_view_denominators() {
    let tmp = tempfile::tempdir().unwrap();
    let demo = Demo::new(tmp.path());
    let w = demo.load();
    let seed = w.experiment_lineage("seed-grid").unwrap();
    assert!(seed.authored.is_none());
    assert_eq!(seed.pin.experiment, "seed-grid");
    assert_eq!(seed.pin.node, "seed");
    assert_eq!(seed.pin.repo, "seed-data");
    assert_eq!(
        seed.pin.source_revision,
        w.receipt.versions["seed-data"].revision
    );
    assert_eq!(seed.pin.manifest.path, "manifest.json");
    assert_eq!(seed.pin.manifest.hash, digest(SEED_MANIFEST));
    assert_eq!(seed.pin.dataset.hash, digest(SEED));
    assert_eq!(seed.pin.dataset_sha256, digest(SEED));
    assert_eq!(seed.pin.claim.alias, "C-017");
    assert_eq!(seed.pin.dataset_revision.alias, "D-031");
    assert_eq!(seed.protocol.threshold, 0.2);
    let grid = seed.protocol.declared_grid.unwrap();
    assert_eq!((grid.start, grid.step, grid.end), (-0.02, 0.0025, 0.02));
    let [coarse, fine] = seed.views.as_slice() else {
        panic!("expected both view summaries")
    };
    assert_eq!(coarse.name, "coarse");
    assert_eq!(fine.name, "fine");
    assert_eq!(coarse.coverage.samples, 9);
    assert_eq!(fine.coverage.samples, 17);
    assert_eq!(coarse.bundle_rows, 17);
    assert_eq!(fine.bundle_rows, 17);
    assert_eq!(coarse.coverage.grid_points_declared, Some(17));
    assert_eq!(coarse.coverage.grid_points_in_view, Some(9));
    assert_eq!(fine.coverage.grid_points_in_view, Some(17));
    assert_eq!((coarse.grid_stride, fine.grid_stride), (Some(2), Some(1)));
    assert_eq!((coarse.exceedance_count, fine.exceedance_count), (0, 1));
    assert_eq!(fine.exceedance_preview, ["S013"]);
    assert!((coarse.max_abs - 0.16).abs() < 1e-9);
    assert!((fine.max_abs - 0.34).abs() < 1e-9);
    let fine = w.experiment_view("seed-grid", "fine").unwrap();
    assert_eq!(fine.pin.dataset_sha256, seed.pin.dataset_sha256);
    assert_eq!(fine.view.coverage.samples, 17);
    let overlap = w.experiment_overlap("seed-grid", "coarse", "fine").unwrap();
    assert_eq!(
        (overlap.left_rows, overlap.right_rows, overlap.bundle_rows),
        (9, 17, 17)
    );
    assert_eq!(
        (overlap.shared, overlap.left_only, overlap.right_only),
        (9, 0, 8)
    );
    let opposite = w.experiment_overlap("seed-grid", "fine", "coarse").unwrap();
    assert_eq!(
        (opposite.shared, opposite.left_only, opposite.right_only),
        (9, 8, 0)
    );
    let same = w.experiment_overlap("seed-grid", "fine", "fine").unwrap();
    assert_eq!((same.shared, same.left_only, same.right_only), (17, 0, 0));

    let syn = w.experiment_lineage("synapse-budget").unwrap();
    assert_eq!(syn.pin.dataset_sha256, digest(SYNAPSE));
    assert_ne!(syn.pin.bundle_project, seed.pin.bundle_project);
    assert!(syn.protocol.declared_grid.is_none());
    assert_eq!(syn.protocol.comparison, "upper");
    assert_eq!(syn.views[0].coverage.samples, 3);
    assert_eq!(syn.views[0].exceedance_preview, ["S002"]);
    assert!(syn.views[0].grid_stride.is_none());
    assert!(w
        .experiment_overlap("synapse-budget", "all", "fine")
        .unwrap_err()
        .0
        .contains("unknown experiment view"));
    assert!(w
        .experiment_lineage("absent")
        .unwrap_err()
        .0
        .contains("unknown experiment"));

    let raw = serde_json::to_value(&w).unwrap();
    assert!(raw["manifest"]["experiments"][0].get("lineage").is_none());
    assert!(raw["view"]["experiments"]["seed-grid"]["evaluation"]
        .get("declared_grid")
        .is_none());
    let report = serde_json::to_value(seed).unwrap();
    assert!(report.get("authored").is_none());
    assert!(report.get("samples").is_none());
    assert!(report["views"][1].get("ids").is_none());
}

#[test]
fn explicit_notes_and_bundle_stats_follow_retained_source_after_edits() {
    let tmp = tempfile::tempdir().unwrap();
    let mut demo = Demo::new(tmp.path());
    demo.manifest["experiments"][0]["lineage"] = json!({
        "question":{"id":"question-grid","text":"Which sample exceeds the declared criterion?"},
        "protocol":{"id":"recipe-grid","revision":1,"description":"Teaching note for the captured bundle"}
    });
    let old = demo.load();
    let receipt = tmp.path().join("retained.json");
    old.save_experiment_selection(&receipt, true, "seed-grid", "fine", "S013")
        .unwrap();
    let original = old.experiment_lineage("seed-grid").unwrap();
    assert_eq!(
        original
            .authored
            .as_ref()
            .unwrap()
            .protocol
            .as_ref()
            .unwrap()
            .revision,
        1
    );
    demo.manifest["experiments"][0]["lineage"]["protocol"]["revision"] = json!(2);
    let updated = std::str::from_utf8(SEED)
        .unwrap()
        .replace("1.0160212182758726", "1.0125784515406344");
    let mut contract: Value = serde_json::from_slice(SEED_MANIFEST).unwrap();
    contract["dataset"]["sha256"] = json!(digest(updated.as_bytes()));
    fs::write(demo.seed.join("seed.csv"), updated).unwrap();
    fs::write(demo.seed.join("manifest.json"), contract.to_string()).unwrap();

    let latest = demo.load().experiment_lineage("seed-grid").unwrap();
    assert_eq!(latest.pin.dataset_revision, original.pin.dataset_revision);
    assert_ne!(latest.pin.dataset_sha256, original.pin.dataset_sha256);
    assert_ne!(
        latest.pin.solution_manifest_hash,
        original.pin.solution_manifest_hash
    );
    assert_eq!(latest.views[1].exceedance_count, 0);
    let replay = Workspace::reopen(&receipt, &Mapping::new()).unwrap();
    assert_eq!(
        serde_json::to_value(replay.experiment_lineage("seed-grid").unwrap()).unwrap(),
        serde_json::to_value(original).unwrap()
    );
    let replayed = replay
        .experiment_overlap("seed-grid", "coarse", "fine")
        .unwrap();
    assert_eq!((replayed.shared, replayed.right_only), (9, 8));
    assert_eq!(replayed.pin.dataset_sha256, digest(SEED));
    fs::remove_file(tmp.path().join("retained.json.files").join(digest(SEED))).unwrap();
    let unavailable = Workspace::reopen(&receipt, &demo.map).unwrap();
    assert!(unavailable
        .experiment_lineage("seed-grid")
        .unwrap_err()
        .0
        .contains("unavailable"));
    assert!(unavailable
        .experiment_overlap("seed-grid", "coarse", "fine")
        .is_err());
}

#[test]
fn nonuniform_grid_and_truncated_exceedance_preview_disclose_denominators() {
    let tmp = tempfile::tempdir().unwrap();
    let demo = Demo::new(tmp.path());
    let seed = std::str::from_utf8(SEED)
        .unwrap()
        .lines()
        .map(|line| line.rsplit_once(',').unwrap().0)
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    let mut contract: Value = serde_json::from_slice(SEED_MANIFEST).unwrap();
    contract["dataset"]["sha256"] = json!(digest(seed.as_bytes()));
    contract["views"]["uneven"] = json!(["S004", "S000", "S001"]);
    fs::write(demo.seed.join("seed.csv"), seed).unwrap();
    fs::write(demo.seed.join("manifest.json"), contract.to_string()).unwrap();
    let mut contract: Value = serde_json::from_slice(SYNAPSE_MANIFEST).unwrap();
    let ids: Vec<_> = (0..40).map(|id| format!("S{id:03}")).collect();
    let mut csv = "id,workload,latency_ms,limit_ms\n".to_owned();
    for id in &ids {
        csv.push_str(&format!("{id},example,4,1\n"));
    }
    contract["dataset"]["sha256"] = json!(digest(csv.as_bytes()));
    contract["dataset"]["required_ids"] = json!(ids);
    contract["views"]["all"] = contract["dataset"]["required_ids"].clone();
    fs::write(demo.synapse.join("synapse.csv"), csv).unwrap();
    fs::write(demo.synapse.join("manifest.json"), contract.to_string()).unwrap();

    let w = demo.load();
    let uneven = w.experiment_view("seed-grid", "uneven").unwrap().view;
    assert_eq!(uneven.coverage.grid_points_in_view, Some(3));
    assert_eq!(uneven.bundle_rows, 17);
    assert_eq!(uneven.grid_stride, None);
    assert_eq!(
        w.view.experiments["seed-grid"].evaluation.views["uneven"].ids,
        ["S004", "S000", "S001"]
    );
    let all = w.experiment_view("synapse-budget", "all").unwrap().view;
    assert_eq!(all.coverage.samples, 40);
    assert_eq!(all.exceedance_count, 40);
    assert_eq!(all.exceedance_preview.len(), 32);
    assert_eq!(all.exceedance_preview[0], "S000");
    assert_eq!(all.exceedance_preview[31], "S031");
    assert!(all.exceedance_preview_truncated);
}

#[test]
fn malformed_authored_notes_fail_explicitly() {
    let tmp = tempfile::tempdir().unwrap();
    let mut demo = Demo::new(tmp.path());
    for (note, diagnostic) in [
        (json!({}), "needs an authored"),
        (
            json!({"question":{"id":"q invalid","text":"text"}}),
            "question needs",
        ),
        (
            json!({"protocol":{"id":"recipe","revision":0,"description":" "}}),
            "protocol needs",
        ),
        (
            json!({"protocol":{"id":"recipe","revision":-1,"description":"test"}}),
            "nonnegative revision",
        ),
        (
            json!({"question":{"id":"q","text":"text","run":"imagined"}}),
            "unknown field",
        ),
    ] {
        demo.manifest["experiments"][0]["lineage"] = note;
        let error = Workspace::load(demo.manifest.to_string(), &demo.map).unwrap_err();
        assert!(error.0.contains(diagnostic), "{}", error.0);
    }
}
