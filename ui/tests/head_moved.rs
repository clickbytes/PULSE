//! UI1-U6: the window tells the reader that HEAD moved, and F5 reads it. The check runs on the
//! worker; a pinned revision shows nothing.
mod support;
use eframe::egui::{Event, Key};
use pulse::command::Command;
use pulse::git::Git;
use pulse::view::RevSpec;
use std::path::Path;
use support::{window, Win};

fn git(dir: &Path, args: &[&str]) -> String {
    let out = std::process::Command::new("git")
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "-C",
        ])
        .arg(dir)
        .args(args)
        .output()
        .expect("git runs");
    assert!(out.status.success(), "git {args:?}");
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn commit_something(w: &Win) -> String {
    git(&w.repo, &["commit", "--allow-empty", "-m", "later"]);
    git(&w.repo, &["rev-parse", "HEAD"])
}

fn focus(w: &mut Win) {
    w.h.event(Event::WindowFocused(true));
    w.settle();
}

#[test]
fn a_moved_head_shows_a_note_and_f5_clears_it() {
    let mut w = window();
    let opened =
        w.h.state()
            .model
            .session
            .as_ref()
            .unwrap()
            .head()
            .to_string();
    focus(&mut w);
    assert!(
        w.h.state().model.head_note().is_none(),
        "HEAD has not moved"
    );
    let new = commit_something(&w);
    assert_ne!(new, opened);
    focus(&mut w);
    let note = format!("HEAD moved to {}; F5 reads it", Git::short(&new));
    assert_eq!(
        w.h.state().model.head_note().as_deref(),
        Some(note.as_str())
    );
    assert!(w.has(&note), "the status bar shows it");
    assert_eq!(
        w.h.state()
            .model
            .queue_view()
            .unwrap()
            .as_ref()
            .unwrap()
            .commit,
        Git::short(&opened)
    );
    w.key(Key::F5);
    assert!(w.h.state().model.head_note().is_none());
    assert!(!w.has(&note));
    assert_eq!(
        w.h.state()
            .model
            .queue_view()
            .unwrap()
            .as_ref()
            .unwrap()
            .commit,
        Git::short(&new)
    );
}

#[test]
fn a_pinned_revision_shows_no_note() {
    let mut w = window();
    w.h.state_mut()
        .model
        .run(Command::SetRevision(RevSpec::Commit("9444f6d".into())));
    w.settle();
    commit_something(&w);
    focus(&mut w);
    assert!(w.h.state().model.head_moved.is_some(), "the check saw it");
    assert!(w.h.state().model.head_note().is_none());
}
