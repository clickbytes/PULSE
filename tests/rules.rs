//! A01-A05 at core level on the synthetic fixtures. Mutations run on temporary copies; the baseline
//! fixtures are never touched. `expected.json` is read here only, as the oracle.
mod support;
use pulse::pins::sha256_hex;
use pulse::rules;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use support::root;

fn fixture(name: &str) -> PathBuf {
    root().join("fixtures").join(name)
}

fn copy(name: &str) -> tempfile::TempDir {
    let tmp = tempfile::tempdir().unwrap();
    for f in std::fs::read_dir(fixture(name)).unwrap() {
        let f = f.unwrap();
        std::fs::copy(f.path(), tmp.path().join(f.file_name())).unwrap();
    }
    tmp
}

fn manifest(dir: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(dir.join("manifest.json")).unwrap()).unwrap()
}

fn eval(dir: &Path) -> pulse::git::Result<Value> {
    rules::evaluate(dir, "manifest.json")
}

/// Writes a changed CSV as a new revision: the manifest digest and revision follow the bytes.
fn revise(dir: &Path, csv: &str) {
    let mut m = manifest(dir);
    let file = m["dataset"]["file"].as_str().unwrap().to_string();
    std::fs::write(dir.join(&file), csv).unwrap();
    m["dataset"]["sha256"] = json!(sha256_hex(csv.as_bytes()));
    m["dataset"]["revision"] = json!(m["dataset"]["revision"].as_i64().unwrap() + 1);
    std::fs::write(
        dir.join("manifest.json"),
        serde_json::to_string_pretty(&m).unwrap(),
    )
    .unwrap();
}

fn csv_of(dir: &Path) -> String {
    std::fs::read_to_string(dir.join(manifest(dir)["dataset"]["file"].as_str().unwrap())).unwrap()
}

/// (view, key, value) for every evaluated sample. The sample reference carries the revision, so it is left out.
fn flat(r: &Value) -> Vec<(String, String, String)> {
    let mut out = vec![];
    for (view, v) in r["sampled_result"].as_object().unwrap() {
        for x in v["values"].as_array().unwrap() {
            out.push((
                view.clone(),
                x["key"].as_str().unwrap().to_string(),
                x["value"].to_string(),
            ));
        }
    }
    out
}

fn keys(v: &Value) -> Vec<String> {
    v["exceedances"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["key"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn a01_both_bundles_match_the_oracle() {
    let oracle: Value = serde_json::from_str(
        &std::fs::read_to_string(fixture("seed").join("expected.json")).unwrap(),
    )
    .unwrap();
    let seed = eval(&fixture("seed")).unwrap();
    for view in ["coarse", "fine"] {
        let (got, want) = (&seed["sampled_result"][view], &oracle[view]);
        assert_eq!(got["count"], want["count"], "{view}");
        assert_eq!(
            keys(got),
            want["exceeds"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| x.as_str().unwrap().to_string())
                .collect::<Vec<_>>()
        );
    }
    assert!(
        (seed["sampled_result"]["coarse"]["max_abs"]
            .as_f64()
            .unwrap()
            - oracle["coarse"]["maximum_abs"].as_f64().unwrap())
        .abs()
            < 1e-9
    );
    let s013 = seed["sampled_result"]["fine"]["exceedances"][0]["value"]
        .as_f64()
        .unwrap();
    assert!((s013 - oracle["fine"]["sample"]["S013"].as_f64().unwrap()).abs() < 1e-9);

    let syn_oracle: Value = serde_json::from_str(
        &std::fs::read_to_string(fixture("synapse").join("expected.json")).unwrap(),
    )
    .unwrap();
    let syn = eval(&fixture("synapse")).unwrap();
    let all = &syn["sampled_result"]["all"];
    assert_eq!(
        keys(all),
        syn_oracle["all"]["exceeds"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_str().unwrap().to_string())
            .collect::<Vec<_>>()
    );
    let value = |k: &str| {
        all["values"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["key"] == k)
            .unwrap()["value"]
            .as_f64()
            .unwrap()
    };
    assert_eq!((value("S013"), value("S002")), (-1.0, 4.0));
}

#[test]
fn the_claim_stays_separate_from_the_sampled_result() {
    let r = eval(&fixture("seed")).unwrap();
    assert!(r["claim"]["text"].as_str().unwrap().contains("|s| <= 0.02"));
    assert!(r["inference"]
        .as_str()
        .unwrap()
        .contains("does not establish"));
    assert_eq!(
        r["sampled_result"]["coarse"]["coverage"]["grid_points_in_view"],
        9
    );
    assert_eq!(
        r["sampled_result"]["coarse"]["coverage"]["grid_points_declared"],
        17
    );
}

#[test]
fn a02_shuffling_rows_100_times_changes_nothing_but_the_revision() {
    let dir = copy("seed");
    let original = csv_of(dir.path());
    let want = flat(&eval(dir.path()).unwrap());
    let (header, rows) = original.split_once('\n').unwrap();
    let mut rows: Vec<&str> = rows.lines().collect();
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    for _ in 0..100 {
        for i in (1..rows.len()).rev() {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            rows.swap(i, (state >> 33) as usize % (i + 1));
        }
        revise(dir.path(), &format!("{header}\n{}\n", rows.join("\n")));
        let got = eval(dir.path()).unwrap();
        assert_eq!(
            flat(&got),
            want,
            "shuffled rows must give the same values per sample key"
        );
        assert_eq!(
            got["sampled_result"]["fine"]["exceedances"][0]["key"],
            "S013"
        );
    }
}

#[test]
fn a02_invalid_input_never_passes() {
    let base = copy("seed");
    let csv = csv_of(base.path());
    let lines: Vec<&str> = csv.lines().collect();
    let cases: Vec<(&str, String)> = vec![
        (
            "removed row",
            lines
                .iter()
                .filter(|l| !l.starts_with("S013"))
                .cloned()
                .collect::<Vec<_>>()
                .join("\n")
                + "\n",
        ),
        ("duplicated row", format!("{csv}{}\n", lines[3])),
        ("extra identifier", format!("{csv}S099,0.0,1.0,fine\n")),
        ("NaN", csv.replace("0.9786303554294644", "NaN")),
        ("infinity", csv.replace("0.9786303554294644", "inf")),
        ("not a number", csv.replace("0.9786303554294644", "abc")),
        (
            "short row",
            csv.replace("S001,-0.0175,0.9813747877587087,fine", "S001,-0.0175"),
        ),
        ("off the grid", csv.replace("-0.0175", "-0.0176")),
        (
            "view disagrees with grid column",
            csv.replace(
                "S013,0.0125,1.0160212182758726,fine",
                "S013,0.0125,1.0160212182758726,both",
            ),
        ),
        ("quoted field", csv.replace("S000", "\"S000\"")),
    ];
    for (name, bad) in cases {
        let d = copy("seed");
        revise(d.path(), &bad);
        assert!(eval(d.path()).is_err(), "{name} must be rejected");
    }
    // a changed byte without a new digest is a mismatch
    let d = copy("seed");
    std::fs::write(
        d.path().join("seed.csv"),
        csv.replace("1.0160212182758726", "1.0160212182758727"),
    )
    .unwrap();
    assert!(eval(d.path()).unwrap_err().to_string().contains("SHA-256"));
}

#[test]
fn a03_a_new_revision_moves_the_anomaly_and_the_original_still_resolves() {
    let original = eval(&fixture("seed")).unwrap();
    let moved = copy("seed");
    // S013 returns to the reference curve and S003 deviates by +0.34 percent
    let csv = csv_of(moved.path());
    let fix = |id: &str, new: f64| -> String {
        csv.lines()
            .map(|l| {
                if l.starts_with(id) {
                    let f: Vec<&str> = l.split(',').collect();
                    format!("{},{},{},{}", f[0], f[1], new, f[3])
                } else {
                    l.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
            + "\n"
    };
    let s013 = 0.0125_f64.exp();
    let s003 = (-0.0125_f64).exp() * 1.0034;
    let step1 = fix("S013", s013);
    let d1 = copy("seed");
    revise(d1.path(), &step1);
    let mid = csv_of(d1.path());
    let step2 = mid
        .lines()
        .map(|l| {
            if l.starts_with("S003") {
                let f: Vec<&str> = l.split(',').collect();
                format!("{},{},{},{}", f[0], f[1], s003, f[3])
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    revise(d1.path(), &step2);
    let newer = eval(d1.path()).unwrap();
    assert_eq!(keys(&newer["sampled_result"]["fine"]), ["S003"]);
    assert_eq!(newer["dataset"]["revision"], 3);
    // the original revision resolves unchanged, from its own bytes and digest
    assert_eq!(keys(&original["sampled_result"]["fine"]), ["S013"]);
    assert_eq!(original["dataset"]["revision"], 1);
    assert_ne!(original["dataset"]["sha256"], newer["dataset"]["sha256"]);
    assert_eq!(eval(&fixture("seed")).unwrap(), original);
}

#[test]
fn a04_a_filtered_out_sample_is_absent_never_replaced() {
    let r = rules::sample(&fixture("seed"), "manifest.json", "coarse", "S013").unwrap();
    assert_eq!(r["state"], "absent_in_view");
    assert_eq!(r["present_in_views"], json!(["fine"]));
    assert!(r.get("value").is_none());
    let ok = rules::sample(&fixture("seed"), "manifest.json", "fine", "S013").unwrap();
    assert_eq!(
        (ok["state"].as_str(), ok["exceeds"].as_bool()),
        (Some("present"), Some(true))
    );
    assert!(rules::sample(&fixture("seed"), "manifest.json", "nope", "S013").is_err());
}

#[test]
fn a05_equal_local_ids_in_two_projects_do_not_collide_and_paths_do_not_matter() {
    let (seed, syn) = (
        eval(&fixture("seed")).unwrap(),
        eval(&fixture("synapse")).unwrap(),
    );
    let sample = |r: &Value, v: &str| {
        r["sampled_result"][v]["values"]
            .as_array()
            .unwrap()
            .iter()
            .find(|x| x["key"] == "S013")
            .unwrap()
            .clone()
    };
    let (a, b) = (sample(&seed, "fine"), sample(&syn, "all"));
    assert_eq!(a["sample"], "physics/seed/D-031@1#S013");
    assert_eq!(b["sample"], "systems/synapse/D-031@1#S013");
    assert_ne!(a["value"], b["value"]);
    // a renamed working copy gives the same result
    let renamed = copy("seed");
    assert_eq!(eval(renamed.path()).unwrap(), seed);
}

#[test]
fn unknown_or_inconsistent_rules_fail() {
    let edit = |f: &dyn Fn(&mut Value)| {
        let d = copy("seed");
        let mut m = manifest(d.path());
        f(&mut m);
        std::fs::write(d.path().join("manifest.json"), m.to_string()).unwrap();
        eval(d.path())
    };
    assert!(edit(&|m| m["rule"] = json!("exp-v2"))
        .unwrap_err()
        .to_string()
        .contains("unknown rule"));
    assert!(
        edit(&|m| m["comparison"] = json!("upper")).is_err(),
        "rule and comparison must agree"
    );
    assert!(edit(&|m| m["unit"] = json!("ms")).is_err());
    assert!(edit(&|m| m["contract"] = json!(2)).is_err());
    assert!(edit(&|m| m["dataset"]["file"] = json!("../seed/seed.csv"))
        .unwrap_err()
        .to_string()
        .contains("escapes"));
    assert!(edit(&|m| m["dataset"]["file"] = json!("/etc/hosts")).is_err());
    assert!(edit(&|m| m["threshold"] = json!("x")).is_err());
}
