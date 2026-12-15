//! Helpers shared by the integration tests: throw-away git repositories and bundle clones.
#![allow(dead_code)]
use pulse::git::Git;
use std::path::{Path, PathBuf};
use std::process::Command;
use tempfile::TempDir;

pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

pub fn git(dir: &Path, args: &[&str]) -> String {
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
            "-c",
            "core.autocrlf=false",
            "-C",
        ])
        .arg(dir)
        .args(args)
        .output()
        .expect("git runs");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// Clones one of the pinned bundles in `fixtures/real`.
pub fn bundle(name: &str) -> (TempDir, Git) {
    let tmp = tempfile::tempdir().unwrap();
    let src = root().join("fixtures/real").join(format!("{name}.bundle"));
    let dest = tmp.path().join(name);
    let out = Command::new("git")
        .args(["clone", "--quiet"])
        .arg(&src)
        .arg(&dest)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    git(&dest, &["checkout", "--quiet", "main"]);
    let g = Git::open(&dest).unwrap();
    (tmp, g)
}

/// A scratch repository with commits made from `(path, content)` lists.
pub struct Scratch {
    pub dir: TempDir,
}

impl Scratch {
    pub fn new() -> Scratch {
        let dir = tempfile::tempdir().unwrap();
        git(dir.path(), &["init", "--quiet", "-b", "main"]);
        Scratch { dir }
    }
    pub fn path(&self) -> &Path {
        self.dir.path()
    }
    pub fn commit(&self, files: &[(&str, &str)], message: &str) -> String {
        for (p, c) in files {
            let full = self.path().join(p);
            std::fs::create_dir_all(full.parent().unwrap()).unwrap();
            std::fs::write(full, c).unwrap();
        }
        git(self.path(), &["add", "-A"]);
        git(self.path(), &["commit", "--quiet", "-m", message]);
        git(self.path(), &["rev-parse", "HEAD"])
    }
    pub fn commit_bytes(&self, files: &[(&str, &[u8])], message: &str) -> String {
        for (p, c) in files {
            let full = self.path().join(p);
            std::fs::create_dir_all(full.parent().unwrap()).unwrap();
            std::fs::write(full, c).unwrap();
        }
        git(self.path(), &["add", "-A"]);
        git(self.path(), &["commit", "--quiet", "-m", message]);
        git(self.path(), &["rev-parse", "HEAD"])
    }
    pub fn remove(&self, path: &str, message: &str) -> String {
        git(self.path(), &["rm", "--quiet", path]);
        git(self.path(), &["commit", "--quiet", "-m", message]);
        git(self.path(), &["rev-parse", "HEAD"])
    }
    pub fn git(&self) -> Git {
        Git::open(self.path()).unwrap()
    }
}

pub fn claim(id: &str, status: &str, statement: &str) -> String {
    format!("---\nid: {id}\nkind: claim\nstatus: {status}\nproject_field: kept\n---\n\n## Statement\n\n{statement}\n\n## Evidence\n\nNone.\n")
}
