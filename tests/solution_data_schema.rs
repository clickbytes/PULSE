use pulse::solution::{digest, Local, Mapping, Provider, Workspace};
use serde_json::{json, Value};
use std::{fs, path::Path, process::Command};

fn manifest() -> String {
    json!({
        "formatVersion": 1, "framework": "research-boilerplate", "labId": "lab",
        "solutionId": "schema", "entry": "study", "repositories": [{"id":"repo","name":"Repo"}],
        "nodes": [{"id":"study","kind":"research","name":"Study","bindings":[
            {"repo":"repo","role":"main","root":"data"},
            {"repo":"repo","role":"data","root":"data"},
            {"repo":"repo","role":"reference","root":"other"}
        ]}]
    })
    .to_string()
}

fn descriptor(text: &str) -> Value {
    json!({
        "pulse":"data-v1","name":"scan","title":"Temperature scan",
        "path":"scan.csv","format":"csv","hash":format!("sha256:{}",digest(text.as_bytes())),
        "dialect":{"delimiter":";","decimalChar":","},
        "schema":{"fields":[
            {"name":"id","type":"string","constraints":{"required":true}},
            {"name":"value","type":"number","unit":"K"},
            {"name":"x","type":"integer","unit":"1"},
            {"name":"group","type":"string","constraints":{"enum":["A","B"]}}
        ],"missingValues":["","NA"]},
        "shape":{"kind":"series","x":"x","y":["value"],"group":"group"}
    })
}

fn setup(base: &Path, text: &str, descriptor: &Value) {
    fs::create_dir_all(base.join("data")).unwrap();
    fs::write(base.join("data/scan.csv"), text).unwrap();
    fs::write(base.join("data/scan.csv.data.json"), descriptor.to_string()).unwrap();
}

fn mapping(path: &Path, provider: Provider) -> Mapping {
    [(
        "repo".into(),
        Local {
            provider,
            path: path.into(),
        },
    )]
    .into()
}

#[test]
fn declared_csv_uses_exact_folder_receipt_including_offline_reopen() {
    let temp = tempfile::tempdir().unwrap();
    let repo = temp.path().join("repo");
    let old = "x;id;group;value\r\n1;\"point; one\";A;12,5\r\n2;\"point\r\ntwo\";B;NA\r\n";
    setup(&repo, old, &descriptor(old));
    let local = mapping(&repo, Provider::Folder);
    let current = Workspace::load(manifest(), &local).unwrap();
    let data = &current.view.declared_data["repo/data/scan.csv"];
    assert!(data.usable, "{:?}", data.diagnostics);
    assert_eq!(data.fields[1].unit.as_deref(), Some("K"));
    assert_eq!(
        data.rows,
        [
            ["point; one", "12,5", "1", "A"],
            ["point\r\ntwo", "NA", "2", "B"]
        ]
    );
    assert_eq!(data.number("12,5"), Some(12.5));
    assert_eq!(data.number("NA"), None);
    let receipt = temp.path().join("capture.json");
    current.save(&receipt, true).unwrap();
    fs::write(repo.join("data/scan.csv"), "changed").unwrap();
    let reopened = Workspace::reopen(&receipt, &Mapping::new()).unwrap();
    assert_eq!(
        reopened.view.declared_data["repo/data/scan.csv"].rows,
        data.rows
    );
}

#[test]
fn mismatches_preserve_raw_rows_and_locate_errors() {
    let temp = tempfile::tempdir().unwrap();
    let input = "x;id;group;value;unexpected\n10;;C;not-numeric;3";
    let mut spec = descriptor("a different pinned version");
    spec["schema"]["fields"][1]["unit"] = json!("");
    spec["shape"]["x"] = json!("id");
    setup(temp.path(), input, &spec);
    let w = Workspace::load(manifest(), &mapping(temp.path(), Provider::Folder)).unwrap();
    let data = &w.view.declared_data["repo/data/scan.csv"];
    assert!(!data.usable);
    assert_eq!(data.rows[0][1], "not-numeric");
    for (row, column, message) in [
        (None, None, "SHA-256"),
        (None, Some("value"), "declared unit"),
        (None, Some("id"), "numeric column"),
        (Some(1), Some("unexpected"), "not declared"),
        (Some(2), Some("id"), "Required"),
        (Some(2), Some("value"), "declared type"),
        (Some(2), Some("group"), "declared enum"),
    ] {
        assert!(
            data.diagnostics.iter().any(|d| {
                d.row == row && d.column.as_deref() == column && d.message.contains(message)
            }),
            "{row:?} {column:?}: {:?}",
            data.diagnostics
        );
    }
}

#[test]
fn declarations_cannot_load_an_out_of_scope_target_and_unsupported_formats_remain_visible() {
    let temp = tempfile::tempdir().unwrap();
    let input = "x;id;group;value\n1;a;A;2,5";
    let mut spec = descriptor(input);
    spec["path"] = json!("../other/scan.csv");
    setup(temp.path(), input, &spec);
    fs::create_dir(temp.path().join("other")).unwrap();
    fs::write(temp.path().join("other/scan.csv"), input).unwrap();
    fs::write(
        temp.path().join("other/scan.csv.data.json"),
        descriptor(input).to_string(),
    )
    .unwrap();
    let local = mapping(temp.path(), Provider::Folder);
    let w = Workspace::load(manifest(), &local).unwrap();
    assert_eq!(w.view.declared_data.len(), 1);
    let invalid = &w.view.declared_data["repo/data/scan.csv.data.json"];
    assert!(!invalid.usable && invalid.rows.is_empty());
    spec["path"] = json!("scan.csv");
    spec["format"] = json!("parquet");
    setup(temp.path(), input, &spec);
    let w = Workspace::load(manifest(), &local).unwrap();
    let unsupported = &w.view.declared_data["repo/data/scan.csv"];
    assert!(!unsupported.usable && unsupported.rows.is_empty());
    assert!(unsupported
        .diagnostics
        .iter()
        .any(|d| d.message.contains("Unsupported data format")));
}

#[test]
fn git_blob_preview_is_read_from_the_pinned_commit() {
    let temp = tempfile::tempdir().unwrap();
    let repo = temp.path().join("repo");
    let input = "x;id;group;value\n1;a;A;2,5";
    setup(&repo, input, &descriptor(input));
    let git = |args: &[&str]| {
        let output = Command::new("git")
            .current_dir(&repo)
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    };
    git(&["init", "-q"]);
    git(&["add", "."]);
    git(&[
        "-c",
        "user.name=Fixture",
        "-c",
        "user.email=fixture@example.test",
        "-c",
        "commit.gpgsign=false",
        "commit",
        "-qm",
        "capture",
    ]);
    let local = mapping(&repo, Provider::Git);
    let w = Workspace::load(manifest(), &local).unwrap();
    assert!(w.view.declared_data["repo/data/scan.csv"].usable);
    let receipt = temp.path().join("capture.json");
    w.save(&receipt, false).unwrap();
    let new_input = "x;id;group;value\n1;a;A;7,5";
    setup(&repo, new_input, &descriptor(new_input));
    git(&["add", "."]);
    git(&[
        "-c",
        "user.name=Fixture",
        "-c",
        "user.email=fixture@example.test",
        "-c",
        "commit.gpgsign=false",
        "commit",
        "-qm",
        "change",
    ]);
    let restored = Workspace::reopen(&receipt, &local).unwrap();
    assert_eq!(
        restored.view.declared_data["repo/data/scan.csv"].rows[0][1],
        "2,5"
    );
    assert_eq!(
        Workspace::load(manifest(), &local)
            .unwrap()
            .view
            .declared_data["repo/data/scan.csv"]
            .rows[0][1],
        "7,5"
    );
}
