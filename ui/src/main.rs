use pulse_ui::control::{ControlConfig, FrameWatch};
use pulse_ui::PulseApp;
use std::path::PathBuf;

fn main() -> eframe::Result {
    let mut repo = None;
    let mut state = None;
    let mut map = None;
    let mut size = [1200.0_f32, 760.0];
    let mut control: Option<ControlConfig> = None;
    let mut token_file = None;
    let mut write_root = None;
    let mut args = std::env::args_os().skip(1);
    while let Some(a) = args.next() {
        if a == "--map" {
            map = Some(value(&mut args, "--map"));
        } else if a == "--state" {
            state = Some(value(&mut args, "--state"));
        } else if a == "--control" {
            let text = args
                .next()
                .map(|t| t.to_string_lossy().into_owned())
                .unwrap_or_default();
            match ControlConfig::parse_port(&text) {
                Ok(p) => control = Some(ControlConfig::new(p)),
                Err(e) => refuse_start(&e),
            }
        } else if a == "--size" {
            // WIDTHxHEIGHT of the window, for screenshots at a known size.
            let t = args.next().map(|t| t.to_string_lossy().into_owned());
            let parsed = t
                .as_deref()
                .and_then(|t| t.split_once('x'))
                .and_then(|(w, h)| Some([w.parse::<f32>().ok()?, h.parse::<f32>().ok()?]));
            match parsed {
                Some(sz) => size = sz,
                None => refuse_start("--size needs WIDTHxHEIGHT, for example 1440x900"),
            }
        } else if a == "--control-token-file" {
            token_file = Some(value(&mut args, "--control-token-file"));
        } else if a == "--control-write-root" {
            write_root = Some(value(&mut args, "--control-write-root"));
        } else if a.to_string_lossy().starts_with('-') {
            // An unknown or misspelt option is an error, not a repository path (REVIEW-UI3 K10).
            refuse_start(&format!("unknown option {}", a.to_string_lossy()));
        } else if repo.is_some() {
            refuse_start("one repository per window (D23): give one path");
        } else {
            repo = Some(PathBuf::from(a));
        }
    }
    // Resolved before the control listener opens, so a refused renderer starts nothing.
    let renderer = renderer_from_env().unwrap_or_else(|e| refuse_start(&e));
    let state = state.or_else(default_state_path);
    let mut app = if let Some(path) = map {
        let manifest = repo
            .as_deref()
            .unwrap_or_else(|| refuse_start("--map requires a solution file"));
        let mut app = PulseApp::with_state(None, state);
        app.open_solution(manifest, &path);
        app
    } else {
        PulseApp::with_state(repo.as_deref(), state)
    };
    // Debug builds use ui/theme.json when it exists; a broken file keeps the built-in theme and
    // opens the DevTool with the reason.
    if let Err(e) = pulse_ui::devtool::load_at_start() {
        eprintln!("pulse-ui: {e}");
        app.model.devtool.message = Some((e, true));
        app.model.devtool.open = true;
    }
    if let Some(mut cfg) = control {
        cfg.token_file = token_file;
        cfg.write_root = write_root;
        if let Err(e) = app.start_control(cfg) {
            refuse_start(&e.to_string());
        }
    }
    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_title("PULSE")
        .with_icon(window_icon())
        .with_inner_size(size);
    let off = offscreen().unwrap_or_else(|e| refuse_start(&e));
    if off {
        // For automated runs on a person's desktop (tools/windows_window.ps1): the window is
        // placed far outside every screen, never takes focus and has no taskbar button, so it
        // cannot be seen or receive the person's keys. It still draws every frame, so the
        // control channel and its screenshots work as usual.
        viewport = viewport
            .with_position([-20000.0, -20000.0])
            .with_active(false)
            .with_taskbar(false);
        ignore_console_interrupts();
    }
    let options = eframe::NativeOptions {
        viewport,
        renderer,
        #[cfg(feature = "wgpu")]
        wgpu_options: wgpu_configuration(),
        ..Default::default()
    };
    // Times each frame; a slow one is written to stderr (docs/CONTROL-CHANNEL.md, section 10).
    let watch = app
        .control
        .as_ref()
        .map(|c| c.watch())
        .unwrap_or_else(|| std::sync::Arc::new(FrameWatch::new()));
    let timed = Timed {
        app,
        watch,
        close_noted: false,
        offscreen: off,
    };
    eframe::run_native("PULSE", options, Box::new(move |_cc| Ok(Box::new(timed))))
}

/// An off-screen window must never take the person's keys. Showing it without activation is not
/// enough: Windows activates the next window in z-order when the person closes or minimizes the
/// active one, and Alt+Tab lists every window without `WS_EX_TOOLWINDOW`, taskbar button or not
/// (seen on 2026-12-18: run 6 of ten found the off-screen window in the foreground at start).
/// `WS_EX_NOACTIVATE` keeps the system from activating the window and `WS_EX_TOOLWINDOW` keeps it
/// out of Alt+Tab. Both are added to every top-level window of the UI thread (the PULSE window and
/// winit's hidden message window) at each frame, because winit rewrites the extended style
/// whenever one of its own window flags changes, the first time when it shows the window after the
/// first frame (winit 0.30 `WindowFlags::apply_diff`). That show does not activate the window
/// (`with_active(false)` makes it `SW_SHOWNOACTIVATE`). The control channel does not need the
/// focus, since it hands its input to egui directly.
#[cfg(all(windows, target_pointer_width = "64"))]
fn keep_out_of_focus() {
    type Hwnd = *mut std::ffi::c_void;
    #[link(name = "user32")]
    extern "system" {
        fn EnumThreadWindows(
            thread: u32,
            each: extern "system" fn(Hwnd, isize) -> i32,
            l: isize,
        ) -> i32;
        fn GetWindowLongPtrW(window: Hwnd, index: i32) -> isize;
        fn SetWindowLongPtrW(window: Hwnd, index: i32, value: isize) -> isize;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentThreadId() -> u32;
    }
    const GWL_EXSTYLE: i32 = -20;
    const WS_EX_TOOLWINDOW: isize = 0x0000_0080;
    const WS_EX_NOACTIVATE: isize = 0x0800_0000;
    extern "system" fn each(window: Hwnd, _: isize) -> i32 {
        // SAFETY: `window` is a handle Windows passes to the enumeration; reading and writing its
        // extended style passes no memory.
        unsafe {
            let ex = GetWindowLongPtrW(window, GWL_EXSTYLE);
            let want = ex | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
            if want != ex {
                SetWindowLongPtrW(window, GWL_EXSTYLE, want);
            }
        }
        1
    }
    // SAFETY: enumerates this thread's windows with a callback that only changes their styles.
    unsafe {
        EnumThreadWindows(GetCurrentThreadId(), each, 0);
    }
}

#[cfg(not(all(windows, target_pointer_width = "64")))]
fn keep_out_of_focus() {}

/// Whether `PULSE_WINDOW_OFFSCREEN` asks for the off-screen window: "1" yes, "0" or unset no.
fn offscreen() -> Result<bool, String> {
    match std::env::var("PULSE_WINDOW_OFFSCREEN") {
        Err(std::env::VarError::NotPresent) => Ok(false),
        Err(e) => Err(format!("PULSE_WINDOW_OFFSCREEN: {e}")),
        Ok(v) => match v.as_str() {
            "1" => Ok(true),
            "0" | "" => Ok(false),
            other => Err(format!(
                "PULSE_WINDOW_OFFSCREEN must be 1 or 0, not {other:?}"
            )),
        },
    }
}

/// An off-screen window is stopped by its process id (CloseMainWindow), never by Ctrl+C. A
/// Ctrl+C sent to the console it shares with other processes must not end it in the middle of
/// a run (seen on 2026-12-18: exit code 0xC000013A during the attack).
#[cfg(windows)]
fn ignore_console_interrupts() {
    #[link(name = "kernel32")]
    extern "system" {
        fn SetConsoleCtrlHandler(
            handler: Option<unsafe extern "system" fn(u32) -> i32>,
            add: i32,
        ) -> i32;
    }
    // SAFETY: a null handler with `add` = TRUE only tells Windows that this process ignores
    // Ctrl+C; no memory is passed or kept.
    unsafe {
        SetConsoleCtrlHandler(None, 1);
    }
}

#[cfg(not(windows))]
fn ignore_console_interrupts() {}

/// The window icon: the pulse mark of `panels::logo` (`theme::ACCENT_TEXT`) on a dark rounded square,
/// drawn into 64x64 RGBA with a distance-to-segment coverage and 4x4 supersampling.
fn window_icon() -> eframe::egui::IconData {
    const N: usize = 64;
    const SS: usize = 4;
    // The logo's points (22x18 box centred on 0,0), scaled to 64 px.
    let k = 2.6_f32;
    let pts: Vec<(f32, f32)> = [
        (-11.0, 0.0),
        (-5.0, 0.0),
        (-2.0, -7.0),
        (2.0, 7.0),
        (5.0, 0.0),
        (11.0, 0.0),
    ]
    .iter()
    .map(|&(x, y)| (32.0 + x * k, 32.0 + y * k))
    .collect();
    let half = 2.4_f32;
    let dist = |px: f32, py: f32| -> f32 {
        let mut best = f32::MAX;
        for w in pts.windows(2) {
            let (ax, ay) = w[0];
            let (bx, by) = w[1];
            let (dx, dy) = (bx - ax, by - ay);
            let t = (((px - ax) * dx + (py - ay) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
            best = best.min((px - ax - t * dx).hypot(py - ay - t * dy));
        }
        best
    };
    // Rounded square: inside when the corner distance is within the radius.
    let inside = |px: f32, py: f32| -> bool {
        let r = 12.0_f32;
        let cx = (px - 32.0).abs() - (32.0 - r);
        let cy = (py - 32.0).abs() - (32.0 - r);
        cx.max(0.0).hypot(cy.max(0.0)) <= r
    };
    let (bg, fg) = ([0x10_u8, 0x10, 0x16], {
        let c = pulse_ui::theme::ACCENT_TEXT();
        [c.r(), c.g(), c.b()]
    });
    let mut rgba = vec![0u8; N * N * 4];
    for y in 0..N {
        for x in 0..N {
            let (mut shape, mut line) = (0u32, 0u32);
            for sy in 0..SS {
                for sx in 0..SS {
                    let px = x as f32 + (sx as f32 + 0.5) / SS as f32;
                    let py = y as f32 + (sy as f32 + 0.5) / SS as f32;
                    if inside(px, py) {
                        shape += 1;
                        if dist(px, py) <= half {
                            line += 1;
                        }
                    }
                }
            }
            let total = (SS * SS) as f32;
            let alpha = shape as f32 / total;
            // Line coverage within the shape decides the mix between background and violet.
            let mix = if shape == 0 {
                0.0
            } else {
                line as f32 / shape as f32
            };
            let i = (y * N + x) * 4;
            for c in 0..3 {
                rgba[i + c] = (bg[c] as f32 * (1.0 - mix) + fg[c] as f32 * mix).round() as u8;
            }
            rgba[i + 3] = (alpha * 255.0).round() as u8;
        }
    }
    eframe::egui::IconData {
        rgba,
        width: N as u32,
        height: N as u32,
    }
}

/// The renderer: glow unless `PULSE_RENDERER` says `wgpu` or `glow`. Asking for wgpu in a build
/// without the `wgpu` feature refuses the start, so a job cannot quietly draw with glow instead.
fn renderer_from_env() -> Result<eframe::Renderer, String> {
    let wanted = match std::env::var("PULSE_RENDERER") {
        Ok(v) => v,
        Err(std::env::VarError::NotPresent) => String::new(),
        Err(e) => return Err(format!("PULSE_RENDERER: {e}")),
    };
    match wanted.as_str() {
        "" | "glow" => Ok(eframe::Renderer::Glow),
        #[cfg(feature = "wgpu")]
        "wgpu" => Ok(eframe::Renderer::Wgpu),
        #[cfg(not(feature = "wgpu"))]
        "wgpu" => Err("PULSE_RENDERER=wgpu needs a build with --features wgpu".to_owned()),
        other => Err(format!(
            "PULSE_RENDERER must be wgpu or glow, not {other:?}"
        )),
    }
}

/// The wgpu setup, used only when the renderer is wgpu. egui picks the adapter by power preference
/// (the GPU). With `WGPU_ADAPTER_NAME` set, the adapter whose name contains that text (case ignored)
/// is used instead, as wgpu's own `initialize_adapter_from_env` does. egui-wgpu 0.38.1 fixes
/// `force_fallback_adapter` to false and never reads `WGPU_ADAPTER_NAME`, so this selector is the
/// only way to reach the DX12 software adapter (WARP, "Microsoft Basic Render Driver") on a VM
/// without a GPU. A name that matches no adapter is an error, not a silent GPU fallback.
#[cfg(feature = "wgpu")]
fn wgpu_configuration() -> eframe::WgpuConfiguration {
    use eframe::egui_wgpu::{WgpuSetup, WgpuSetupCreateNew};
    let mut setup = WgpuSetupCreateNew::without_display_handle();
    if let Some(name) = std::env::var("WGPU_ADAPTER_NAME")
        .ok()
        .filter(|n| !n.is_empty())
    {
        let wanted = name.to_lowercase();
        setup.native_adapter_selector = Some(std::sync::Arc::new(
            move |adapters: &[eframe::wgpu::Adapter],
                  surface: Option<&eframe::wgpu::Surface<'_>>| {
                adapters
                    .iter()
                    .find(|a| {
                        a.get_info().name.to_lowercase().contains(&wanted)
                            && surface.is_none_or(|s| a.is_surface_supported(s))
                    })
                    .cloned()
                    .ok_or_else(|| format!("WGPU_ADAPTER_NAME={name}: no adapter has that name"))
            },
        ));
    }
    eframe::WgpuConfiguration {
        wgpu_setup: WgpuSetup::CreateNew(setup),
        ..Default::default()
    }
}

/// `%APPDATA%\pulse\state.json`, else `$HOME/.config/pulse/state.json`.
fn default_state_path() -> Option<PathBuf> {
    if let Some(a) = std::env::var_os("APPDATA") {
        return Some(PathBuf::from(a).join("pulse").join("state.json"));
    }
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config/pulse/state.json"))
}

/// A start that is refused exits with code 2 before any window or listener exists.
fn refuse_start(msg: &str) -> ! {
    eprintln!("pulse-ui: {msg}");
    std::process::exit(2);
}

/// The value after an option; a missing value stops the start instead of being ignored.
fn value(args: &mut impl Iterator<Item = std::ffi::OsString>, name: &str) -> PathBuf {
    match args.next() {
        Some(v) if !v.to_string_lossy().starts_with("--") => PathBuf::from(v),
        _ => refuse_start(&format!("{name} needs a value")),
    }
}

/// The window's app, with a clock around each frame.
struct Timed {
    app: PulseApp,
    watch: std::sync::Arc<FrameWatch>,
    close_noted: bool,
    /// `PULSE_WINDOW_OFFSCREEN=1`: keep the window from ever being activated (`keep_out_of_focus`).
    offscreen: bool,
}

impl eframe::App for Timed {
    fn ui(&mut self, ui: &mut eframe::egui::Ui, frame: &mut eframe::Frame) {
        if self.offscreen {
            keep_out_of_focus();
        }
        let started = self.watch.begin();
        self.app.ui(ui, frame);
        let took = self.watch.end(started);
        // A close from the window system (the user, or another process asking the window to close)
        // looks the same as a normal quit in the log; say that it was asked for (LOCAL-WIN-RUNS).
        if ui.ctx().input(|i| i.viewport().close_requested()) && !self.close_noted {
            self.close_noted = true;
            self.watch.note(&format!(
                "the window system asked the window to close (last frame took {} ms)",
                took.as_millis()
            ));
        }
    }

    fn on_exit(&mut self, gl: Option<&eframe::glow::Context>) {
        self.app.on_exit(gl);
    }
}
