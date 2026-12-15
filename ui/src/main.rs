use pulse_ui::PulseApp;
use std::path::PathBuf;

fn main() -> eframe::Result {
    let repo = std::env::args_os().nth(1).map(PathBuf::from);
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("PULSE")
            .with_inner_size([1200.0, 760.0]),
        ..Default::default()
    };
    eframe::run_native(
        "PULSE",
        options,
        Box::new(move |_cc| Ok(Box::new(PulseApp::new(repo.as_deref())))),
    )
}
