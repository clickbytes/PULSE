use pulse::solution::cli;
const A: &str = "lab-01/latency/papers/claims/C-0013.md";
const B: &str = "lab-01/replication/model/study/claims/C-0013.md";
fn run(from: &str, to: &str, flags: &[&str]) -> Result<serde_json::Value, pulse::git::Error> {
    let mut args = vec![
        "path",
        "docs/examples/solution/research.solution.json",
        "--map",
        "docs/examples/solution/local.json",
        "--select",
        from,
        "--to",
        to,
    ];
    args.extend(flags);
    cli(&args.into_iter().map(String::from).collect::<Vec<_>>())
}

#[test]
fn shared_measurement_connects_distinct_documents_only_when_direction_permits() {
    let out = run(A, B, &["--kind", "measurement"]).unwrap();
    assert_eq!(out["path"]["outcome"], "no_path");
    let both = run(A, B, &["--direction", "both", "--kind", "measurement"]).unwrap();
    let path = &both["path"];
    assert_eq!(path["outcome"], "found");
    assert_eq!(path["steps"].as_array().unwrap().len(), 2);
    assert_eq!(path["steps"][0]["direction"], "outgoing");
    assert_eq!(path["steps"][1]["direction"], "incoming");
    let limited = run(
        A,
        B,
        &[
            "--direction",
            "both",
            "--max-depth",
            "1",
            "--kind",
            "measurement",
        ],
    )
    .unwrap();
    assert_eq!(limited["path"]["outcome"], "limited");
    let series = run(
        "measurement:measurements/series/a/latency.samples.json",
        A,
        &["--direction", "incoming"],
    )
    .unwrap();
    assert_eq!(series["path"]["outcome"], "found");
    let study = run("study:lab-01/sol-01/latency", A, &["--kind", "contains"]).unwrap();
    assert_eq!(study["path"]["outcome"], "found");
}

#[test]
fn invalid_selectors_and_incomplete_context_fail_closed() {
    for args in [
        vec!["--direction", "any"],
        vec!["--kind", ""],
        vec!["--kind", "support"],
        vec!["--at", "1"],
        vec!["--max-depth", "129"],
        vec!["--max-nodes", "0"],
        vec!["--max-edges", "50001"],
        vec!["--to", B],
    ] {
        assert!(run(A, B, &args).is_err(), "{args:?}");
    }
    assert!(run(A, "C-0013", &[]).is_err());
    assert!(run(A, &format!("study:{B}"), &[]).is_err());
}
