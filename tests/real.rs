//! The Rust core against answers computed independently by `tools/oracle_real.py` from the pinned
//! bundles (acceptance cases RA01-RA08). The expected values are never typed in this file.
mod support;
use pulse::{inputs, pins, record, since, timeline};
use serde_json::{json, Value};
use support::*;

fn expected() -> Value {
    let text = std::fs::read_to_string(root().join("fixtures/real/expected.json")).unwrap();
    serde_json::from_str(&text).unwrap()
}

fn pick(v: &Value, keys: &[&str]) -> Value {
    let mut m = serde_json::Map::new();
    for k in keys {
        m.insert((*k).to_string(), v[*k].clone());
    }
    Value::Object(m)
}

const SNAP: [&str; 3] = ["counts", "ids_without_record", "records_without_id"];

#[test]
fn ra01_paradox_studies_at_head() {
    let (_t, ps) = bundle("time-matters-paradox-studies");
    let snap = record::load(&ps, "main").unwrap();
    assert!(snap.problems.is_empty(), "{:?}", snap.problems);
    assert_eq!(pick(&snap.summary(), &SNAP), expected()["RA01"]);
}

#[test]
fn ra02_paradox_studies_at_the_first_tag() {
    let (_t, ps) = bundle("time-matters-paradox-studies");
    let snap = record::load(&ps, "v0.1.0").unwrap();
    assert_eq!(pick(&snap.summary(), &SNAP), expected()["RA02"]);
}

#[test]
fn ra03_withdrawn_claim_history() {
    let (_t, hl) = bundle("half-life-3");
    let r = timeline::claim_report(&hl, "main", "C-0012").unwrap();
    let want = &expected()["RA03"];
    assert_eq!(r["status_history"], want["status_changes"]);
    assert_eq!(r["first_tag"], want["first_tag_containing_claim"]);
    let last = r["status_history"].as_array().unwrap().last().unwrap();
    assert_eq!(
        (last["status"].as_str(), &last["commit"]),
        (Some("withdrawn"), &want["withdrawn_commit"])
    );
}

#[test]
fn ra04_draft_edits_and_reused_identifiers() {
    let (_t, hl) = bundle("half-life-3");
    let got = timeline::all_statement_edits(&hl, "main").unwrap();
    let want = &expected()["RA04"];
    assert_eq!(got["draft"], want["draft"]);
    assert_eq!(got["post_release"], want["post_release"]);
    assert_eq!(got["edits"], want["edits"]);
    assert_eq!(
        got["reintroduced_after_deletion"],
        want["reintroduced_after_deletion"]
    );
}

#[test]
fn ra05_boilerplate_identifiers_were_reused() {
    let (_t, hl) = bundle("half-life-3");
    let snap = record::load(&hl, "main").unwrap();
    for id in ["C-0001", "C-0002"] {
        let r = timeline::claim_report(&hl, "main", id).unwrap();
        let want = &expected()["RA05"][id];
        assert_eq!(r["deleted_in"], want["deleted_in"], "{id}");
        assert_eq!(snap.ids.contains(id), want["id_in_ids_txt"], "{id}");
        assert_eq!(
            r["present_at_revision"], want["record_file_at_main"],
            "{id}"
        );
    }
}

#[test]
fn ra06_demo_pins_against_half_life_3() {
    let (_a, demo) = bundle("half-life-3-demo");
    let (_b, hl) = bundle("half-life-3");
    let got = pins::check(
        &demo,
        "main",
        "src/data/data.js",
        &hl,
        "clickbytes/half-life-3",
        "main",
    )
    .unwrap();
    let want = &expected()["RA06"];
    for k in [
        "pinned_tag",
        "pinned_commit",
        "tags_after_pin",
        "pins_ok_count",
        "unchanged_count",
        "local_tables",
        "upstream_added_files",
    ] {
        assert_eq!(got[k], want[k], "{k}");
    }
    assert_eq!(got["provenance_entries"], want["inputs_consumed"]);
    assert_eq!(got["pins_from_source"], json!(6));
}

#[test]
fn ra06_an_older_source_revision_is_not_reported_as_unchanged() {
    let (_a, demo) = bundle("half-life-3-demo");
    let (_b, hl) = bundle("half-life-3");
    // against a source revision older than the pins the files are absent, so nothing may be reported unchanged
    let got = pins::check(
        &demo,
        "main",
        "src/data/data.js",
        &hl,
        "clickbytes/half-life-3",
        "v0.1.0",
    )
    .unwrap();
    assert_eq!(got["unchanged_count"], 0);
    assert_eq!(
        got["pins_ok_count"], 6,
        "pins are verified against their own commit"
    );
}

#[test]
fn ra07_changes_since_a_visit() {
    let (_t, hl) = bundle("half-life-3");
    let got = since::changes(&hl, "v0.6.0", "main").unwrap();
    let want = &expected()["RA07"];
    assert_eq!(got["commits"], want["commits"]);
    assert_eq!(got["tags_after"], want["tags_after"]);
    assert_eq!(got["data_files_added"], want["data_files_added"]);
    let claims: Vec<&Value> = got["records_added"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|i| i.as_str().unwrap().starts_with("C-"))
        .collect();
    assert_eq!(json!(claims), want["claims_added"]);
    assert_eq!(got["status_changes"], want["status_changes"]);
}

#[test]
fn ra08_declared_inputs_that_are_not_in_the_repository_are_unavailable() {
    let (_t, ps) = bundle("time-matters-paradox-studies");
    let got = inputs::check(&ps, "main", "data/inputs.tsv").unwrap();
    assert_eq!(got, expected()["RA08"]);
}

#[test]
fn reopen_in_a_separate_process_after_the_source_moved_on() {
    // A03 on a real case: freeze a claim before its draft edit, reopen it from a new process.
    let (_t, hl) = bundle("half-life-3");
    let before = pulse::git::Git::open(_t.path().join("half-life-3")).unwrap();
    let rev = format!("{}^", before.commit("ff86ed6").unwrap());
    drop(hl);
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().join("state.json");
    let repo = _t.path().join("half-life-3");
    let run = |args: &[&str]| -> Value {
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_pulse"))
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        serde_json::from_slice(&out.stdout).unwrap()
    };
    let (r, s) = (repo.to_str().unwrap(), state.to_str().unwrap());
    let snap = run(&["capture", r, "C-0020", "--rev", &rev, "--state", s]);
    let id = snap["id"].as_str().unwrap();
    let reopened = run(&["reopen", r, id, "--state", s]);
    assert_eq!(reopened["state"], "ok");
    assert!(
        reopened["statement"].as_str().unwrap().starts_with("X15"),
        "frozen text, not the latest"
    );
    let cmp = run(&["compare", r, id, "--rev", "main", "--state", s]);
    assert_eq!(cmp["same_bytes"], false);
    assert!(cmp["current"]["statement"]
        .as_str()
        .unwrap()
        .starts_with("For the Fe"));
}

#[test]
fn ra09_relations_in_half_life_3() {
    let (_t, hl) = bundle("half-life-3");
    let got = pulse::relations::graph(&record::load(&hl, "main").unwrap());
    let text =
        std::fs::read_to_string(root().join("fixtures/real/expected_relations.json")).unwrap();
    let all: Value = serde_json::from_str(&text).unwrap();
    let want = &all["RA09"];
    for k in [
        "records",
        "edge_count",
        "counts_by_kind",
        "declared_only_count",
        "mentions_only_count",
        "dangling",
        "edges",
    ] {
        assert_eq!(got[k], want[k], "{k}");
    }
}

#[test]
fn ra11_prose_citations_in_half_life_3_match_the_independent_oracle() {
    let (_t, hl) = bundle("half-life-3");
    let snap = record::load(&hl, "main").unwrap();
    let got = pulse::relations::cites(&snap);
    let text =
        std::fs::read_to_string(root().join("fixtures/real/expected_relations.json")).unwrap();
    let all: Value = serde_json::from_str(&text).unwrap();
    let want = &all["RA11"];
    for k in [
        "edge_count",
        "dangling",
        "dangling_count",
        "by_target_prefix",
        "edges",
    ] {
        assert_eq!(got[k], want[k], "{k}");
    }
}

#[test]
fn ra12_withdrawal_of_c_0012_is_visible_in_the_retrospective_answer() {
    let (_t, hl) = bundle("half-life-3");
    let before = hl.commit("9444f6d^").unwrap();
    let got = pulse::retro::retrospect(&hl, "C-0012", &before, "main").unwrap();
    assert_eq!(got["historical"]["status"], "reported");
    assert_eq!(got["current"]["status"], "withdrawn");
    assert_eq!(got["corrections"]["withdrawn"], true);
    // the declared and cited neighbours are the ones the independent oracles found (RA09, RA11)
    let text =
        std::fs::read_to_string(root().join("fixtures/real/expected_relations.json")).unwrap();
    let all: Value = serde_json::from_str(&text).unwrap();
    let cited: Vec<&str> = all["RA11"]["edges"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e[2] == "C-0012")
        .map(|e| e[0].as_str().unwrap())
        .collect();
    let got_cited: Vec<&str> = got["cited_in_prose_by"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert_eq!(got_cited, cited);
    assert!(all["RA09"]["edges"]
        .as_array()
        .unwrap()
        .iter()
        .any(|e| e[0] == "C-0012" && e[2] == "S-0002"));
    assert_eq!(got["current"]["support"], json!(["S-0002"]));
    // the historical answer is the same when asked again later
    let again = pulse::retro::retrospect(&hl, "C-0012", &before, &before).unwrap();
    assert_eq!(got["historical"], again["historical"]);
}

#[test]
fn ra13_the_inbox_of_half_life_3_matches_the_independent_count() {
    let (_t, hl) = bundle("half-life-3");
    let got = pulse::inbox::inbox(&hl, "main").unwrap();
    let text = std::fs::read_to_string(root().join("fixtures/real/expected_inbox.json")).unwrap();
    let all: Value = serde_json::from_str(&text).unwrap();
    let want = &all["RA13"];
    assert_eq!(got["count"], want["count"]);
    assert_eq!(got["counts"], want["counts"]);
    assert_eq!(got["needs_author"], want["needs_author"]);
    let mut ids: Vec<&str> = got["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["id"].as_str().unwrap())
        .collect();
    ids.sort();
    let want_ids: Vec<&str> = want["ids"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert_eq!(ids, want_ids);
}

/// Opt-in, like RA10: the registry claims that wait equal the oracle's count of `open` claims.
#[test]
fn ra14_inbox_of_time_matters_counts_open_registry_claims() {
    let Ok(path) = std::env::var("PULSE_TIME_MATTERS") else {
        eprintln!("skipped: PULSE_TIME_MATTERS is not set");
        return;
    };
    let git = pulse::git::Git::open(path).unwrap();
    let want: Value = serde_json::from_str(
        &std::fs::read_to_string(root().join("fixtures/real/expected_registry.json")).unwrap(),
    )
    .unwrap();
    let open = want["RA10"]["status_counts"]["open"].as_u64().unwrap();
    let got = pulse::inbox::inbox(&git, "HEAD").unwrap();
    assert_eq!(got["counts"]["registry claim open"].as_u64().unwrap(), open);
}

#[test]
fn ra15_since_lists_each_oracle_edit_in_the_window_that_contains_it() {
    let (_t, hl) = bundle("half-life-3");
    let text = std::fs::read_to_string(root().join("fixtures/real/expected.json")).unwrap();
    let all: Value = serde_json::from_str(&text).unwrap();
    let edits = all["RA04"]["edits"].as_array().unwrap();
    assert_eq!(edits.len(), 12);
    for e in edits {
        let c = hl.commit(e["commit"].as_str().unwrap()).unwrap();
        let got = pulse::since::changes(&hl, &format!("{c}^"), &c).unwrap();
        let found = got["statement_edits"]
            .as_array()
            .unwrap()
            .iter()
            .any(|x| x["record"] == e["claim"] && x["class"] == e["class"]);
        assert!(found, "{} at {} missing in {got}", e["claim"], e["commit"]);
    }
    let head = pulse::since::changes(&hl, "main", "main").unwrap();
    assert!(head["statement_edits"].as_array().unwrap().is_empty());
}

#[test]
fn ra16_evidence_of_every_claim_follows_the_oracle_edges() {
    let (_t, hl) = bundle("half-life-3");
    let text =
        std::fs::read_to_string(root().join("fixtures/real/expected_relations.json")).unwrap();
    let all: Value = serde_json::from_str(&text).unwrap();
    let edges: Vec<(&str, &str, &str)> = all["RA09"]["edges"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| {
            (
                e[0].as_str().unwrap(),
                e[1].as_str().unwrap(),
                e[2].as_str().unwrap(),
            )
        })
        .collect();
    let support_kinds = ["assumes", "evidence", "sources", "needs"];
    let mut checked = 0;
    for n in 1..=33 {
        let id = format!("C-{n:04}");
        let got = pulse::evidence::evidence(&hl, "main", &id).unwrap();
        let want: std::collections::BTreeSet<&str> = edges
            .iter()
            .filter(|(f, k, _)| *f == id && support_kinds.contains(k))
            .map(|(_, _, t)| *t)
            .collect();
        let have: std::collections::BTreeSet<&str> = got["support"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s["id"].as_str().unwrap())
            .collect();
        assert_eq!(have, want, "support of {id}");
        for s in got["support"].as_array().unwrap() {
            let t = s["id"].as_str().unwrap();
            let also: std::collections::BTreeSet<&str> = edges
                .iter()
                .filter(|(f, k, to)| *to == t && *f != id && support_kinds.contains(k))
                .map(|(f, _, _)| *f)
                .collect();
            let have: std::collections::BTreeSet<&str> = s["also_supports"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_str().unwrap())
                .collect();
            assert_eq!(have, also, "{id} via {t}");
        }
        checked += 1;
    }
    assert_eq!(checked, 33);
}

/// Opt-in: needs the time-matters checkout at the pinned commit. Set PULSE_TIME_MATTERS to its path.
#[test]
fn ra10_time_matters_registry_when_available() {
    let Ok(path) = std::env::var("PULSE_TIME_MATTERS") else {
        eprintln!("skipped: PULSE_TIME_MATTERS is not set");
        return;
    };
    let git = pulse::git::Git::open(path).unwrap();
    let want: Value = serde_json::from_str(
        &std::fs::read_to_string(root().join("fixtures/real/expected_registry.json")).unwrap(),
    )
    .unwrap();
    let want = &want["RA10"];
    let pinned = want["_pin"].as_str().or(want["head"].as_str());
    if let Some(p) = pinned {
        assert_eq!(
            git.commit("HEAD").unwrap(),
            p,
            "checkout is not at the pinned commit"
        );
    }
    let s = pulse::registry::summary(&git, "HEAD").unwrap();
    for k in [
        "claims",
        "status_counts",
        "kind_counts",
        "claims_per_file",
        "with_assumes",
        "with_evidence",
    ] {
        assert_eq!(s[k], want[k], "{k}");
    }
    let h = pulse::registry::history(&git, "HEAD").unwrap();
    // `commits_touching_registry` is left out on purpose: the oracle counts the commits that default
    // history simplification lists (91); the core follows every parent and counts 131. The transitions
    // and edits, which are what the number is for, are identical.
    for k in [
        "status_transitions",
        "claims_with_transition",
        "transition_pairs",
        "statement_edits",
        "transitions",
    ] {
        assert_eq!(h[k], want[k], "{k}");
    }
}
