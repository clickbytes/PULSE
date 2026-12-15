//! Shared by the window tests: the half-life-3 bundle cloned into a temp directory, and a harness.
#![allow(dead_code)]
use eframe::egui;
use egui_kittest::Harness;
use pulse_ui::PulseApp;
use std::path::{Path, PathBuf};
use std::process::Command;
use tempfile::TempDir;

pub fn clone_bundle(name: &str) -> (TempDir, PathBuf) {
    let tmp = tempfile::tempdir().unwrap();
    let src = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../fixtures/real")
        .join(format!("{name}.bundle"));
    let dest = tmp.path().join(name);
    let run = |args: &[&str], dir: Option<&Path>| {
        let mut c = Command::new("git");
        c.args(["-c", "safe.directory=*"]);
        if let Some(d) = dir {
            c.arg("-C").arg(d);
        }
        let out = c.args(args).output().unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    };
    run(
        &[
            "clone",
            "--quiet",
            src.to_str().unwrap(),
            dest.to_str().unwrap(),
        ],
        None,
    );
    run(&["checkout", "--quiet", "main"], Some(&dest));
    (tmp, dest)
}

pub struct Win {
    pub h: Harness<'static, PulseApp>,
    pub repo: PathBuf,
    pub state: PathBuf,
    _tmp: TempDir,
}

pub fn window() -> Win {
    window_sized(egui::vec2(1280.0, 800.0))
}

pub fn window_sized(size: egui::Vec2) -> Win {
    let (tmp, repo) = clone_bundle("half-life-3");
    let state = tmp.path().join("state.json");
    window_at(tmp, repo, state, size)
}

/// A window on an existing clone and state file (a second start of the same window).
pub fn window_at(tmp: TempDir, repo: PathBuf, state: PathBuf, size: egui::Vec2) -> Win {
    let app = PulseApp::with_state(Some(&repo), Some(state.clone()));
    let mut h = Harness::builder()
        .with_size(size)
        // Only egui_dock's two splitters lack a name (checked again 2026-12-15); see a11y.rs.
        .with_accessibility_check(false)
        .build_ui_state(|ui, app: &mut PulseApp| app.draw(ui), app);
    h.run();
    Win {
        h,
        repo,
        state,
        _tmp: tmp,
    }
}

/// A scratch git repository with the given files in one commit.
pub fn scratch_repo(files: &[(&str, &str)]) -> (TempDir, PathBuf) {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("scratch");
    std::fs::create_dir_all(&dir).unwrap();
    let git = |args: &[&str]| {
        let out = Command::new("git")
            .args([
                "-c",
                "safe.directory=*",
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@example.invalid",
                "-c",
                "commit.gpgsign=false",
                "-C",
            ])
            .arg(&dir)
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    };
    git(&["init", "--quiet", "-b", "main"]);
    for (p, c) in files {
        let full = dir.join(p);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(full, c).unwrap();
    }
    git(&["add", "-A"]);
    git(&["commit", "--quiet", "-m", "scratch"]);
    (tmp, dir)
}

/// The bars and the four panels without the dock, with kittest's accessibility check ON.
pub fn flat_window() -> Win {
    let (tmp, repo) = clone_bundle("half-life-3");
    let state = tmp.path().join("state.json");
    let app = PulseApp::with_state(Some(&repo), Some(state.clone()));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1280.0, 1400.0))
        .build_ui_state(|ui, app: &mut PulseApp| app.draw_flat(ui), app);
    h.run();
    Win {
        h,
        repo,
        state,
        _tmp: tmp,
    }
}

impl Win {
    pub fn key(&mut self, k: egui::Key) {
        self.h.key_press(k);
        self.h.run();
    }
    pub fn ctrl(&mut self, k: egui::Key) {
        self.h.key_press_modifiers(egui::Modifiers::COMMAND, k);
        self.h.run();
    }
    /// Types into whatever text field has focus, then Enter.
    pub fn type_enter(&mut self, text: &str) {
        self.h.event(egui::Event::Text(text.to_string()));
        self.h.run();
        self.key(egui::Key::Enter);
    }
    pub fn has(&self, label: &str) -> bool {
        use egui_kittest::kittest::Queryable;
        self.h.query_all_by_label(label).next().is_some()
    }
    pub fn select(&mut self, id: &str) {
        self.ctrl(egui::Key::K);
        self.type_enter(id);
    }
    /// Empties the filter box the jump to an id left behind.
    pub fn clear_filter(&mut self) {
        self.ctrl(egui::Key::K);
        self.key(egui::Key::Backspace);
        self.key(egui::Key::Enter);
        self.key(egui::Key::Escape);
    }
}
