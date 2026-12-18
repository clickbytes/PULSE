use pulse::{
    record,
    solution::{
        digest,
        draft::{
            saved::{DraftProblem, SavedDraft, SavedSample},
            ClaimDraft, DraftAvailability, DraftContextSource,
        },
        Mapping, Workspace,
    },
    verification::FrozenSample,
};
use serde_json::json;
use std::{fs, path::Path};

fn draft(study: &str) -> ClaimDraft {
    ClaimDraft {
        study: study.into(),
        id: "C-0007".into(),
        title: "Test a stated limit".into(),
        statement: "The stated inequality holds when x < y.".into(),
        quantifier: "For each observed point".into(),
        scope: "The stated range".into(),
        criterion: "Check the declared upper limit".into(),
        assumptions: "Independent measurement".into(),
    }
}

fn studies(root: &Path) -> (String, Mapping) {
    for path in ["a/project", "b", "appendix"] {
        fs::create_dir_all(root.join(path)).unwrap();
    }
    let raw = json!({
        "formatVersion": 1,
        "framework": "research-boilerplate",
        "labId": "lab",
        "solutionId": "drafts",
        "entry": "group",
        "repositories": [
            {"id":"a","name":"A"}, {"id":"b","name":"B"}, {"id":"appendix","name":"Appendix"}
        ],
        "nodes": [
            {"id":"group","name":"Group","kind":"group","children":["first","second"]},
            {"id":"first","name":"First","kind":"research","bindings":[
                {"repo":"a","role":"main","root":"project"},
                {"repo":"appendix","role":"records","root":"."}
            ]},
            {"id":"second","name":"Second","kind":"research","bindings":[
                {"repo":"b","role":"main","root":"."}
            ]}
        ]
    });
    let mapping = serde_json::from_value(json!({
        "a":{"provider":"folder","path":root.join("a")}, "b":{"provider":"folder","path":root.join("b")},
        "appendix":{"provider":"folder","path":root.join("appendix")}
    }))
    .unwrap();
    (raw.to_string(), mapping)
}

#[test]
fn blanks_round_trip_and_content_hash_is_distinct_from_target_confirmation() {
    let temp = tempfile::tempdir().unwrap();
    let (manifest, mapping) = studies(temp.path());
    let w = Workspace::load(manifest.clone(), &mapping).unwrap();
    let first = draft("first").preview(&w, None).unwrap();
    let second = draft("second").preview(&w, None).unwrap();
    assert_eq!(first.target().path, "project/claims/C-0007.md");
    assert_eq!(second.target().path, "claims/C-0007.md");
    assert_eq!(first.availability(), &DraftAvailability::Checked);
    assert_eq!(first.markdown(), second.markdown());
    assert_eq!(first.hash(), digest(first.markdown().as_bytes()));
    assert_eq!(first.hash(), second.hash());
    assert_ne!(first.confirmation(), second.confirmation());
    let reloaded = Workspace::load(manifest.clone(), &mapping).unwrap();
    assert_eq!(
        first.confirmation(),
        draft("first")
            .preview(&reloaded, None)
            .unwrap()
            .confirmation()
    );
    let parsed = record::parse("claims", "C-0007", first.markdown()).unwrap();
    assert_eq!(
        parsed.statement().as_deref(),
        Some(draft("first").statement.as_str())
    );
    assert_eq!(parsed.status(), Some("draft"));
    assert_eq!(parsed.fields["title"], draft("first").title);
    assert!(draft("group").preview(&w, None).is_err());
    assert!(!temp.path().join("a/project/claims").exists());
    let value = serde_json::to_value(&first).unwrap();
    assert_eq!(value["confirmation"], first.confirmation());
    assert!(value.get("frozen").is_none());
    assert!(value.get("draft").is_none());

    fs::write(
        temp.path().join("a/project/README.md"),
        "New captured input",
    )
    .unwrap();
    let changed = Workspace::load(manifest, &mapping).unwrap();
    let next = draft("first").preview(&changed, None).unwrap();
    assert_eq!(first.hash(), next.hash());
    assert_ne!(first.confirmation(), next.confirmation());
}

#[test]
fn collision_is_scoped_and_unavailable_records_block_export() {
    let temp = tempfile::tempdir().unwrap();
    let (manifest, mut mapping) = studies(temp.path());
    fs::create_dir(temp.path().join("b/claims")).unwrap();
    fs::write(temp.path().join("b/claims/C-0007.md"), "bad front matter").unwrap();
    let w = Workspace::load(manifest.clone(), &mapping).unwrap();
    assert!(draft("second")
        .preview(&w, None)
        .unwrap_err()
        .0
        .contains("already exists"));
    assert!(draft("first").preview(&w, None).is_ok());

    fs::create_dir(temp.path().join("appendix/claims")).unwrap();
    fs::write(
        temp.path().join("appendix/claims/c-0007.MD"),
        "bad front matter",
    )
    .unwrap();
    let w = Workspace::load(manifest.clone(), &mapping).unwrap();
    assert!(draft("first")
        .preview(&w, None)
        .unwrap_err()
        .0
        .contains("already exists"));

    mapping.remove("appendix");
    let w = Workspace::load(manifest, &mapping).unwrap();
    let preview = draft("first").preview(&w, None).unwrap();
    assert_eq!(
        preview.availability(),
        &DraftAvailability::Unchecked {
            repositories: vec!["appendix".into()]
        }
    );
    let output = temp.path().join("C-0007.md");
    assert!(preview.export(&w, &output, &[]).is_err());
    assert!(!output.exists());
}

#[test]
fn export_creates_one_external_file_and_refuses_protected_or_changed_inputs() {
    let temp = tempfile::tempdir().unwrap();
    let (manifest, mapping) = studies(temp.path());
    let w = Workspace::load(manifest, &mapping).unwrap();
    let preview = draft("first").preview(&w, None).unwrap();
    let output = temp.path().join("C-0007.md");
    for bad in [
        temp.path().join("C-0007.txt"),
        temp.path().join("c-0007.md"),
        temp.path().join("a/project/C-0007.md"),
        temp.path().join("a/project/../C-0007.md"),
        temp.path().join("missing/C-0007.md"),
    ] {
        assert!(preview.export(&w, &bad, &[]).is_err(), "{bad:?}");
        assert!(!bad.exists());
    }
    let protected = output.join("retained");
    assert!(preview.export(&w, &output, &[protected]).is_err());
    assert!(preview
        .export(&w, &output, std::slice::from_ref(&output))
        .is_err());
    #[cfg(windows)]
    assert!(preview
        .export(&w, &output, &[output.with_file_name("c-0007.md")])
        .is_err());
    preview.export(&w, &output, &[]).unwrap();
    assert_eq!(fs::read_to_string(&output).unwrap(), preview.markdown());
    assert!(preview.export(&w, &output, &[]).is_err());
    assert_eq!(fs::read_to_string(&output).unwrap(), preview.markdown());
    assert!(!temp.path().join("a/project/claims").exists());

    fs::create_dir(temp.path().join("next")).unwrap();
    let changed = temp.path().join("next/C-0007.md");
    fs::write(temp.path().join("appendix/change.md"), "new captured input").unwrap();
    assert!(preview
        .export(&w, &changed, &[])
        .unwrap_err()
        .0
        .contains("changed"));
    assert!(!changed.exists());
}

#[test]
fn author_text_cannot_inject_metadata_or_sections() {
    let temp = tempfile::tempdir().unwrap();
    let (manifest, mapping) = studies(temp.path());
    let w = Workspace::load(manifest, &mapping).unwrap();
    for invalid in ["S-0007", "C-007", "C-0007/../C-0007"] {
        let mut d = draft("first");
        d.id = invalid.into();
        assert!(d.preview(&w, None).is_err());
    }
    for injected in [
        "Quoted text\nstatus: accepted",
        "Text\r\n---",
        "Title<!-- hidden -->",
    ] {
        let mut d = draft("first");
        d.title = injected.into();
        assert!(d.preview(&w, None).is_err());
    }
    for injected in [
        "A line\n## Criterion\ninjected",
        "A line\n~~~\nunterminated fence",
        "A line\n<!-- hidden",
        "A line\n---\nstatus: accepted",
        "A line\0hidden",
    ] {
        let mut d = draft("first");
        d.statement = injected.into();
        assert!(d.preview(&w, None).is_err(), "{injected:?}");
    }
}

#[test]
fn seed_context_is_exact_read_only_and_contains_no_raw_cells() {
    let temp = tempfile::tempdir().unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let fixture = root.join("docs/examples/experiments");
    let manifest = fs::read_to_string(fixture.join("research.solution.json")).unwrap();
    let mut mapping: Mapping =
        serde_json::from_slice(&fs::read(fixture.join("local.json")).unwrap()).unwrap();
    for (repository, local) in &mut mapping {
        let destination = temp.path().join(repository);
        fs::create_dir(&destination).unwrap();
        let source = root.join(&local.path);
        for file in fs::read_dir(source).unwrap() {
            let file = file.unwrap();
            if file.path().is_file() {
                fs::copy(file.path(), destination.join(file.file_name())).unwrap();
            }
        }
        local.path = destination;
    }
    let w = Workspace::load(manifest.clone(), &mapping).unwrap();
    let seed = FrozenSample::from_experiment(&w, "seed-grid", "fine", "S013").unwrap();
    assert!(draft("synapse").preview(&w, Some(&seed)).is_err());
    let preview = draft("seed").preview(&w, Some(&seed)).unwrap();
    let context = preview.context().unwrap();
    assert_eq!(context.input_hash, seed.hash());
    assert_eq!(context.policy, "exp-v1");
    assert_eq!(context.comparison, "absolute");
    assert!(matches!(&context.source,
        DraftContextSource::Experiment { view, identity, sample, .. }
        if view == "fine" && identity == "physics/seed/D-031@1#S013" && sample == "S013"));
    for disallowed in [
        "cells",
        "s_bits",
        "observed_bits",
        "threshold_bits",
        "claim_text",
        "0.34",
    ] {
        assert!(!preview.markdown().contains(disallowed), "{disallowed}");
    }
    assert!(preview
        .markdown()
        .contains("Source reference for drafting."));
    let output = temp.path().join("C-0007.md");
    fs::write(temp.path().join("seed-data/edit.md"), "new source revision").unwrap();
    let changed = Workspace::load(manifest, &mapping).unwrap();
    assert!(draft("seed").preview(&changed, Some(&seed)).is_err());
    assert!(preview.export(&w, &output, &[]).is_err());
    assert!(!output.exists());
}

#[test]
fn document_context_identifies_both_claim_and_measurement_artifacts() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut mapping: Mapping =
        serde_json::from_str(include_str!("../docs/examples/solution/local.json")).unwrap();
    for location in mapping.values_mut() {
        location.path = root.join(&location.path);
    }
    let w = Workspace::load(
        include_str!("../docs/examples/solution/research.solution.json").into(),
        &mapping,
    )
    .unwrap();
    let key = "lab-01/latency/papers/claims/C-0013.md";
    let frozen = FrozenSample::from_workspace(&w, key, "A-02").unwrap();
    assert!(draft("replication").preview(&w, Some(&frozen)).is_err());
    let preview = draft("latency").preview(&w, Some(&frozen)).unwrap();
    let context = preview.context().unwrap();
    assert_eq!(context.policy, "sample-threshold/1");
    assert_eq!(context.input_hash, frozen.hash());
    assert!(matches!(&context.source,
        DraftContextSource::Document {
            key: source, measurement_repository, measurement_path, sample, ..
        } if source == key && measurement_repository == "measurements"
            && measurement_path == "series/a/latency.samples.json" && sample == "A-02"));
    assert!(!preview.markdown().contains("18.4"));
}

// ---- a draft that survives a restart (docs/CLAIM-DRAFTS.md, "Saved draft")

/// The seed experiment fixture copied into `root`, as the seed test above does.
fn seed_copy(root: &Path) -> (String, Mapping) {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"));
    let fixture = source.join("docs/examples/experiments");
    let manifest = fs::read_to_string(fixture.join("research.solution.json")).unwrap();
    let mut mapping: Mapping =
        serde_json::from_slice(&fs::read(fixture.join("local.json")).unwrap()).unwrap();
    for (repository, local) in &mut mapping {
        let destination = root.join(repository);
        fs::create_dir(&destination).unwrap();
        for file in fs::read_dir(source.join(&local.path)).unwrap() {
            let file = file.unwrap();
            if file.path().is_file() {
                fs::copy(file.path(), destination.join(file.file_name())).unwrap();
            }
        }
        local.path = destination;
    }
    (manifest, mapping)
}

fn saved_seed_draft(w: &Workspace) -> (SavedDraft, FrozenSample) {
    let frozen = FrozenSample::from_experiment(w, "seed-grid", "fine", "S013").unwrap();
    let saved = SavedDraft::capture(
        "key-1",
        "lab/solution",
        &w.receipt.manifest_hash,
        &draft("seed"),
        Some(SavedSample::of(&frozen)),
    );
    (saved, frozen)
}

#[test]
fn a_saved_draft_comes_back_with_its_study_and_exact_pin_after_a_restart() {
    let temp = tempfile::tempdir().unwrap();
    let (manifest, mapping) = seed_copy(temp.path());
    let w = Workspace::load(manifest.clone(), &mapping).unwrap();
    let (saved, frozen) = saved_seed_draft(&w);
    let before = draft("seed").preview(&w, Some(&frozen)).unwrap();

    // The window state file holds JSON; a restart reads it and loads the workspace again.
    let text = serde_json::to_string(&saved).unwrap();
    assert!(text.contains("\"version\":1"), "{text}");
    let read: SavedDraft = serde_json::from_str(&text).unwrap();
    assert_eq!(read, saved);
    let again = Workspace::load(manifest, &mapping).unwrap();
    let back = read.restore(&again, read.key());
    assert!(back.problems.is_empty(), "{:?}", back.problems);
    assert_eq!(back.claim, draft("seed"));
    assert!(back.lost_pin.is_none());
    let sample = back.sample.expect("the pin is restored");
    assert_eq!(sample.hash(), frozen.hash());
    assert_eq!(sample.sample(), "S013");
    // The restored draft previews exactly as the one that was saved.
    let after = back.claim.preview(&again, Some(&sample)).unwrap();
    assert_eq!(after.confirmation(), before.confirmation());
    assert_eq!(after.hash(), before.hash());
}

#[test]
fn a_draft_with_a_document_pin_comes_back_the_same_way() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut mapping: Mapping =
        serde_json::from_str(include_str!("../docs/examples/solution/local.json")).unwrap();
    for location in mapping.values_mut() {
        location.path = root.join(&location.path);
    }
    let manifest = include_str!("../docs/examples/solution/research.solution.json");
    let w = Workspace::load(manifest.into(), &mapping).unwrap();
    let key = "lab-01/latency/papers/claims/C-0013.md";
    let frozen = FrozenSample::from_workspace(&w, key, "A-02").unwrap();
    let saved = SavedDraft::capture(
        "k",
        "o",
        &w.receipt.manifest_hash,
        &draft("latency"),
        Some(SavedSample::of(&frozen)),
    );
    let read: SavedDraft = serde_json::from_str(&serde_json::to_string(&saved).unwrap()).unwrap();
    let back = read.restore(
        &Workspace::load(manifest.into(), &mapping).unwrap(),
        read.key(),
    );
    assert!(back.problems.is_empty(), "{:?}", back.problems);
    assert_eq!(back.sample.unwrap().hash(), frozen.hash());
}

#[test]
fn an_unknown_or_newer_saved_version_does_not_parse_so_the_caller_keeps_it_intact() {
    let temp = tempfile::tempdir().unwrap();
    let (manifest, mapping) = seed_copy(temp.path());
    let w = Workspace::load(manifest, &mapping).unwrap();
    let (saved, _) = saved_seed_draft(&w);
    let good = serde_json::to_value(&saved).unwrap();
    assert!(serde_json::from_value::<SavedDraft>(good.clone()).is_ok());
    let mut newer = good.clone();
    newer["version"] = json!(2);
    assert!(serde_json::from_value::<SavedDraft>(newer).is_err());
    let mut older = good.clone();
    older["version"] = json!(0);
    assert!(serde_json::from_value::<SavedDraft>(older).is_err());
    // A field this build does not know belongs to a newer writer: it must not be dropped.
    let mut extra = good.clone();
    extra["reviewer_notes"] = json!("later");
    assert!(serde_json::from_value::<SavedDraft>(extra).is_err());
    let mut bad_hash = good.clone();
    bad_hash["manifest_hash"] = json!("not a hash");
    assert!(serde_json::from_value::<SavedDraft>(bad_hash).is_err());
    let mut bad_pin = good;
    bad_pin["sample"]["input_hash"] = json!("ABC");
    assert!(serde_json::from_value::<SavedDraft>(bad_pin).is_err());
}

#[test]
fn an_edited_pinned_dataset_keeps_the_text_and_names_what_is_wrong_without_a_substitute() {
    let temp = tempfile::tempdir().unwrap();
    let (manifest, mapping) = seed_copy(temp.path());
    let w = Workspace::load(manifest.clone(), &mapping).unwrap();
    let (saved, _) = saved_seed_draft(&w);
    // The experiment's dataset is one of the pinned inputs; the manifest declares its SHA-256, so
    // an edited file makes the experiment unavailable rather than a different sample.
    let dataset = temp.path().join("seed-data/seed.csv");
    let mut bytes = fs::read(&dataset).unwrap();
    bytes.extend_from_slice(b"\n");
    fs::write(&dataset, bytes).unwrap();
    let changed = Workspace::load(manifest, &mapping).unwrap();
    let back = saved.restore(&changed, saved.key());
    assert_eq!(back.claim, draft("seed"), "the text is kept");
    assert!(back.sample.is_none(), "no sample takes the pin's place");
    assert_eq!(back.lost_pin, saved.sample().cloned());
    let [DraftProblem::SampleMissing { sample, reason }] = back.problems.as_slice() else {
        panic!("{:?}", back.problems);
    };
    assert_eq!(sample.sample(), "S013");
    assert!(reason.contains("seed.csv"), "{reason}");
    let words = back.problems[0].to_string();
    assert!(
        words.contains("S013") && words.contains("seed-grid / fine"),
        "{words}"
    );
    // Saving again keeps the same pin, so the draft restores once the input is back.
    let kept = SavedDraft::capture(
        saved.key(),
        saved.origin(),
        &changed.receipt.manifest_hash,
        &back.claim,
        back.lost_pin.clone(),
    );
    assert_eq!(kept.sample(), saved.sample());
}

#[test]
fn a_pin_whose_frozen_input_differs_is_reported_as_changed_and_not_restored() {
    let temp = tempfile::tempdir().unwrap();
    let (manifest, mapping) = seed_copy(temp.path());
    let w = Workspace::load(manifest, &mapping).unwrap();
    let (saved, frozen) = saved_seed_draft(&w);
    // The saved pin names the same sample but another frozen input.
    let mut value = serde_json::to_value(&saved).unwrap();
    value["sample"]["input_hash"] = json!("0".repeat(64));
    let other: SavedDraft = serde_json::from_value(value).unwrap();
    let back = other.restore(&w, other.key());
    assert!(back.sample.is_none());
    assert_eq!(back.claim, draft("seed"));
    let [DraftProblem::SampleChanged { sample, now }] = back.problems.as_slice() else {
        panic!("{:?}", back.problems);
    };
    assert_eq!(sample.input_hash(), "0".repeat(64));
    assert_eq!(now, frozen.hash());
    assert!(back.problems[0].to_string().contains("changed"));
}

#[test]
fn a_missing_source_or_study_is_named_and_the_text_is_kept() {
    let temp = tempfile::tempdir().unwrap();
    let (manifest, mapping) = seed_copy(temp.path());
    let w = Workspace::load(manifest.clone(), &mapping).unwrap();
    let (saved, _) = saved_seed_draft(&w);

    // The pinned experiment is not in a manifest that has no experiments: the study and the
    // sample are both reported, and the manifest has changed.
    let (other, other_mapping) = studies(temp.path());
    let other_w = Workspace::load(other, &other_mapping).unwrap();
    let back = saved.restore(&other_w, saved.key());
    assert_eq!(back.claim, draft("seed"));
    assert!(back.sample.is_none());
    assert!(back.lost_pin.is_some());
    assert!(
        back.problems.contains(&DraftProblem::SourcesChanged),
        "{:?}",
        back.problems
    );
    assert!(
        back.problems.contains(&DraftProblem::StudyMissing {
            study: "seed".into()
        }),
        "{:?}",
        back.problems
    );
    assert!(
        back.problems.iter().any(
            |p| matches!(p, DraftProblem::SampleMissing { sample, .. } if sample.sample() == "S013")
        ),
        "{:?}",
        back.problems
    );

    // A draft without a study (none chosen yet) has no study problem.
    let blank = SavedDraft::capture(
        "k",
        "o",
        &other_w.receipt.manifest_hash,
        &ClaimDraft::default(),
        None,
    );
    assert!(blank.is_blank());
    assert!(blank.restore(&other_w, blank.key()).problems.is_empty());
}

#[test]
fn a_draft_restored_under_another_key_names_the_changed_sources_with_the_same_manifest() {
    let temp = tempfile::tempdir().unwrap();
    let (manifest, mapping) = seed_copy(temp.path());
    let w = Workspace::load(manifest, &mapping).unwrap();
    let (saved, frozen) = saved_seed_draft(&w);
    // The same manifest bytes and the same pin, but the window's key for the buffer changed (the
    // applied sources were mapped elsewhere): that is named, and nothing else is.
    let back = saved.restore(&w, "another-key");
    assert_eq!(back.problems, vec![DraftProblem::SourcesChanged]);
    assert_eq!(back.claim, draft("seed"));
    assert_eq!(back.sample.unwrap().hash(), frozen.hash());
    assert!(saved.restore(&w, saved.key()).problems.is_empty());
}
