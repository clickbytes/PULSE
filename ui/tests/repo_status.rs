//! The status line of the repository face (issue #55): HEAD moved, F5, errors, the capture
//! message, the name of where the keys are, and Polish.
mod repo_support;
mod support;

use eframe::egui::{self, Event, Key, Modifiers};
use egui_kittest::kittest::Queryable;
use pulse::command::Command;
use pulse::git::Git;
use pulse::view::RevSpec;
use pulse_ui::Tab;
use repo_support::{click, open, restart_in_polish, WIDE};
use support::Win;

const NARROW: egui::Vec2 = egui::vec2(780.0, 900.0);

/// A text of the status line, which stands at the foot and may take a second row.
fn in_line(w: &Win, words: &str) -> bool {
    let foot = w.h.ctx.content_rect().bottom() - 70.0;
    w.h.query_all_by_label_contains(words)
        .any(|node| node.rect().top() >= foot)
}

fn press(w: &mut Win, key: Key) {
    w.key(key);
    w.h.run();
}

fn ctrl(w: &mut Win, key: Key) {
    w.ctrl(key);
    w.h.run();
}

fn git(w: &Win, args: &[&str]) -> String {
    let out = std::process::Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(["-c", "commit.gpgsign=false", "-c", "safe.directory=*", "-C"])
        .arg(&w.repo)
        .args(args)
        .output()
        .expect("git runs");
    assert!(out.status.success(), "git {args:?}");
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn commit_something(w: &Win) -> String {
    git(w, &["commit", "--allow-empty", "-m", "later"]);
    git(w, &["rev-parse", "HEAD"])
}

/// The window looks at HEAD again when it gets the focus.
fn focus(w: &mut Win) {
    w.h.event(Event::WindowFocused(true));
    w.settle();
    w.h.run();
}

/// Puts a message in the model, as the old code that writes it does, and draws it.
fn say(w: &mut Win, words: &str) {
    let m = &mut w.h.state_mut().model;
    m.status = words.into();
    m.status_is_error = false;
    w.h.run();
}

#[test]
fn a_moved_head_shows_a_note_and_f5_clears_it() {
    let mut w = open(WIDE);
    let new = commit_something(&w);
    focus(&mut w);
    let note = format!("HEAD moved to {}; F5 reads it", Git::short(&new));
    assert!(in_line(&w, &note));
    press(&mut w, Key::F5);
    assert!(!in_line(&w, &note));
    assert!(in_line(&w, &format!("HEAD is now {}", Git::short(&new))));
    assert!(in_line(&w, &format!("/ HEAD {}", Git::short(&new))));
}

#[test]
fn a_revision_that_does_not_exist_is_an_error_in_the_line() {
    let mut w = open(WIDE);
    ctrl(&mut w, Key::R);
    w.type_enter("no-such-revision");
    w.h.run();
    assert!(w.h.state().model.status_is_error);
    assert!(in_line(&w, "Error: "));
}

#[test]
fn capture_says_what_was_frozen() {
    let mut w = open(WIDE);
    w.select("Q-0003");
    ctrl(&mut w, Key::S);
    let commit = w.h.state().model.short_commit();
    assert!(in_line(&w, &format!("froze Q-0003 at {commit}")));
}

#[test]
fn the_line_names_the_records_and_the_open_document() {
    let mut w = open(WIDE);
    w.h.state_mut().focus_tab(Tab::Explorer);
    w.h.run();
    assert!(in_line(&w, "Records · Tab / Shift+Tab"));
    w.h.state_mut().open_record_tab("C-0013");
    w.settle();
    w.h.run();
    assert!(in_line(&w, "Document · C-0013 · Tab"));
}

#[test]
fn a_narrow_window_names_only_what_is_on_screen() {
    let mut w = open(NARROW);
    assert!(!in_line(&w, "Queue · Tab"), "the pages are on screen");
    assert!(in_line(&w, "Relations · Tab"));
    ctrl(&mut w, Key::J);
    assert!(in_line(&w, "Queue · Tab"));
    ctrl(&mut w, Key::J);
    assert!(in_line(&w, "Relations · Tab"));
    // Hidden from its own head, the place gives the screen back to the pages.
    ctrl(&mut w, Key::J);
    click(&mut w, "Hide panel · Queue");
    assert!(!in_line(&w, "Queue · Tab"));
    assert!(in_line(&w, "Relations · Tab"));
}

#[test]
fn the_line_is_polish_in_a_polish_window() {
    let mut w = open(WIDE);
    restart_in_polish(&mut w, WIDE);
    w.h.state_mut().focus_tab(Tab::Queue);
    w.h.run();
    assert!(in_line(&w, "Kolejka · Tab"));
    ctrl(&mut w, Key::W);
    assert!(in_line(&w, "Błąd: Kolejki nie można zamknąć"));
    w.h.state_mut().focus_tab(Tab::Explorer);
    w.h.run();
    assert!(in_line(&w, "Rekordy · Tab"));
    let new = commit_something(&w);
    focus(&mut w);
    let short = Git::short(&new);
    assert!(in_line(
        &w,
        &format!("HEAD przesunął się na {short}; F5 go odczyta")
    ));
    press(&mut w, Key::F5);
    assert!(in_line(&w, &format!("HEAD to teraz {short}")));
}

#[test]
fn the_fixed_messages_are_said_in_polish() {
    let mut w = open(WIDE);
    restart_in_polish(&mut w, WIDE);
    for (english, polish) in [
        ("layout reset", "układ przywrócony"),
        ("nothing is selected", "nic nie jest zaznaczone"),
        ("no state file is open", "brak otwartego pliku stanu"),
        (
            "no repository is open",
            "żadne repozytorium nie jest otwarte",
        ),
        (
            "no repository is open (boom)",
            "żadne repozytorium nie jest otwarte (boom)",
        ),
        (
            "the view worker stopped; restart the window",
            "wątek odczytu zatrzymał się; uruchom okno ponownie",
        ),
        ("opened here", "otwarto: here"),
        (
            "cannot list revisions: boom",
            "nie można wypisać wersji: boom",
        ),
        (
            "froze Q-0003 at 1234567",
            "zamrożono Q-0003 w wersji 1234567",
        ),
        ("words of no table", "words of no table"),
    ] {
        say(&mut w, english);
        assert!(in_line(&w, polish), "{english}");
    }
    // "viewing" is quiet at HEAD, so it is read at an earlier commit.
    let earlier = git(&w, &["rev-parse", "HEAD^"]);
    w.h.state_mut()
        .model
        .run(Command::SetRevision(RevSpec::Commit(earlier.clone())));
    w.settle();
    w.h.run();
    assert!(in_line(&w, &format!("widok: {}", Git::short(&earlier))));
}

/// Ctrl+Shift+0 says what it did.
#[test]
fn a_reset_of_the_layout_is_said() {
    let mut w = open(WIDE);
    w.h.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::Num0);
    w.settle();
    w.h.run();
    assert!(in_line(&w, "layout reset"));
}
