use std::{
    fs,
    path::{Path, PathBuf},
};

pub struct Alias(pub PathBuf);

impl Alias {
    pub fn new(path: PathBuf, target: &Path) -> Self {
        link_directory(&path, target);
        Self(path)
    }

    pub fn retarget(&self, target: &Path) {
        unlink_directory(&self.0).unwrap();
        link_directory(&self.0, target);
    }
}

impl Drop for Alias {
    fn drop(&mut self) {
        let _ = unlink_directory(&self.0);
    }
}

#[cfg(windows)]
fn link_directory(path: &Path, target: &Path) {
    let result = std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command",
            "New-Item -ItemType Junction -Path $env:PULSE_REVIEW_ALIAS -Target $env:PULSE_REVIEW_TARGET -ErrorAction Stop | Out-Null"])
        .env("PULSE_REVIEW_ALIAS", path)
        .env("PULSE_REVIEW_TARGET", target)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}

#[cfg(unix)]
fn link_directory(path: &Path, target: &Path) {
    std::os::unix::fs::symlink(target, path).unwrap();
}

#[cfg(windows)]
use fs::remove_dir as unlink_directory;
#[cfg(unix)]
use fs::remove_file as unlink_directory;
