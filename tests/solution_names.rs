//! Optional short names and summaries in the lab file (O33).
use pulse::solution::{Manifest, Mapping, Workspace};
use serde_json::{json, Value};
use std::path::Path;

const PLAIN: &str = include_str!("../docs/examples/experiments/history.solution.json");
const NAMED: &str = include_str!("../docs/examples/experiments/named.solution.json");

fn value(raw: &str) -> Value {
    serde_json::from_str(raw).unwrap()
}

fn written(raw: &str) -> Value {
    serde_json::to_value(Manifest::parse(raw).unwrap()).unwrap()
}

#[test]
fn a_file_without_names_is_written_back_without_them() {
    assert_eq!(written(PLAIN)["experiments"], value(PLAIN)["experiments"]);
}

#[test]
fn written_names_and_summaries_survive_a_round_trip() {
    assert_eq!(written(NAMED)["experiments"], value(NAMED)["experiments"]);
}

#[test]
fn unknown_and_blank_fields_are_refused() {
    let changes: [fn(&mut Value); 22] = [
        |e| e["title"] = json!("x"),
        |e| e["claim"]["text"] = json!("x"),
        |e| e["lineage"]["question"]["title"] = json!("x"),
        |e| e["name"] = json!("  "),
        |e| e["name"] = json!("two\nlines"),
        |e| e["summary"] = json!(""),
        |e| e["claim"] = json!({"revision": 2}),
        |e| e["claim"] = json!({"name": "x"}),
        |e| e["claim"]["revision"] = json!(-1),
        |e| e["claim"]["summary"] = json!(" "),
        |e| e["lineage"]["question"]["name"] = json!(" "),
        |e| e["runs"]["RUN-041"]["title"] = json!("x"),
        |e| e["results"]["F-057"]["title"] = json!("x"),
        |e| e["data"]["title"] = json!("x"),
        |e| e["runs"]["RUN-041"]["name"] = json!("  "),
        |e| e["results"]["F-057"]["name"] = json!("two\nlines"),
        |e| e["data"]["name"] = json!(""),
        |e| e["data"]["summary"] = json!(" "),
        |e| e["runs"]["RUN-031"] = json!({}),
        |e| e["results"]["F-042"] = json!({}),
        |e| e["data"] = json!({}),
        |e| e["runs"]["RUN-031"]["summary"] = json!(""),
    ];
    for (index, change) in changes.into_iter().enumerate() {
        let mut manifest = value(NAMED);
        change(&mut manifest["experiments"][0]);
        assert!(
            Manifest::parse(&manifest.to_string()).is_err(),
            "change {index} was accepted"
        );
    }
}

#[test]
fn new_fields_survive_a_round_trip() {
    // A name alone and a summary alone are both kept, and nothing is added to either.
    let mut manifest = value(PLAIN);
    let experiment = &mut manifest["experiments"][0];
    experiment["runs"] = json!({"RUN-041": {"name": "Fine check"}});
    experiment["results"] = json!({"F-057": {"summary": "One point is over."}});
    experiment["data"] = json!({"name": "Made-up values", "summary": "Seventeen points."});
    let back = written(&manifest.to_string());
    assert_eq!(back["experiments"], manifest["experiments"]);

    // A file without the three fields gets none of them.
    let back = written(PLAIN);
    assert_eq!(back["experiments"], value(PLAIN)["experiments"]);
    for experiment in back["experiments"].as_array().unwrap() {
        for field in ["runs", "results", "data"] {
            assert!(experiment.get(field).is_none(), "{field} was added");
        }
    }
}

#[test]
fn the_readme_history_command_opens_the_named_lab() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let readme = std::fs::read_to_string(root.join("README.md")).unwrap();
    // The history row of the table is the one that links the history document.
    let rows: Vec<_> = readme
        .lines()
        .filter(|line| line.starts_with('|') && line.contains("(docs/EXPERIMENT-HISTORY.md)"))
        .collect();
    assert_eq!(rows.len(), 1, "{rows:?}");
    let command = rows[0].split('`').nth(1).unwrap();
    let mut words = command.split_whitespace().skip_while(|word| *word != "--");
    let lab = words.nth(1).unwrap();
    assert_eq!(lab, "docs/examples/experiments/named.solution.json");
    assert_eq!(words.next(), Some("--map"));
    let map = words.next().unwrap();
    let mut mapping: Mapping =
        serde_json::from_slice(&std::fs::read(root.join(map)).unwrap()).unwrap();
    for source in mapping.values_mut() {
        source.path = root.join(&source.path);
    }
    let workspace =
        Workspace::load(std::fs::read_to_string(root.join(lab)).unwrap(), &mapping).unwrap();
    assert!(workspace.view.experiment_problems.is_empty());
    assert!(!workspace.view.experiments.is_empty());
}
