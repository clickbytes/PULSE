use serde_json::Value;
use std::{
    fs,
    process::{Command, Output},
};

const SAMPLE: &[&str] = &[
    "--experiment",
    "seed-grid",
    "--view",
    "fine",
    "--sample",
    "S013",
];
const MAP: &str = "docs/examples/experiments/local.json";
const MANIFEST: &str = "docs/examples/experiments/annotated.solution.json";
const INPUT: &str = "docs/examples/experiments/claim-draft.json";

fn run(file: &str, input: &str, opts: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_pulse"))
        .args(["solution", "draft", file, "--input", input])
        .args(opts)
        .output()
        .unwrap()
}

fn success(out: Output) -> Value {
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}

#[test]
fn separate_process_confirms_exact_draft_source_and_manifest_once() {
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("C-0042.md");
    let mut args = vec!["--map", MAP];
    args.extend_from_slice(SAMPLE);
    let response = success(run(MANIFEST, INPUT, &args));
    let preview = &response["preview"];
    assert_eq!(response["exported"], false);
    assert!(!dest.exists());
    assert_eq!(preview["target"]["repository"], "seed-data");
    assert_eq!(preview["context"]["source"]["sample"], "S013");
    let hash = preview["confirmation"].as_str().unwrap();
    let changed = dir.path().join("changed.json");
    args.extend(["--out", dest.to_str().unwrap(), "--confirm", hash]);
    for (file, input, original) in [
        (changed.to_str().unwrap(), INPUT, MANIFEST),
        (MANIFEST, changed.to_str().unwrap(), INPUT),
    ] {
        let text = fs::read_to_string(original).unwrap();
        fs::write(
            &changed,
            if original == INPUT {
                text.replace("Residual limit", "Revised limit")
            } else {
                text + "\n"
            },
        )
        .unwrap();
        let err = run(file, input, &args);
        assert!(!err.status.success());
        assert!(String::from_utf8_lossy(&err.stderr).contains("confirmation changed"));
        assert!(!dest.exists());
    }
    assert_eq!(success(run(MANIFEST, INPUT, &args))["exported"], true);
    assert_eq!(fs::read_to_string(&dest).unwrap(), preview["markdown"]);
    fs::write(&dest, "another author's work").unwrap();
    assert!(!run(MANIFEST, INPUT, &args).status.success());
    assert_eq!(fs::read_to_string(dest).unwrap(), "another author's work");
}

#[test]
fn offline_preview_is_unchecked_and_options_fail_closed() {
    let response = success(run(MANIFEST, INPUT, &[]));
    assert_eq!(response["preview"]["availability"]["status"], "unchecked");
    assert_eq!(response["preview"]["context"], Value::Null);
    for args in [
        vec!["--out", "C-0042.md"],
        vec!["--confirm", "digest"],
        vec!["--sample", "S013"],
        vec!["--select", "foo"],
        vec!["--view", "fine"],
        vec!["--experiment", "seed-grid", "--sample", "S013"],
        vec!["--input", INPUT],
        vec!["--map", MAP, "--keep", "yes"],
        vec!["--out"],
        vec![
            "--select",
            "one",
            "--experiment",
            "seed-grid",
            "--view",
            "fine",
            "--sample",
            "S013",
        ],
    ] {
        assert!(!run(MANIFEST, INPUT, &args).status.success(), "{args:?}");
    }
}
