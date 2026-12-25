//! Optional short names and summaries in the lab file (O33).
use pulse::solution::Manifest;
use serde_json::{json, Value};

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
    let changes: [fn(&mut Value); 11] = [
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
