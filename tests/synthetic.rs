//! Negative and edge cases on small repositories built inside the tests, so they depend on no real project.
mod support;
use pulse::{record, state::State, timeline};
use support::*;

#[test]
fn malformed_and_mismatched_records_are_reported_not_skipped() {
    let r = Scratch::new();
    r.commit(
        &[
            ("IDS.txt", "C-0001\nC-0002\nC-0003\nC-0004\n"),
            ("claims/C-0001.md", &claim("C-0001", "assumed", "ok")),
            ("claims/C-0002.md", "no front matter at all"),
            (
                "claims/C-0003.md",
                &claim("C-0009", "assumed", "wrong id inside"),
            ),
            ("claims/README.md", "ignored"),
        ],
        "records",
    );
    let snap = record::load(&r.git(), "HEAD").unwrap();
    assert_eq!(snap.records.len(), 1);
    assert_eq!(snap.problems.len(), 2, "{:?}", snap.problems);
    let s = snap.summary();
    assert_eq!(
        s["ids_without_record"],
        serde_json::json!(["C-0002", "C-0003", "C-0004"])
    );
    assert_eq!(snap.records[0].fields["project_field"], "kept");
}

#[test]
fn a_missing_ids_file_is_a_problem() {
    let r = Scratch::new();
    r.commit(
        &[("claims/C-0001.md", &claim("C-0001", "assumed", "x"))],
        "no ids",
    );
    let snap = record::load(&r.git(), "HEAD").unwrap();
    assert!(snap.problems.iter().any(|p| p.path == "IDS.txt"));
    assert_eq!(
        snap.summary()["records_without_id"],
        serde_json::json!(["C-0001"])
    );
}

#[test]
fn edits_before_the_first_tag_are_draft_and_after_it_post_release() {
    let r = Scratch::new();
    let p = "claims/C-0001.md";
    r.commit(&[(p, &claim("C-0001", "assumed", "first"))], "add");
    r.commit(&[(p, &claim("C-0001", "assumed", "second"))], "draft edit");
    git(r.path(), &["tag", "v0.1.0"]);
    r.commit(
        &[(p, &claim("C-0001", "computed", "second"))],
        "status only",
    );
    r.commit(
        &[(p, &claim("C-0001", "computed", "third"))],
        "post-release edit",
    );
    let g = r.git();
    let report = timeline::claim_report(&g, "HEAD", "C-0001").unwrap();
    let edits = report["statement_edits"].as_array().unwrap();
    assert_eq!(edits.len(), 2);
    assert_eq!(edits[0]["class"], "draft");
    assert_eq!(edits[1]["class"], "post-release");
    assert_eq!(edits[1]["first_tag"], "v0.1.0");
    let statuses: Vec<_> = report["status_history"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["status"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(statuses, ["assumed", "computed"]);
}

#[test]
fn a_reused_identifier_after_deletion_is_not_an_edit() {
    let r = Scratch::new();
    let p = "claims/C-0001.md";
    r.commit(
        &[(p, &claim("C-0001", "assumed", "boilerplate example"))],
        "add",
    );
    r.remove(p, "delete");
    r.commit(
        &[(p, &claim("C-0001", "assumed", "a different claim"))],
        "re-add",
    );
    let all = timeline::all_statement_edits(&r.git(), "HEAD").unwrap();
    assert_eq!(all["edits"].as_array().unwrap().len(), 0);
    assert_eq!(
        all["reintroduced_after_deletion"].as_array().unwrap().len(),
        1
    );
}

#[test]
fn unreleased_claims_are_labelled_unreleased() {
    let r = Scratch::new();
    let p = "claims/C-0001.md";
    r.commit(&[(p, &claim("C-0001", "assumed", "a"))], "add");
    r.commit(&[(p, &claim("C-0001", "assumed", "b"))], "edit");
    let all = timeline::all_statement_edits(&r.git(), "HEAD").unwrap();
    assert_eq!(all["unreleased"], 1);
}

#[test]
fn a_frozen_selection_survives_new_commits_and_rename_of_the_folder() {
    let r = Scratch::new();
    let p = "claims/C-0001.md";
    let c1 = r.commit(
        &[
            ("IDS.txt", "C-0001\n"),
            (p, &claim("C-0001", "assumed", "old text")),
        ],
        "add",
    );
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().join("state.json");
    let snap = State::open(&state)
        .unwrap()
        .capture(&r.git(), "C-0001", "HEAD")
        .unwrap();
    let id = snap["id"].as_str().unwrap().to_string();
    r.commit(&[(p, &claim("C-0001", "computed", "new text"))], "edit");
    let again = State::open(&state).unwrap(); // a fresh load, as a separate process would do
    let reopened = again.reopen(&r.git(), &id).unwrap();
    assert_eq!(reopened["state"], "ok");
    assert_eq!(reopened["statement"], "old text");
    let cmp = again.compare(&r.git(), &id, "HEAD").unwrap();
    assert_eq!(cmp["same_bytes"], false);
    assert_eq!(cmp["current"]["statement"], "new text");
    // capturing the same thing twice yields the same selection
    let twice = State::open(&state)
        .unwrap()
        .capture(&r.git(), "C-0001", &c1)
        .unwrap();
    assert_eq!(twice["id"], snap["id"]);
}

#[test]
fn a_frozen_commit_that_no_longer_exists_is_unavailable_and_never_replaced() {
    let r = Scratch::new();
    r.commit(
        &[
            ("IDS.txt", "C-0001\n"),
            ("claims/C-0001.md", &claim("C-0001", "assumed", "first")),
        ],
        "one",
    );
    r.commit(
        &[("claims/C-0001.md", &claim("C-0001", "assumed", "second"))],
        "two",
    );
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().join("state.json");
    let snap = State::open(&state)
        .unwrap()
        .capture(&r.git(), "C-0001", "HEAD")
        .unwrap();
    let id = snap["id"].as_str().unwrap().to_string();
    // history is rewritten: the captured commit is dropped, the root commit (repository identity) stays
    git(r.path(), &["reset", "--quiet", "--hard", "HEAD~1"]);
    git(r.path(), &["reflog", "expire", "--expire=now", "--all"]);
    git(r.path(), &["gc", "--quiet", "--prune=now"]);
    let reopened = State::open(&state).unwrap().reopen(&r.git(), &id).unwrap();
    assert_eq!(reopened["state"], "unavailable");
    assert!(reopened["reason"]
        .as_str()
        .unwrap()
        .contains("commit not found"));
    assert!(
        reopened.get("statement").is_none(),
        "no content may be substituted"
    );
}

#[test]
fn a_selection_is_refused_in_a_different_repository() {
    let (a, b) = (Scratch::new(), Scratch::new());
    a.commit(
        &[("claims/C-0001.md", &claim("C-0001", "assumed", "x"))],
        "a",
    );
    b.commit(
        &[("claims/C-0001.md", &claim("C-0001", "assumed", "x"))],
        "b",
    );
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().join("state.json");
    let snap = State::open(&state)
        .unwrap()
        .capture(&a.git(), "C-0001", "HEAD")
        .unwrap();
    let err = State::open(&state)
        .unwrap()
        .reopen(&b.git(), snap["id"].as_str().unwrap())
        .unwrap_err();
    assert!(err.to_string().contains("different repository"), "{err}");
}

#[test]
fn rewritten_history_is_reported_by_visit() {
    let r = Scratch::new();
    r.commit(&[("IDS.txt", "C-0001\n")], "one");
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().join("state.json");
    let mut st = State::open(&state).unwrap();
    assert_eq!(
        st.visit(&r.git(), "HEAD", true).unwrap()["first_visit"],
        true
    );
    r.commit(&[("IDS.txt", "C-0001\nC-0002\n")], "two");
    let report = st.visit(&r.git(), "HEAD", false).unwrap();
    assert_eq!(report["commits"], 1);
    st.visit(&r.git(), "HEAD", true).unwrap();
    // amend the tip so the stored cursor is no longer an ancestor of head
    git(
        r.path(),
        &["commit", "--quiet", "--amend", "-m", "two, rewritten"],
    );
    let report = st.visit(&r.git(), "HEAD", false).unwrap();
    assert_eq!(report["history_rewritten"], true);
}

#[test]
fn formats_are_named_and_unknown_repositories_say_so() {
    let toml = Scratch::new();
    toml.commit(
        &[(
            "registry/d1.toml",
            "[[claim]]\nid = \"D1-001\"\nstatus = \"open\"\nstatement = \"x\"\n",
        )],
        "registry",
    );
    let f = pulse::formats::detect(&toml.git(), "HEAD").unwrap();
    assert_eq!(f["formats"][0]["format"], "registry-toml");
    let c = pulse::registry::load(&toml.git(), &mut toml.git().batch().unwrap(), "HEAD")
        .unwrap()
        .claims;
    assert_eq!(
        (c.len(), c[0].id.as_str(), c[0].status.as_str()),
        (1, "D1-001", "open")
    );

    let none = Scratch::new();
    none.commit(&[("notes.txt", "nothing here")], "unknown");
    let f = pulse::formats::detect(&none.git(), "HEAD").unwrap();
    assert!(f["formats"].as_array().unwrap().is_empty());
    assert!(f["note"].as_str().unwrap().contains("nothing was read"));
}

#[test]
fn an_unparsable_registry_file_is_reported_not_skipped() {
    let r = Scratch::new();
    r.commit(
        &[
            ("registry/d1.toml", "[[claim]\nbroken"),
            (
                "registry/d3.toml",
                "[[claim]]\nid = \"D3-001\"\nstatus = \"open\"\n",
            ),
        ],
        "mixed",
    );
    let loaded = pulse::registry::load(&r.git(), &mut r.git().batch().unwrap(), "HEAD").unwrap();
    assert_eq!(loaded.claims.len(), 1);
    assert_eq!(loaded.unparsable, ["registry/d1.toml"]);
}

#[test]
fn registry_history_finds_a_status_change_and_a_statement_edit() {
    let r = Scratch::new();
    let doc = |status: &str, text: &str| {
        format!("[[claim]]\nid = \"D1-001\"\nstatus = \"{status}\"\nstatement = \"{text}\"\n")
    };
    r.commit(&[("registry/d1.toml", &doc("open", "a"))], "one");
    r.commit(&[("registry/d1.toml", &doc("answered", "a"))], "two");
    r.commit(&[("registry/d1.toml", &doc("answered", "b"))], "three");
    let h = pulse::registry::history(&r.git(), "HEAD").unwrap();
    assert_eq!(h["commits_touching_registry"], 3);
    assert_eq!(h["status_transitions"], 1);
    assert_eq!(h["transition_pairs"]["open->answered"], 1);
    assert_eq!(h["statement_edits"].as_array().unwrap().len(), 1);
}
