//! Every page of the workbench in a 400 by 700 window, in English and in Polish: nothing reaches
//! past the right edge, and the main action is reached with Tab and pressed with Enter.
use eframe::egui::{self, accesskit::Role, Key, Modifiers};
use egui_kittest::kittest::{By, NodeT, Queryable};

#[path = "workbench_narrow/window.rs"]
mod window;
use window::*;

#[derive(Clone, Copy)]
struct Lang(bool);

impl Lang {
    fn t(self, en: &'static str, pl: &'static str) -> &'static str {
        if self.0 {
            pl
        } else {
            en
        }
    }
}

/// Opens a page in English (the routes are the same), switches the language if asked, checks
/// the width, then runs the keyboard part.
fn in_both(page: &str, judged: bool, open: impl Fn(&mut Window), act: impl Fn(&mut Window, Lang)) {
    for l in [Lang(false), Lang(true)] {
        let files = files(judged);
        let mut h = window(&files);
        open(&mut h);
        if l.0 {
            click(&mut h, "PL / EN");
        }
        fits(&h, &format!("{page} ({})", l.t("EN", "PL")));
        act(&mut h, l);
    }
}

/// At this width a bottom panel covers the page; its tabs are gone once it steps aside.
fn panel_stepped_aside(h: &Window, l: Lang) {
    assert!(
        !has(h, l.t("Panel tab · ", "Karta panelu · ")),
        "the panel still covers what was opened"
    );
}

fn open_claim(h: &mut Window) {
    palette(h, "C-017");
    expect(h, "Claim tab · C-017@2");
}

fn bottom(h: &mut Window, title: &str) {
    palette(h, &format!("Show panel · {title}"));
    expect(h, &format!("Panel tab · {title}"));
}

#[test]
fn problems() {
    in_both(
        "Needs attention",
        false,
        |h| {
            press(h, Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::M);
            expect(h, "Needs your decision");
        },
        |h, l| {
            tab_to(h, "the row of S013", |node| {
                node.accesskit_node().role() == Role::Button && name(node).contains("S013")
            });
            press(h, Modifiers::NONE, Key::Enter);
            panel_stepped_aside(h, l);
        },
    );
}

#[test]
fn a_panel_asked_for_twice_stays_open() {
    let files = files(false);
    let mut h = window(&files);
    bottom(&mut h, "Needs attention");
    bottom(&mut h, "Check results");
    bottom(&mut h, "Check results");
}

#[test]
fn check_results() {
    in_both(
        "Check results",
        false,
        |h| bottom(h, "Check results"),
        |h, l| {
            let open = l.t("Open sample", "Otwórz próbkę");
            tab_to(h, open, |node| {
                is_control(node) && name(node).starts_with(open)
            });
            press(h, Modifiers::NONE, Key::Enter);
            panel_stepped_aside(h, l);
        },
    );
}

#[test]
fn claim_page() {
    in_both("Claim", false, open_claim, |h, l| {
        tab_and_enter(h, l.t("Start a claim draft", "Zacznij szkic tezy"));
        assert!(!has(h, l.t("History of this claim", "Historia tej tezy")));
    });
}

#[test]
fn comparison_of_versions() {
    in_both(
        "Compare",
        false,
        |h| {
            open_claim(h);
            click(h, "Compare with version 1");
            expect(h, "comparison of versions");
        },
        |h, l| {
            tab_and_enter(h, l.t("Open claim version 2", "Otwórz tezę, wersja 2"));
            assert!(has(h, l.t("History of this claim", "Historia tej tezy")));
        },
    );
}

#[test]
fn narrowing() {
    in_both(
        "Narrowing",
        false,
        |h| {
            open_claim(h);
            click(h, "What if I narrow the claim?");
            expect(h, "What changes if you narrow claim");
        },
        |h, l| {
            tab_and_enter(h, l.t("Start a claim draft", "Zacznij szkic tezy"));
            assert!(!has(
                h,
                l.t(
                    "What changes if you narrow claim",
                    "Co się zmieni, gdy zawęzisz tezę"
                )
            ));
        },
    );
}

#[test]
fn review_of_one_result_by_keyboard_alone() {
    for l in [Lang(false), Lang(true)] {
        let files = files(false);
        let mut h = window(&files);
        palette(&mut h, "Show panel · To review");
        expect(&mut h, "Waiting for your judgement");
        fits(&h, "To review panel");
        h.query_all_by_label_contains("S013")
            .find(is_control)
            .expect("the waiting check")
            .focus();
        settle(&mut h);
        press(&mut h, Modifiers::NONE, Key::Enter);
        expect(&mut h, "Your judgement");
        if l.0 {
            click(&mut h, "PL / EN");
        }
        fits(&h, "Review");

        tab_and_enter(&mut h, l.t("the original data", "oryginalne dane"));
        tab_and_enter(&mut h, l.t("I checked it", "Sprawdziłem(-am) to"));
        tab_and_enter(&mut h, l.t("No mistake found", "Nie znaleziono błędu"));
        tab_to(&mut h, "the reason", |node| {
            node.accesskit_node().role() == Role::MultilineTextInput
        });
        h.event(egui::Event::Text("Above the limit.".into()));
        settle(&mut h);
        tab_and_enter(
            &mut h,
            l.t(
                "Count this result against the claim",
                "Zalicz ten wynik przeciw tezie",
            ),
        );
        expect(
            &mut h,
            l.t(
                "A stored judgement cannot be changed here.",
                "Zapisanej oceny nie można tu zmienić.",
            ),
        );
        settle(&mut h);
        let heading = l.t("Your judgement", "Twoja ocena");
        assert!(
            h.query_all(By::new())
                .any(|node| node.is_focused() && name(&node) == heading),
            "saving the judgement lost the focus"
        );
        fits(&h, "Review, judged");
    }
}

#[test]
fn history() {
    in_both(
        "History",
        false,
        |h| {
            open_claim(h);
            click(h, "History of this claim");
            expect(h, "Back to the claim");
        },
        |h, l| {
            let step = l.t("Step ", "Etap ");
            tab_to(h, "an earlier step", |node| {
                is_control(node) && name(node).starts_with(step)
            });
            press(h, Modifiers::NONE, Key::Enter);
            fits(h, "History at an earlier step");
            tab_and_enter(h, l.t("Back to now", "Wróć do teraz"));
            let heading = l.t("Claim C-017 · history", "Teza C-017 · historia");
            assert!(
                h.query_all(By::new())
                    .any(|node| node.is_focused() && name(&node) == heading),
                "going back to now lost the focus"
            );
            tab_and_enter(h, l.t("Back to the claim", "Wróć do tezy"));
            assert!(has(h, l.t("History of this claim", "Historia tej tezy")));
        },
    );
}

#[test]
fn how_the_window_is_built() {
    in_both(
        "How the window is built",
        false,
        |h| {
            palette(h, "How the window is built");
            expect(h, "Show it on the window");
        },
        |h, l| {
            let show = l.t("Show it on the window", "Pokaż to na oknie");
            tab_and_enter(h, show);
            expect(h, l.t("Parts of the window", "Części okna"));
            press(h, Modifiers::NONE, Key::Enter);
            assert!(!has(h, l.t("Parts of the window", "Części okna")));
            assert!(h
                .query_all(By::new())
                .any(|node| node.is_focused() && name(&node) == show));
        },
    );
}

#[test]
fn help() {
    in_both(
        "Help",
        false,
        |h| {
            press(h, Modifiers::NONE, Key::F1);
            expect(h, "First steps");
        },
        |h, l| {
            tab_and_enter(h, l.t("Open Start", "Otwórz Początek"));
            // Start has the first steps too; only Help explains the words.
            assert!(!has(
                h,
                l.t("What do these words mean?", "Co znaczą te słowa?")
            ));
            expect(h, l.t("First steps", "Pierwsze kroki"));
        },
    );
}

#[test]
fn decisions() {
    in_both(
        "Decisions",
        true,
        |h| bottom(h, "Decisions"),
        |h, l| {
            tab_and_enter(h, l.t("Show pinned sample", "Pokaż przypiętą próbkę"));
            panel_stepped_aside(h, l);
        },
    );
}

#[test]
fn to_do() {
    in_both(
        "To do",
        false,
        |h| bottom(h, "To do"),
        |h, l| {
            tab_and_enter(h, l.t("Show pinned sample", "Pokaż przypiętą próbkę"));
            panel_stepped_aside(h, l);
        },
    );
}

#[test]
fn log() {
    in_both(
        "Log",
        false,
        |h| bottom(h, "Log"),
        |h, l| {
            // A line that leads somewhere is itself the link.
            tab_to(h, "a line of the log that opens", |node| {
                node.accesskit_node().role() == Role::Link && name(node).contains("manifest.json")
            });
            press(h, Modifiers::NONE, Key::Enter);
            panel_stepped_aside(h, l);
        },
    );
}
