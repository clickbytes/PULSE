use pulse_ui::PulseApp;
use std::path::PathBuf;

fn main() -> eframe::Result {
    let mut repo = None;
    let mut state = None;
    let mut args = std::env::args_os().skip(1);
    while let Some(a) = args.next() {
        if a == "--state" {
            state = args.next().map(PathBuf::from);
        } else {
            repo = Some(PathBuf::from(a));
        }
    }
    let state = state.or_else(default_state_path);
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("PULSE")
            .with_inner_size([1200.0, 760.0]),
        ..Default::default()
    };
    eframe::run_native(
        "PULSE",
        options,
        Box::new(move |_cc| Ok(Box::new(PulseApp::with_state(repo.as_deref(), state)))),
    )
}

/// `%APPDATA%\pulse\state.json`, else `$HOME/.config/pulse/state.json`.
fn default_state_path() -> Option<PathBuf> {
    if let Some(a) = std::env::var_os("APPDATA") {
        return Some(PathBuf::from(a).join("pulse").join("state.json"));
    }
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config/pulse/state.json"))
}
