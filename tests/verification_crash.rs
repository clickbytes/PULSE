use serde_json::Value;
use std::process::{Command, Output, Stdio};

fn cli(args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_pulse"));
    command.args(args);
    command
}

fn json(output: Output) -> Value {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

fn disconnect_response(args: &[&str]) {
    let mut child = cli(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    drop(child.stdout.take().unwrap());
    // The client has no reply to interpret. Waiting only ensures the OS reaps the process.
    let _ = child.wait().unwrap();
}

fn reconnect(db: &str) -> Value {
    std::thread::scope(|scope| {
        let client = || json(cli(&["verify", "list", db]).output().unwrap());
        let first = scope.spawn(client);
        let second = scope.spawn(client);
        let first = first.join().unwrap();
        let second = second.join().unwrap();
        assert_eq!(first, second);
        assert_eq!(first.as_array().unwrap().len(), 1);
        first
    })
}

fn operation<'a>(
    db: &'a str,
    action: &'a str,
    command: &'a str,
    pin: (&'a str, &'a str),
    extra: &[&'a str],
) -> Vec<&'a str> {
    let mut args = vec![
        "verify",
        action,
        db,
        "--id",
        command,
        "--task",
        pin.0,
        "--attempt",
        pin.1,
    ];
    args.extend_from_slice(extra);
    args
}

#[test]
fn cli_reopens_each_lost_reply_and_rejects_an_old_attempt_after_retry() {
    let temp = tempfile::tempdir().unwrap();
    let database = temp.path().join("verification.sqlite");
    let db = database.to_str().unwrap();
    let receipt = temp.path().join("verification-receipt.json");
    let receipt = receipt.to_str().unwrap();
    let capture = cli(&[
        "solution",
        "capture",
        "docs/examples/solution/research.solution.json",
        "--map",
        "docs/examples/solution/local.json",
        "--state",
        receipt,
        "--select",
        "lab-01/latency/papers/claims/C-0013.md",
        "--sample",
        "A-02",
        "--keep",
    ])
    .output()
    .unwrap();
    assert!(
        capture.status.success(),
        "{}",
        String::from_utf8_lossy(&capture.stderr)
    );

    disconnect_response(&[
        "verify",
        "queue",
        db,
        "--id",
        "queue",
        "--receipt",
        receipt,
        "--actor",
        "Requester",
    ]);
    let queued = reconnect(db);
    let pin = (
        queued[0]["id"].as_str().unwrap(),
        queued[0]["attempts"][0]["id"].as_str().unwrap(),
    );
    assert!(queued[0]["attempts"][0]["observation"].is_null());

    disconnect_response(&operation(db, "run", "run", pin, &[]));
    let observed = reconnect(db);
    assert_eq!(observed[0]["attempts"][0]["observation"]["value"], 18.4);
    assert!(observed[0]["attempts"][0]["finding"].is_null());

    disconnect_response(&operation(
        db,
        "propose",
        "propose",
        pin,
        &["--actor", "Analyst"],
    ));
    let proposed = reconnect(db);
    let finding = proposed[0]["attempts"][0]["finding"]["id"]
        .as_str()
        .unwrap();
    assert!(proposed[0]["attempts"][0]["assessment"].is_null());
    let review = [
        "--finding",
        finding,
        "--actor",
        "Reviewer",
        "--reason",
        "Checked frozen observation",
    ];
    let accept = operation(db, "accept", "accept", pin, &review);
    disconnect_response(&accept);
    let assessed = reconnect(db);
    let committed = &assessed[0]["attempts"][0]["assessment"];
    assert_eq!(committed["decision"], "accept");

    disconnect_response(&operation(
        db,
        "retry",
        "retry",
        pin,
        &["--actor", "Requester"],
    ));
    let current = reconnect(db);
    let attempts = current[0]["attempts"].as_array().unwrap();
    assert_eq!(attempts.len(), 2);
    assert_ne!(attempts[1]["id"], pin.1);
    assert!(attempts[1]["assessment"].is_null());
    let stale = cli(&operation(db, "dismiss", "late-conflict", pin, &review))
        .output()
        .unwrap();
    assert!(!stale.status.success());
    assert!(stale.stdout.is_empty());
    assert!(String::from_utf8_lossy(&stale.stderr).contains("stale verification attempt"));

    // An exact replay confirms the original operation, while reopening still shows the new attempt.
    let replay = json(cli(&accept).output().unwrap());
    assert_eq!(replay["assessment"], *committed);
    assert_eq!(reconnect(db), current);
}
