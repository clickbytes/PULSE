use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

const CLAIM: &str = "lab-01/latency/papers/claims/C-0013.md";
const OTHER: &str = "lab-01/replication/model/study/claims/C-0013.md";
const SAMPLE: &str = "A-02";
const SERIES: &str = "series/a/latency.samples.json";
const MEASUREMENT: &[u8] =
    include_bytes!("../docs/examples/solution/measurements/series/a/latency.samples.json");
const RAW: &str = include_str!("../docs/examples/solution/research.solution.json");
const OLDER_CLAIM: &str = include_str!("../docs/examples/solution/papers/claims/C-0013.md");

fn write(path: &Path, bytes: &[u8]) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

fn archive(receipt: &Path) -> PathBuf {
    let mut name = receipt.as_os_str().to_owned();
    name.push(".files");
    name.into()
}

fn archive_files(path: &Path) -> BTreeMap<String, Vec<u8>> {
    fs::read_dir(path)
        .unwrap()
        .map(|entry| {
            let entry = entry.unwrap();
            (
                entry.file_name().into_string().unwrap(),
                fs::read(entry.path()).unwrap(),
            )
        })
        .collect()
}

fn cli(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_pulse"))
        .current_dir(root)
        .args(args)
        .output()
        .unwrap()
}

fn value(output: Output) -> Value {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

fn refused(output: Output) -> String {
    assert!(!output.status.success(), "command unexpectedly succeeded");
    assert!(
        output.stdout.is_empty(),
        "failed command emitted a success payload"
    );
    String::from_utf8(output.stderr).unwrap()
}

fn capture(root: &Path, receipt: &Path) -> Output {
    cli(
        root,
        &[
            "solution",
            "capture",
            "solution.json",
            "--map",
            "map.json",
            "--state",
            receipt.to_str().unwrap(),
            "--keep",
            "--select",
            CLAIM,
            "--sample",
            SAMPLE,
        ],
    )
}

fn reopen(root: &Path, receipt: &Path) -> Output {
    cli(
        root,
        &[
            "solution",
            "reopen",
            receipt.to_str().unwrap(),
            "--map",
            "map.json",
        ],
    )
}

fn diff(root: &Path, receipt: &Path) -> Value {
    value(cli(
        root,
        &[
            "solution",
            "diff",
            "solution.json",
            "--map",
            "map.json",
            "--prior-map",
            "map.json",
            "--state",
            receipt.to_str().unwrap(),
            "--select",
            CLAIM,
            "--sample",
            SAMPLE,
        ],
    ))
}

fn queue(root: &Path, receipt: &Path) -> Output {
    cli(
        root,
        &[
            "verify",
            "queue",
            "verification.sqlite",
            "--receipt",
            receipt.to_str().unwrap(),
            "--map",
            "map.json",
            "--actor",
            "recovery test",
            "--id",
            "queue",
        ],
    )
}

fn interrupt_publication(lib_tests: &Path, root: &Path, destination: &Path) {
    write(&root.join("source").join(SERIES), MEASUREMENT);
    let output = Command::new(lib_tests)
        .args([
            "--exact",
            "solution::archive::crash_tests::snapshot_worker",
            "--ignored",
            "--nocapture",
        ])
        .current_dir(root)
        .env("PULSE_SNAPSHOT_TEST_BOUNDARY", "archive complete")
        .env("PULSE_SNAPSHOT_TEST_DESTINATION", destination)
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("aborting snapshot: archive complete"));
    assert!(!String::from_utf8_lossy(&output.stderr).contains("panicked"));
    assert!(!destination.exists());
    let orphan = archive(destination);
    let existing = archive_files(&orphan);
    let hash = pulse::solution::digest(MEASUREMENT);
    assert_eq!(existing[&hash], MEASUREMENT);
    refused(reopen(root, destination));
    refused(capture(root, destination));
    assert!(!destination.exists());
    assert_eq!(archive_files(&orphan), existing);
}

fn exercise(lib_tests: Option<&Path>) {
    let scratch = tempfile::tempdir().unwrap();
    let root = scratch.path().canonicalize().unwrap();
    write(&root.join("solution.json"), RAW.as_bytes());
    write(
        &root.join("papers/claims/C-0013.md"),
        OLDER_CLAIM.as_bytes(),
    );
    write(
        &root.join("model/study/claims/C-0013.md"),
        include_bytes!("../docs/examples/solution/model/study/claims/C-0013.md"),
    );
    write(&root.join("measurements").join(SERIES), MEASUREMENT);
    write(
        &root.join("map.json"),
        &serde_json::to_vec(&json!({
            "papers": {"provider":"folder","path":root.join("papers")},
            "model": {"provider":"folder","path":root.join("model")},
            "measurements": {"provider":"folder","path":root.join("measurements")},
        }))
        .unwrap(),
    );
    if let Some(bin) = lib_tests {
        interrupt_publication(bin, &root, &root.join("interrupted.json"));
    }

    let exported = root.join("published.json");
    let captured = value(capture(&root, &exported));
    assert_eq!(captured["selected"], CLAIM);
    assert_eq!(captured["sample"], SAMPLE);
    assert_eq!(
        captured["manifest_hash"],
        pulse::solution::digest(RAW.as_bytes())
    );
    assert_eq!(captured["missing"], json!({}));
    let hash = captured["versions"]["measurements"]["files"][SERIES]["hash"]
        .as_str()
        .unwrap();
    assert_eq!(hash, pulse::solution::digest(MEASUREMENT));
    let backup = root.join("restored").join("restored.json");
    let receipt_bytes = fs::read(&exported).unwrap();
    write(&backup, &receipt_bytes);
    let original_archive = archive_files(&archive(&exported));
    for (name, bytes) in &original_archive {
        if name != hash {
            write(&archive(&backup).join(name), bytes);
        }
    }
    let partial = archive_files(&archive(&backup));
    assert_eq!(partial.len() + 1, original_archive.len());

    let mut newer: Value = serde_json::from_slice(MEASUREMENT).unwrap();
    newer["samples"][SAMPLE] = json!(40.0);
    write(
        &root.join("measurements").join(SERIES),
        newer.to_string().as_bytes(),
    );
    write(
        &root.join("papers/claims/C-0013.md"),
        format!("{OLDER_CLAIM}\nNewer wording.").as_bytes(),
    );
    let live = value(cli(
        &root,
        &["solution", "inspect", "solution.json", "--map", "map.json"],
    ));
    let series = format!("measurements/{SERIES}");
    assert_eq!(live["view"]["series"][&series]["samples"][SAMPLE], 40.0);

    let incomplete = value(reopen(&root, &backup));
    assert_eq!(incomplete["receipt"], captured);
    assert_eq!(incomplete["view"]["documents"][CLAIM]["raw"], OLDER_CLAIM);
    assert_eq!(incomplete["view"]["documents"][OTHER]["id"], "C-0013");
    assert_eq!(
        incomplete["view"]["documents"][CLAIM]["measurement"],
        Value::Null
    );
    assert!(incomplete["view"]["unavailable"]["measurements"].is_string());
    assert_eq!(incomplete["view"]["series"], json!({}));
    assert!(incomplete["view"]["problems"]
        .as_array()
        .unwrap()
        .iter()
        .any(|message| message
            .as_str()
            .unwrap()
            .contains("sample unavailable: A-02")));

    let unavailable = diff(&root, &backup);
    assert_eq!(unavailable["key"], CLAIM);
    assert_eq!(unavailable["sample"], SAMPLE);
    assert_eq!(unavailable["sample_comparison"], "unavailable");
    assert_eq!(unavailable["before"]["state"]["status"], "present");
    let missing = &unavailable["before"]["state"]["measurement"];
    assert_eq!(missing["status"], "unavailable");
    assert_eq!(missing["source"]["hash"], hash);
    assert!(missing.get("sample").is_none());
    assert_eq!(
        unavailable["after"]["state"]["measurement"]["sample"]["value"],
        40.0
    );
    let inventory_delta = value(cli(
        &root,
        &[
            "solution",
            "compare",
            "solution.json",
            "--map",
            "map.json",
            "--state",
            backup.to_str().unwrap(),
        ],
    ));
    assert_eq!(inventory_delta["files"]["measurements"], json!([SERIES]));
    assert_eq!(
        inventory_delta["files"]["papers"],
        json!(["claims/C-0013.md"])
    );
    assert!(refused(queue(&root, &backup)).contains("measurement"));
    assert!(!root.join("verification.sqlite").exists());
    assert_eq!(fs::read(&backup).unwrap(), receipt_bytes);
    assert_eq!(archive_files(&archive(&backup)), partial);

    // Restore from the saved copy, with the newer mapped source still in place.
    write(&archive(&backup).join(hash), &original_archive[hash]);
    let complete = value(reopen(&root, &backup));
    assert_eq!(complete["receipt"], captured);
    assert_eq!(complete["view"]["series"][&series]["samples"][SAMPLE], 18.4);
    assert_eq!(
        complete["view"]["series"][&series]["samples"]["A-03"],
        Value::Null
    );
    let restored = diff(&root, &backup);
    assert_eq!(restored["sample_comparison"], "comparable");
    assert_eq!(
        restored["before"]["state"]["measurement"]["sample"]["value"],
        18.4
    );
    assert_eq!(
        restored["after"]["state"]["measurement"]["sample"]["value"],
        40.0
    );
    let queued = value(queue(&root, &backup));
    let run = value(cli(
        &root,
        &[
            "verify",
            "run",
            "verification.sqlite",
            "--task",
            queued["task"].as_str().unwrap(),
            "--attempt",
            queued["attempt"].as_str().unwrap(),
            "--id",
            "run",
        ],
    ));
    assert_eq!(run["observation"]["value"], 18.4);
    assert_eq!(run["observation"]["result"], "at_or_below_threshold");
    let tasks = value(cli(&root, &["verify", "list", "verification.sqlite"]));
    assert_eq!(tasks.as_array().unwrap().len(), 1);
    assert_eq!(tasks[0]["attempts"][0]["finding"], Value::Null);
    assert_eq!(tasks[0]["attempts"][0]["assessment"], Value::Null);
    assert_eq!(fs::read(&backup).unwrap(), receipt_bytes);
    assert_eq!(archive_files(&archive(&backup)), original_archive);
}

#[test]
fn incomplete_backup_never_substitutes_a_newer_sample() {
    exercise(None);
}

#[test]
#[ignore = "requires PULSE_RECOVERY_LIB_TEST_BIN pointing to the lib unit-test executable"]
fn interrupted_publication_and_partial_backup_recover_across_processes() {
    let binary = PathBuf::from(
        std::env::var_os("PULSE_RECOVERY_LIB_TEST_BIN").expect("lib unit-test executable"),
    );
    exercise(Some(&binary.canonicalize().unwrap()));
}
