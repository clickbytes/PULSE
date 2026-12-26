//! The control channel (C3, spec in `docs/CONTROL-CHANNEL.md`): a loopback line protocol so an
//! agent can read the window's state, send it `pulse::command::Command`s and take a screenshot.
//! Off by default. Connection threads parse and check requests and hand them to the UI thread
//! through a channel; they never touch the model or git. Nothing here logs a token, a request
//! body or record text.
use eframe::egui;
use pulse::command::Command;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const MAX_LINE: usize = 64 * 1024;
const MAX_PNG: usize = 8 * 1024 * 1024;
const MAX_LOG: usize = 1024 * 1024;

/// Why a request was not served (section 8 of the spec).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    BadRequest,
    Unauthorized,
    TooLarge,
    Refused,
    Busy,
    NotAvailable,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::BadRequest => "bad_request",
            Kind::Unauthorized => "unauthorized",
            Kind::TooLarge => "too_large",
            Kind::Refused => "refused",
            Kind::Busy => "busy",
            Kind::NotAvailable => "not_available",
        }
    }
}

pub type Outcome = Result<Value, (Kind, String)>;

// The refusals of `open` and `show`, each written once.
const UNKNOWN_TARGET: &str = "unknown target";
const NOT_A_RECORD_ID: &str = "not a record id";
const UNKNOWN_PANEL: &str = "unknown panel";

/// What `open` can name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    Record(String),
    Relations(String),
    Help,
}

/// What `show` can name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelName {
    Records,
    Queue,
    History,
    Details,
}

fn record_id(v: &Value) -> Result<String, &'static str> {
    v.as_str()
        .filter(|s| !s.is_empty() && s.len() <= 64 && s.bytes().all(|b| b.is_ascii_graphic()))
        .map(String::from)
        .ok_or(NOT_A_RECORD_ID)
}

fn parse_target(v: &Value) -> Result<Target, &'static str> {
    let mut fields = v.as_object().ok_or(UNKNOWN_TARGET)?.iter();
    let (Some((key, value)), None) = (fields.next(), fields.next()) else {
        return Err(UNKNOWN_TARGET);
    };
    match key.as_str() {
        "record" => record_id(value).map(Target::Record),
        "relations" => record_id(value).map(Target::Relations),
        "page" if value.as_str() == Some("help") => Ok(Target::Help),
        _ => Err(UNKNOWN_TARGET),
    }
}

fn parse_panel(v: &Value) -> Result<PanelName, &'static str> {
    match v.as_str() {
        Some("records") => Ok(PanelName::Records),
        Some("queue") => Ok(PanelName::Queue),
        Some("history") => Ok(PanelName::History),
        Some("details") => Ok(PanelName::Details),
        _ => Err(UNKNOWN_PANEL),
    }
}

/// A field that is there stays there, also as `null`.
fn present<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Value>, D::Error> {
    Value::deserialize(d).map(Some)
}

/// What the UI thread is asked to do.
pub enum UiOp {
    State,
    Command(Command),
    /// A page of the new frame.
    Open(Target),
    /// A panel of the new frame.
    Show(PanelName),
    /// Capture the window; the answer is `Reply::Shot`.
    Screenshot,
}

pub enum Reply {
    Done(Outcome),
    Shot(Arc<egui::ColorImage>),
}

pub struct UiRequest {
    pub op: UiOp,
    pub reply: Sender<Reply>,
    /// When the connection thread queued it, and (set by `Control::try_next`) how many
    /// milliseconds later the window took it, plus one; 0 = not taken yet. Only for timing
    /// diagnostics (`FrameWatch`).
    queued: Instant,
    taken: Arc<AtomicU64>,
}

impl UiRequest {
    fn new(op: UiOp, reply: Sender<Reply>, taken: Arc<AtomicU64>) -> UiRequest {
        UiRequest {
            op,
            reply,
            queued: Instant::now(),
            taken,
        }
    }
}

/// A short fixed name for the op, for the timing log: the operation, and for a command only its
/// variant name (never its argument, which can name research records).
fn op_label(op: &UiOp) -> String {
    match op {
        UiOp::State => "state".into(),
        UiOp::Screenshot => "screenshot".into(),
        UiOp::Open(_) => "open".into(),
        UiOp::Show(_) => "show".into(),
        UiOp::Command(c) => {
            let name = serde_json::to_value(c)
                .ok()
                .and_then(|v| v.get("command").and_then(Value::as_str).map(String::from))
                .unwrap_or_else(|| "?".into());
            format!("command {name}")
        }
    }
}

#[derive(Debug, Clone)]
pub struct ControlConfig {
    /// 0 = let the system pick.
    pub port: u16,
    pub token_file: Option<PathBuf>,
    pub write_root: Option<PathBuf>,
    /// The repository the window shows; the token file may not be inside it.
    pub read_root: Option<PathBuf>,
    pub idle_timeout: Duration,
    pub auth_delay: Duration,
    pub max_connections: usize,
    pub max_requests: usize,
    pub request_wait: Duration,
    /// A frame, or a wait for the window, at least this long is logged (`FrameWatch`). Zero turns
    /// the timing lines off. `new` takes it from `PULSE_SLOW_FRAME_MS` (default 500 ms); a test
    /// that matches these lines sets it itself.
    pub slow_frame: Duration,
}

impl ControlConfig {
    pub fn new(port: u16) -> ControlConfig {
        ControlConfig {
            port,
            token_file: None,
            write_root: None,
            read_root: None,
            idle_timeout: Duration::from_secs(30),
            auth_delay: Duration::from_secs(1),
            max_connections: 8,
            max_requests: 200,
            request_wait: Duration::from_secs(5),
            slow_frame: slow_frame_from_env(),
        }
    }

    /// `--control` takes a port number and nothing else: no host, no address, no name.
    pub fn parse_port(text: &str) -> Result<u16, String> {
        if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
            return Err(
                "--control takes a port number only; the channel always binds 127.0.0.1".into(),
            );
        }
        text.parse::<u16>()
            .map_err(|_| "--control: the port must be 0 to 65535".to_string())
    }
}

#[derive(Debug)]
pub enum StartError {
    /// Refuse to start at all (exit code 2 for the binary).
    Refused(String),
    /// The port is held by something else; the window opens without a channel.
    PortInUse(u16),
    /// Another live window owns the token file.
    OtherWindowLive,
}

impl std::fmt::Display for StartError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StartError::Refused(m) => write!(f, "{m}"),
            StartError::PortInUse(p) => write!(
                f,
                "control port {p} is in use; this window has no control channel"
            ),
            StartError::OtherWindowLive => write!(
                f,
                "another window owns the control token file; this window has no control channel"
            ),
        }
    }
}

/// Constant-time comparison of two tokens: the lengths are public, the bytes are folded.
pub fn token_eq(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut acc = 0u8;
    for (x, y) in a.iter().zip(b) {
        acc |= x ^ y;
    }
    std::hint::black_box(acc) == 0
}

fn new_token() -> Result<String, String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|e| format!("no random source for the token: {e}"))?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

// ---------------------------------------------------------------- log

struct Log {
    file: Mutex<Option<std::fs::File>>,
    written: AtomicUsize,
}

impl Log {
    fn open(dir: &Path) -> Log {
        // REVIEW-UI3 K9: keep the log from growing across starts: cut it to its last 1 MiB.
        const KEEP: u64 = 1 << 20;
        let path = dir.join("control.log");
        if std::fs::metadata(&path).is_ok_and(|m| m.len() > KEEP) {
            if let Ok(bytes) = std::fs::read(&path) {
                let tail = &bytes[bytes.len() - KEEP as usize..];
                // start at a line boundary so no line is cut in half
                let from = tail.iter().position(|b| *b == b'\n').map_or(0, |i| i + 1);
                let _ = std::fs::write(&path, &tail[from..]);
            }
        }
        let file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(dir.join("control.log"))
            .ok();
        Log {
            file: Mutex::new(file),
            written: AtomicUsize::new(0),
        }
    }

    /// Time and a short fixed vocabulary only: never a token, body, argument or record text.
    fn line(&self, text: &str) {
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let line = format!("{secs} {text}\n");
        // A closed stderr must never take the window down: `eprint!` would panic.
        let _ = write!(std::io::stderr(), "control: {line}");
        if self.written.fetch_add(line.len(), Ordering::Relaxed) > MAX_LOG {
            return;
        }
        if let Some(f) = self.file.lock().unwrap().as_mut() {
            let _ = f.write_all(line.as_bytes());
        }
    }
}

// ---------------------------------------------------------------- token file

/// `%LOCALAPPDATA%\pulse\control\token`; Unix `$XDG_RUNTIME_DIR` or `~/.local/state`.
pub fn default_token_path() -> Option<PathBuf> {
    if cfg!(windows) {
        let base = std::env::var_os("LOCALAPPDATA")?;
        Some(PathBuf::from(base).join("pulse/control/token"))
    } else if let Some(x) = std::env::var_os("XDG_RUNTIME_DIR") {
        Some(PathBuf::from(x).join("pulse/control/token"))
    } else {
        let h = std::env::var_os("HOME")?;
        Some(PathBuf::from(h).join(".local/state/pulse/control/token"))
    }
}

/// A path made absolute without requiring it to exist: the deepest existing ancestor is
/// canonicalised and the rest appended.
fn absolutize(p: &Path) -> PathBuf {
    let p = if p.is_absolute() {
        p.to_path_buf()
    } else {
        std::env::current_dir().unwrap_or_default().join(p)
    };
    // The last component is never resolved: a symbolic link at the token path must be replaced by
    // the rename, not followed to its target (found on Linux CI, test t15).
    let mut rest = Vec::new();
    let mut cur = p.as_path();
    if let (Some(parent), Some(name)) = (cur.parent(), cur.file_name()) {
        rest.push(name.to_os_string());
        cur = parent;
    }
    loop {
        if let Ok(c) = cur.canonicalize() {
            let mut out = c;
            for part in rest.iter().rev() {
                out.push(part);
            }
            return out;
        }
        match (cur.parent(), cur.file_name()) {
            (Some(parent), Some(name)) => {
                rest.push(name.to_os_string());
                cur = parent;
            }
            _ => return p,
        }
    }
}

fn check_token_path(path: &Path, roots: &[&Path]) -> Result<(), String> {
    for anc in path.ancestors().skip(1) {
        if anc.join(".git").exists() {
            return Err("the token file may not be inside a git working tree".into());
        }
    }
    for r in roots {
        if path.starts_with(absolutize(r)) {
            return Err("the token file may not be inside the repository or the write root".into());
        }
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if let Some(dir) = path.parent() {
            if let Ok(m) = std::fs::metadata(dir) {
                let mode = m.mode();
                if mode & 0o022 != 0 && mode & 0o1000 == 0 {
                    return Err("the token directory is writable by others".into());
                }
            }
        }
    }
    Ok(())
}

fn write_token_file(path: &Path, token: &str) -> Result<(), String> {
    let dir = path.parent().ok_or("the token path has no directory")?;
    if !dir.exists() {
        let mut b = std::fs::DirBuilder::new();
        b.recursive(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            b.mode(0o700);
        }
        b.create(dir)
            .map_err(|e| format!("cannot create the token directory: {e}"))?;
    }
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    let _ = std::fs::remove_file(&tmp);
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut f = opts
        .open(&tmp)
        .map_err(|e| format!("cannot create the token file: {e}"))?;
    f.write_all(format!("{token}\n").as_bytes())
        .and_then(|_| f.sync_all())
        .map_err(|e| format!("cannot write the token file: {e}"))?;
    drop(f);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&tmp).map(|m| m.permissions().mode() & 0o777);
        if mode.ok() != Some(0o600) {
            let _ = std::fs::remove_file(&tmp);
            return Err("the token file does not have mode 0600".into());
        }
    }
    // The rename replaces a link at the target instead of following it.
    std::fs::rename(&tmp, path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("cannot place the token file: {e}")
    })
}

fn port_file(token_path: &Path) -> PathBuf {
    token_path.with_file_name("control.port")
}

// ---------------------------------------------------------------- screenshot paths

const RESERVED: [&str; 4] = ["CON", "PRN", "AUX", "NUL"];

fn is_reserved(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or("").to_ascii_uppercase();
    if RESERVED.contains(&stem.as_str()) {
        return true;
    }
    for p in ["COM", "LPT"] {
        if let Some(n) = stem.strip_prefix(p) {
            if n.len() == 1 && matches!(n.as_bytes()[0], b'1'..=b'9') {
                return true;
            }
        }
    }
    false
}

fn allowed_component(n: &str) -> bool {
    let b = n.as_bytes();
    !b.is_empty()
        && b.len() <= 64
        && b[0].is_ascii_alphanumeric()
        && !n.ends_with('.')
        && b.iter()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'-' | b'_'))
}

fn is_link(p: &Path) -> bool {
    let Ok(m) = std::fs::symlink_metadata(p) else {
        return false;
    };
    if m.file_type().is_symlink() {
        return true;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if m.file_attributes() & 0x400 != 0 {
            return true; // reparse point: junctions included
        }
    }
    false
}

/// Checks a screenshot path against every rule of section 9 and returns the absolute target.
pub fn check_shot_path(root: &Path, rel: &str) -> Result<PathBuf, String> {
    let refuse = |m: &str| Err(m.to_string());
    if rel.is_empty() || rel.contains(':') || rel.contains('\0') {
        return refuse("the path is not allowed");
    }
    if !rel.to_ascii_lowercase().ends_with(".png") {
        return refuse("the path must end in .png");
    }
    let rp = Path::new(rel);
    let mut parts = Vec::new();
    for c in rp.components() {
        match c {
            Component::Normal(n) => {
                let n = n.to_str().ok_or("the path is not valid text")?;
                // Allowlist (REVIEW-UI3 K1): ASCII letters and digits first, then letters, digits,
                // dot, dash or underscore, at most 64 characters, not ending in a dot. Spaces,
                // superscript digits, `$` and trailing dots are refused by construction.
                if !allowed_component(n) {
                    return refuse(
                        "the path may hold only letters, digits, dot, dash and underscore",
                    );
                }
                if is_reserved(n) {
                    return refuse("the path names a reserved device");
                }
                parts.push(n.to_string());
            }
            _ => return refuse("the path must be relative with plain components"),
        }
    }
    if parts.is_empty() {
        return refuse("the path is empty");
    }
    let mut cur = root.to_path_buf();
    for (i, n) in parts.iter().enumerate() {
        cur.push(n);
        if std::fs::symlink_metadata(&cur).is_ok() {
            if is_link(&cur) {
                return refuse("the path goes through a link");
            }
            if i + 1 == parts.len() {
                return refuse("that file already exists");
            }
        }
    }
    Ok(cur)
}

fn encode_png(img: &egui::ColorImage) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, img.width() as u32, img.height() as u32);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut w = enc.write_header().map_err(|e| e.to_string())?;
        w.write_image_data(img.as_raw())
            .map_err(|e| e.to_string())?;
    }
    Ok(out)
}

#[doc(hidden)]
pub fn write_shot(target: &Path, png: &[u8]) -> Result<(), String> {
    if png.len() > MAX_PNG {
        return Err("the screenshot is larger than 8 MiB".into());
    }
    let dir = target.parent().ok_or("no directory")?;
    std::fs::create_dir_all(dir).map_err(|_| "cannot create the folder".to_string())?;
    let name = target
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("shot.png");
    // Temporary files of this name older than an hour were left by a crash: remove them
    // (REVIEW-CLOSE1 C83-3). Younger ones may belong to a call in progress and stay.
    if let Ok(entries) = std::fs::read_dir(dir) {
        let prefix = format!(".{name}.");
        for e in entries.flatten() {
            let file = e.file_name();
            let f = file.to_string_lossy();
            let old = e
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.elapsed().ok())
                .is_some_and(|age| age > Duration::from_secs(3600));
            // Only names this function makes: `.{name}.{pid}-{seq}-{nanos}.tmp` (REVIEW-CLOSE3 CL3-1).
            let ours = f
                .strip_prefix(&prefix)
                .and_then(|r| r.strip_suffix(".tmp"))
                .is_some_and(|mid| {
                    let parts: Vec<&str> = mid.split('-').collect();
                    parts.len() == 3
                        && parts
                            .iter()
                            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
                });
            if ours && old {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
    // A fresh temporary name per call (REVIEW-CLOSE1 CL1-1): a temporary file left by a crash
    // must not block later screenshots, and it is removed on every path below.
    static SEQ: AtomicUsize = AtomicUsize::new(0);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.subsec_nanos());
    let tmp = dir.join(format!(
        ".{name}.{}-{}-{nanos}.tmp",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::SeqCst)
    ));
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp)
        .map_err(|_| "cannot create the file".to_string())?;
    let written = f.write_all(png).and_then(|_| f.sync_all());
    drop(f);
    if written.is_err() {
        let _ = std::fs::remove_file(&tmp);
        return Err("cannot write the file".into());
    }
    // Place the file with a hard link, which fails if the name exists (REVIEW-UI3 K4): unlike
    // `rename`, it cannot replace a file another process created after the checks. A file system
    // without hard links fails closed.
    let placed = std::fs::hard_link(&tmp, target);
    let _ = std::fs::remove_file(&tmp);
    match placed {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            Err("that file already exists".into())
        }
        Err(_) => Err("cannot place the file".into()),
    }
}

// ---------------------------------------------------------------- frame timing

/// Frame and request timing for the window's stderr and `control.log` (CI-LINUX-FLAKES). It is
/// always on and costs two clock reads and two short locks per frame (`begin` and `end`). It times
/// the app's `ui` call only: tessellation, painting and presenting happen after it and are not
/// timed, so a slow paint shows only as a request that waited, or a `busy` line that says the
/// window never took the request. It writes these lines:
///
/// - `slow frame N ms; ...`: one frame of `ui` took at least the threshold, with the control
///   commands the window took in it or just before it;
/// - `request OP waited N ms before the window took it; ...`: the window did not run a frame for
///   that long after the request was queued;
/// - `request OP busy after N ms; ...`: the answer did not come within `request_wait`, and
///   whether the window had taken the request at all.
///
/// The threshold is 500 ms; `PULSE_SLOW_FRAME_MS` changes it, and 0 turns all these lines off,
/// `note` included. Lines
/// hold the operation and a command's variant name only: never an argument, token or record text.
pub struct FrameWatch {
    slow: Duration,
    log: Mutex<Option<Arc<Log>>>,
    state: Mutex<WatchState>,
}

struct WatchState {
    in_frame: Option<Instant>,
    last_end: Option<Instant>,
    last_took: Duration,
    recent: VecDeque<(Instant, String)>,
}

const DEFAULT_SLOW_MS: u64 = 500;

impl Default for FrameWatch {
    fn default() -> Self {
        Self::new()
    }
}

/// `PULSE_SLOW_FRAME_MS`, or 500 ms when it is unset or not a number.
fn slow_frame_from_env() -> Duration {
    let ms = match std::env::var("PULSE_SLOW_FRAME_MS") {
        Ok(v) => v.trim().parse::<u64>().unwrap_or(DEFAULT_SLOW_MS),
        Err(_) => DEFAULT_SLOW_MS,
    };
    Duration::from_millis(ms)
}

impl FrameWatch {
    pub fn new() -> FrameWatch {
        FrameWatch::with_threshold(slow_frame_from_env())
    }

    /// A threshold of zero turns the lines off.
    pub fn with_threshold(slow: Duration) -> FrameWatch {
        FrameWatch {
            slow,
            log: Mutex::new(None),
            state: Mutex::new(WatchState {
                in_frame: None,
                last_end: None,
                last_took: Duration::ZERO,
                recent: VecDeque::new(),
            }),
        }
    }

    fn use_log(&self, log: Arc<Log>) {
        *self.log.lock().unwrap() = Some(log);
    }

    /// One line about the window itself, such as a close request from the window system. The
    /// text is fixed by the caller and never holds record text.
    pub fn note(&self, text: &str) {
        if !self.slow.is_zero() {
            self.say(text);
        }
    }

    fn say(&self, text: &str) {
        match self.log.lock().unwrap().as_ref() {
            Some(l) => l.line(text),
            None => {
                let _ = writeln!(std::io::stderr(), "pulse-ui: {text}");
            }
        }
    }

    /// Call at the start of a frame; pass the result to `end`.
    pub fn begin(&self) -> Instant {
        let now = Instant::now();
        self.state.lock().unwrap().in_frame = Some(now);
        now
    }

    /// Call at the end of a frame. Returns the frame's duration; logs it when it is slow.
    pub fn end(&self, started: Instant) -> Duration {
        let now = Instant::now();
        let took = now.duration_since(started);
        let mut report = None;
        {
            let mut st = self.state.lock().unwrap();
            st.in_frame = None;
            st.last_end = Some(now);
            st.last_took = took;
            if !self.slow.is_zero() && took >= self.slow {
                report = Some(Self::commands_near(&st.recent, started, now));
            }
        }
        if let Some(near) = report {
            self.say(&format!("slow frame {} ms; {near}", took.as_millis()));
        }
        took
    }

    /// The commands taken in the frame `[started, end]` or in the 10 s before it.
    fn commands_near(
        recent: &VecDeque<(Instant, String)>,
        started: Instant,
        end: Instant,
    ) -> String {
        let mut parts = Vec::new();
        for (t, name) in recent {
            if *t > end {
                continue;
            }
            if *t >= started {
                parts.push(format!(
                    "{name} in this frame, {} ms in",
                    t.duration_since(started).as_millis()
                ));
            } else if started.duration_since(*t) <= Duration::from_secs(10) {
                parts.push(format!(
                    "{name} {} ms before it",
                    started.duration_since(*t).as_millis()
                ));
            }
        }
        if parts.is_empty() {
            "no control command in or just before it".into()
        } else {
            format!("control: {}", parts.join(", "))
        }
    }

    /// The window took a queued request (called by `Control::try_next`, on the UI thread).
    fn took(&self, req: &UiRequest) {
        let waited = req.queued.elapsed();
        req.taken
            .store(waited.as_millis() as u64 + 1, Ordering::SeqCst);
        let label = op_label(&req.op);
        let now = Instant::now();
        let mut late = None;
        {
            let mut st = self.state.lock().unwrap();
            st.recent.push_back((now, label.clone()));
            while st.recent.len() > 16 {
                st.recent.pop_front();
            }
            if !self.slow.is_zero() && waited >= self.slow {
                late = Some(Self::ui_thread_now(&st, now));
            }
        }
        if let Some(there) = late {
            self.say(&format!(
                "request {label} waited {} ms before the window took it; {there}",
                waited.as_millis()
            ));
        }
    }

    /// A request got no answer within `wait`: it was never taken, or taken and not yet answered.
    fn stalled(&self, label: &str, wait: Duration, taken: &AtomicU64) {
        if self.slow.is_zero() {
            return;
        }
        let there = Self::ui_thread_now(&self.state.lock().unwrap(), Instant::now());
        let t = taken.load(Ordering::SeqCst);
        let fate = if t == 0 {
            "the window never took it".to_string()
        } else if label == "screenshot" {
            format!(
                "the window took it after {} ms and the screenshot was not delivered",
                t - 1
            )
        } else {
            format!(
                "the window took it after {} ms and had not answered (views still loading)",
                t - 1
            )
        };
        self.say(&format!(
            "request {label} busy after {} ms; {fate}; {there}",
            wait.as_millis()
        ));
    }

    fn ui_thread_now(st: &WatchState, now: Instant) -> String {
        let last = format!("last frame took {} ms", st.last_took.as_millis());
        match (st.in_frame, st.last_end) {
            (Some(b), _) => format!(
                "the UI thread has been inside one frame for {} ms; {last}",
                now.duration_since(b).as_millis()
            ),
            (None, Some(e)) => format!(
                "the last frame ended {} ms ago; {last}",
                now.duration_since(e).as_millis()
            ),
            (None, None) => "the window has not finished a frame yet".into(),
        }
    }
}

// ---------------------------------------------------------------- the server

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    // Checked from the raw JSON before the envelope is read; declared so `deny_unknown_fields`
    // accepts it.
    #[allow(dead_code)]
    token: Option<String>,
    op: Option<String>,
    command: Option<Command>,
    path: Option<String>,
    #[serde(default, deserialize_with = "present")]
    target: Option<Value>,
    #[serde(default, deserialize_with = "present")]
    panel: Option<Value>,
}

struct Shared {
    token: String,
    cfg: ControlConfig,
    write_root: Option<PathBuf>,
    tx: Mutex<Sender<UiRequest>>,
    ctx: Mutex<Option<egui::Context>>,
    stop: AtomicBool,
    conns: AtomicUsize,
    log: Arc<Log>,
    watch: Arc<FrameWatch>,
}

pub struct Control {
    pub port: u16,
    /// Only for tests; never logged.
    pub token: String,
    token_path: PathBuf,
    rx: Receiver<UiRequest>,
    shared: Arc<Shared>,
    /// The accept thread; `shutdown` waits for it, so the listener is closed when it returns.
    acceptor: Mutex<Option<std::thread::JoinHandle<()>>>,
}

impl Control {
    pub fn start(cfg: ControlConfig) -> Result<Control, StartError> {
        let refuse = |m: String| StartError::Refused(m);
        let token_path = cfg
            .token_file
            .clone()
            .or_else(default_token_path)
            .ok_or_else(|| refuse("no token file: set --control-token-file".into()))?;
        let token_path = absolutize(&token_path);
        // REVIEW-UI3 K5: outside the per-user default folder the token is protected only as well
        // as the chosen folder is; say so once at start.
        if let Some(default) = default_token_path().map(|d| absolutize(&d)) {
            let (chosen_dir, default_dir) = (token_path.parent(), default.parent());
            if chosen_dir != default_dir {
                let _ = writeln!(
                    std::io::stderr(),
                    "pulse-ui: warning: the control token file is outside the per-user folder; \
                     anyone who can read that folder can control this window"
                );
            }
        }
        let mut roots: Vec<&Path> = Vec::new();
        if let Some(r) = &cfg.read_root {
            roots.push(r);
        }
        if let Some(r) = &cfg.write_root {
            roots.push(r);
        }
        check_token_path(&token_path, &roots).map_err(refuse)?;
        let write_root = match &cfg.write_root {
            Some(r) => {
                std::fs::create_dir_all(r)
                    .map_err(|_| refuse("cannot create the write root".into()))?;
                Some(
                    r.canonicalize()
                        .map_err(|_| refuse("bad write root".into()))?,
                )
            }
            None => None,
        };
        let listener = match TcpListener::bind((Ipv4Addr::LOCALHOST, cfg.port)) {
            Ok(l) => l,
            Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => {
                return Err(StartError::PortInUse(cfg.port))
            }
            Err(e) => return Err(refuse(format!("cannot listen on 127.0.0.1: {e}"))),
        };
        let port = listener
            .local_addr()
            .map_err(|e| refuse(e.to_string()))?
            .port();
        // A live window already owns this token file: do not replace it. A file naming a port
        // where nothing listens is stale (a crash) and is replaced.
        if let Ok(text) = std::fs::read_to_string(port_file(&token_path)) {
            if let Ok(old) = text.trim().parse::<u16>() {
                if old != port
                    && TcpStream::connect_timeout(
                        &SocketAddr::from((Ipv4Addr::LOCALHOST, old)),
                        Duration::from_millis(300),
                    )
                    .is_ok()
                {
                    return Err(StartError::OtherWindowLive);
                }
            }
        }
        let token = new_token().map_err(refuse)?;
        write_token_file(&token_path, &token).map_err(refuse)?;
        let dir = token_path.parent().unwrap_or(Path::new("."));
        // REVIEW-UI3 K7: without the port file a second window cannot tell this one is live, so
        // a failure to write it stops the channel (and takes the token file back).
        if let Err(e) = std::fs::write(port_file(&token_path), format!("{port}\n")) {
            let _ = std::fs::remove_file(&token_path);
            return Err(refuse(format!("cannot write the port file: {e}")));
        }
        let log = Arc::new(Log::open(dir));
        log.line(&format!("listening on 127.0.0.1 port {port}"));
        let watch = Arc::new(FrameWatch::with_threshold(cfg.slow_frame));
        watch.use_log(log.clone());
        let (tx, rx) = channel();
        let shared = Arc::new(Shared {
            token: token.clone(),
            cfg,
            write_root,
            tx: Mutex::new(tx),
            ctx: Mutex::new(None),
            stop: AtomicBool::new(false),
            conns: AtomicUsize::new(0),
            log,
            watch,
        });
        let sh = shared.clone();
        let acceptor = std::thread::spawn(move || accept_loop(listener, sh));
        Ok(Control {
            port,
            token,
            token_path,
            rx,
            shared,
            acceptor: Mutex::new(Some(acceptor)),
        })
    }

    pub fn bind_ctx(&self, ctx: &egui::Context) {
        let mut slot = self.shared.ctx.lock().unwrap();
        if slot.is_none() {
            *slot = Some(ctx.clone());
        }
    }

    pub fn try_next(&self) -> Option<UiRequest> {
        let req = self.rx.try_recv().ok()?;
        self.shared.watch.took(&req);
        Some(req)
    }

    /// The frame timer: the window calls `begin` and `end` around each frame (see `FrameWatch`).
    pub fn watch(&self) -> Arc<FrameWatch> {
        self.shared.watch.clone()
    }

    pub fn token_path(&self) -> &Path {
        &self.token_path
    }

    /// Stops listening and removes the token file if it is still this window's.
    pub fn shutdown(&self) {
        if self.shared.stop.swap(true, Ordering::SeqCst) {
            return;
        }
        // Wake the accept loop so it drops the listener, and wait for it: until it returns, the
        // listener would still accept (found as a rare failure of test 44 under load). One deadline
        // bounds the whole call to 2 s (REVIEW-CLOSE1 C83-1, REVIEW-CLOSE3 CL3-7): the wake is
        // repeated until the thread has finished, because a wake can fail (a full backlog under
        // load) while the thread is still in `accept`. A thread that is still there at the
        // deadline is left behind: it keeps the port until its next accept returns, and that
        // returns at once and exits on the stop check, or the process exits first.
        let until = Instant::now() + Duration::from_secs(2);
        if let Some(h) = self.acceptor.lock().unwrap().take() {
            let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, self.port));
            while !h.is_finished() && Instant::now() < until {
                let left = until.saturating_duration_since(Instant::now());
                let _ = TcpStream::connect_timeout(&addr, left.min(Duration::from_millis(500)));
                let round = (Instant::now() + Duration::from_millis(50)).min(until);
                while !h.is_finished() && Instant::now() < round {
                    std::thread::sleep(Duration::from_millis(5));
                }
            }
            if h.is_finished() {
                let _ = h.join();
            } else {
                self.shared.log.line(
                    "accept thread did not stop within 2 s; left behind, the port stays bound until its next connection",
                );
            }
        }
        if let Ok(text) = std::fs::read_to_string(&self.token_path) {
            if token_eq(text.trim(), &self.token) {
                let _ = std::fs::remove_file(&self.token_path);
                let _ = std::fs::remove_file(port_file(&self.token_path));
            }
        }
        self.shared.log.line("stopped");
    }
}

impl Drop for Control {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn accept_loop(listener: TcpListener, sh: Arc<Shared>) {
    for stream in listener.incoming() {
        if sh.stop.load(Ordering::SeqCst) {
            return;
        }
        let Ok(stream) = stream else { continue };
        let peer = stream.peer_addr().ok();
        // Second check on top of the bind: only 127.0.0.1 is served.
        if !matches!(peer, Some(SocketAddr::V4(a)) if *a.ip() == Ipv4Addr::LOCALHOST) {
            continue;
        }
        let peer_port = peer.map(|p| p.port()).unwrap_or(0);
        if sh.conns.fetch_add(1, Ordering::SeqCst) >= sh.cfg.max_connections {
            sh.conns.fetch_sub(1, Ordering::SeqCst);
            sh.log.line("connection refused busy");
            // Answer and close politely on a short-lived thread (REVIEW-UI3 K12): dropping the
            // socket with the client's request unread lets Windows reset the connection before
            // the client reads `busy`. The accept loop does not wait for it.
            // At most MAX_BUSY such threads at once, each done within about 1.2 s (write 1 s,
            // drain 200 ms in all); past the cap the socket is dropped (REVIEW-CLOSE1 CL1-3).
            static BUSY: AtomicUsize = AtomicUsize::new(0);
            const MAX_BUSY: usize = 16;
            if BUSY.fetch_add(1, Ordering::SeqCst) >= MAX_BUSY {
                BUSY.fetch_sub(1, Ordering::SeqCst);
                // Past the cap the socket is dropped without an answer (C83-2); say so in the log.
                sh.log
                    .line("connection dropped, too many busy answers in flight");
                continue;
            }
            std::thread::spawn(move || {
                let _ = stream.set_write_timeout(Some(Duration::from_secs(1)));
                let mut out = &stream;
                let _ = writeln!(out, "{}", failure(Kind::Busy, "too many connections"));
                let _ = stream.shutdown(Shutdown::Write);
                let mut r = DeadlineRead {
                    inner: stream,
                    deadline: Instant::now() + Duration::from_millis(200),
                };
                let mut sink = [0u8; 4096];
                let mut drained = 0usize;
                while drained < MAX_LINE {
                    match r.read(&mut sink) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => drained += n,
                    }
                }
                BUSY.fetch_sub(1, Ordering::SeqCst);
            });
            continue;
        }
        let sh2 = sh.clone();
        std::thread::spawn(move || {
            sh2.log.line(&format!("connection open peer {peer_port}"));
            let (reqs, fails) = serve(stream, &sh2);
            sh2.conns.fetch_sub(1, Ordering::SeqCst);
            sh2.log.line(&format!(
                "connection closed peer {peer_port} requests {reqs} failures {fails}"
            ));
        });
    }
}

fn failure(kind: Kind, msg: &str) -> Value {
    json!({"ok": false, "error": kind.as_str(), "message": msg})
}

enum Line {
    Ok(Vec<u8>),
    TooLarge,
    /// End of stream, with a partial line that had no terminator.
    Unterminated,
    Closed,
}

fn read_line<R: BufRead>(r: &mut R) -> Line {
    let mut buf = Vec::new();
    // Bounded: never buffers more than the limit plus one byte.
    match r
        .by_ref()
        .take(MAX_LINE as u64 + 1)
        .read_until(b'\n', &mut buf)
    {
        Ok(0) => Line::Closed,
        Ok(_) if buf.ends_with(b"\n") => {
            if buf.len() > MAX_LINE {
                return Line::TooLarge;
            }
            buf.pop();
            if buf.ends_with(b"\r") {
                buf.pop();
            }
            Line::Ok(buf)
        }
        Ok(_) if buf.len() > MAX_LINE => Line::TooLarge,
        Ok(_) => Line::Unterminated,
        Err(_) => Line::Closed,
    }
}

/// A socket reader with one deadline for a whole request line (REVIEW-UI3 K11): a client that
/// trickles one byte just under the idle timeout cannot hold a connection thread for long.
struct DeadlineRead {
    inner: TcpStream,
    deadline: Instant,
}

impl Read for DeadlineRead {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let left = self.deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(std::io::ErrorKind::TimedOut.into());
        }
        self.inner
            .set_read_timeout(Some(left.max(Duration::from_millis(1))))?;
        self.inner.read(buf)
    }
}

/// Serves one connection; returns (requests, failures).
fn serve(stream: TcpStream, sh: &Shared) -> (usize, usize) {
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
    let Ok(mut out) = stream.try_clone() else {
        return (0, 0);
    };
    let mut reader = BufReader::new(DeadlineRead {
        inner: stream,
        deadline: Instant::now(),
    });
    let (mut requests, mut failures, mut auth_failures) = (0usize, 0usize, 0usize);
    loop {
        if sh.stop.load(Ordering::SeqCst) {
            break;
        }
        let first = requests == 0;
        reader.get_mut().deadline = Instant::now() + sh.cfg.idle_timeout;
        let (reply, close) = match read_line(&mut reader) {
            Line::Closed => break,
            Line::TooLarge => (
                failure(Kind::TooLarge, "the line is longer than 64 KiB"),
                true,
            ),
            Line::Unterminated => (
                failure(Kind::BadRequest, "the line has no terminator"),
                true,
            ),
            Line::Ok(bytes) => {
                if requests >= sh.cfg.max_requests {
                    (
                        failure(Kind::Refused, "too many requests on this connection"),
                        true,
                    )
                } else {
                    requests += 1;
                    let (value, kind_close) = handle_line(&bytes, first, &mut auth_failures, sh);
                    (value, kind_close)
                }
            }
        };
        if reply["ok"] == false {
            failures += 1;
        }
        if writeln!(out, "{reply}").is_err() || close {
            break;
        }
    }
    // Close politely: send FIN first and drain what the client still sends, so unread input does
    // not turn the close into a reset that discards the last answer.
    let _ = out.shutdown(Shutdown::Write);
    reader.get_mut().deadline = Instant::now() + Duration::from_millis(200);
    let mut sink = [0u8; 4096];
    let mut drained = 0usize;
    while drained < MAX_LINE {
        match reader.read(&mut sink) {
            Ok(0) | Err(_) => break,
            Ok(n) => drained += n,
        }
    }
    (requests, failures)
}

fn handle_line(bytes: &[u8], first: bool, auth_failures: &mut usize, sh: &Shared) -> (Value, bool) {
    let log = |op: &str, outcome: &str| sh.log.line(&format!("request op {op} result {outcome}"));
    let bad = |m: &str| {
        log("?", "bad_request");
        (failure(Kind::BadRequest, m), false)
    };
    let Ok(text) = std::str::from_utf8(bytes) else {
        return bad("the line is not valid UTF-8");
    };
    if first && !text.trim_start().starts_with('{') {
        // Not a JSON object on the first line (an HTTP request, say): close.
        log("?", "bad_request");
        return (failure(Kind::BadRequest, "not a JSON object"), true);
    }
    // The token is checked before anything else in the request is validated (REVIEW-UI3 K2): a
    // line that is not JSON costs the same delay and counts as a failed authentication, so an
    // unauthenticated peer cannot probe the parser cheaply; it is still answered bad_request.
    let Ok(value) = serde_json::from_str::<Value>(text) else {
        std::thread::sleep(sh.cfg.auth_delay);
        *auth_failures += 1;
        log("?", "bad_request");
        return (
            failure(Kind::BadRequest, "malformed request"),
            *auth_failures >= 3,
        );
    };
    let authed = value
        .get("token")
        .and_then(Value::as_str)
        .is_some_and(|t| token_eq(t, &sh.token));
    if !authed {
        std::thread::sleep(sh.cfg.auth_delay);
        *auth_failures += 1;
        sh.log.line("authentication failed");
        log("?", "unauthorized");
        return (
            failure(Kind::Unauthorized, "missing or wrong token"),
            *auth_failures >= 3,
        );
    }
    let Ok(env) = serde_json::from_value::<Envelope>(value) else {
        return bad("malformed request");
    };
    let Some(op) = env.op.as_deref() else {
        // The reply these got before `target` and `panel` were listed.
        if env.target.is_some() || env.panel.is_some() {
            return bad("malformed request");
        }
        return bad("no op");
    };
    let result: Outcome = match (op, env.command, env.path, env.target, env.panel) {
        ("state", None, None, None, None) => ask(sh, UiOp::State),
        ("command", Some(c), None, None, None) => ask(sh, UiOp::Command(c)),
        ("screenshot", None, Some(p), None, None) => screenshot(sh, &p),
        ("open", None, None, Some(t), None) => match parse_target(&t) {
            Ok(t) => ask(sh, UiOp::Open(t)),
            Err(m) => return bad(m),
        },
        ("show", None, None, None, Some(p)) => match parse_panel(&p) {
            Ok(p) => ask(sh, UiOp::Show(p)),
            Err(m) => return bad(m),
        },
        ("open" | "show", ..) => return bad("the fields do not fit the op"),
        // The reply these got before `target` and `panel` were listed.
        (_, _, _, t, p) if t.is_some() || p.is_some() => return bad("malformed request"),
        ("state" | "command" | "screenshot", ..) => return bad("the fields do not fit the op"),
        _ => return bad("unknown op"),
    };
    match result {
        Ok(v) => {
            log(op, "ok");
            (json!({"ok": true, "result": v}), false)
        }
        Err((k, m)) => {
            log(op, k.as_str());
            (failure(k, &m), false)
        }
    }
}

fn wake(sh: &Shared) {
    if let Some(ctx) = sh.ctx.lock().unwrap().as_ref() {
        ctx.request_repaint();
    }
}

fn ask(sh: &Shared, op: UiOp) -> Outcome {
    let (tx, rx) = channel();
    let label = op_label(&op);
    let taken = Arc::new(AtomicU64::new(0));
    sh.tx
        .lock()
        .unwrap()
        .send(UiRequest::new(op, tx, taken.clone()))
        .map_err(|_| (Kind::NotAvailable, "the window is closing".to_string()))?;
    wake(sh);
    match rx.recv_timeout(sh.cfg.request_wait) {
        Ok(Reply::Done(o)) => o,
        Ok(Reply::Shot(_)) => Err((Kind::NotAvailable, "unexpected answer".into())),
        Err(_) => {
            sh.watch.stalled(&label, sh.cfg.request_wait, &taken);
            Err((Kind::Busy, "the window did not answer in time".into()))
        }
    }
}

fn screenshot(sh: &Shared, rel: &str) -> Outcome {
    let Some(root) = &sh.write_root else {
        return Err((
            Kind::NotAvailable,
            "screenshots need --control-write-root".into(),
        ));
    };
    let target = check_shot_path(root, rel).map_err(|m| (Kind::Refused, m))?;
    let (tx, rx) = channel();
    let taken = Arc::new(AtomicU64::new(0));
    sh.tx
        .lock()
        .unwrap()
        .send(UiRequest::new(UiOp::Screenshot, tx, taken.clone()))
        .map_err(|_| (Kind::NotAvailable, "the window is closing".to_string()))?;
    wake(sh);
    let started = Instant::now();
    match rx.recv_timeout(sh.cfg.request_wait) {
        Ok(Reply::Shot(img)) => {
            let png = encode_png(&img).map_err(|_| (Kind::Refused, "cannot encode".to_string()))?;
            write_shot(&target, &png).map_err(|m| (Kind::Refused, m))?;
            let _ = started;
            Ok(json!({"path": rel.replace('\\', "/")}))
        }
        Ok(Reply::Done(o)) => o,
        Err(_) => {
            sh.watch.stalled("screenshot", sh.cfg.request_wait, &taken);
            Err((Kind::Busy, "the window did not answer in time".into()))
        }
    }
}

/// Kept for tests that need to read what the spec calls a `refused` revision.
pub fn revision_is_option(rev: &str) -> bool {
    rev.trim_start().starts_with('-')
}
