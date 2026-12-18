use pulse::solution::{
    compare::{Absence, ComparedSample, DocumentState, MeasurementState, SampleComparison},
    digest, Mapping, Workspace,
};
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
};

const RAW: &str = include_str!("../docs/examples/solution/research.solution.json");
const MAP: &str = include_str!("../docs/examples/solution/local.json");
const CLAIM: &str = "lab-01/latency/papers/claims/C-0013.md";
const OTHER: &str = "lab-01/replication/model/study/claims/C-0013.md";
const SERIES: &str = "measurements/series/a/latency.samples.json";
const CLAIM_PATH: &str = "papers/claims/C-0013.md";
const BASE: &str = "---\nid: C-0013\ntitle: Scoped claim\nstatus: proposed\nmeasurement: measurements/series/a/latency.samples.json\n---\n## Statement\nThe original wording.\n## Limitations\nA known sampling limitation.\n";

struct Demo {
    map: Mapping,
    document: PathBuf,
    data: PathBuf,
    receipt: PathBuf,
}

impl Demo {
    fn new(root: &Path) -> Self {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/examples/solution");
        for file in [
            CLAIM_PATH,
            "papers/questions/Q-0001.md",
            "model/study/claims/C-0013.md",
            SERIES,
        ] {
            let destination = root.join(file);
            fs::create_dir_all(destination.parent().unwrap()).unwrap();
            fs::copy(fixture.join(file), destination).unwrap();
        }
        let mut map: Mapping = serde_json::from_str(MAP).unwrap();
        for (id, local) in &mut map {
            local.path = root.join(id);
        }
        let document = root.join(CLAIM_PATH);
        fs::write(&document, BASE).unwrap();
        Self {
            map,
            document,
            data: root.join(SERIES),
            receipt: root.join("before.json"),
        }
    }

    fn live(&self) -> Workspace {
        Workspace::load(RAW.into(), &self.map).unwrap()
    }

    fn save(&self) -> Workspace {
        self.live()
            .save_selection(&self.receipt, true, Some(CLAIM.into()), Some("A-02".into()))
            .unwrap();
        self.reopen()
    }

    fn reopen(&self) -> Workspace {
        Workspace::reopen(&self.receipt, &Mapping::new()).unwrap()
    }
}

fn measurement(state: &DocumentState) -> &MeasurementState {
    let DocumentState::Present { measurement, .. } = state else {
        panic!("expected present document")
    };
    measurement
}

#[test]
fn comparison_keeps_exact_pins_scopes_and_measurement_identity() {
    let tmp = tempfile::tempdir().unwrap();
    let demo = Demo::new(tmp.path());
    let old = demo.save();
    let current_text = BASE
        .replace("status: proposed", "status: reviewed")
        .replace("The original wording.", "The updated wording.")
        .replace(
            "A known sampling limitation.",
            "The sample size is still limited.",
        );
    fs::write(&demo.document, &current_text).unwrap();
    let mut series: Value = serde_json::from_slice(&fs::read(&demo.data).unwrap()).unwrap();
    series["samples"]["A-02"] = json!(21.0);
    series["samples"].as_object_mut().unwrap().remove("A-03");
    series["threshold"] = json!(22.0);
    fs::write(&demo.data, series.to_string()).unwrap();
    let current = demo.live();
    let diff = current.compare_document(&old, CLAIM, Some("A-02")).unwrap();
    assert_eq!(diff.key, CLAIM);
    assert_eq!(
        diff.before.location.hash.as_deref(),
        Some(digest(BASE.as_bytes()).as_str())
    );
    assert_eq!(
        diff.after.location.hash.as_deref(),
        Some(digest(current_text.as_bytes()).as_str())
    );
    assert_ne!(diff.before.location.revision, diff.after.location.revision);
    assert_eq!(diff.before.manifest_hash, diff.after.manifest_hash);
    assert_eq!(diff.sample_comparison, SampleComparison::Comparable);
    let before_measure = measurement(&diff.before.state);
    let after_measure = measurement(&diff.after.state);
    let MeasurementState::Present {
        key: before_key,
        threshold: before_threshold,
        sample: before_value,
        source: before_source,
        ..
    } = before_measure
    else {
        panic!()
    };
    let MeasurementState::Present {
        key: after_key,
        threshold: after_threshold,
        sample: after_value,
        source: after_source,
        ..
    } = after_measure
    else {
        panic!()
    };
    assert_eq!(before_key, SERIES);
    assert_eq!(before_key, after_key);
    assert_eq!((*before_threshold, *after_threshold), (20.0, 22.0));
    assert_ne!(before_source.hash, after_source.hash);
    assert_eq!(before_value, &Some(ComparedSample::Value { value: 18.4 }));
    assert_eq!(after_value, &Some(ComparedSample::Value { value: 21.0 }));
    let markdown = diff.markdown.unwrap();
    assert!(markdown.changed && !markdown.truncated);
    assert_eq!(markdown.blocks.len(), 3);
    assert!(markdown.blocks[1]
        .before
        .lines
        .iter()
        .any(|line| line.text == "The original wording.\n"));
    let fields = diff.fields.unwrap();
    assert_eq!(fields.changed, 1);
    assert_eq!(fields.rows[0].name.text, "status");
    assert_eq!(fields.rows[0].before.as_ref().unwrap().text, "proposed");
    assert_eq!(fields.rows[0].after.as_ref().unwrap().text, "reviewed");

    let null = current.compare_document(&old, CLAIM, Some("A-03")).unwrap();
    assert!(matches!(
        measurement(&null.before.state),
        MeasurementState::Present {
            sample: Some(ComparedSample::Null),
            ..
        }
    ));
    assert!(matches!(
        measurement(&null.after.state),
        MeasurementState::Present {
            sample: Some(ComparedSample::Absent),
            ..
        }
    ));
    assert_eq!(null.sample_comparison, SampleComparison::Unavailable);

    series["unit"] = json!("s");
    fs::write(&demo.data, series.to_string()).unwrap();
    assert_eq!(
        demo.live()
            .compare_document(&old, CLAIM, Some("A-02"))
            .unwrap()
            .sample_comparison,
        SampleComparison::DifferentUnit
    );
    fs::copy(&demo.data, demo.data.with_file_name("other.samples.json")).unwrap();
    fs::write(
        &demo.document,
        current_text.replace("latency.samples.json", "other.samples.json"),
    )
    .unwrap();
    assert_eq!(
        demo.live()
            .compare_document(&old, CLAIM, Some("A-02"))
            .unwrap()
            .sample_comparison,
        SampleComparison::DifferentMeasurement
    );
    let other = current.compare_document(&old, OTHER, None).unwrap();
    assert!(!other.markdown.unwrap().changed);
    assert_eq!(other.after.location.repo, "model");
    assert_eq!(other.sample_comparison, SampleComparison::NotRequested);
}

#[test]
fn removed_document_and_unavailable_text_are_distinct_with_no_alias_fallback() {
    let tmp = tempfile::tempdir().unwrap();
    let demo = Demo::new(tmp.path());
    let old = demo.save();
    fs::remove_file(&demo.document).unwrap();
    let current = demo.live();
    assert!(current.view.documents.contains_key(OTHER));
    let diff = current.compare_document(&old, CLAIM, Some("A-02")).unwrap();
    assert!(matches!(
        diff.after.state,
        DocumentState::Absent {
            reason: Absence::FileAbsent
        }
    ));
    assert!(diff.after.location.revision.is_some() && diff.after.location.hash.is_none());
    assert_eq!(diff.markdown.unwrap().after_lines, 0);

    fs::write(&demo.document, BASE).unwrap();
    let raw = RAW.replace(
        "\"role\": \"main\", \"root\": \".\"",
        "\"role\": \"main\", \"root\": \"other\"",
    );
    let unbound = Workspace::load(raw, &demo.map).unwrap();
    let diff = unbound.compare_document(&old, CLAIM, None).unwrap();
    assert!(matches!(
        diff.after.state,
        DocumentState::Absent {
            reason: Absence::Unbound
        }
    ));

    let blob = tmp
        .path()
        .join("before.json.files")
        .join(digest(BASE.as_bytes()));
    fs::remove_file(blob).unwrap();
    let missing = Workspace::reopen(&demo.receipt, &demo.map).unwrap();
    let result = demo
        .live()
        .compare_document(&missing, CLAIM, Some("A-02"))
        .unwrap();
    assert!(matches!(
        result.before.state,
        DocumentState::Unavailable { .. }
    ));
    assert_eq!(
        result.before.location.hash.as_deref(),
        Some(digest(BASE.as_bytes()).as_str())
    );
    assert!(result.markdown.is_none() && result.fields.is_none());

    fs::write(
        tmp.path()
            .join("before.json.files")
            .join(digest(BASE.as_bytes())),
        BASE,
    )
    .unwrap();
    let data_hash = digest(&fs::read(&demo.data).unwrap());
    fs::remove_file(tmp.path().join("before.json.files").join(data_hash)).unwrap();
    let measurement_missing = Workspace::reopen(&demo.receipt, &demo.map).unwrap();
    let result = demo
        .live()
        .compare_document(&measurement_missing, CLAIM, Some("A-02"))
        .unwrap();
    assert!(matches!(
        measurement(&result.before.state),
        MeasurementState::Unavailable { .. }
    ));
    assert_eq!(result.sample_comparison, SampleComparison::Unavailable);
    assert!(!result.markdown.unwrap().changed);

    let old_receipt: Value = serde_json::from_slice(&fs::read(&demo.receipt).unwrap()).unwrap();
    let mut corrupt = old_receipt;
    corrupt["selected"] = json!("lab-01/replication/papers/claims/C-0013.md");
    let pin = tmp.path().join("bad-pin.json");
    fs::write(&pin, corrupt.to_string()).unwrap();
    assert!(Workspace::reopen(&pin, &demo.map)
        .unwrap_err()
        .0
        .contains("invalid receipt document key"));
    assert!(demo.live().compare_document(&old, "C-0013", None).is_err());
    let foreign = Workspace::load(RAW.replace("sol-01", "foreign"), &demo.map).unwrap();
    assert!(foreign.compare_document(&old, CLAIM, None).is_err());
}

#[test]
fn raw_metadata_format_and_long_text_have_explicit_diff_limits() {
    let tmp = tempfile::tempdir().unwrap();
    let demo = Demo::new(tmp.path());
    let old = demo.save();
    fs::write(
        &demo.document,
        BASE.replace("The original wording.", "A narrower statement."),
    )
    .unwrap();
    let wording = demo
        .live()
        .compare_document(&old, CLAIM, Some("A-02"))
        .unwrap();
    assert!(wording.markdown.unwrap().changed);
    assert_eq!(wording.fields.unwrap().changed, 0);
    assert_eq!(wording.sample_comparison, SampleComparison::Comparable);
    let changed = BASE.replace("title: Scoped claim", "title:     Scoped claim");
    fs::write(&demo.document, &changed).unwrap();
    let diff = demo.live().compare_document(&old, CLAIM, None).unwrap();
    assert_eq!(diff.fields.unwrap().changed, 0);
    assert!(diff.markdown.unwrap().changed);

    let long_line = "😀".repeat(200);
    fs::write(
        &demo.document,
        changed.replace("The original wording.", &long_line),
    )
    .unwrap();
    let report = demo
        .live()
        .compare_document(&old, CLAIM, None)
        .unwrap()
        .markdown
        .unwrap();
    assert!(report.truncated && !report.summary_only);
    assert!(report
        .blocks
        .iter()
        .flat_map(|block| &block.after.lines)
        .any(|line| line.truncated && line.text.len() <= 320 && line.text.ends_with('😀')));

    let many_lines = format!("{BASE}{}", "generated line\n".repeat(33_000));
    fs::write(&demo.document, many_lines).unwrap();
    let report = demo
        .live()
        .compare_document(&old, CLAIM, None)
        .unwrap()
        .markdown
        .unwrap();
    assert!(report.summary_only && report.truncated);
    assert_eq!(report.after_lines, 33_010);
    assert!(report.blocks[0].after.lines.len() <= 48);

    let headings = |phrase| {
        (0..20)
            .map(|i| format!("## Section {i}\n{phrase}\n"))
            .collect::<String>()
    };
    let before_sections = tmp.path().join("before-sections.json");
    fs::write(&demo.document, format!("{BASE}{}", headings("before"))).unwrap();
    demo.live().save(&before_sections, true).unwrap();
    fs::write(&demo.document, format!("{BASE}{}", headings("after"))).unwrap();
    let before = Workspace::reopen(&before_sections, &Mapping::new()).unwrap();
    let report = demo
        .live()
        .compare_document(&before, CLAIM, None)
        .unwrap()
        .markdown
        .unwrap();
    assert_eq!(report.blocks.len(), 12);
    assert_eq!(report.omitted_blocks, 8);
    assert!(report.truncated && !report.summary_only);

    fs::write(&demo.document, "x".repeat(4 * 1024 * 1024 + 1)).unwrap();
    let diff = demo.live().compare_document(&old, CLAIM, None).unwrap();
    assert!(matches!(
        diff.after.state,
        DocumentState::Unavailable { .. }
    ));
    assert_eq!(diff.after.location.bytes, Some(4 * 1024 * 1024 + 1));
    assert!(diff.markdown.is_none());
}
