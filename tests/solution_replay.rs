use serde_json::{json, Value};
use std::{fs, path::Path, process::Command};

const CLAIM: &str = "lab-01/latency/papers/claims/C-0013.md";
const SERIES: &str = "series/a/latency.samples.json";

fn solution(action: &str, file: &Path, args: &[&str], paths: &[&Path]) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_pulse"))
        .arg("solution")
        .arg(action)
        .arg(file)
        .args(args)
        .args(paths)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{action} {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn selected_sample_reopens_at_the_captured_value_after_source_changes() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/examples/solution");
    for relative in [
        "research.solution.json",
        "papers/claims/C-0013.md",
        "papers/questions/Q-0001.md",
        "model/study/claims/C-0013.md",
        "measurements/series/a/latency.samples.json",
    ] {
        let destination = root.join(relative);
        fs::create_dir_all(destination.parent().unwrap()).unwrap();
        fs::copy(fixture.join(relative), destination).unwrap();
    }

    let mapping = root.join("local.json");
    fs::write(
        &mapping,
        json!({
            "papers": {"provider": "folder", "path": root.join("papers")},
            "model": {"provider": "folder", "path": root.join("model")},
            "measurements": {"provider": "folder", "path": root.join("measurements")}
        })
        .to_string(),
    )
    .unwrap();
    let manifest = root.join("research.solution.json");
    let capture = |receipt: &Path, keep: bool| {
        let mut args = vec!["--select", CLAIM, "--sample", "A-02"];
        if keep {
            args.push("--keep");
        }
        solution(
            "capture",
            &manifest,
            &args,
            &[Path::new("--map"), &mapping, Path::new("--state"), receipt],
        )
    };
    let kept = root.join("kept.json");
    let plain = root.join("plain.json");
    let captured = capture(&kept, true);
    let captured_without_files = capture(&plain, false);
    assert_eq!(captured_without_files["versions"], captured["versions"]);
    assert_eq!(captured["selected"], CLAIM);
    assert_eq!(captured["sample"], "A-02");

    let series = root.join("measurements").join(SERIES);
    let mut changed: Value = serde_json::from_slice(&fs::read(&series).unwrap()).unwrap();
    changed["samples"]["A-02"] = json!(24.0);
    fs::write(&series, changed.to_string()).unwrap();

    let inspect = || solution("inspect", &manifest, &[], &[Path::new("--map"), &mapping]);
    let reopen = |receipt| solution("reopen", receipt, &[], &[Path::new("--map"), &mapping]);
    let live = inspect();
    let measurement = live["view"]["documents"][CLAIM]["measurement"]
        .as_str()
        .unwrap();
    assert_eq!(live["view"]["series"][measurement]["samples"]["A-02"], 24.0);
    for remove in [false, true] {
        if remove {
            fs::remove_file(&series).unwrap();
            assert_eq!(inspect()["view"]["series"], json!({}));
        }
        let replay = reopen(&kept);
        assert_eq!(replay["receipt"], captured);
        let pinned = replay["view"]["documents"][CLAIM]["measurement"]
            .as_str()
            .unwrap();
        assert_eq!(replay["view"]["series"][pinned]["samples"]["A-02"], 18.4);
        assert_eq!(replay["view"]["series"][pinned]["unit"], "ms");
        assert!(replay["view"]["series"][pinned]["samples"]
            .as_object()
            .unwrap()
            .get("A-03")
            .unwrap()
            .is_null());

        let unavailable = reopen(&plain);
        assert_eq!(unavailable["receipt"], captured_without_files);
        assert!(unavailable["view"]["unavailable"]["measurements"].is_string());
        assert!(unavailable["view"]["documents"][CLAIM]["measurement"].is_null());
        assert_eq!(unavailable["view"]["series"], json!({}));
    }
}
