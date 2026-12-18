//! Regression tests for the findings of the independent review (docs/REVIEW-IT1.md). Each test
//! reproduces the input the reviewer used. Names carry the finding number.
mod support;
use pulse::state::State;
use pulse::{formats, inputs, pins, record, registry, relations, since, timeline, workspace};
use serde_json::json;
use support::*;

fn temp_state() -> (tempfile::TempDir, std::path::PathBuf) {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("state.json");
    (d, p)
}

#[test]
fn f1_a_state_file_of_the_wrong_shape_is_an_error_not_a_panic() {
    for bad in [
        "{}",
        "{\"version\":1}",
        "[]",
        "{\"version\":2,\"cursors\":{},\"snapshots\":{}}",
        "not json",
    ] {
        let (_d, p) = temp_state();
        std::fs::write(&p, bad).unwrap();
        assert!(State::open(&p).is_err(), "{bad} must be rejected");
    }
}

#[test]
fn f2_an_empty_submodule_folder_is_not_checked_out() {
    let w = Scratch::new();
    w.commit(&[("README.md", "workspace")], "one");
    let head = git(w.path(), &["rev-parse", "HEAD"]);
    std::fs::write(
        w.path().join(".gitmodules"),
        "[submodule \"sub\"]\n\tpath = sub\n\turl = https://example.invalid/sub.git\n",
    )
    .unwrap();
    git(w.path(), &["add", ".gitmodules"]);
    git(
        w.path(),
        &[
            "update-index",
            "--add",
            "--cacheinfo",
            &format!("160000,{head},sub"),
        ],
    );
    git(w.path(), &["commit", "--quiet", "-m", "pin a submodule"]);
    std::fs::create_dir_all(w.path().join("sub")).unwrap();
    let r = workspace::report(w.path(), false).unwrap();
    assert_eq!(r["rows"][0]["state"], "not checked out", "{r}");
    assert_eq!(r["not_checked_out"], 1);
}

fn rules_manifest_with(
    f: &dyn Fn(&mut serde_json::Value),
    fixture: &str,
) -> pulse::git::Result<serde_json::Value> {
    let d = tempfile::tempdir().unwrap();
    for e in std::fs::read_dir(root().join("fixtures").join(fixture)).unwrap() {
        let e = e.unwrap();
        std::fs::copy(e.path(), d.path().join(e.file_name())).unwrap();
    }
    let mut m: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(d.path().join("manifest.json")).unwrap())
            .unwrap();
    f(&mut m);
    std::fs::write(d.path().join("manifest.json"), m.to_string()).unwrap();
    pulse::rules::evaluate(d.path(), "manifest.json")
}

#[test]
fn f3_to_f6_and_r7_grid_and_range_validation() {
    let seed = "seed";
    assert!(
        rules_manifest_with(&|m| m["grid"]["step"] = json!(0), seed).is_err(),
        "F3 step 0"
    );
    assert!(
        rules_manifest_with(&|m| m["grid"]["step"] = json!(-0.0025), seed).is_err(),
        "negative step"
    );
    assert!(
        rules_manifest_with(&|m| m["grid"]["end"] = json!(0.0213), seed).is_err(),
        "F6 end off the grid"
    );
    assert!(
        rules_manifest_with(
            &|m| m["grid"] = json!({"start": 0, "step": 1, "end": 2}),
            "synapse"
        )
        .is_err(),
        "F4 grid on budget-v1"
    );
    assert!(
        rules_manifest_with(&|m| m["dataset"]["revision"] = json!(1.9), seed).is_err(),
        "R7 fractional revision"
    );
    assert!(rules_manifest_with(&|m| m["claim"]["revision"] = json!(-1), seed).is_err());
}

#[test]
fn f5_an_exponent_out_of_range_is_an_error() {
    let d = tempfile::tempdir().unwrap();
    for e in std::fs::read_dir(root().join("fixtures/seed")).unwrap() {
        let e = e.unwrap();
        std::fs::copy(e.path(), d.path().join(e.file_name())).unwrap();
    }
    let csv = std::fs::read_to_string(d.path().join("seed.csv"))
        .unwrap()
        .replace("S016,0.02,", "S016,800,");
    let mut m: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(d.path().join("manifest.json")).unwrap())
            .unwrap();
    std::fs::write(d.path().join("seed.csv"), &csv).unwrap();
    m["dataset"]["sha256"] = json!(pins::sha256_hex(csv.as_bytes()));
    m["grid"] = json!(null);
    m.as_object_mut().unwrap().remove("grid");
    std::fs::write(d.path().join("manifest.json"), m.to_string()).unwrap();
    let err = pulse::rules::evaluate(d.path(), "manifest.json").unwrap_err();
    assert!(err.to_string().contains("out of range"), "{err}");
}

#[test]
fn f7_a_provenance_file_with_a_brace_before_the_first_one_is_an_error() {
    assert!(pins::parse_provenance("x} y {").is_err());
    assert!(pins::parse_provenance("}{").is_err());
}

#[test]
fn f8_a_change_on_a_side_branch_is_not_hidden_by_an_ours_merge() {
    let r = Scratch::new();
    let p = "claims/C-0001.md";
    r.commit(
        &[(p, &claim("C-0001", "assumed", "text")), ("a.txt", "1")],
        "base",
    );
    git(r.path(), &["checkout", "--quiet", "-b", "side"]);
    r.commit(&[(p, &claim("C-0001", "reported", "text"))], "side change");
    git(r.path(), &["checkout", "--quiet", "main"]);
    r.commit(&[("a.txt", "2")], "unrelated on main");
    git(
        r.path(),
        &[
            "merge",
            "--quiet",
            "-s",
            "ours",
            "side",
            "-m",
            "merge, ours",
        ],
    );
    let h = timeline::status_history(&r.git(), "HEAD", p).unwrap();
    let statuses: Vec<_> = h.iter().map(|e| e["status"].as_str().unwrap()).collect();
    assert_eq!(
        statuses,
        ["assumed", "reported"],
        "the side branch change must stay visible"
    );
}

#[test]
fn f8_a_status_that_only_a_merge_introduces_is_counted_once_at_the_merge() {
    let r = Scratch::new();
    let doc = |status: &str| {
        format!("[[claim]]\nid = \"D1-001\"\nstatus = \"{status}\"\nstatement = \"x\"\n")
    };
    r.commit(
        &[("registry/d1.toml", &doc("open")), ("a.txt", "0")],
        "base",
    );
    git(r.path(), &["checkout", "--quiet", "-b", "side"]);
    r.commit(&[("b.txt", "side")], "side work");
    git(r.path(), &["checkout", "--quiet", "main"]);
    r.commit(&[("a.txt", "main")], "main work");
    git(
        r.path(),
        &["merge", "--quiet", "--no-commit", "--no-ff", "side"],
    );
    std::fs::write(r.path().join("a.txt"), "merged").unwrap();
    std::fs::write(r.path().join("registry/d1.toml"), doc("answered")).unwrap();
    git(r.path(), &["add", "-A"]);
    git(
        r.path(),
        &[
            "commit",
            "--quiet",
            "-m",
            "merge that also answers the claim",
        ],
    );
    let h = registry::history(&r.git(), "HEAD").unwrap();
    assert_eq!(h["status_transitions"], 1, "{h}");
    // a branch merged cleanly is counted at its own commit, not again at the merge
    let c = Scratch::new();
    c.commit(
        &[("registry/d1.toml", &doc("open")), ("a.txt", "0")],
        "base",
    );
    git(c.path(), &["checkout", "--quiet", "-b", "side"]);
    c.commit(&[("registry/d1.toml", &doc("answered"))], "side answers");
    git(c.path(), &["checkout", "--quiet", "main"]);
    c.commit(&[("a.txt", "1")], "main work");
    git(
        c.path(),
        &["merge", "--quiet", "--no-ff", "side", "-m", "merge side"],
    );
    assert_eq!(
        registry::history(&c.git(), "HEAD").unwrap()["status_transitions"],
        1
    );
}

#[test]
fn f9_a_selection_survives_unshallowing_and_an_unrelated_history_merge() {
    let origin = Scratch::new();
    origin.commit(
        &[
            ("IDS.txt", "C-0001\n"),
            ("claims/C-0001.md", &claim("C-0001", "assumed", "one")),
        ],
        "one",
    );
    origin.commit(
        &[("claims/C-0001.md", &claim("C-0001", "assumed", "two"))],
        "two",
    );
    let (dir, state) = temp_state();
    let shallow = dir.path().join("shallow");
    let out = std::process::Command::new("git")
        .args([
            "clone",
            "--quiet",
            "--depth",
            "1",
            &format!("file://{}", origin.path().display()),
        ])
        .arg(&shallow)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let g = pulse::git::Git::open(&shallow).unwrap();
    let snap = State::open(&state)
        .unwrap()
        .capture(&g, "C-0001", "HEAD")
        .unwrap();
    State::open(&state)
        .unwrap()
        .visit(&g, "HEAD", true)
        .unwrap();
    git(&shallow, &["fetch", "--quiet", "--unshallow"]);
    let id = snap["id"].as_str().unwrap();
    assert_eq!(
        State::open(&state).unwrap().reopen(&g, id).unwrap()["state"],
        "ok"
    );
    assert!(
        State::open(&state)
            .unwrap()
            .visit(&g, "HEAD", false)
            .unwrap()
            .get("first_visit")
            .is_none(),
        "cursor kept"
    );
    // unrelated history merged in: the earlier identity stays valid
    let m = Scratch::new();
    m.commit(
        &[
            ("IDS.txt", "C-0001\n"),
            ("claims/C-0001.md", &claim("C-0001", "assumed", "one")),
        ],
        "one",
    );
    let snap = State::open(&state)
        .unwrap()
        .capture(&m.git(), "C-0001", "HEAD")
        .unwrap();
    git(m.path(), &["checkout", "--quiet", "--orphan", "other"]);
    git(m.path(), &["rm", "-rf", "--quiet", "."]);
    m.commit(&[("other.txt", "x")], "unrelated root");
    git(m.path(), &["checkout", "--quiet", "main"]);
    git(
        m.path(),
        &[
            "merge",
            "--quiet",
            "--allow-unrelated-histories",
            "other",
            "-m",
            "join",
        ],
    );
    assert_eq!(
        State::open(&state)
            .unwrap()
            .reopen(&m.git(), snap["id"].as_str().unwrap())
            .unwrap()["state"],
        "ok"
    );
}

#[test]
fn f10_to_f12_unreadable_and_oddly_named_records_are_reported() {
    let r = Scratch::new();
    r.commit_bytes(
        &[
            ("IDS.txt", b"C-0001\nC-0002\n"),
            ("claims/C-0001.md", &[0xff, 0xfe, 0x00, 0x41]),
            (
                "claims/c-0002.md",
                claim("C-0002", "assumed", "x").as_bytes(),
            ),
            (
                "claims/C-0003.MD",
                claim("C-0003", "assumed", "x").as_bytes(),
            ),
            (
                "claims/C-0004.md",
                claim("C-0004", "assumed", "fine").as_bytes(),
            ),
            ("claims/README.md", b"ignored"),
        ],
        "records",
    );
    let snap = record::load(&r.git(), "HEAD").unwrap();
    assert_eq!(snap.records.len(), 1);
    let problems: Vec<(&str, &str)> = snap
        .problems
        .iter()
        .map(|p| (p.path.as_str(), p.message.as_str()))
        .collect();
    assert!(
        problems
            .iter()
            .any(|(p, m)| *p == "claims/C-0001.md" && m.contains("UTF-8")),
        "{problems:?}"
    );
    assert!(
        problems
            .iter()
            .any(|(p, m)| *p == "claims/c-0002.md" && m.contains("not exactly")),
        "{problems:?}"
    );
    assert!(
        problems.iter().any(|(p, _)| *p == "claims/C-0003.MD"),
        "{problems:?}"
    );
    assert!(!problems.iter().any(|(p, _)| p.ends_with("README.md")));
    // a non-UTF-8 IDS.txt is a problem too
    let b = Scratch::new();
    b.commit_bytes(
        &[
            ("IDS.txt", &[0xff, 0xff]),
            (
                "claims/C-0001.md",
                claim("C-0001", "assumed", "x").as_bytes(),
            ),
        ],
        "bad ids",
    );
    let snap = record::load(&b.git(), "HEAD").unwrap();
    assert!(snap
        .problems
        .iter()
        .any(|p| p.path == "IDS.txt" && p.message.contains("UTF-8")));
    assert_eq!(snap.records.len(), 1);
}

#[test]
fn f11_and_f14_registry_oddities_are_reported() {
    let r = Scratch::new();
    r.commit_bytes(
        &[
            ("registry/binary.toml", &[0xff, 0xfe]),
            ("registry/dir.toml/inner.txt", b"a directory named like a registry file"),
            ("registry/ok.toml", b"[[claim]]\nid = \"D1-001\"\nstatus = \"open\"\n\n[[claim]]\nid = \"D1-002\"\nstatus = 1\n\n[[claim]]\nstatus = \"open\"\n\n[[claim]]\nid = \"D1-001\"\nstatus = \"open\"\n"),
            ("registry/single.toml", b"[claim]\nid = \"D1-009\"\nstatus = \"open\"\n"),
        ],
        "oddities",
    );
    let s = registry::summary(&r.git(), "HEAD").unwrap();
    let bad: Vec<&str> = s["unparsable_files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_str().unwrap())
        .collect();
    assert!(
        bad.contains(&"registry/binary.toml") && bad.contains(&"registry/dir.toml"),
        "{bad:?}"
    );
    assert_eq!(s["claims"], 2, "two valid entries (one duplicated id)");
    assert_eq!(s["malformed_claims"].as_array().unwrap().len(), 3, "{s}");
    assert_eq!(s["duplicate_ids"], json!(["D1-001"]));
    assert_eq!(
        formats::detect(&r.git(), "HEAD").unwrap()["formats"][0]["format"],
        "registry-toml"
    );
}

#[test]
fn f13_a_tag_on_a_blob_is_ignored_and_other_tags_still_work() {
    let r = Scratch::new();
    r.commit(&[("a.txt", "x")], "one");
    git(r.path(), &["tag", "lightweight"]);
    git(r.path(), &["tag", "-a", "annotated", "-m", "annotated"]);
    let blob = git(r.path(), &["rev-parse", "HEAD:a.txt"]);
    git(r.path(), &["tag", "blobtag", &blob]);
    let names: Vec<String> = r
        .git()
        .tags()
        .unwrap()
        .into_iter()
        .map(|t| t.name)
        .collect();
    assert_eq!(names, ["annotated", "lightweight"]);
    r.commit(&[("a.txt", "y")], "two");
    assert!(since::changes(&r.git(), "lightweight", "HEAD").is_ok());
}

#[test]
fn f15_f16_identifier_boundaries_and_link_titles() {
    assert_eq!(relations::bounded_ids("[C-00121, S-0003]"), ["S-0003"]);
    assert_eq!(
        relations::link_targets("[t](C-0012.md \"a title\") and [u](Q-0002.md#x \"t\")"),
        ["C-0012", "Q-0002"]
    );
}

#[test]
fn f17_an_upper_case_digest_verifies() {
    let r = Scratch::new();
    let content = "pdf bytes";
    let digest = pins::sha256_hex(content.as_bytes()).to_uppercase();
    r.commit(
        &[
            ("data/x.pdf", content),
            (
                "data/inputs.tsv",
                &format!(
                    "# header\ndata/x.pdf\thttps://example.org\tv1\t{}\t{digest}\n",
                    content.len()
                ),
            ),
        ],
        "inputs",
    );
    let got = inputs::check(&r.git(), "HEAD", "data/inputs.tsv").unwrap();
    assert_eq!(got["verified_count"], 1, "{got}");
}

#[test]
fn f18_a_byte_order_mark_is_ignored() {
    let text = format!("\u{feff}{}", claim("C-0001", "assumed", "x"));
    assert_eq!(
        record::parse("claims", "C-0001", &text).unwrap().status(),
        Some("assumed")
    );
}

#[test]
fn r6_since_says_when_the_range_is_not_linear() {
    let r = Scratch::new();
    r.commit(&[("a.txt", "1")], "base");
    git(r.path(), &["checkout", "--quiet", "-b", "side"]);
    let side = r.commit(&[("a.txt", "side")], "side");
    git(r.path(), &["checkout", "--quiet", "main"]);
    r.commit(&[("a.txt", "main")], "main");
    let got = since::changes(&r.git(), &side, "main").unwrap();
    assert_eq!(got["from_is_ancestor_of_to"], false);
}

// ---- second review (docs/REVIEW-IT2.md)

#[test]
fn n1_a_claim_brought_back_by_a_merge_is_reported_as_reintroduced() {
    let r = Scratch::new();
    let p = "claims/C-0001.md";
    r.commit(
        &[
            (p, &claim("C-0001", "assumed", "one")),
            ("claims/C-0002.md", &claim("C-0002", "assumed", "x")),
        ],
        "base",
    );
    git(r.path(), &["checkout", "--quiet", "-b", "side"]);
    r.commit(
        &[(p, &claim("C-0001", "assumed", "edited on side"))],
        "side edits",
    );
    git(r.path(), &["checkout", "--quiet", "main"]);
    git(r.path(), &["rm", "--quiet", p]);
    git(
        r.path(),
        &["commit", "--quiet", "-m", "main deletes C-0001"],
    );
    let _ = std::process::Command::new("git")
        .current_dir(r.path())
        .args(["merge", "side", "-m", "merge"])
        .output();
    git(r.path(), &["checkout", "--quiet", "side", "--", p]);
    git(r.path(), &["add", "-A"]);
    git(
        r.path(),
        &["commit", "--quiet", "-m", "merge, keeping the side version"],
    );
    let got = timeline::all_statement_edits(&r.git(), "HEAD").unwrap();
    assert_eq!(
        got["reintroduced_after_deletion"].as_array().unwrap().len(),
        1,
        "{got}"
    );
}

#[test]
fn n3_a_submodule_name_with_a_space_keeps_its_path() {
    let w = Scratch::new();
    w.commit(&[("README.md", "workspace")], "one");
    let head = git(w.path(), &["rev-parse", "HEAD"]);
    git(
        w.path(),
        &[
            "config",
            "-f",
            ".gitmodules",
            "submodule.my sub.path",
            "sub",
        ],
    );
    git(
        w.path(),
        &[
            "config",
            "-f",
            ".gitmodules",
            "submodule.my sub.url",
            "../sub",
        ],
    );
    git(w.path(), &["add", ".gitmodules"]);
    git(
        w.path(),
        &[
            "update-index",
            "--add",
            "--cacheinfo",
            &format!("160000,{head},sub"),
        ],
    );
    git(w.path(), &["commit", "--quiet", "-m", "pin"]);
    let r = workspace::report(w.path(), false).unwrap();
    assert_eq!(r["rows"][0]["path"], "sub", "{r}");
    assert!(r["rows"][0]["pinned"].is_string());
}

#[test]
fn n7_a_registry_commit_that_does_not_parse_is_listed() {
    let r = Scratch::new();
    let doc = |s: &str| format!("[[claim]]\nid = \"D1-001\"\nstatus = \"{s}\"\n");
    r.commit(&[("registry/d1.toml", &doc("derived"))], "c1");
    r.commit(&[("registry/d1.toml", "[[claim]")], "c2 broken");
    r.commit(&[("registry/d1.toml", &doc("checked"))], "c3");
    let h = registry::history(&r.git(), "HEAD").unwrap();
    assert_eq!(
        h["commits_with_unreadable_registry"]
            .as_array()
            .unwrap()
            .len(),
        1,
        "{h}"
    );
}

#[test]
fn n13_a_file_name_that_is_not_utf8_is_reported() {
    let r = Scratch::new();
    r.commit(
        &[("claims/C-0001.md", &claim("C-0001", "assumed", "x"))],
        "one",
    );
    let blob = {
        let out = std::process::Command::new("git")
            .current_dir(r.path())
            .args(["hash-object", "-w", "claims/C-0001.md"])
            .output()
            .unwrap();
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    };
    let idx = format!("100644 {blob}\tclaims/C-0009\u{ff}.md\n");
    let mut child = std::process::Command::new("git")
        .current_dir(r.path())
        .args(["update-index", "--index-info"])
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    use std::io::Write;
    let mut bytes = idx.into_bytes();
    // replace the UTF-8 encoding of U+00FF (c3 bf) by the single byte ff
    let at = bytes.windows(2).position(|w| w == [0xc3, 0xbf]).unwrap();
    bytes.splice(at..at + 2, [0xff]);
    child.stdin.take().unwrap().write_all(&bytes).unwrap();
    assert!(child.wait().unwrap().success());
    git(r.path(), &["commit", "--quiet", "-m", "odd name"]);
    let snap = record::load(&r.git(), "HEAD").unwrap();
    assert!(
        snap.problems
            .iter()
            .any(|p| p.message.contains("not valid UTF-8")),
        "{:?}",
        snap.problems.iter().map(|p| &p.message).collect::<Vec<_>>()
    );
    assert_eq!(snap.records.len(), 1);
}

// ---- A06 at core level: historical answer, then delayed evidence and a withdrawal

#[test]
fn a06_the_historical_answer_is_unchanged_and_the_retrospective_one_exposes_the_correction() {
    let r = Scratch::new();
    let rec = |id: &str, status: &str, extra: &str| {
        format!("---\nid: {id}\nkind: claim\nstatus: {status}\n{extra}---\n\n## Statement\n\ntext of {id}\n")
    };
    let at = r.commit(
        &[
            ("IDS.txt", "C-0001\nC-0002\nC-0003\nS-0001\nS-0002\n"),
            (
                "claims/C-0001.md",
                &rec("C-0001", "reported", "evidence: S-0001\n"),
            ),
            (
                "claims/C-0002.md",
                &rec("C-0002", "assumed", "assumes: C-0001\n"),
            ),
            (
                "claims/C-0003.md",
                &rec("C-0003", "assumed", "assumes: C-0002\n"),
            ),
            (
                "sources/S-0001.md",
                "---\nid: S-0001\nkind: source\nstatus: kept\n---\n\n## Statement\n\nsource one\n",
            ),
            (
                "sources/S-0002.md",
                "---\nid: S-0002\nkind: source\nstatus: kept\n---\n\n## Statement\n\nsource two\n",
            ),
        ],
        "first answer",
    );
    let before = pulse::retro::retrospect(&r.git(), "C-0001", &at, &at).unwrap();
    r.commit(
        &[(
            "claims/C-0001.md",
            &rec("C-0001", "reported", "evidence: S-0001, S-0002\n"),
        )],
        "delayed evidence",
    );
    r.commit(
        &[(
            "claims/C-0001.md",
            &rec("C-0001", "withdrawn", "evidence: S-0001, S-0002\n"),
        )],
        "withdrawal",
    );
    let got = pulse::retro::retrospect(&r.git(), "C-0001", &at, "HEAD").unwrap();
    assert_eq!(
        got["historical"], before["historical"],
        "the historical answer must not move"
    );
    assert_eq!(got["historical"]["status"], "reported");
    assert_eq!(got["historical"]["support"], json!(["S-0001"]));
    assert_eq!(got["corrections"]["status_changed"], true);
    assert_eq!(got["corrections"]["withdrawn"], true);
    assert_eq!(got["corrections"]["support_added"], json!(["S-0002"]));
    let affected: Vec<(&str, i64)> = got["affected"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| (a["record"].as_str().unwrap(), a["depth"].as_i64().unwrap()))
        .collect();
    assert_eq!(affected, [("C-0002", 1), ("C-0003", 2)], "{got}");
    // a claim that nothing corrected reports no correction
    let same = pulse::retro::retrospect(&r.git(), "C-0002", &at, "HEAD").unwrap();
    assert_eq!(same["corrections"]["status_changed"], false);
    assert_eq!(same["corrections"]["withdrawn"], false);
}

// ---- the shared reader keeps the exact semantics of the slow path

#[test]
fn shared_reader_keeps_absent_vs_error_and_sees_later_commits() {
    let r = Scratch::new();
    r.commit(&[("a.txt", "one")], "one");
    let g = r.git();
    assert_eq!(g.read("HEAD", "a.txt").unwrap().unwrap(), b"one");
    assert!(
        g.read("HEAD", "missing.txt").unwrap().is_none(),
        "absent file is None"
    );
    assert!(
        g.read("no-such-rev", "a.txt").is_err(),
        "a bad revision is an error, not an absent file"
    );
    assert!(g.read("HEAD", "").is_err(), "a directory is not a file");
    // a commit made after the reader started is visible to it
    r.commit(&[("a.txt", "two"), ("b.txt", "new")], "two");
    assert_eq!(g.read("HEAD", "a.txt").unwrap().unwrap(), b"two");
    assert_eq!(g.read("HEAD", "b.txt").unwrap().unwrap(), b"new");
    // and it still works after an error
    assert_eq!(g.read("HEAD~1", "a.txt").unwrap().unwrap(), b"one");
}

#[test]
fn inbox_reports_blockers_that_are_not_settled() {
    let r = Scratch::new();
    let rec = |id: &str, kind: &str, status: &str, extra: &str| {
        format!("---\nid: {id}\nkind: {kind}\ntitle: \"title of {id}\"\nstatus: {status}\n{extra}---\n\n## The item\n")
    };
    r.commit(
        &[
            ("IDS.txt", "T-0001\nT-0002\nT-0003\nQ-0001\n"),
            (
                "tasks/T-0001.md",
                &rec(
                    "T-0001",
                    "task",
                    "open",
                    "needs: [author]\nblocked_by: [T-0002]\n",
                ),
            ),
            (
                "tasks/T-0002.md",
                &rec("T-0002", "task", "open", "needs: [data]\n"),
            ),
            ("tasks/T-0003.md", &rec("T-0003", "task", "done", "")),
            (
                "questions/Q-0001.md",
                &rec("Q-0001", "question", "proposed", "blocked_by: [T-0003]\n"),
            ),
        ],
        "records",
    );
    let got = pulse::inbox::inbox(&r.git(), "HEAD").unwrap();
    assert_eq!(got["count"], 3);
    assert_eq!(
        got["ready"], 2,
        "T-0001 waits on an open task; Q-0001's blocker is done"
    );
    let t1 = got["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["id"] == "T-0001")
        .unwrap();
    assert_eq!(t1["waiting_on"], json!(["T-0002"]));
    assert_eq!(t1["needs"], json!(["author"]));
    assert_eq!(got["needs_author"], 1);
}

#[test]
fn a_diverged_submodule_reports_both_sides_not_zero() {
    let sub = Scratch::new();
    let c1 = sub.commit(&[("a.txt", "1")], "c1");
    let c2 = sub.commit(&[("a.txt", "2")], "c2");
    let w = Scratch::new();
    w.commit(&[("README.md", "workspace")], "one");
    git(
        w.path(),
        &["config", "-f", ".gitmodules", "submodule.sub.path", "sub"],
    );
    git(
        w.path(),
        &["config", "-f", ".gitmodules", "submodule.sub.url", "../sub"],
    );
    git(w.path(), &["add", ".gitmodules"]);
    git(
        w.path(),
        &[
            "update-index",
            "--add",
            "--cacheinfo",
            &format!("160000,{c2},sub"),
        ],
    );
    git(w.path(), &["commit", "--quiet", "-m", "pin c2"]);
    let out = std::process::Command::new("git")
        .args(["clone", "--quiet"])
        .arg(sub.path())
        .arg(w.path().join("sub"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    git(&w.path().join("sub"), &["checkout", "--quiet", &c1]);
    std::fs::write(w.path().join("sub/a.txt"), "diverged").unwrap();
    git(
        &w.path().join("sub"),
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.invalid",
            "commit",
            "--quiet",
            "-am",
            "d1",
        ],
    );
    let r = workspace::report(w.path(), false).unwrap();
    let row = &r["rows"][0];
    assert_eq!(row["state"], "diverged from pin", "{r}");
    assert!(row["commits_between"].is_null());
    assert_eq!(
        (
            row["commits_only_in_head"].as_i64(),
            row["commits_only_in_pin"].as_i64()
        ),
        (Some(1), Some(1)),
        "{row}"
    );
}

#[test]
fn inbox_includes_open_registry_claims() {
    let r = Scratch::new();
    r.commit(&[("registry/d1.toml", "[[claim]]\nid = \"D1-001\"\nstatus = \"open\"\nkind = \"question\"\nstatement = \"Is it exact?\"\n\n[[claim]]\nid = \"D1-002\"\nstatus = \"derived\"\nstatement = \"x\"\n")], "registry only");
    let got = pulse::inbox::inbox(&r.git(), "HEAD");
    // a repository with no ResearchGraph records may not load as records; the registry still counts
    let got = got.unwrap();
    assert_eq!(got["count"], 1, "{got}");
    assert_eq!(got["items"][0]["id"], "D1-001");
    assert_eq!(got["counts"]["registry claim open"], 1);
}

// ---- third review (docs/REVIEW-IT3.md)

#[test]
fn s1_a_folder_with_an_empty_git_directory_is_not_read_as_the_workspace() {
    let w = Scratch::new();
    w.commit(&[("README.md", "workspace")], "one");
    let head = git(w.path(), &["rev-parse", "HEAD"]);
    git(
        w.path(),
        &["config", "-f", ".gitmodules", "submodule.sub.path", "sub"],
    );
    git(
        w.path(),
        &["config", "-f", ".gitmodules", "submodule.sub.url", "../sub"],
    );
    git(w.path(), &["add", ".gitmodules"]);
    git(
        w.path(),
        &[
            "update-index",
            "--add",
            "--cacheinfo",
            &format!("160000,{head},sub"),
        ],
    );
    git(w.path(), &["commit", "--quiet", "-m", "pin"]);
    std::fs::create_dir_all(w.path().join("sub/.git")).unwrap();
    let r = workspace::report(w.path(), false).unwrap();
    assert_eq!(r["rows"][0]["state"], "not checked out", "{r}");
}

#[test]
fn s2_a_duplicate_id_does_not_let_a_settled_copy_unblock_a_waiting_record() {
    let r = Scratch::new();
    let rec = |id: &str, status: &str, extra: &str| {
        format!("---\nid: {id}\nkind: task\nstatus: {status}\n{extra}---\n\n## The item\n")
    };
    r.commit(
        &[
            (
                "tasks/T-0001.md",
                &rec("T-0001", "open", "blocked_by: [T-0002]\n"),
            ),
            ("tasks/T-0002.md", &rec("T-0002", "done", "")),
            ("claims/T-0002.md", &rec("T-0002", "open", "")),
        ],
        "duplicate id",
    );
    let got = pulse::inbox::inbox(&r.git(), "HEAD").unwrap();
    let t1 = got["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["id"] == "T-0001")
        .unwrap();
    assert_eq!(t1["ready"], false, "{got}");
}

#[test]
fn s3_s4_status_case_and_needs_spellings() {
    let r = Scratch::new();
    let rec = |id: &str, status: &str, needs: &str| {
        format!("---\nid: {id}\nkind: task\nstatus: {status}\n{needs}---\n\n## The item\n")
    };
    r.commit(
        &[
            (
                "tasks/T-0001.md",
                &rec("T-0001", "Open", "needs: [author]\n"),
            ),
            (
                "tasks/T-0002.md",
                &rec("T-0002", "OPEN", "needs: [\"author\", 'data']\n"),
            ),
            (
                "tasks/T-0003.md",
                &rec("T-0003", "open", "needs:\n  - author\n  - data\n"),
            ),
            (
                "registry/d1.toml",
                "[[claim]]\nid = \"D1-001\"\nstatus = \"Open\"\n",
            ),
        ],
        "spellings",
    );
    let got = pulse::inbox::inbox(&r.git(), "HEAD").unwrap();
    assert_eq!(got["count"], 4, "{got}");
    assert_eq!(got["needs_author"], 3, "{got}");
}

#[test]
fn s5_s6_retro_on_a_renamed_record_and_on_backwards_revisions() {
    let r = Scratch::new();
    let rec = |id: &str| {
        format!("---\nid: {id}\nkind: claim\nstatus: reported\nevidence: [S-0001]\n---\n\n## Statement\n\nx\n")
    };
    let c1 = r.commit(&[("claims/C-0010.md", &rec("C-0010"))], "one");
    git(r.path(), &["mv", "claims/C-0010.md", "claims/C-0011.md"]);
    std::fs::write(r.path().join("claims/C-0011.md"), rec("C-0011")).unwrap();
    git(r.path(), &["add", "-A"]);
    git(r.path(), &["commit", "--quiet", "-m", "rename"]);
    let got = pulse::retro::retrospect(&r.git(), "C-0010", &c1, "HEAD").unwrap();
    assert_eq!(got["corrections"]["withdrawn"], false, "{got}");
    assert_eq!(got["corrections"]["absent_at_now"], true);
    assert!(got["corrections"]["support_removed"].is_null());
    assert!(
        pulse::retro::retrospect(&r.git(), "C-0010", "HEAD", &c1).is_err(),
        "backwards must fail"
    );
}

#[test]
fn s7_a_newline_in_a_path_never_returns_another_files_bytes() {
    let r = Scratch::new();
    r.commit(&[("a.txt", "secret-a"), ("b.txt", "secret-b")], "two files");
    let g = r.git();
    assert_eq!(g.read("HEAD", "a.txt").unwrap().unwrap(), b"secret-a");
    // "a.txt\nHEAD:b.txt" would be two requests on a line-based protocol
    let got = g.read("HEAD", "a.txt\nHEAD:b.txt");
    assert!(
        !matches!(got, Ok(Some(ref b)) if b == b"secret-b" || b == b"secret-a"),
        "{got:?}"
    );
    assert_eq!(
        g.read("HEAD", "b.txt").unwrap().unwrap(),
        b"secret-b",
        "the reader still works"
    );
}

#[test]
fn since_classifies_statement_edits_as_draft_post_release_or_across() {
    let r = Scratch::new();
    let a = r.commit(
        &[
            ("claims/C-0001.md", &claim("C-0001", "assumed", "one")),
            ("claims/C-0002.md", &claim("C-0002", "assumed", "one")),
        ],
        "base",
    );
    let b = r.commit(
        &[("claims/C-0001.md", &claim("C-0001", "assumed", "two"))],
        "edit before any tag",
    );
    git(r.path(), &["tag", "v1"]);
    let c = r.commit(
        &[("claims/C-0002.md", &claim("C-0002", "assumed", "two"))],
        "edit after the tag",
    );
    let class = |from: &str, to: &str, id: &str| {
        let got = since::changes(&r.git(), from, to).unwrap();
        got["statement_edits"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["record"] == id)
            .map(|e| e["class"].as_str().unwrap().to_string())
    };
    // C-0001 was first tagged in v1 (it existed there): an edit before the tag is a draft edit
    assert_eq!(class(&a, &b, "C-0001").as_deref(), Some("draft"));
    // C-0002 is in v1 too; editing it after the tag is post-release
    assert_eq!(class(&b, &c, "C-0002").as_deref(), Some("post-release"));
    // a window that contains the tag is reported as straddling it
    assert_eq!(class(&a, &c, "C-0002").as_deref(), Some("across first tag"));
}

#[test]
fn n5_n6_inbox_names_unreadable_registry_files_and_nul_paths_are_refused() {
    let r = Scratch::new();
    r.commit_bytes(
        &[
            ("registry/bad.toml", b"[[claim]"),
            (
                "registry/ok.toml",
                b"[[claim]]\nid = \"D1-001\"\nstatus = \"open\"\n",
            ),
            ("a.txt", b"secret-a"),
            ("b.txt", b"secret-b"),
        ],
        "files",
    );
    let got = pulse::inbox::inbox(&r.git(), "HEAD").unwrap();
    assert_eq!(
        got["unreadable_registry_files"],
        json!(["registry/bad.toml"]),
        "{got}"
    );
    assert_eq!(got["count"], 1);
    let g = r.git();
    let out = g.read("HEAD", "a.txt\0HEAD:b.txt");
    assert!(
        !matches!(out, Ok(Some(ref b)) if b == b"secret-b"),
        "{out:?}"
    );
}

#[test]
fn evidence_lists_support_shared_support_and_transitive_dependants() {
    let r = Scratch::new();
    let rec = |id: &str, kind: &str, extra: &str| {
        format!("---\nid: {id}\nkind: {kind}\nstatus: reported\ntitle: \"t {id}\"\n{extra}---\n\n## Statement\n\nx\n")
    };
    r.commit(
        &[
            (
                "claims/C-0001.md",
                &rec("C-0001", "claim", "evidence: [S-0001, S-0009]\n"),
            ),
            (
                "claims/C-0002.md",
                &rec("C-0002", "claim", "evidence: [S-0001]\nassumes: [C-0001]\n"),
            ),
            (
                "claims/C-0003.md",
                &rec("C-0003", "claim", "assumes: [C-0002]\n"),
            ),
            ("sources/S-0001.md", &rec("S-0001", "source", "")),
        ],
        "graph",
    );
    let got = pulse::evidence::evidence(&r.git(), "HEAD", "C-0001").unwrap();
    let s1 = got["support"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == "S-0001")
        .unwrap();
    assert_eq!(s1["also_supports"], json!(["C-0002"]));
    assert_eq!(s1["title"], "t S-0001");
    let missing = got["support"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == "S-0009")
        .unwrap();
    assert_eq!(
        missing["missing"], true,
        "support that has no record is flagged"
    );
    assert_eq!(got["rests_on_it"], json!(["C-0002", "C-0003"]));
}

#[test]
fn a_directory_named_like_a_record_is_a_problem_and_blobs_are_read_by_id() {
    let r = Scratch::new();
    r.commit(
        &[
            (
                "claims/C-0001.md/inner.txt",
                "a directory where a record should be",
            ),
            ("claims/C-0002.md", &claim("C-0002", "assumed", "fine")),
        ],
        "odd tree",
    );
    let snap = record::load(&r.git(), "HEAD").unwrap();
    assert_eq!(snap.records.len(), 1);
    assert!(
        snap.problems
            .iter()
            .any(|p| p.path == "claims/C-0001.md" && p.message.contains("not a file")),
        "{:?}",
        snap.problems
            .iter()
            .map(|p| (&p.path, &p.message))
            .collect::<Vec<_>>()
    );
}

#[test]
fn it5_r1_a_non_ascii_name_is_reported_and_r4_a_failed_listing_is_an_error() {
    let r = Scratch::new();
    r.commit(
        &[
            ("IDS.txt", "C-0001\n"),
            ("claims/C-0001.md", &claim("C-0001", "reported", "fine")),
            (
                "claims/C-0004\u{e9}.md",
                &claim("C-0004", "reported", "misspelt"),
            ),
            ("claims/notes.md", "not a record, ASCII, ignored\n"),
        ],
        "names",
    );
    let snap = pulse::record::load(&r.git(), "HEAD").unwrap();
    let probs: Vec<&str> = snap.problems.iter().map(|p| p.path.as_str()).collect();
    assert_eq!(probs, ["claims/C-0004\u{e9}.md"], "{:?}", snap.problems);
    assert!(r
        .git()
        .tree_entries("0123456789abcdef0123456789abcdef01234567", "claims")
        .is_err());
    assert!(r
        .git()
        .tree_entries("HEAD", "no-such-dir")
        .unwrap()
        .is_empty());
}

#[test]
fn workspace_inbox_sums_what_waits_in_each_project() {
    let sub = Scratch::new();
    let q = "---\nid: Q-0001\nkind: question\nstatus: open\ntitle: \"q\"\nneeds: [author]\n---\n\n## Statement\n\nWhy?\n";
    let t = "---\nid: T-0001\nkind: task\nstatus: open\ntitle: \"t\"\n---\n\n## Statement\n\nDo.\n";
    let head = sub.commit(
        &[
            ("IDS.txt", "Q-0001\nT-0001\n"),
            ("questions/Q-0001.md", q),
            ("tasks/T-0001.md", t),
        ],
        "records",
    );
    let w = Scratch::new();
    w.commit(&[("README.md", "workspace")], "one");
    let out = std::process::Command::new("git")
        .args(["clone", "--quiet"])
        .arg(sub.path())
        .arg(w.path().join("sub"))
        .output()
        .unwrap();
    assert!(out.status.success());
    git(
        w.path(),
        &["config", "-f", ".gitmodules", "submodule.sub.path", "sub"],
    );
    git(
        w.path(),
        &["config", "-f", ".gitmodules", "submodule.sub.url", "../sub"],
    );
    git(w.path(), &["add", ".gitmodules"]);
    git(
        w.path(),
        &[
            "update-index",
            "--add",
            "--cacheinfo",
            &format!("160000,{head},sub"),
        ],
    );
    git(w.path(), &["commit", "--quiet", "-m", "pin"]);
    let r = workspace::report_with(w.path(), false, true).unwrap();
    assert_eq!(r["rows"][0]["inbox"]["waiting"], 2, "{r}");
    assert_eq!(r["rows"][0]["inbox"]["needs_author"], 1, "{r}");
    assert_eq!(
        (r["waiting"].as_u64(), r["needs_author"].as_u64()),
        (Some(2), Some(1))
    );
    let plain = workspace::report(w.path(), false).unwrap();
    assert!(
        plain["rows"][0]["inbox"].is_null() && plain["waiting"].is_null(),
        "opt-in only"
    );
}

/// REVIEW-IT1 R2 (reproduced in iteration 3 by the open-items register): a missing path with a
/// space made the batch reader wait for ever, because `HEAD:a b.csv missing` was read as an
/// object of kind `b.csv` and size `missing`. Each call runs on a thread with a time limit.
#[test]
fn it1_r2_a_missing_path_with_a_space_does_not_hang_the_batch_reader() {
    let r = Scratch::new();
    r.commit_bytes(&[("data/x y.csv", b"a,b\n"), ("data/z.csv", b"c\n")], "c");
    let git = r.git();
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut b = git.batch().unwrap();
        let missing = b.read("HEAD", "data/a b.csv").unwrap();
        let missing_dir = b.list("HEAD", "no such/dir").unwrap();
        let present = b.read("HEAD", "data/x y.csv").unwrap();
        let after = b.read("HEAD", "data/z.csv").unwrap();
        tx.send((missing, missing_dir, present, after)).unwrap();
    });
    let (missing, missing_dir, present, after) = rx
        .recv_timeout(std::time::Duration::from_secs(20))
        .expect("the batch reader hung on a missing path with a space");
    assert_eq!(missing, None);
    assert_eq!(missing_dir, None);
    assert_eq!(present.as_deref(), Some(&b"a,b\n"[..]));
    assert_eq!(
        after.as_deref(),
        Some(&b"c\n"[..]),
        "the stream stays in step"
    );
}

/// IT1-R9: `compare` names a record that no longer parses or is not UTF-8, instead of giving a
/// `null` status.
#[test]
fn it1_r9_compare_reports_a_record_that_no_longer_parses() {
    let r = Scratch::new();
    let good = "---\nid: Q-0001\nkind: question\nstatus: open\n---\n\n## Statement\n\nx\n";
    r.commit(&[("questions/Q-0001.md", good)], "good");
    let (_d, p) = temp_state();
    let mut st = State::open(&p).unwrap();
    let snap = st.capture(&r.git(), "Q-0001", "HEAD").unwrap();
    let id = snap["id"].as_str().unwrap().to_string();
    r.commit(&[("questions/Q-0001.md", "no front matter\n")], "broken");
    let e = st.compare(&r.git(), &id, "HEAD").unwrap_err().to_string();
    assert!(e.contains("questions/Q-0001.md"), "{e}");
    r.commit_bytes(
        &[("questions/Q-0001.md", &[0xff, 0xfe, b'x'][..])],
        "binary",
    );
    let e = st.compare(&r.git(), &id, "HEAD").unwrap_err().to_string();
    assert!(e.contains("UTF-8"), "{e}");
}

/// Builds a workspace whose `.gitmodules` names `path` and pins it to the workspace's own HEAD.
fn workspace_with_submodule(w: &Scratch, path: &str) {
    w.commit(&[("README.md", "workspace")], "one");
    let head = git(w.path(), &["rev-parse", "HEAD"]);
    std::fs::write(
        w.path().join(".gitmodules"),
        format!("[submodule \"s\"]\n\tpath = {path}\n\turl = https://example.invalid/s.git\n"),
    )
    .unwrap();
    git(w.path(), &["add", ".gitmodules"]);
    if !path.contains(':') {
        git(
            w.path(),
            &[
                "update-index",
                "--add",
                "--cacheinfo",
                &format!("160000,{head},{path}"),
            ],
        );
    }
    git(w.path(), &["commit", "--quiet", "-m", "pin a submodule"]);
}

/// REVIEW-IT4 N7: a `.git` file that points back at the workspace's git directory is not read
/// as a project (its HEAD would be the workspace's own).
#[test]
fn it4_n7_a_gitfile_pointing_at_the_workspace_is_not_a_project() {
    let w = Scratch::new();
    workspace_with_submodule(&w, "sub");
    std::fs::create_dir_all(w.path().join("sub")).unwrap();
    std::fs::write(w.path().join("sub/.git"), "gitdir: ../.git\n").unwrap();
    let r = workspace::report(w.path(), false).unwrap();
    assert_eq!(
        r["rows"][0]["state"], "points at the workspace repository",
        "{r}"
    );
}

/// REVIEW-IT4 N9: a `.gitmodules` path with `:` is not read, and the report names it.
#[test]
fn it4_n9_a_path_that_leaves_the_workspace_is_named_not_dropped() {
    let w = Scratch::new();
    workspace_with_submodule(&w, "c:/elsewhere");
    let r = workspace::report(w.path(), false).unwrap();
    assert_eq!(r["submodules"], 0, "{r}");
    assert_eq!(r["skipped_paths"], json!(["c:/elsewhere"]), "{r}");
}

/// REVIEW-CLOSE1 CL1-11, CL1-4 and the stream after a skip: a symbolic link named like a record
/// is reported as a link, not read as the record's text; a gitlink read through the batch reader
/// says "submodule"; and after either answer the reader stays in step.
#[test]
fn close1_symlinks_and_gitlinks_are_named_and_the_reader_stays_in_step() {
    let r = Scratch::new();
    r.commit_bytes(
        &[(
            "claims/C-0002.md",
            claim("C-0002", "assumed", "fine").as_bytes(),
        )],
        "c",
    );
    let blob = {
        std::fs::write(r.path().join("t.txt"), "../elsewhere.md").unwrap();
        git(r.path(), &["hash-object", "-w", "t.txt"])
    };
    // A gitlink to a commit this repository does not have: git answers "<id> submodule".
    let absent = "1234567890abcdef1234567890abcdef12345678";
    git(
        r.path(),
        &[
            "update-index",
            "--add",
            "--cacheinfo",
            &format!("120000,{blob},claims/C-0001.md"),
        ],
    );
    git(
        r.path(),
        &[
            "update-index",
            "--add",
            "--cacheinfo",
            &format!("160000,{absent},sub"),
        ],
    );
    git(r.path(), &["commit", "--quiet", "-m", "link and gitlink"]);
    let g = r.git();
    let snap = record::load(&g, "HEAD").unwrap();
    let p = snap
        .problems
        .iter()
        .find(|p| p.path == "claims/C-0001.md")
        .expect("the link is reported");
    assert_eq!(p.message, "is a symbolic link, not a file");
    assert_eq!(snap.records.len(), 1, "C-0002 still loads");
    let mut b = g.batch().unwrap();
    let e = b.read("HEAD", "sub").unwrap_err().to_string();
    assert!(e.contains("is a submodule, not a file"), "{e}");
    let e = b.read("HEAD", "claims").unwrap_err().to_string();
    assert!(e.contains("is a tree, not a file"), "{e}");
    let text = b.read_text("HEAD", "claims/C-0002.md").unwrap().unwrap();
    assert!(text.contains("C-0002"), "in step after the skips");
}

/// Writes `size` zero bytes into the object store of `dir` as a blob. The bytes come from a
/// reader and go straight into `git hash-object --stdin`, so neither this process nor git holds the
/// whole content in memory; zeros compress to almost nothing on disk.
fn hash_zeros(dir: &std::path::Path, size: u64) -> String {
    use std::io::{Read, Write};
    use std::process::{Command, Stdio};
    let mut child = Command::new("git")
        .args(["-c", "safe.directory=*", "-c", "core.autocrlf=false", "-C"])
        .arg(dir)
        .args(["hash-object", "-w", "--stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("git runs");
    let mut stdin = child.stdin.take().expect("git stdin");
    let writer = std::thread::spawn(move || {
        let mut zeros = std::io::repeat(0).take(size);
        std::io::copy(&mut zeros, &mut stdin).expect("git reads the stream");
        stdin.flush().ok();
    });
    let out = child.wait_with_output().expect("git finishes");
    writer.join().expect("writer thread");
    assert!(
        out.status.success(),
        "hash-object: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

/// REVIEW-CLOSE3 CL3-2: an object over `MAX_OBJECT` is refused on every path. The batch reader
/// (`record::load`, behind `pulse scan`) refuses an IDS.txt of 256 MiB + 1 bytes and names the
/// limit. `Git::read`, behind `pulse formats`, falls back to `git cat-file blob` on that error and
/// loads all of it, and `formats` then reports "IDS.txt present". The object is streamed into git.
#[test]
fn close3_cl3_2_an_object_over_the_limit_is_refused_on_every_path() {
    let w = Scratch::new();
    let blob = hash_zeros(w.path(), pulse::git::MAX_OBJECT as u64 + 1);
    git(
        w.path(),
        &[
            "update-index",
            "--add",
            "--cacheinfo",
            &format!("100644,{blob},IDS.txt"),
        ],
    );
    git(
        w.path(),
        &["commit", "--quiet", "-m", "an IDS.txt over the limit"],
    );
    let g = w.git();
    let limit = "more than the 256 MiB";
    let mut mismatches = Vec::new();

    // scan: the batch reader refuses the file and says why.
    let snap = record::load(&g, "HEAD").unwrap();
    match snap.problems.iter().find(|p| p.path == "IDS.txt") {
        Some(p) if p.message.contains(limit) => {}
        other => mismatches.push(format!(
            "scan (record::load): {:?}",
            other.map(|p| &p.message)
        )),
    }
    // The library function behind `pulse formats`: it must refuse as well, not return the bytes.
    match g.read("HEAD", "IDS.txt") {
        Err(e) if e.to_string().contains(limit) => {}
        Err(e) => mismatches.push(format!("Git::read: an error, but not the limit: {e}")),
        Ok(None) => mismatches.push("Git::read: absent, although IDS.txt is at HEAD".into()),
        Ok(Some(bytes)) => mismatches.push(format!("Git::read: loaded {} bytes", bytes.len())),
    }
    // What `pulse formats` says about the same file.
    let f = formats::detect(&g, "HEAD").unwrap();
    let says_present = f["formats"].as_array().into_iter().flatten().any(|x| {
        x["evidence"]
            .as_str()
            .is_some_and(|e| e.contains("IDS.txt present"))
    });
    if says_present {
        mismatches.push(format!("formats says IDS.txt is present: {f}"));
    }
    assert!(
        mismatches.is_empty(),
        "the limit is not applied on every path:\n  {}",
        mismatches.join("\n  ")
    );
}

/// Runs `git <args>` in `dir` with `input` on its standard input; returns its standard output.
fn git_with_input(dir: &std::path::Path, args: &[&str], input: &[u8]) -> String {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let mut child = Command::new("git")
        .args(["-c", "safe.directory=*", "-C"])
        .arg(dir)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("git runs");
    child.stdin.take().unwrap().write_all(input).unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

/// REVIEW-CLOSE3 CL3-6: a gitlink reads "is a submodule, not a file" on every path: the record
/// listing (`record::load`), the batch reader, and the slow path (`Git::read` after a batch error).
#[test]
fn close3_cl3_6_a_gitlink_is_a_submodule_on_every_path() {
    let w = Scratch::new();
    w.commit(
        &[("claims/C-0002.md", &claim("C-0002", "assumed", "fine"))],
        "one",
    );
    let absent = "1234567890abcdef1234567890abcdef12345678";
    for path in ["claims/C-0001.md", "sub"] {
        git(
            w.path(),
            &[
                "update-index",
                "--add",
                "--cacheinfo",
                &format!("160000,{absent},{path}"),
            ],
        );
    }
    git(w.path(), &["commit", "--quiet", "-m", "gitlinks"]);
    let g = w.git();
    let mut mismatches = Vec::new();

    let snap = record::load(&g, "HEAD").unwrap();
    let listed = snap
        .problems
        .iter()
        .find(|p| p.path == "claims/C-0001.md")
        .map(|p| p.message.clone());
    if listed.as_deref() != Some("is a submodule, not a file") {
        mismatches.push(format!("record listing: {listed:?}"));
    }
    let want: Result<(), String> = Err("HEAD:sub is a submodule, not a file".to_string());
    let mut batch = g.batch().unwrap();
    let batched = batch
        .read("HEAD", "sub")
        .map(|_| ())
        .map_err(|e| e.to_string());
    if batched != want {
        mismatches.push(format!("batch reader: {batched:?}"));
    }
    let slow = g.read("HEAD", "sub").map(|_| ()).map_err(|e| e.to_string());
    if slow != want {
        mismatches.push(format!("Git::read (slow path): {slow:?}"));
    }
    assert!(
        mismatches.is_empty(),
        "a gitlink is not a submodule on every path:\n  {}",
        mismatches.join("\n  ")
    );
}

/// REVIEW-CLOSE3 CL3-6, the parent-tree lookup: names next to a gitlink, and paths under it, stay
/// absent on the batch reader and on `Git::read`. Git 2.39 answers "missing" for each of them, so
/// each read goes through the tree entry lookup; the gitlink itself is covered by the test above.
#[test]
fn cl3_6_a_name_next_to_a_gitlink_is_absent_on_every_path() {
    let w = Scratch::new();
    w.commit(&[("sub.md", "x"), ("dir/file.md", "y")], "one");
    let absent = "1234567890abcdef1234567890abcdef12345678";
    git(
        w.path(),
        &[
            "update-index",
            "--add",
            "--cacheinfo",
            &format!("160000,{absent},sub"),
        ],
    );
    git(w.path(), &["commit", "--quiet", "-m", "gitlink"]);
    let g = w.git();
    let mut batch = g.batch().unwrap();
    assert_eq!(
        batch.read("HEAD", "sub.md").unwrap().as_deref(),
        Some(&b"x"[..])
    );
    for path in ["su", "sub2", "dir/sub", "sub/x", "dir/file.md/x"] {
        assert_eq!(
            batch.read("HEAD", path).unwrap(),
            None,
            "batch reader: {path}"
        );
        assert_eq!(g.read("HEAD", path).unwrap(), None, "Git::read: {path}");
    }
}

/// REVIEW-CLOSE3 CL3-10: a short id that names two commits is reported as ambiguous, by `Git::commit`
/// (every `--rev` in the core) and by `retrospect`, not as an unknown revision.
#[test]
fn close3_cl3_10_an_ambiguous_revision_is_named_as_ambiguous() {
    let w = Scratch::new();
    // A chain of 1500 commits from one fast-import process: some four-character prefix is shared.
    let mut stream = String::new();
    for i in 0..1500 {
        let msg = format!("c{i}");
        stream.push_str(&format!(
            "commit refs/heads/main\ncommitter t <t@example.invalid> {} +0000\ndata {}\n{msg}\n",
            1_700_000_000 + i,
            msg.len()
        ));
    }
    git_with_input(w.path(), &["fast-import", "--quiet"], stream.as_bytes());
    let ids = git(w.path(), &["rev-list", "--all"]);
    let mut seen = std::collections::HashSet::new();
    let prefix = ids
        .lines()
        .find(|id| !seen.insert(&id[..4]))
        .map(|id| id[..4].to_string())
        .expect("two commits share a four-character prefix");
    let g = w.git();
    let mut mismatches = Vec::new();

    let want: Result<String, String> = Err(format!("{prefix} is ambiguous"));
    let got: Result<String, String> = g.commit(&prefix).map_err(|e| e.to_string());
    if got != want {
        mismatches.push(format!("Git::commit: {got:?}"));
    }
    let retro = pulse::retro::retrospect(&g, "C-0001", &prefix, "HEAD")
        .map(|_| ())
        .map_err(|e| e.to_string());
    if retro != Err(format!("{prefix} is ambiguous")) {
        mismatches.push(format!("retrospect: {retro:?}"));
    }
    let unknown = g.commit("nosuch").map_err(|e| e.to_string());
    if unknown != Err("unknown revision nosuch".to_string()) {
        mismatches.push(format!("unknown revision: {unknown:?}"));
    }
    assert!(
        mismatches.is_empty(),
        "an ambiguous revision is not named as ambiguous:\n  {}",
        mismatches.join("\n  ")
    );
}
