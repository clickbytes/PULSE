use pulse_ui::control::ControlConfig;
use pulse_ui::PulseApp;
use std::path::PathBuf;

fn main() -> eframe::Result {
    let mut repo = None;
    let mut state = None;
    let mut size = [1200.0_f32, 760.0];
    let mut control: Option<ControlConfig> = None;
    let mut token_file = None;
    let mut write_root = None;
    let mut args = std::env::args_os().skip(1);
    while let Some(a) = args.next() {
        if a == "--state" {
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
    let mut app = PulseApp::with_state(repo.as_deref(), state);
    if let Some(mut cfg) = control {
        cfg.token_file = token_file;
        cfg.write_root = write_root;
        if let Err(e) = app.start_control(cfg) {
            refuse_start(&e.to_string());
        }
    }
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("PULSE")
            .with_inner_size(size),
        renderer,
        #[cfg(feature = "wgpu")]
        wgpu_options: wgpu_configuration(),
        ..Default::default()
    };
    eframe::run_native("PULSE", options, Box::new(move |_cc| Ok(Box::new(app))))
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
