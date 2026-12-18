use pulse::{
    record,
    solution::{draft::ClaimDraft, Mapping, Workspace},
    verification::FrozenSample,
};
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

const CLAIM_PATH: &str = "nested/topic/claims/C-0013.md";
const CLAIM_KEY: &str = "lab-01/latency/papers/nested/topic/claims/C-0013.md";
const EXPORTED_KEY: &str = "lab-01/latency/papers/nested/topic/claims/C-0042.md";
const SERIES: &str = "series/a/latency.samples.json";
const STATEMENT: &str = "The sampled latency meets the stated limit. Inspect C-0013.";

struct Demo {
    root: tempfile::TempDir,
    manifest: String,
    mapping: Mapping,
    draft: ClaimDraft,
}

impl Demo {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let mut manifest: Value = serde_json::from_str(include_str!(
            "../docs/examples/solution/research.solution.json"
        ))
        .unwrap();
        manifest["nodes"][1]["bindings"][0]["root"] = json!("nested/topic");
        let manifest = manifest.to_string();
        let mut mapping: Mapping =
            serde_json::from_str(include_str!("../docs/examples/solution/local.json")).unwrap();
        for (repo, map) in &mut mapping {
            map.path = root.path().join(repo);
            fs::create_dir(&map.path).unwrap();
        }
        let original = include_str!("../docs/examples/solution/papers/claims/C-0013.md").replace(
            "status: proposed",
            "status: proposed\nlab_extension: preserved metadata",
        );
        write(
            &mapping["papers"].path.join(CLAIM_PATH),
            original.as_bytes(),
        );
        write(
            &mapping["model"].path.join("study/claims/C-0042.md"),
            b"---\nid: C-0042\nkind: claim\nstatus: proposed\n---\n\n## Statement\n\nOther study.\n",
        );
        write(
            &mapping["measurements"].path.join(SERIES),
            include_bytes!("../docs/examples/solution/measurements/series/a/latency.samples.json"),
        );
        let draft = ClaimDraft {
            study: "latency".into(),
            id: "C-0042".into(),
            title: "Nested study draft".into(),
            statement: STATEMENT.into(),
            quantifier: "Selected measurements".into(),
            scope: "The captured fixture series.".into(),
            criterion: "Read the upper threshold.".into(),
            assumptions: "Synthetic fixture.".into(),
        };
        fs::write(root.path().join("solution.json"), &manifest).unwrap();
        fs::write(
            root.path().join("map.json"),
            serde_json::to_vec(&mapping).unwrap(),
        )
        .unwrap();
        fs::write(
            root.path().join("input.json"),
            serde_json::to_vec(&draft).unwrap(),
        )
        .unwrap();
        Self {
            root,
            manifest,
            mapping,
            draft,
        }
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_pulse"))
            .current_dir(self.root.path())
            .args(args)
            .output()
            .unwrap()
    }

    fn draft(&self, args: &[&str]) -> Output {
        let mut command = vec![
            "solution",
            "draft",
            "solution.json",
            "--input",
            "input.json",
        ];
        command.extend_from_slice(args);
        self.run(&command)
    }

    fn original(&self) -> PathBuf {
        self.mapping["papers"].path.join(CLAIM_PATH)
    }

    fn external(&self) -> PathBuf {
        let path = self.root.path().join("external");
        fs::create_dir_all(&path).unwrap();
        path.join("C-0042.md")
    }

    fn imported(&self, exported: &Path) -> Value {
        let mut copied = self.mapping.clone();
        copied.get_mut("papers").unwrap().path = self.root.path().join("imported-papers");
        let root = &copied["papers"].path;
        write(&root.join(CLAIM_PATH), &fs::read(self.original()).unwrap());
        write(
            &root.join("nested/topic/claims/C-0042.md"),
            &fs::read(exported).unwrap(),
        );
        fs::write(
            self.root.path().join("imported-map.json"),
            serde_json::to_vec(&copied).unwrap(),
        )
        .unwrap();
        success(self.run(&[
            "solution",
            "inspect",
            "solution.json",
            "--map",
            "imported-map.json",
        ]))
    }
}

fn write(path: &Path, bytes: &[u8]) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

fn success(output: Output) -> Value {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

fn refuses(output: Output, diagnostic: &str) {
    assert!(
        !output.status.success(),
        "command accepted despite missing {diagnostic}"
    );
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(error.contains(diagnostic), "{error}");
}

fn context<'a>() -> [&'a str; 6] {
    [
        "--map", "map.json", "--select", CLAIM_KEY, "--sample", "A-02",
    ]
}

#[test]
fn export_reload_preserves_exact_bytes_context_and_nested_aliases() {
    let demo = Demo::new();
    let out = demo.external();
    let neighbor = fs::read(demo.original()).unwrap();
    let response = success(demo.draft(&context()));
    assert!(!out.exists());
    let preview = &response["preview"];
    assert_eq!(preview["target"]["path"], "nested/topic/claims/C-0042.md");
    assert_eq!(preview["target"]["provider"], "folder");
    assert!(preview["target"]["revision"]
        .as_str()
        .unwrap()
        .starts_with("sha256:"));
    assert_eq!(preview["availability"]["status"], "checked");
    let source = &preview["context"]["source"];
    assert_eq!(source["key"], CLAIM_KEY);
    assert_eq!(source["measurement_path"], SERIES);
    assert_eq!(source["sample"], "A-02");
    assert!(source.get("value").is_none());
    let mut args = context().to_vec();
    args.extend([
        "--out",
        out.to_str().unwrap(),
        "--confirm",
        preview["confirmation"].as_str().unwrap(),
    ]);
    assert_eq!(success(demo.draft(&args))["exported"], true);
    let bytes = fs::read(&out).unwrap();
    let markdown = preview["markdown"].as_str().unwrap();
    assert_eq!(bytes, markdown.as_bytes());
    assert_eq!(pulse::solution::digest(&bytes), preview["hash"]);
    assert_eq!(fs::read(demo.original()).unwrap(), neighbor);
    assert!(!demo.mapping["papers"]
        .path
        .join("nested/topic/claims/C-0042.md")
        .exists());
    let loaded = demo.imported(&out);
    let documents = &loaded["view"]["documents"];
    let claim = &documents[EXPORTED_KEY];
    assert_eq!(claim["raw"], markdown);
    assert_eq!(claim["fields"]["status"], "draft");
    let parsed = record::parse("claims", "C-0042", claim["raw"].as_str().unwrap()).unwrap();
    assert_eq!(parsed.statement().as_deref(), Some(STATEMENT));
    assert_eq!(claim["links"]["C-0013"]["key"], CLAIM_KEY);
    assert_eq!(
        documents[CLAIM_KEY]["fields"]["lab_extension"],
        "preserved metadata"
    );
    assert_eq!(
        documents["lab-01/replication/model/study/claims/C-0042.md"]["id"],
        "C-0042"
    );
    assert_eq!(fs::read(out).unwrap(), bytes);
}

#[test]
fn stale_context_and_windows_style_path_aliases_fail_closed() {
    let demo = Demo::new();
    let workspace = Workspace::load(demo.manifest.clone(), &demo.mapping).unwrap();
    let frozen = FrozenSample::from_workspace(&workspace, CLAIM_KEY, "A-02").unwrap();
    let old = demo.draft.preview(&workspace, Some(&frozen)).unwrap();
    let inside = demo.mapping["papers"].path.join("unbound");
    fs::create_dir(&inside).unwrap();
    let mut args = context().to_vec();
    let path = if cfg!(windows) {
        "PAPERS/unbound/../C-0042.md"
    } else {
        "papers/unbound/../C-0042.md"
    };
    args.extend(["--out", path, "--confirm", old.confirmation()]);
    refuses(demo.draft(&args), "outside mapped and protected");
    assert!(!demo.mapping["papers"].path.join("C-0042.md").exists());

    let protected = demo.root.path().join("C-0042.md");
    let input = fs::read(demo.root.path().join("input.json")).unwrap();
    fs::write(&protected, &input).unwrap();
    let mut command = vec!["solution", "draft", "solution.json", "--input", "C-0042.md"];
    command.extend(context());
    command.extend(["--out", "C-0042.md", "--confirm", old.confirmation()]);
    refuses(demo.run(&command), "outside mapped and protected");
    assert_eq!(fs::read(&protected).unwrap(), input);

    let source = demo.mapping["measurements"].path.join(SERIES);
    let mut raw = fs::read(&source).unwrap();
    raw.push(b'\n');
    fs::write(source, raw).unwrap();
    let external = demo.external();
    let mut args = context().to_vec();
    args.extend([
        "--out",
        external.to_str().unwrap(),
        "--confirm",
        old.confirmation(),
    ]);
    refuses(demo.draft(&args), "confirmation changed");
    assert!(old
        .export(&workspace, &external, &[])
        .unwrap_err()
        .to_string()
        .contains("context"));
    assert!(!external.exists());
}

#[test]
fn draft_export_cannot_publish_markdown_that_solution_does_not_read() {
    let mut demo = Demo::new();
    let response = success(demo.draft(&["--map", "map.json"]));
    let preview_bytes = response["preview"]["markdown"].as_str().unwrap().len();
    let overhead = preview_bytes - demo.draft.statement.len();
    demo.draft.statement = "x".repeat(4 * 1024 * 1024 - overhead);
    fs::write(
        demo.root.path().join("input.json"),
        serde_json::to_vec(&demo.draft).unwrap(),
    )
    .unwrap();
    let preview = success(demo.draft(&["--map", "map.json"]));
    assert_eq!(
        preview["preview"]["markdown"].as_str().unwrap().len(),
        4 * 1024 * 1024
    );
    let confirmation = preview["preview"]["confirmation"].as_str().unwrap();
    let out = demo.external();
    let args = [
        "--map",
        "map.json",
        "--confirm",
        confirmation,
        "--out",
        out.to_str().unwrap(),
    ];
    assert_eq!(success(demo.draft(&args))["exported"], true);
    let view = demo.imported(&out);
    assert_eq!(
        view["view"]["documents"][EXPORTED_KEY]["raw"]
            .as_str()
            .unwrap()
            .len(),
        4 * 1024 * 1024
    );

    fs::remove_file(&out).unwrap();
    demo.draft.statement.push('x');
    fs::write(
        demo.root.path().join("input.json"),
        serde_json::to_vec(&demo.draft).unwrap(),
    )
    .unwrap();
    refuses(demo.draft(&["--map", "map.json"]), "4 MiB");
    refuses(demo.draft(&args), "4 MiB");
    assert!(!out.exists());
}

#[test]
fn nested_same_study_duplicate_and_unavailable_inventory_remain_explicit() {
    let mut demo = Demo::new();
    demo.draft.id = "C-0013".into();
    let input = demo.root.path().join("input.json");
    fs::write(&input, serde_json::to_vec(&demo.draft).unwrap()).unwrap();
    refuses(
        demo.draft(&["--map", "map.json"]),
        "claim ID already exists",
    );

    demo.draft.id = "C-0042".into();
    fs::write(input, serde_json::to_vec(&demo.draft).unwrap()).unwrap();
    fs::rename(
        &demo.mapping["papers"].path,
        demo.root.path().join("papers-moved"),
    )
    .unwrap();
    let response = success(demo.draft(&["--map", "map.json"]));
    let preview = &response["preview"];
    assert_eq!(
        preview["availability"],
        json!({"status":"unchecked","repositories":["papers"]})
    );
    assert_eq!(preview["target"]["revision"], Value::Null);
    refuses(demo.draft(&context()), "unavailable");
    let out = demo.external();
    refuses(
        demo.draft(&[
            "--map",
            "map.json",
            "--out",
            out.to_str().unwrap(),
            "--confirm",
            preview["confirmation"].as_str().unwrap(),
        ]),
        "requires checked claim inventories",
    );
    assert!(!out.exists());
}
