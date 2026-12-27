//! Section 13 of docs/CONTROL-CHANNEL.md, in process: a kittest harness ticks the UI side while a
//! client thread talks to the real listener. Test numbers are in the function names.
mod support;
use egui_kittest::Harness;
use pulse::view::RevSpec;
use pulse_ui::control::{token_eq, Control, ControlConfig, StartError};
use pulse_ui::PulseApp;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::time::Duration;
use support::clone_bundle;
use tempfile::TempDir;

struct Rig {
    h: Harness<'static, PulseApp>,
    port: u16,
    token: String,
    token_path: PathBuf,
    shots: PathBuf,
    state: PathBuf,
    repo: PathBuf,
    _repo_tmp: TempDir,
    tok: TempDir,
}

fn cfg_for(tok: &TempDir, repo: &std::path::Path) -> ControlConfig {
    let mut c = ControlConfig::new(0);
    c.token_file = Some(tok.path().join("ctl/token"));
    c.write_root = Some(tok.path().join("shots"));
    c.read_root = Some(repo.to_path_buf());
    c.auth_delay = Duration::from_millis(30);
    c
}

fn harness(app: PulseApp) -> Harness<'static, PulseApp> {
    Harness::builder()
        .with_size(eframe_vec(1280.0, 800.0))
        .with_max_steps(20)
        .with_accessibility_check(false)
        .build_ui_state(|ui, app: &mut PulseApp| app.draw(ui), app)
}

fn eframe_vec(x: f32, y: f32) -> eframe::egui::Vec2 {
    eframe::egui::vec2(x, y)
}

fn rig_with(tweak: impl FnOnce(&mut ControlConfig)) -> Rig {
    let (repo_tmp, repo) = clone_bundle("half-life-3");
    let tok = tempfile::tempdir().unwrap();
    let state = repo_tmp.path().join("state.json");
    let mut app = PulseApp::with_state(Some(&repo), Some(state.clone()));
    let mut cfg = cfg_for(&tok, &repo);
    tweak(&mut cfg);
    let token_path = cfg.token_file.clone().unwrap();
    let shots = cfg
        .write_root
        .clone()
        .unwrap_or_else(|| tok.path().join("shots"));
    app.start_control(cfg).expect("control starts");
    let c = app.control.as_ref().expect("a channel");
    let (port, token) = (c.port, c.token.clone());
    let mut h = harness(app);
    h.run();
    Rig {
        h,
        port,
        token,
        token_path,
        shots,
        state,
        repo,
        _repo_tmp: repo_tmp,
        tok,
    }
}

fn rig() -> Rig {
    rig_with(|_| {})
}

/// Runs `f` on a client thread while the UI side keeps drawing frames.
fn drive<T: Send + 'static>(
    h: &mut Harness<'static, PulseApp>,
    f: impl FnOnce() -> T + Send + 'static,
) -> T {
    let jh = std::thread::spawn(f);
    while !jh.is_finished() {
        h.step();
        std::thread::sleep(Duration::from_millis(2));
    }
    jh.join().unwrap()
}

struct Client {
    s: TcpStream,
    r: BufReader<TcpStream>,
}

impl Client {
    fn open(port: u16) -> Client {
        let s = TcpStream::connect(("127.0.0.1", port)).unwrap();
        s.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
        let r = BufReader::new(s.try_clone().unwrap());
        Client { s, r }
    }
    fn raw(&mut self, b: &[u8]) {
        let _ = self.s.write_all(b);
    }
    /// One response line; None when the connection is closed.
    fn line(&mut self) -> Option<Value> {
        let mut l = String::new();
        match self.r.read_line(&mut l) {
            Ok(0) | Err(_) => None,
            Ok(_) => serde_json::from_str(&l).ok(),
        }
    }
    fn call(&mut self, v: &Value) -> Value {
        self.raw(format!("{v}\n").as_bytes());
        self.line().expect("an answer")
    }
    fn closed(&mut self) -> bool {
        self.line().is_none()
    }
}

fn err_kind(v: &Value) -> &str {
    assert_eq!(v["ok"], false, "{v}");
    v["error"].as_str().unwrap()
}

fn ask(port: u16, token: &str, body: Value) -> Value {
    let mut env = json!({"token": token});
    for (k, v) in body.as_object().unwrap() {
        env[k] = v.clone();
    }
    Client::open(port).call(&env)
}

// ---- start and bind (1-7)

#[test]
fn t01_anything_but_a_port_number_is_refused() {
    for bad in [
        "0.0.0.0:7000",
        "192.168.1.5",
        "localhost",
        "::1",
        "",
        "70000",
        "-1",
    ] {
        assert!(ControlConfig::parse_port(bad).is_err(), "{bad}");
    }
    assert_eq!(ControlConfig::parse_port("0"), Ok(0));
    // The binary exits with code 2 before any window or listener, and writes no token file.
    let tmp = tempfile::tempdir().unwrap();
    let tf = tmp.path().join("t/token");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_pulse-ui"))
        .args(["--control", "0.0.0.0:7000", "--control-token-file"])
        .arg(&tf)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(!tf.exists());
}

#[test]
fn t02_no_token_file_and_no_default_directory_is_refused() {
    // Lead decision 2: a default per-user directory exists, so the start only fails when the
    // environment names no such directory.
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_pulse-ui"))
        .args(["--control", "7000"])
        .env_remove("LOCALAPPDATA")
        .env_remove("XDG_RUNTIME_DIR")
        .env_remove("HOME")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn t03_a_token_file_inside_a_git_working_tree_or_a_root_is_refused() {
    let (_t, repo) = clone_bundle("half-life-3");
    let mut cfg = ControlConfig::new(0);
    cfg.token_file = Some(repo.join("ctl/token"));
    let e = Control::start(cfg).err().expect("refused");
    assert!(matches!(e, StartError::Refused(_)), "{e}");
    assert!(!repo.join("ctl").exists(), "nothing written");
    // Inside the write root, outside any repository.
    let tok = tempfile::tempdir().unwrap();
    let mut cfg = ControlConfig::new(0);
    cfg.write_root = Some(tok.path().join("shots"));
    cfg.token_file = Some(tok.path().join("shots/token"));
    assert!(matches!(
        Control::start(cfg).err(),
        Some(StartError::Refused(_))
    ));
}

#[test]
fn t04_port_zero_binds_loopback_and_the_files_name_the_port() {
    let r = rig();
    let text = std::fs::read_to_string(&r.token_path).unwrap();
    assert_eq!(text.len(), 65);
    assert!(text.ends_with('\n'));
    assert!(text[..64]
        .bytes()
        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
    assert_eq!(text.trim(), r.token);
    assert_ne!(r.port, 0);
    let port_file = std::fs::read_to_string(r.token_path.with_file_name("control.port")).unwrap();
    assert_eq!(port_file.trim(), r.port.to_string());
    let s = TcpStream::connect(("127.0.0.1", r.port)).unwrap();
    assert_eq!(s.peer_addr().unwrap().ip().to_string(), "127.0.0.1");
}

#[test]
fn t05_a_port_in_use_leaves_the_window_without_a_channel_and_the_token_file_alone() {
    let holder = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = holder.local_addr().unwrap().port();
    let (_t, repo) = clone_bundle("half-life-3");
    let tok = tempfile::tempdir().unwrap();
    let tf = tok.path().join("ctl/token");
    std::fs::create_dir_all(tf.parent().unwrap()).unwrap();
    std::fs::write(&tf, "keep-me\n").unwrap();
    let mut app = PulseApp::with_state(Some(&repo), None);
    let mut cfg = cfg_for(&tok, &repo);
    cfg.port = port;
    app.start_control(cfg).unwrap();
    assert!(app.control.is_none());
    assert!(app
        .model
        .status
        .contains(&format!("control port {port} is in use")));
    assert_eq!(std::fs::read_to_string(&tf).unwrap(), "keep-me\n");
    // The other socket still accepts.
    let _c = TcpStream::connect(("127.0.0.1", port)).unwrap();
    assert!(holder.accept().is_ok());
}

#[test]
fn t06_a_second_window_does_not_replace_a_live_windows_token_file() {
    let mut a = rig();
    let before = std::fs::read_to_string(&a.token_path).unwrap();
    let mut cfg = ControlConfig::new(0);
    cfg.token_file = Some(a.token_path.clone());
    let e = Control::start(cfg).err().expect("refused");
    assert!(matches!(e, StartError::OtherWindowLive), "{e}");
    assert_eq!(std::fs::read_to_string(&a.token_path).unwrap(), before);
    let (port, token) = (a.port, a.token.clone());
    let v = drive(&mut a.h, move || ask(port, &token, json!({"op": "state"})));
    assert_eq!(v["ok"], true);
}

#[test]
fn t07_a_stale_token_file_is_replaced_and_the_old_token_stops_working() {
    let (_t, repo) = clone_bundle("half-life-3");
    let tok = tempfile::tempdir().unwrap();
    let dead = {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        l.local_addr().unwrap().port()
    };
    let tf = tok.path().join("ctl/token");
    std::fs::create_dir_all(tf.parent().unwrap()).unwrap();
    std::fs::write(&tf, format!("{}\n", "a".repeat(64))).unwrap();
    std::fs::write(tf.with_file_name("control.port"), format!("{dead}\n")).unwrap();
    let mut app = PulseApp::with_state(Some(&repo), None);
    app.start_control(cfg_for(&tok, &repo)).unwrap();
    let (port, token) = {
        let c = app.control.as_ref().unwrap();
        (c.port, c.token.clone())
    };
    assert_ne!(token, "a".repeat(64));
    let mut h = harness(app);
    let old = "a".repeat(64);
    let v = drive(&mut h, move || ask(port, &old, json!({"op": "state"})));
    assert_eq!(err_kind(&v), "unauthorized");
}

// ---- authentication (8-14)

#[test]
fn t08_to_t10_missing_wrong_and_malformed_tokens() {
    let r = rig();
    let mut c = Client::open(r.port);
    assert_eq!(err_kind(&c.call(&json!({"op": "state"}))), "unauthorized");
    let t = r.token.clone();
    for bad in [
        t[..63].to_string(),
        format!("{t}0"),
        t.to_uppercase(),
        String::new(),
    ] {
        let mut c = Client::open(r.port);
        let v = c.call(&json!({"token": bad, "op": "state"}));
        assert_eq!(err_kind(&v), "unauthorized");
        assert!(v.get("result").is_none());
    }
    let mut c = Client::open(r.port);
    assert_eq!(err_kind(&c.call(&json!({"token": t}))), "bad_request");
}

#[test]
fn t11_three_wrong_tokens_close_the_connection() {
    let r = rig();
    let mut c = Client::open(r.port);
    for _ in 0..3 {
        assert_eq!(
            err_kind(&c.call(&json!({"token": "x", "op": "state"}))),
            "unauthorized"
        );
    }
    c.raw(b"{\"op\":\"state\"}\n");
    assert!(c.closed());
}

#[test]
fn t12_every_start_makes_a_new_64_hex_token() {
    let (_t, repo) = clone_bundle("half-life-3");
    let tok = tempfile::tempdir().unwrap();
    let a = Control::start(cfg_for(&tok, &repo)).unwrap();
    let ta = a.token.clone();
    drop(a);
    let b = Control::start(cfg_for(&tok, &repo)).unwrap();
    assert_ne!(ta, b.token);
    for t in [&ta, &b.token] {
        assert_eq!(t.len(), 64);
        assert!(t
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c)));
    }
}

#[test]
fn t13_token_eq_is_exact_and_nothing_compares_tokens_with_equals() {
    let a = "ab".repeat(32);
    assert!(token_eq(&a, &a.clone()));
    let mut flipped = a.clone().into_bytes();
    flipped[10] ^= 1;
    assert!(!token_eq(&a, &String::from_utf8(flipped).unwrap()));
    assert!(!token_eq(&a, &a[..63]));
    // Review check: no `==` or `!=` on a line that mentions a token.
    let src = include_str!("../src/control.rs");
    for (n, l) in src.lines().enumerate() {
        let code = l.split("//").next().unwrap();
        if code.contains("token") && (code.contains(" == ") || code.contains(" != ")) {
            panic!("control.rs:{}: {l}", n + 1);
        }
    }
}

#[test]
fn t14_the_log_never_holds_the_token_or_a_request_body() {
    let mut r = rig();
    let (port, token) = (r.port, r.token.clone());
    drive(&mut r.h, move || {
        let mut c = Client::open(port);
        c.call(&json!({"token": "wrong", "op": "state"}));
        let v = c.call(&json!({"token": token, "op": "command",
            "command": {"command": "set_filter_text", "arg": "SECRETFILTERTEXT"}}));
        assert_eq!(v["ok"], true);
        ask(port, &token, json!({"op": "state"}));
    });
    std::thread::sleep(Duration::from_millis(100));
    let log = std::fs::read_to_string(r.token_path.with_file_name("control.log")).unwrap();
    assert!(log.contains("listening"), "{log}");
    assert!(!log.contains(&r.token));
    assert!(!log.contains("SECRETFILTERTEXT"));
}

// ---- token file (15-19)

#[cfg(unix)]
#[test]
fn t15_t16_t19_unix_token_file_rules() {
    use std::os::unix::fs::PermissionsExt;
    let (_t, repo) = clone_bundle("half-life-3");
    let tok = tempfile::tempdir().unwrap();
    let c = Control::start(cfg_for(&tok, &repo)).unwrap();
    let mode = std::fs::metadata(c.token_path())
        .unwrap()
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(mode, 0o600);
    drop(c);
    // A symbolic link at the token path is replaced, its target is not written.
    let target = tok.path().join("victim");
    std::fs::write(&target, "untouched").unwrap();
    let link = tok.path().join("ctl/token");
    std::fs::create_dir_all(link.parent().unwrap()).unwrap();
    let _ = std::fs::remove_file(&link);
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let c = Control::start(cfg_for(&tok, &repo)).unwrap();
    assert_eq!(std::fs::read_to_string(&target).unwrap(), "untouched");
    drop(c);
    // A directory writable by others is refused.
    let open = tok.path().join("open");
    std::fs::create_dir_all(&open).unwrap();
    std::fs::set_permissions(&open, std::fs::Permissions::from_mode(0o777)).unwrap();
    let mut cfg = cfg_for(&tok, &repo);
    cfg.token_file = Some(open.join("token"));
    assert!(matches!(
        Control::start(cfg).err(),
        Some(StartError::Refused(_))
    ));
}

#[test]
fn t18_a_clean_exit_removes_the_token_file_unless_it_was_replaced() {
    let (_t, repo) = clone_bundle("half-life-3");
    let tok = tempfile::tempdir().unwrap();
    let c = Control::start(cfg_for(&tok, &repo)).unwrap();
    let path = c.token_path().to_path_buf();
    drop(c);
    assert!(!path.exists());
    let c = Control::start(cfg_for(&tok, &repo)).unwrap();
    std::fs::write(&path, format!("{}\n", "b".repeat(64))).unwrap();
    drop(c);
    assert!(path.exists(), "a successor's file is kept");
}

// ---- framing and limits (20-29)

#[test]
fn t20_a_line_over_64_kib_is_too_large_and_closes() {
    let r = rig();
    let mut c = Client::open(r.port);
    c.raw(&vec![b'a'; 64 * 1024 + 1]);
    let v = c.line().expect("an answer");
    assert_eq!(err_kind(&v), "too_large");
    assert!(c.closed());
}

#[test]
fn t21_t22_http_input_is_refused_and_nothing_is_applied() {
    let mut r = rig();
    let mut c = Client::open(r.port);
    c.raw(b"GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert_eq!(err_kind(&c.line().unwrap()), "bad_request");
    assert!(c.closed());
    let (port, token) = (r.port, r.token.clone());
    drive(&mut r.h, move || {
        let body = json!({"token": token, "op": "command", "command": {"command": "select", "arg": "C-0013"}}).to_string();
        let mut c = Client::open(port);
        c.raw(format!("POST / HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: http://attacker.example\r\nContent-Length: {}\r\n\r\n{body}\n", body.len()).as_bytes());
        assert_eq!(err_kind(&c.line().unwrap()), "bad_request");
        assert!(c.closed());
    });
    assert_eq!(r.h.state().model.ui.selected, None);
}

#[test]
fn t23_t24_t26_deep_nesting_extra_fields_and_bad_utf8() {
    let r = rig();
    let mut c = Client::open(r.port);
    let deep = format!("{}\n", "[".repeat(30_000));
    c.raw(deep.as_bytes());
    assert_eq!(err_kind(&c.line().unwrap()), "bad_request");
    let mut c = Client::open(r.port);
    let v = c.call(&json!({"token": r.token, "op": "state", "extra": 1}));
    assert_eq!(err_kind(&v), "bad_request");
    c.raw(&[b'{', 0xff, 0xfe, b'}', b'\n']);
    assert_eq!(err_kind(&c.line().unwrap()), "bad_request");
    let v = c.call(&json!({"token": r.token}));
    assert_eq!(err_kind(&v), "bad_request", "still alive");
}

#[test]
fn t25_crlf_lf_and_no_terminator() {
    let r = rig();
    let t = &r.token;
    let mut c = Client::open(r.port);
    c.raw(format!("{{\"token\":\"{t}\"}}\r\n").as_bytes());
    assert_eq!(
        err_kind(&c.line().unwrap()),
        "bad_request",
        "CRLF is read as a line"
    );
    c.raw(format!("{{\"token\":\"{t}\"}}\n").as_bytes());
    assert_eq!(err_kind(&c.line().unwrap()), "bad_request");
    let mut c = Client::open(r.port);
    c.raw(b"{\"token\":");
    c.s.shutdown(std::net::Shutdown::Write).unwrap();
    assert_eq!(err_kind(&c.line().unwrap()), "bad_request");
}

#[test]
fn t27_the_ninth_connection_is_busy() {
    let r = rig();
    let mut open: Vec<Client> = (0..8).map(|_| Client::open(r.port)).collect();
    std::thread::sleep(Duration::from_millis(300));
    let mut ninth = Client::open(r.port);
    assert_eq!(err_kind(&ninth.line().unwrap()), "busy");
    assert!(ninth.closed());
    open.clear();
}

#[test]
fn t28_an_idle_connection_is_closed() {
    let r = rig_with(|c| c.idle_timeout = Duration::from_millis(200));
    let mut c = Client::open(r.port);
    assert!(c.closed());
}

#[test]
fn t29_the_201st_request_is_refused_and_closes() {
    let r = rig();
    let mut c = Client::open(r.port);
    for _ in 0..200 {
        assert_eq!(err_kind(&c.call(&json!({"token": r.token}))), "bad_request");
    }
    assert_eq!(err_kind(&c.call(&json!({"token": r.token}))), "refused");
    assert!(c.closed());
}

// ---- operations (30-36)

#[test]
fn t30_to_t36_commands_and_state() {
    let mut r = rig();
    let (port, token, state_path) = (r.port, r.token.clone(), r.state.clone());
    let repo = r.repo.clone();
    drive(&mut r.h, move || {
        let sel = ask(
            port,
            &token,
            json!({"op": "command", "command": {"command": "select", "arg": "C-0013"}}),
        );
        assert_eq!(sel["ok"], true, "{sel}");
        let st = ask(port, &token, json!({"op": "state"}));
        assert_eq!(st["result"]["ui"]["selected"], "C-0013");
        // 36: repository path in, token and state path out.
        let text = st.to_string();
        assert!(text.contains("half-life-3"));
        assert!(!text.contains(&token));
        assert!(!text.contains(&state_path.to_string_lossy().replace('\\', "\\\\")));
        for k in ["ui", "queue", "inspector", "retro", "revisions"] {
            assert!(st["result"].get(k).is_some(), "{k}");
        }
        // 31
        let v = ask(
            port,
            &token,
            json!({"op": "command", "command": {"command": "open_repo", "arg": "/etc"}}),
        );
        assert_eq!(err_kind(&v), "bad_request");
        // 32, 33
        for rev in ["--all", "-x"] {
            let v = ask(
                port,
                &token,
                json!({"op": "command", "command": {"command": "set_revision", "arg": {"Commit": rev}}}),
            );
            assert_eq!(err_kind(&v), "refused", "{rev}");
        }
        let st = ask(port, &token, json!({"op": "state"}));
        assert_eq!(st["result"]["ui"]["revision"], "Head");
        // 34: with a selection capture works; with a path field it is a bad request.
        let v = ask(
            port,
            &token,
            json!({"op": "command", "command": {"command": "capture"}, "path": "x"}),
        );
        assert_eq!(err_kind(&v), "bad_request");
        let v = ask(
            port,
            &token,
            json!({"op": "command", "command": {"command": "capture"}}),
        );
        assert_eq!(v["ok"], true, "{v}");
        // 35
        let v = ask(
            port,
            &token,
            json!({"op": "command", "command": {"command": "reset_layout"}}),
        );
        assert_eq!(v["ok"], true);
        let _ = repo;
    });
    assert!(r.h.state().model.status.contains("layout reset"));
    let doc: Value = serde_json::from_str(&std::fs::read_to_string(&r.state).unwrap()).unwrap();
    assert_eq!(
        doc["snapshots"].as_object().unwrap().len(),
        1,
        "capture wrote one snapshot"
    );
    assert_eq!(r.h.state().model.ui.revision, RevSpec::Head);
}

#[test]
fn t34_capture_with_nothing_selected_is_refused() {
    let mut r = rig();
    let (port, token) = (r.port, r.token.clone());
    let v = drive(&mut r.h, move || {
        ask(
            port,
            &token,
            json!({"op": "command", "command": {"command": "capture"}}),
        )
    });
    assert_eq!(err_kind(&v), "refused");
    assert!(v["message"]
        .as_str()
        .unwrap()
        .contains("nothing is selected"));
}

// ---- screenshot (37-42)

#[test]
fn t37_without_a_write_root_screenshot_is_not_available() {
    let (_t, repo) = clone_bundle("half-life-3");
    let tok = tempfile::tempdir().unwrap();
    let mut cfg = cfg_for(&tok, &repo);
    cfg.write_root = None;
    let c = Control::start(cfg).unwrap();
    let v = ask(
        c.port,
        &c.token,
        json!({"op": "screenshot", "path": "a.png"}),
    );
    assert_eq!(err_kind(&v), "not_available");
}

#[test]
fn t38_to_t41_bad_screenshot_paths_are_refused_and_nothing_is_written() {
    let r = rig();
    std::fs::create_dir_all(&r.shots).unwrap();
    let before: Vec<_> = std::fs::read_dir(r.shots.parent().unwrap())
        .unwrap()
        .collect();
    for p in [
        "../x.png",
        "/abs/x.png",
        "C:/x.png",
        "a:b.png",
        "sub/../../x.png",
        "CON.png",
        "shots/NUL.png",
        "a.txt",
        "COM1.png",
        "lpt9.PNG",
        "",
        "./",
    ] {
        let v = ask(r.port, &r.token, json!({"op": "screenshot", "path": p}));
        assert_eq!(err_kind(&v), "refused", "{p}: {v}");
        assert!(
            !v.to_string().contains(&*r.shots.to_string_lossy()),
            "no absolute path"
        );
    }
    // 40: an existing file is not overwritten.
    std::fs::write(r.shots.join("shot.png"), "old").unwrap();
    let v = ask(
        r.port,
        &r.token,
        json!({"op": "screenshot", "path": "shot.png"}),
    );
    assert_eq!(err_kind(&v), "refused");
    assert_eq!(
        std::fs::read_to_string(r.shots.join("shot.png")).unwrap(),
        "old"
    );
    // 41: a link folder inside the write root that points outside.
    let outside = r.tok.path().join("outside");
    std::fs::create_dir_all(&outside).unwrap();
    let link = r.shots.join("link");
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(&outside, &link).is_ok();
    #[cfg(windows)]
    let made = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(&link)
        .arg(&outside)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    if made {
        let v = ask(
            r.port,
            &r.token,
            json!({"op": "screenshot", "path": "link/a.png"}),
        );
        assert_eq!(err_kind(&v), "refused", "{v}");
        assert_eq!(std::fs::read_dir(&outside).unwrap().count(), 0);
    } else {
        eprintln!("test 41: could not create a link here; not run");
    }
    drop(before);
}

#[test]
#[ignore = "kittest has no renderer to answer ViewportCommand::Screenshot; covered by the real-window run"]
fn t42_a_screenshot_is_written_as_a_png() {
    let mut r = rig();
    let (port, token) = (r.port, r.token.clone());
    let v = drive(&mut r.h, move || {
        ask(
            port,
            &token,
            json!({"op": "screenshot", "path": "shots/a.png"}),
        )
    });
    assert_eq!(v["result"]["path"], "shots/a.png");
    let mut head = [0u8; 8];
    std::fs::File::open(r.shots.join("shots/a.png"))
        .unwrap()
        .read_exact(&mut head)
        .unwrap();
    assert_eq!(&head, b"\x89PNG\r\n\x1a\n");
}

// ---- reliability (43-44)

#[test]
fn t43_a_blocked_ui_thread_gives_busy_and_recovers() {
    let mut r = rig_with(|c| c.request_wait = Duration::from_millis(1000));
    while !r.h.state().model.is_settled() {
        r.h.step();
        std::thread::sleep(Duration::from_millis(2));
    }
    let (port, token) = (r.port, r.token.clone());
    let v = ask(port, &token, json!({"op": "state"})); // nobody draws frames
    assert_eq!(err_kind(&v), "busy");
    let (port, token) = (r.port, r.token.clone());
    let v = drive(&mut r.h, move || ask(port, &token, json!({"op": "state"})));
    assert_eq!(v["ok"], true, "the window answers the next frame");
}

// ---- timing lines (CI-LINUX-FLAKES): what the window logs when it is slow

fn control_log(r: &Rig) -> String {
    std::fs::read_to_string(r.token_path.with_file_name("control.log")).unwrap()
}

/// The timing lines use a threshold set here, not `PULSE_SLOW_FRAME_MS`, so a test does not depend
/// on the environment. The waits below are several times the threshold, and the checks match the
/// shape of a line, not the digits of a duration.
const SLOW: Duration = Duration::from_millis(100);

fn b1_rig(tweak: impl FnOnce(&mut ControlConfig)) -> Rig {
    rig_with(|c| {
        c.slow_frame = SLOW;
        tweak(c);
    })
}

#[test]
fn b1_a_busy_answer_is_logged_with_what_the_ui_thread_was_doing() {
    let mut r = b1_rig(|c| c.request_wait = Duration::from_millis(300));
    while !r.h.state().model.is_settled() {
        r.h.step();
        std::thread::sleep(Duration::from_millis(2));
    }
    // The window's `main` times each frame; do the same for the last one drawn here.
    let watch = r.h.state().control.as_ref().unwrap().watch();
    let started = watch.begin();
    watch.end(started);
    let (port, token) = (r.port, r.token.clone());
    let v = ask(port, &token, json!({"op": "state"})); // nobody draws frames
    assert_eq!(err_kind(&v), "busy");
    let log = control_log(&r);
    let line = log
        .lines()
        .find(|l| l.contains("request state busy after "))
        .unwrap_or_else(|| panic!("no busy line in {log}"));
    assert!(line.contains("the window never took it"), "{line}");
    assert!(line.contains("the last frame ended"), "{line}");
    assert!(!log.contains(&r.token));
}

#[test]
fn b1_a_slow_frame_is_logged_with_the_command_taken_near_it() {
    let mut r = b1_rig(|_| {});
    let (port, token) = (r.port, r.token.clone());
    let v = drive(&mut r.h, move || {
        ask(
            port,
            &token,
            json!({"op": "command",
                "command": {"command": "set_filter_text", "arg": "SECRETFILTERTEXT"}}),
        )
    });
    assert_eq!(v["ok"], true);
    let watch = r.h.state().control.as_ref().unwrap().watch();
    let started = watch.begin();
    std::thread::sleep(SLOW * 5);
    let took = watch.end(started);
    assert!(took >= SLOW * 5);
    let log = control_log(&r);
    let line = log
        .lines()
        .find(|l| l.contains("slow frame ") && l.contains(" ms; "))
        .unwrap_or_else(|| panic!("no slow-frame line in {log}"));
    assert!(line.contains("command set_filter_text"), "{line}");
    assert!(line.contains(" ms before it"), "{line}");
    assert!(
        !log.contains("SECRETFILTERTEXT"),
        "an argument is never logged"
    );
    // A frame that is far under the threshold writes nothing.
    let quick = watch.begin();
    watch.end(quick);
    assert_eq!(control_log(&r).matches("slow frame ").count(), 1);
}

#[test]
fn b1_a_request_the_window_takes_late_says_how_long_it_waited() {
    let mut r = b1_rig(|_| {});
    let (port, token) = (r.port, r.token.clone());
    let client = std::thread::spawn(move || ask(port, &token, json!({"op": "state"})));
    std::thread::sleep(SLOW * 6); // no frame runs meanwhile
    let until = std::time::Instant::now() + Duration::from_secs(60);
    while !client.is_finished() {
        assert!(
            std::time::Instant::now() < until,
            "the state request was not answered within 60 s of drawing frames"
        );
        r.h.step();
        std::thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(client.join().unwrap()["ok"], true);
    let log = control_log(&r);
    let line = log
        .lines()
        .find(|l| l.contains("request state waited "))
        .unwrap_or_else(|| panic!("no late-take line in {log}"));
    assert!(line.contains(" ms before the window took it"), "{line}");
}

#[test]
fn b1_a_zero_threshold_turns_the_timing_lines_off() {
    let mut r = rig_with(|c| {
        c.slow_frame = Duration::ZERO;
        c.request_wait = Duration::from_millis(200);
    });
    let watch = r.h.state().control.as_ref().unwrap().watch();
    let started = watch.begin();
    std::thread::sleep(Duration::from_millis(300));
    watch.end(started);
    watch.note("the window system asked the window to close (test)");
    let (port, token) = (r.port, r.token.clone());
    let v = ask(port, &token, json!({"op": "state"}));
    assert_eq!(err_kind(&v), "busy");
    let log = control_log(&r);
    for text in ["slow frame", "busy after", "waited", "asked the window"] {
        assert!(
            !log.contains(text),
            "{text} is logged at threshold 0: {log}"
        );
    }
    // The request log lines are not timing lines and stay.
    assert!(log.contains("result busy"), "{log}");
    r.h.step();
}

#[test]
fn t44_a_closed_window_refuses_connections_and_removes_the_token_file() {
    let r = rig();
    let (port, path) = (r.port, r.token_path.clone());
    drop(r.h);
    std::thread::sleep(Duration::from_millis(200));
    assert!(!path.exists());
    assert!(TcpStream::connect_timeout(
        &std::net::SocketAddr::from(([127, 0, 0, 1], port)),
        Duration::from_millis(500)
    )
    .is_err());
}

#[test]
fn a_state_after_a_command_shows_what_the_command_caused() {
    let mut r = rig();
    let (port, token) = (r.port, r.token.clone());
    let (rows, insp) = drive(&mut r.h, move || {
        ask(
            port,
            &token,
            json!({"op": "command", "command": {"command": "set_filter_text", "arg": "Q-0002"}}),
        );
        ask(
            port,
            &token,
            json!({"op": "command", "command": {"command": "select", "arg": "C-0013"}}),
        );
        let st = ask(port, &token, json!({"op": "state"}));
        (
            st["result"]["queue"]["rows"].as_array().unwrap().len(),
            st["result"]["inspector"]["id"].clone(),
        )
    });
    assert_eq!(rows, 1);
    assert_eq!(insp, "C-0013");
}

/// REVIEW-UI3 K1: the forms the blocklist missed are refused by the allowlist.
#[test]
fn k1_screenshot_path_allowlist() {
    let root = tempfile::tempdir().unwrap();
    for bad in [
        "NUL .png",
        "CON .png",
        "COM\u{b9}.png",
        "COM\u{b2} .png",
        "LPT\u{b9}.png",
        "CONIN$.png",
        "CONOUT$.png",
        "a .png",
        "dir./a.png",
        ".hidden.png",
        "-x.png",
        "a\u{e9}.png",
        &format!("{}.png", "a".repeat(70)),
    ] {
        assert!(
            pulse_ui::control::check_shot_path(root.path(), bad).is_err(),
            "{bad:?} must be refused"
        );
    }
    for good in ["a.png", "shots/c0013-live.png", "x_1.y-2.PNG"] {
        assert!(
            pulse_ui::control::check_shot_path(root.path(), good).is_ok(),
            "{good:?} must be allowed"
        );
    }
}

/// REVIEW-UI3 K9: a log over 1 MiB is cut to its last 1 MiB at start, on a line boundary.
#[test]
fn k9_the_log_is_cut_to_its_last_mebibyte() {
    let (_t, repo) = clone_bundle("half-life-3");
    let tok = tempfile::tempdir().unwrap();
    let dir = tok.path().join("ctl");
    std::fs::create_dir_all(&dir).unwrap();
    let line = "0 request op state result ok\n";
    std::fs::write(
        dir.join("control.log"),
        line.repeat(3 * (1 << 20) / line.len()),
    )
    .unwrap();
    let c = Control::start(cfg_for(&tok, &repo)).unwrap();
    drop(c);
    let text = std::fs::read_to_string(dir.join("control.log")).unwrap();
    assert!(text.len() <= (1 << 20) + 200, "{} bytes", text.len());
    assert!(text.starts_with('0'), "starts at a line boundary");
}

/// REVIEW-UI3 K11: the timeout covers the whole request line, not each read; a client that
/// trickles bytes faster than the idle timeout is still closed once the line's time is up.
#[test]
fn k11_a_trickled_line_is_closed_at_the_line_deadline() {
    use std::io::{Read as _, Write as _};
    let r = rig_with(|c| c.idle_timeout = Duration::from_millis(600));
    let mut s = TcpStream::connect(("127.0.0.1", r.port)).unwrap();
    let start = std::time::Instant::now();
    let mut closed_at = None;
    for _ in 0..20 {
        std::thread::sleep(Duration::from_millis(150));
        if s.write_all(b"{").is_err() {
            closed_at = Some(start.elapsed());
            break;
        }
        s.set_read_timeout(Some(Duration::from_millis(1))).unwrap();
        let mut b = [0u8; 64];
        if let Ok(0) = s.read(&mut b) {
            closed_at = Some(start.elapsed());
            break;
        }
    }
    let t = closed_at.expect("the server kept a trickling connection open for 3 s");
    assert!(t < Duration::from_millis(2000), "closed after {t:?}");
}

/// REVIEW-UI3 K4: the placement step itself never replaces a file, so a name created by another
/// process after the path checks is left alone (the race is simulated by calling the step with
/// the name already taken).
#[test]
fn k4_placement_never_replaces_an_existing_file() {
    let d = tempfile::tempdir().unwrap();
    let target = d.path().join("taken.png");
    std::fs::write(&target, b"theirs").unwrap();
    let r = pulse_ui::control::write_shot(&target, b"\x89PNG ours");
    assert_eq!(r.unwrap_err(), "that file already exists");
    assert_eq!(std::fs::read(&target).unwrap(), b"theirs");
    let left: Vec<_> = std::fs::read_dir(d.path()).unwrap().collect();
    assert_eq!(left.len(), 1, "no temporary file is left behind");
    let fresh = d.path().join("new.png");
    pulse_ui::control::write_shot(&fresh, b"\x89PNG ours").unwrap();
    assert_eq!(std::fs::read(&fresh).unwrap(), b"\x89PNG ours");
}

/// REVIEW-UI3 K2 (test gap named by the open-items register): without the token nothing about
/// the request is validated. An unknown field without a token is `unauthorized`, not
/// `bad_request`; a line that is not JSON pays the authentication delay and counts toward the
/// three failures that close the connection.
#[test]
fn k2_nothing_is_validated_before_the_token() {
    let r = rig_with(|c| c.auth_delay = Duration::from_millis(200));
    let mut c = Client::open(r.port);
    let v = c.call(&json!({"op": "state", "no_such_field": 1}));
    assert_eq!(err_kind(&v), "unauthorized");
    let mut c = Client::open(r.port);
    c.raw(b"{\"op\": \"state\"\n");
    let start = std::time::Instant::now();
    assert_eq!(err_kind(&c.line().unwrap()), "bad_request");
    assert!(
        start.elapsed() >= Duration::from_millis(150),
        "the delay applies"
    );
    c.raw(b"{nope\n");
    assert_eq!(err_kind(&c.line().unwrap()), "bad_request");
    c.raw(b"{nope\n");
    assert_eq!(err_kind(&c.line().unwrap()), "bad_request");
    assert!(c.closed(), "the third failure closes the connection");
    // With the token, an unknown field is a plain bad request.
    let mut c = Client::open(r.port);
    let v = c.call(&json!({"token": r.token, "op": "state", "no_such_field": 1}));
    assert_eq!(err_kind(&v), "bad_request");
}

/// REVIEW-UI3 K10 (test gap): the window binary refuses an unknown option, an option without
/// its value and a second repository path, with exit code 2, before any window opens.
#[test]
fn k10_the_window_refuses_bad_start_arguments() {
    let exe = env!("CARGO_BIN_EXE_pulse-ui");
    for args in [
        &["--contrl", "0"][..],
        &["--state"][..],
        &["a", "b"][..],
        &["-x"][..],
    ] {
        let out = std::process::Command::new(exe).args(args).output().unwrap();
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(err.starts_with("pulse-ui: "), "{args:?}: {err}");
    }
}

/// REVIEW-CLOSE1 CL1-1: a temporary file left by a crash (old fixed name `.<name>.tmp`) no longer
/// blocks a screenshot to that name, and no temporary file is left after a call.
#[test]
fn cl1_1_a_stale_temporary_file_does_not_block_a_screenshot() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join(".shot.png.tmp"), b"left by a crash").unwrap();
    let target = d.path().join("shot.png");
    pulse_ui::control::write_shot(&target, b"\x89PNG new").unwrap();
    assert_eq!(std::fs::read(&target).unwrap(), b"\x89PNG new");
    let names: Vec<String> = std::fs::read_dir(d.path())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        names.len(),
        2,
        "only the stale file and the shot: {names:?}"
    );
}

/// REVIEW-CLOSE1 C83-3: temporary files of the same name left by a crash more than an hour ago are
/// removed by the next screenshot to that name; a young one (a call in progress) stays.
#[test]
fn c83_3_old_crash_leftovers_are_removed_young_ones_stay() {
    let d = tempfile::tempdir().unwrap();
    let old = d.path().join(".shot.png.1-0-0.tmp");
    let young = d.path().join(".shot.png.1-1-0.tmp");
    std::fs::write(&old, b"old").unwrap();
    std::fs::write(&young, b"young").unwrap();
    let two_hours_ago = std::time::SystemTime::now() - Duration::from_secs(7200);
    std::fs::File::options()
        .write(true)
        .open(&old)
        .unwrap()
        .set_modified(two_hours_ago)
        .unwrap();
    pulse_ui::control::write_shot(&d.path().join("shot.png"), b"\x89PNG x").unwrap();
    assert!(!old.exists(), "the old leftover is removed");
    assert!(young.exists(), "a young temporary file stays");
}

/// REVIEW-CLOSE3 CL3-1: the cleanup removes only names `write_shot` makes. A user's old file that
/// shares the prefix, and another target's leftover (`a.png.x.png`), stay.
#[test]
fn cl3_1_cleanup_keeps_files_it_did_not_make() {
    let d = tempfile::tempdir().unwrap();
    let two_hours_ago = std::time::SystemTime::now() - Duration::from_secs(7200);
    let names = [
        ".a.png.notes.tmp",
        ".a.png.x.png.1-2-3.tmp",
        ".a.png.1-2.tmp",
        ".a.png.7-8-9.tmp",
    ];
    for n in names {
        let p = d.path().join(n);
        std::fs::write(&p, b"x").unwrap();
        std::fs::File::options()
            .write(true)
            .open(&p)
            .unwrap()
            .set_modified(two_hours_ago)
            .unwrap();
    }
    pulse_ui::control::write_shot(&d.path().join("a.png"), b"\x89PNG x").unwrap();
    for n in &names[..3] {
        assert!(
            d.path().join(n).exists(),
            "{n} is not a leftover of a.png and stays"
        );
    }
    assert!(
        !d.path().join(names[3]).exists(),
        "the real leftover is removed"
    );
}

// ---- `open` and `show` of the new frame (45-49)

/// The rig with the new frame switched on.
fn frame_rig() -> Rig {
    let mut r = rig();
    r.h.state_mut().set_repo_frame(true);
    r.h.run();
    r
}

fn send(r: &mut Rig, body: Value) -> Value {
    let (port, token) = (r.port, r.token.clone());
    drive(&mut r.h, move || ask(port, &token, body))
}

fn applied(r: &mut Rig, body: Value) {
    let v = send(r, body.clone());
    assert_eq!(v["ok"], true, "{body}: {v}");
    assert_eq!(v["result"], json!({"applied": true}), "{body}");
}

/// The `window` part of a `state` answer.
fn window(r: &mut Rig) -> Value {
    let v = send(r, json!({"op": "state"}));
    assert_eq!(v["ok"], true, "{v}");
    v["result"]["window"].clone()
}

fn refused(r: &mut Rig, body: Value, kind: &str, message: &str) {
    let v = send(r, body.clone());
    assert_eq!(err_kind(&v), kind, "{body}: {v}");
    assert_eq!(v["message"], message, "{body}");
}

#[test]
fn t45_open_a_record_the_relations_and_the_help() {
    let mut r = frame_rig();
    let record = json!({"record": "C-0013"});
    let open_record = json!({"op": "open", "target": record});
    applied(&mut r, open_record.clone());
    applied(&mut r, open_record.clone());
    let w = window(&mut r);
    assert_eq!(w["face"], "repository");
    assert_eq!(
        w["tabs"],
        json!([{"page": "relations"}, record]),
        "one tab each"
    );
    assert_eq!(w["active"], record);

    applied(
        &mut r,
        json!({"op": "open", "target": {"relations": "C-0013"}}),
    );
    let w = window(&mut r);
    assert_eq!(w["active"], json!({"page": "relations"}));
    assert_eq!(w["relations_of"], "C-0013");

    applied(&mut r, json!({"op": "open", "target": {"page": "help"}}));
    assert_eq!(window(&mut r)["help"], true);
    applied(&mut r, open_record);
    let w = window(&mut r);
    assert_eq!(w["help"], false, "opening a record closes the help");
    assert_eq!(w["active"], record);

    applied(&mut r, json!({"op": "open", "target": {"page": "help"}}));
    applied(
        &mut r,
        json!({"op": "open", "target": {"relations": "C-0013"}}),
    );
    assert_eq!(
        window(&mut r)["help"],
        false,
        "so does opening the relations"
    );
}

#[test]
fn t46_show_a_panel() {
    let mut r = frame_rig();
    for panel in ["history", "queue"] {
        applied(&mut r, json!({"op": "show", "panel": panel}));
        let w = window(&mut r);
        assert_eq!(w["places"]["bottom"], json!({"panel": panel, "open": true}));
    }
    r.h.key_press_modifiers(eframe::egui::Modifiers::COMMAND, eframe::egui::Key::B);
    r.h.run();
    assert_eq!(window(&mut r)["places"]["left"]["open"], false);
    // Shown, and shown again: `show` never hides.
    for _ in 0..2 {
        applied(&mut r, json!({"op": "show", "panel": "records"}));
        let w = window(&mut r);
        assert_eq!(
            w["places"]["left"],
            json!({"panel": "records", "open": true})
        );
    }
    applied(&mut r, json!({"op": "show", "panel": "details"}));
    let w = window(&mut r);
    assert_eq!(
        w["places"]["right"],
        json!({"panel": "details", "open": true})
    );
}

#[test]
fn t47_with_the_switch_off_there_is_no_window_part_and_nothing_opens() {
    let mut r = rig();
    let before = r.h.state().repo_tabs().to_vec();
    for body in [
        json!({"op": "open", "target": {"record": "C-0013"}}),
        json!({"op": "show", "panel": "history"}),
    ] {
        refused(&mut r, body, "not_available", "this needs the new frame");
    }
    assert_eq!(r.h.state().repo_tabs(), before.as_slice());
    let v = send(&mut r, json!({"op": "state"}));
    assert_eq!(v["ok"], true, "{v}");
    assert!(v["result"].get("window").is_none(), "{v}");
}

#[test]
fn t48_open_and_show_refusals() {
    let mut r = frame_rig();
    let before = window(&mut r);
    let open = |target: Value| json!({"op": "open", "target": target});
    for target in [
        json!({}),
        json!({"record": "C-0013", "relations": "C-0013"}),
        json!({"file": "x"}),
        json!({"page": "about"}),
        json!("C-0013"),
        json!(null),
    ] {
        refused(&mut r, open(target), "bad_request", "unknown target");
    }
    for id in [json!(""), json!("a b"), json!("x".repeat(65)), json!(13)] {
        for key in ["record", "relations"] {
            let target = json!({ key: id.clone() });
            refused(&mut r, open(target), "bad_request", "not a record id");
        }
    }
    for panel in [json!("lab"), json!("Queue"), json!(1), json!(null)] {
        let body = json!({"op": "show", "panel": panel});
        refused(&mut r, body, "bad_request", "unknown panel");
    }
    let record = json!({"record": "C-0013"});
    for body in [
        json!({"op": "open"}),
        json!({"op": "show"}),
        json!({"op": "open", "panel": "queue"}),
        json!({"op": "show", "target": record}),
        json!({"op": "open", "target": record, "panel": "queue"}),
        json!({"op": "open", "target": record, "path": "a.png"}),
        json!({"op": "show", "panel": "queue", "command": {"command": "reset_layout"}}),
    ] {
        refused(&mut r, body, "bad_request", "the fields do not fit the op");
    }
    for body in [
        json!({"op": "open", "target": record, "extra": 1}),
        json!({"op": "show", "panel": "queue", "extra": 1}),
        json!({"op": "state", "target": record}),
        json!({"op": "state", "panel": null}),
        json!({"target": record}),
        json!({"panel": "queue"}),
    ] {
        refused(&mut r, body, "bad_request", "malformed request");
    }
    assert_eq!(window(&mut r), before, "nothing moved");
}

#[test]
fn t49_open_of_an_id_that_names_no_record_is_accepted() {
    let mut r = frame_rig();
    applied(
        &mut r,
        json!({"op": "open", "target": {"record": "C-9999"}}),
    );
    let w = window(&mut r);
    assert_eq!(
        w["tabs"],
        json!([{"page": "relations"}, {"record": "C-9999"}])
    );
    assert_eq!(w["active"], json!({"record": "C-9999"}));
}
