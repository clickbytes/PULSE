//! The status history in the bottom panel of the new frame (issue #50).
mod repo_support;
mod support;

use eframe::egui::{accesskit::Role, Rect};
use egui_kittest::kittest::{NodeT, Queryable};
use pulse::command::Command;
use pulse::view::{Inspector, Presence, RevSpec};
use repo_support::{at, click, open, restart_in_polish, shows, WIDE};
use support::Win;

const LINE_OF_ABSENCE: &str = "I-0002 is absent at 3c1912f";

/// Where `label` stands inside the bottom panel. Details repeats commits, statuses and sentences
/// of the history, so only the part below the panel tabs and left of Details counts.
fn below(w: &Win, label: &str) -> Vec<Rect> {
    let tab = at(w, "Panel tab · Queue");
    w.h.query_all_by_label(label)
        .map(|node| node.rect())
        .filter(|r| r.top() > tab.bottom() && r.left() >= tab.left() - 20.0)
        .filter(|r| r.left() < WIDE.x * 2.0 / 3.0)
        .collect()
}

fn one_below(w: &Win, label: &str) -> Rect {
    let found = below(w, label);
    assert_eq!(found.len(), 1, "{label} in the bottom panel: {found:?}");
    found[0]
}

fn inspector(w: &Win) -> Inspector {
    w.h.state()
        .model
        .inspector
        .as_ref()
        .and_then(|(_, answer)| answer.as_ref().ok())
        .expect("an answer for the record")
        .clone()
}

fn counted(n: usize) -> String {
    format!("{n} change{}", if n == 1 { "" } else { "s" })
}

/// C-0012 chosen and its history brought forward by the link in Details.
fn history_of_c0012() -> (Win, Inspector) {
    let mut w = open(WIDE);
    w.select("C-0012");
    w.h.run();
    let i = inspector(&w);
    let n = i.history.len();
    assert!(n > 1, "the order needs two changes: {:?}", i.history);
    let s = if n == 1 { "" } else { "s" };
    click(&mut w, &format!("{n} status change{s}"));
    assert!(shows(&w, "History"));
    (w, i)
}

#[test]
fn entries_stand_newest_first_with_their_count() {
    let (w, i) = history_of_c0012();
    one_below(&w, &format!("C-0012 · {} · claim", i.commit));
    let head = one_below(&w, "Timeline");
    let count = one_below(&w, &counted(i.history.len()));
    assert!(count.left() > head.right() - 1.0);
    let mut above = head.center().y;
    for (commit, status) in i.history.iter().rev() {
        // The commit of the viewed revision is also in the context line, but not alone there.
        let entry = one_below(&w, commit);
        assert!(entry.center().y > above, "{commit} is out of order");
        above = entry.center().y;
        assert!(
            below(&w, status)
                .iter()
                .any(|r| (r.center().y - entry.center().y).abs() < 8.0),
            "{status} does not stand beside {commit}"
        );
    }
}

#[test]
fn a_step_is_words_and_not_a_button() {
    let (w, i) = history_of_c0012();
    for (commit, _) in &i.history {
        let tab = at(&w, "Panel tab · Queue");
        let node =
            w.h.query_all_by_label(commit)
                .find(|node| node.rect().top() > tab.bottom() && node.rect().left() < WIDE.x / 2.0)
                .expect("the commit of the step");
        assert_eq!(node.accesskit_node().role(), Role::Label);
    }
}

#[test]
fn a_record_without_changes_says_so() {
    let mut w = open(WIDE);
    w.select("S-0007");
    click(&mut w, "Panel tab · History");
    // Every record of the fixture has a change, so the answer is given without any.
    let mut answer = inspector(&w);
    answer.history.clear();
    let key = (RevSpec::Head, "S-0007".to_owned());
    w.h.state_mut().model.inspector = Some((key, Ok(answer)));
    w.h.run();
    one_below(&w, "no status changes recorded");
    assert!(below(&w, "Timeline").is_empty());
    assert!(below(&w, "0 changes").is_empty());
}

#[test]
fn an_absent_record_is_named_absent() {
    let mut w = open(WIDE);
    click(&mut w, "Panel tab · History");
    let before = RevSpec::Commit("3c1912f2641e3e1aa8339c4ab6390d7b5b5ff355".into());
    w.h.state_mut().model.run(Command::SetRevision(before));
    w.settle();
    w.select("I-0002");
    w.h.run();
    assert_eq!(
        inspector(&w).presence,
        Presence::Absent {
            at: "3c1912f".into()
        }
    );
    one_below(&w, LINE_OF_ABSENCE);
    assert!(below(&w, "Timeline").is_empty());
    assert!(below(&w, "no status changes recorded").is_empty());
}

#[test]
fn with_nothing_selected_it_asks_for_a_record() {
    let mut w = open(WIDE);
    assert!(w.h.state().model.ui.selected.is_none());
    click(&mut w, "Panel tab · History");
    one_below(
        &w,
        "No record selected\nSelect a record to trace status changes",
    );
    assert!(below(&w, "Timeline").is_empty());
}

#[test]
fn while_the_next_answer_is_on_the_way_the_old_one_stays() {
    let (mut w, i) = history_of_c0012();
    let asked = (RevSpec::Head, "C-0012".to_owned());
    let short = w.h.state().model.rev_short(&asked.0);
    w.h.state_mut().model.pending_inspector = Some(asked);
    // One frame: no answer will come for this made-up question.
    w.h.step();
    one_below(&w, &format!("loading C-0012 at {short}\u{2026}"));
    one_below(&w, &i.history[0].0);
}

#[test]
fn an_answer_that_failed_shows_its_error() {
    let (mut w, _) = history_of_c0012();
    let key = (RevSpec::Head, "C-0012".to_owned());
    w.h.state_mut().model.inspector = Some((key, Err("cannot read".to_owned())));
    w.h.run();
    one_below(&w, "Error: cannot read");
    assert!(below(&w, "Timeline").is_empty());
}

#[test]
fn a_polish_window_speaks_polish() {
    let mut w = open(WIDE);
    restart_in_polish(&mut w, WIDE);
    click(&mut w, "Karta panelu · Historia");
    assert!(w.has("Nie wybrano rekordu\nWybierz rekord, aby prześledzić zmiany statusu"));
    w.select("C-0012");
    w.h.run();
    let i = inspector(&w);
    assert!(w.has("Oś czasu"));
    assert!(w.has(&format!("C-0012 · {} · teza", i.commit)));
    let n = i.history.len();
    let word = match (n % 10, n % 100) {
        _ if n == 1 => "zmiana",
        (2..=4, hundred) if !(12..=14).contains(&hundred) => "zmiany",
        _ => "zmian",
    };
    assert!(w.has(&format!("{n} {word}")));
    assert!(!w.has("Timeline") && !w.has(&counted(n)));
}
