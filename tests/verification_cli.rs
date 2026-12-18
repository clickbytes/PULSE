use serde_json::Value;
use std::process::Command;

fn run(args: &[&str], ok: bool) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_pulse"))
        .args(args)
        .output()
        .unwrap();
    assert_eq!(
        output.status.success(),
        ok,
        "{args:?} {}",
        String::from_utf8_lossy(&output.stderr)
    );
    if ok {
        serde_json::from_slice(&output.stdout).unwrap()
    } else {
        Value::Null
    }
}

#[test]
fn separate_processes_queue_observe_propose_and_assess_the_same_frozen_sample() {
    let tmp = tempfile::tempdir().unwrap();
    let db = tmp.path().join("checks.db");
    let db = db.to_str().unwrap();
    let file = tmp.path().join("data.json");
    let path = file.to_str().unwrap();
    run(
        &[
            "solution",
            "capture",
            "docs/examples/solution/research.solution.json",
            "--map",
            "docs/examples/solution/local.json",
            "--state",
            path,
            "--select",
            "lab-01/latency/papers/claims/C-0013.md",
            "--sample",
            "A-02",
            "--keep",
        ],
        true,
    );
    let queued = run(
        &[
            "verify",
            "queue",
            db,
            "--id",
            "q1",
            "--receipt",
            path,
            "--actor",
            "owner",
        ],
        true,
    );
    let task = queued["task"].as_str().unwrap();
    let attempt = queued["attempt"].as_str().unwrap();
    std::fs::remove_file(&file).unwrap();
    let operation = |op: &str, id: &str, opts: &[&str], ok| {
        let mut args = vec![
            "verify",
            op,
            db,
            "--task",
            task,
            "--attempt",
            attempt,
            "--id",
            id,
        ];
        args.extend_from_slice(opts);
        run(&args, ok)
    };
    let observation = operation("run", "r1", &[], true);
    assert_eq!(observation["observation"]["value"], 18.4);
    let proposal = operation("propose", "p1", &["--actor", "analyst"], true);
    let finding = proposal["finding"]["id"].as_str().unwrap();
    let opts = [
        "--actor",
        "reviewer",
        "--finding",
        finding,
        "--reason",
        "checked sample",
    ];
    let result = operation("accept", "d1", &opts, true);
    assert_eq!(result, operation("accept", "d1", &opts, true));
    operation("dismiss", "d1", &opts, false);
    let list = run(&["verify", "list", db], true);
    assert_eq!(list.as_array().unwrap().len(), 1);
    assert_eq!(list[0]["attempts"][0]["assessment"]["decision"], "accept");
    use serde_json::json;
    let manifest = "docs/examples/solution/research.solution.json";
    let map = "docs/examples/solution/local.json";
    editorial_cycle(db, manifest, map, task, attempt, finding);
    let handoff = |id: &str, action: Value| {
        run(
            &[
                "verify",
                "handoff",
                db,
                "--manifest",
                manifest,
                "--map",
                map,
                "--id",
                id,
                "--action",
                &action.to_string(),
            ],
            true,
        )
    };
    handoff(
        "enable",
        json!({"kind":"set_enabled","enabled":true,"actor":"owner"}),
    );
    let created = handoff(
        "share",
        json!({"kind":"propose","task":task,"attempt":attempt,"recipient":"replication","purpose":"check timing","author":"owner","forward_from":null}),
    );
    let id = created["handoff"].as_str().unwrap();
    let receive = |node: &str, ok| {
        run(
            &[
                "verify",
                "receive",
                db,
                "--manifest",
                manifest,
                "--map",
                map,
                "--id",
                id,
                "--recipient",
                node,
            ],
            ok,
        )
    };
    receive("replication", false);
    let approved = handoff(
        "approve",
        json!({"kind":"approve","handoff":id,"reviewer":"reviewer"}),
    );
    handoff(
        "deliver",
        json!({"kind":"deliver","handoff":id,"approval":approved["approval"]["id"],"actor":"owner"}),
    );
    receive("latency", false);
    let received = receive("replication", true);
    assert_eq!(received["payload"]["value"], 18.4);
    handoff(
        "respond",
        json!({"kind":"respond","handoff":id,"recipient":received["recipient"],"decision":"request_verification","actor":"replicator","reason":"need independent input"}),
    );
    let audit = run(&["verify", "audit", db, "--id", id], true);
    assert_eq!(audit["response"]["reason"], "need independent input");
    assert_eq!(
        audit["payload"]["input_hash"],
        observation["observation"]["input_hash"]
    );
}

fn editorial_cycle(db: &str, manifest: &str, map: &str, task: &str, attempt: &str, finding: &str) {
    use serde_json::json;
    let candidate = run(
        &[
            "verify",
            "candidate",
            db,
            "--task",
            task,
            "--attempt",
            attempt,
        ],
        true,
    );
    let history = |cut: &str| {
        run(
            &[
                "verify",
                "history",
                db,
                "--lab",
                "lab-01",
                "--solution",
                "sol-01",
                "--through",
                cut,
            ],
            true,
        )
    };
    assert_eq!(candidate["finding"]["finding"], finding);
    assert_eq!(history("0")["active"], json!([]));
    let write = |id: &str, request: Value, ok| {
        run(
            &[
                "verify",
                "editorial",
                db,
                "--manifest",
                manifest,
                "--map",
                map,
                "--id",
                id,
                "--action",
                &request.to_string(),
            ],
            ok,
        )
    };
    let link = json!({"kind":"link","finding":candidate["finding"],"role":"inconclusive","editor":"editor","reason":"One sample cannot establish the median."});
    let mut forged = link.clone();
    forged["claim"] = json!("another");
    write("injected", forged, false);
    let first = write("note", link.clone(), true);
    assert_eq!(first, write("note", link, true));
    assert_eq!(first["sequence"], 1);
    let revise = json!({"kind":"correct","head":first["id"],"role":"outside_scope","editor":"editor","reason":"This point is outside the chosen interval."});
    let second = write("revise", revise.clone(), true);
    write("stale", revise, false);
    let withdrawal = json!({"kind":"withdraw","head":second["id"],"editor":"editor","reason":"Interval needs confirmation."});
    let after = run(
        &[
            "verify",
            "editorial",
            db,
            "--lab",
            "lab-01",
            "--solution",
            "sol-01",
            "--id",
            "stop",
            "--action",
            &withdrawal.to_string(),
        ],
        true,
    );
    assert_eq!(after["sequence"], 3);
    assert_eq!(history("1")["active"][0]["role"], "inconclusive");
    assert_eq!(history("2")["active"][0]["role"], "outside_scope");
    let last = history("3");
    assert_eq!(last["events"].as_array().unwrap().len(), 3);
    assert_eq!(last["active"], json!([]));
}
