use pulse::solution::digest;
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

const CLAIM: &str = "offline/study/papers/claims/C-0001.md";
const SERIES: &str = "measurements/data/latency.samples.json";
const SAMPLES: &[u8] = br#"{"unit":"ms","threshold":20,"samples":{"A-02":18.4,"A-03":null}}"#;

struct Demo {
    manifest: PathBuf,
    map: PathBuf,
    papers: PathBuf,
    data: PathBuf,
    search: PathBuf,
    scratch: PathBuf,
}

fn demo(root: &Path, optional_git: bool) -> Demo {
    let papers = root.join("papers/claims/C-0001.md");
    let data = root.join(SERIES);
    let search = root.join("empty");
    let scratch = root.join("scratch");
    for folder in [
        papers.parent().unwrap(),
        data.parent().unwrap(),
        &search,
        &scratch,
    ] {
        fs::create_dir_all(folder).unwrap();
    }
    fs::write(&papers, format!(
        "---\nid: C-0001\ntitle: Offline example\nmeasurement: {SERIES}\n---\n## Statement\nA copied series describes response time.\n"
    )).unwrap();
    fs::write(&data, SAMPLES).unwrap();
    let mut definition = json!({
        "formatVersion": 1, "framework": "research-boilerplate",
        "labId": "offline", "solutionId": "acceptance", "entry": "study",
        "repositories": [
            {"id":"papers","name":"Folder records"},
            {"id":"measurements","name":"Folder data"}
        ],
        "nodes": [{
            "id":"study","kind":"research","name":"Offline study",
            "bindings":[{"repo":"papers","role":"main","root":"."},
                        {"repo":"measurements","role":"data","root":"data"}]
        }]
    });
    let mut mapping = json!({
        "papers":{"provider":"folder","path":root.join("papers")},
        "measurements":{"provider":"folder","path":root.join("measurements")}
    });
    if optional_git {
        definition["repositories"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id":"optional","name":"Optional Git source"}));
        definition["nodes"][0]["bindings"]
            .as_array_mut()
            .unwrap()
            .push(json!({"repo":"optional","role":"reference","root":"."}));
        mapping["optional"] = json!({"provider":"git","path":root.join("empty")});
    }
    let manifest = root.join("solution.json");
    let map = root.join("mapping.json");
    fs::write(&manifest, definition.to_string()).unwrap();
    fs::write(&map, mapping.to_string()).unwrap();
    Demo {
        manifest,
        map,
        papers,
        data,
        search,
        scratch,
    }
}

impl Demo {
    fn command(&self, args: &[&str]) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_pulse"));
        command
            .args(args)
            .env_clear()
            .current_dir(&self.search)
            .env("PATH", &self.search)
            .env("TEMP", &self.scratch)
            .env("TMP", &self.scratch)
            .env("TMPDIR", &self.scratch);
        #[cfg(windows)]
        if let Some(system_root) = std::env::var_os("SystemRoot") {
            command.env("SystemRoot", system_root);
        }
        command.output().unwrap()
    }

    fn run(&self, args: &[&str]) -> Value {
        let output = self.command(args);
        assert!(
            output.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_slice(&output.stdout).unwrap()
    }
}

#[test]
fn mapped_folders_and_retained_verification_work_with_external_tools_unconfigured() {
    let root = tempfile::tempdir().unwrap();
    let demo = demo(root.path(), false);
    let manifest = demo.manifest.to_str().unwrap();
    let map = demo.map.to_str().unwrap();
    let live = demo.run(&["solution", "inspect", manifest, "--map", map]);
    assert_eq!(live["view"]["unavailable"], json!({}));
    assert_eq!(live["view"]["documents"][CLAIM]["measurement"], SERIES);
    assert_eq!(live["view"]["series"][SERIES]["samples"]["A-02"], 18.4);
    assert!(live["view"]["series"][SERIES]["samples"]
        .as_object()
        .unwrap()["A-03"]
        .is_null());

    let receipt_path = root.path().join("retained.json");
    let receipt = receipt_path.to_str().unwrap();
    let pinned = demo.run(&[
        "solution", "capture", manifest, "--map", map, "--state", receipt, "--keep", "--select",
        CLAIM, "--sample", "A-02",
    ]);
    assert_eq!(
        pinned["versions"]["measurements"]["files"]["data/latency.samples.json"]["hash"],
        digest(SAMPLES)
    );
    fs::remove_file(&demo.papers).unwrap();
    fs::remove_file(&demo.data).unwrap();
    let reopened = demo.run(&["solution", "reopen", receipt]);
    assert_eq!(reopened["receipt"], pinned);
    assert_eq!(reopened["view"]["documents"][CLAIM]["id"], "C-0001");
    assert_eq!(reopened["view"]["series"][SERIES]["samples"]["A-02"], 18.4);

    let forbidden = root.path().join("retained.json.files/checks.sqlite");
    let attempt = demo.command(&[
        "verify",
        "queue",
        forbidden.to_str().unwrap(),
        "--receipt",
        receipt,
        "--id",
        "queue",
        "--actor",
        "local analyst",
    ]);
    assert!(!attempt.status.success());
    assert!(
        String::from_utf8_lossy(&attempt.stderr).contains("outside manifest, mapping and snapshot")
    );
    assert!(!forbidden.exists());

    let db_path = root.path().join("checks.sqlite");
    let db = db_path.to_str().unwrap();
    let queued = demo.run(&[
        "verify",
        "queue",
        db,
        "--receipt",
        receipt,
        "--id",
        "queue",
        "--actor",
        "local analyst",
    ]);
    let action = |operation, id, extra: &[&str]| {
        let mut args = vec![
            "verify",
            operation,
            db,
            "--id",
            id,
            "--task",
            queued["task"].as_str().unwrap(),
            "--attempt",
            queued["attempt"].as_str().unwrap(),
        ];
        args.extend_from_slice(extra);
        demo.run(&args)
    };
    let done = action("run", "check", &[]);
    assert_eq!(done["observation"]["value"], 18.4);
    assert_eq!(done["observation"]["unit"], "ms");
    assert_eq!(done["observation"]["result"], "at_or_below_threshold");
    let finding = action("propose", "propose", &["--actor", "local analyst"]);
    action(
        "accept",
        "review",
        &[
            "--actor",
            "local reviewer",
            "--finding",
            finding["finding"]["id"].as_str().unwrap(),
            "--reason",
            "checked frozen sample",
        ],
    );
    let listed = demo.run(&["verify", "list", db]);
    assert_eq!(listed.as_array().unwrap().len(), 1);
    assert_eq!(listed[0]["attempts"][0]["assessment"]["decision"], "accept");
}

#[cfg(windows)]
fn git_outside_path() -> bool {
    // CreateProcess can also search the application and Windows directories.
    let executable = Path::new(env!("CARGO_BIN_EXE_pulse"));
    let app = executable.parent().unwrap();
    let Some(windows) = std::env::var_os("SystemRoot").map(PathBuf::from) else {
        return true;
    };
    [
        app.to_owned(),
        windows.join("System32"),
        windows.join("SysWOW64"),
        windows.join("System"),
        windows,
    ]
    .iter()
    .any(|directory| directory.join("git.exe").is_file())
}

#[test]
fn unavailable_git_is_explicit_and_plain_sources_stay_readable() {
    #[cfg(windows)]
    if git_outside_path() {
        eprintln!(
            "SKIP Git launch-negative case: an application or Windows directory may supply Git"
        );
        return;
    }
    let root = tempfile::tempdir().unwrap();
    let demo = demo(root.path(), true);
    let w = demo.run(&[
        "solution",
        "inspect",
        demo.manifest.to_str().unwrap(),
        "--map",
        demo.map.to_str().unwrap(),
    ]);
    assert_eq!(w["view"]["unavailable"].as_object().unwrap().len(), 1);
    let reason = w["view"]["unavailable"]["optional"].as_str().unwrap();
    assert!(reason.contains("Git executable unavailable"), "{reason}");
    assert!(!reason.contains("not a git repository"), "{reason}");
    assert_eq!(w["view"]["documents"][CLAIM]["id"], "C-0001");
    assert_eq!(w["view"]["series"][SERIES]["samples"]["A-02"], 18.4);
}
