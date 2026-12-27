use super::*;
use crate::{solution::testkit, PulseApp};
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness,
};
use pulse::solution::{Mapping, Workspace};
use std::path::Path;

fn demo() -> Workspace {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let examples = root.join("docs/examples/experiments");
    let mut mapping: Mapping =
        serde_json::from_slice(&std::fs::read(examples.join("local.json")).unwrap()).unwrap();
    for entry in mapping.values_mut() {
        entry.path = root.join(&entry.path);
    }
    Workspace::load(
        std::fs::read_to_string(examples.join("history.solution.json")).unwrap(),
        &mapping,
    )
    .unwrap()
}

fn claim_of(w: &Workspace, experiment: &str) -> Summary {
    let key = ClaimKey::new(&w.view.experiments[experiment]);
    summary(w, None, &key).unwrap()
}

#[test]
fn seed_claim_shows_its_wording_status_and_both_results() {
    let w = demo();
    let s = claim_of(&w, "seed-grid");
    assert_eq!((s.alias.as_str(), s.revision), ("C-017", 2));
    assert_eq!(
        s.statement,
        "For |s| <= 0.02 absolute relative error against exp(s) is at most 0.2%."
    );
    assert_eq!(s.history, History::Listed);
    let step = s.step.as_ref().unwrap();
    assert_eq!(
        (step.id.as_str(), step.status.as_str()),
        ("R-041", "Contested")
    );
    assert_eq!(s.since.as_deref(), Some("R-023"));
    assert_eq!(s.scope.as_deref(), Some("entire restricted interval"));
    assert!(s.disagrees());
    let findings: Vec<_> = s
        .findings
        .iter()
        .map(|f| {
            (
                f.relation.finding.as_str(),
                f.relation.role.as_str(),
                f.relation.qualification.as_str(),
                f.points,
                f.of,
            )
        })
        .collect();
    assert_eq!(
        findings,
        [
            ("F-042", "supports", "sampled subset only", 9, Some(17)),
            ("F-057", "challenges", "S013", 17, Some(17)),
        ]
    );
    assert_eq!(s.no_separate, Some(Unconfirmed::SameAsDisagreeing));
}

#[test]
fn seed_claim_says_what_it_rests_on_and_what_is_not_recorded() {
    let w = demo();
    let s = claim_of(&w, "seed-grid");
    assert_eq!(s.previous, Some(1));
    assert_eq!(s.changed_after.as_deref(), Some("R-019"));
    assert_eq!(
        (s.dataset.as_str(), s.dataset_revision, s.rows),
        ("D-031", 1, 17)
    );
    assert_eq!(s.dataset_file, "seed-data/seed.csv");
    let [(id, value)] = s.over.as_slice() else {
        panic!("one point over the limit, got {:?}", s.over);
    };
    assert_eq!(id, "S013");
    assert!(*value > s.threshold);
    let over: Vec<_> = s.views.iter().map(|v| (v.name.as_str(), v.over)).collect();
    assert_eq!(over, [("coarse", 0), ("fine", 1)]);
    assert_eq!(
        s.tests,
        [("H-03".to_owned(), "one observable only".to_owned(), false)]
    );
    assert_eq!(s.checks, None);
    assert!(!s.other_wording);
}

#[test]
fn claim_without_history_invents_no_status_scope_or_results() {
    let w = demo();
    let key = ClaimKey::new(&w.view.experiments["synapse-budget"]);
    let s = summary(&w, Some(&[]), &key).unwrap();
    assert_eq!(s.history, History::Missing);
    assert!(s.step.is_none() && s.since.is_none() && s.scope.is_none());
    assert!(s.findings.is_empty() && s.no_separate.is_none());
    assert!(s.changed_after.is_none());
    assert_eq!(s.checks, Some((0, 0)));
}

#[test]
fn one_supporting_result_is_never_a_separate_confirmation() {
    let row = |role: &str, run: &str| Finding {
        relation: Relation {
            finding: format!("F-{run}"),
            role: role.into(),
            qualification: String::new(),
        },
        run: run.into(),
        view: "fine".into(),
        points: 1,
        of: None,
        shared_with: None,
    };
    assert_eq!(
        unconfirmed(&[row("supports", "a")]),
        Some(Unconfirmed::OneResult)
    );
    assert_eq!(
        unconfirmed(&[row("supports", "a"), row("supports", "b")]),
        None
    );
    let mut same = row("supports", "b");
    same.shared_with = Some("a".into());
    assert_eq!(
        unconfirmed(&[row("supports", "a"), same]),
        Some(Unconfirmed::SameData)
    );
    assert_eq!(unconfirmed(&[row("challenges", "a")]), None);
}

#[test]
fn claim_name_is_matched_as_a_whole_word() {
    assert!(names("Supports C-017, see notes", "C-017"));
    assert!(!names("Supports C-0170 only", "C-017"));
}

/// The window on the claim page, wide enough for the strip to stand on one line.
fn claim_window() -> Harness<'static, PulseApp> {
    window_on(demo())
}

fn window_on(w: Workspace) -> Harness<'static, PulseApp> {
    let key = ClaimKey::new(&w.view.experiments["seed-grid"]);
    let mut app = PulseApp::new(None);
    let studio = &mut app.model.solution;
    studio.active = true;
    studio.install(Box::new(w), false);
    let mut h = Harness::builder()
        .with_size(egui::vec2(2200., 1200.))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(20)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    testkit::settle(&mut h);
    let workbench = &mut h.state_mut().model.solution.workbench;
    workbench.open(Page::Claim(key), None);
    h.run();
    h
}

/// The node on the page whose words are exactly `words`.
fn on_page(h: &Harness<'static, PulseApp>, words: &str) -> egui::Rect {
    let foot = h.ctx.content_rect().bottom() - crate::solution::look::status_bar::height();
    let found: Vec<_> = h
        .query_all_by_label(words)
        .map(|node| node.rect())
        // Not the status bar, the tree at the left or the Details panel on the right.
        .filter(|rect| {
            rect.center().y < foot && rect.left() > 300.0 && rect.right() < 2200.0 - 315.0
        })
        .collect();
    let [rect] = found.as_slice() else {
        panic!("\"{words}\" once on the page, got {found:?}");
    };
    *rect
}

fn heading(h: &Harness<'static, PulseApp>, words: &str) -> egui::Rect {
    h.query_all_by_role_and_label(egui::accesskit::Role::Heading, words)
        .map(|node| node.rect())
        .next()
        .unwrap_or_else(|| panic!("heading \"{words}\""))
}

#[test]
fn the_parts_of_the_page_follow_the_mockup_order() {
    let h = claim_window();
    let parts: Vec<_> = crate::solution::board::page_sections::list(&h.ctx)
        .into_iter()
        .map(|part| part.title)
        .collect();
    assert_eq!(
        parts,
        [
            "What it says",
            "How it is tested",
            "For and against",
            "Limits",
            "Where it is used",
            "References",
        ]
    );
    // The references stand beside the text in a window this wide.
    let tops: Vec<_> = parts[..5]
        .iter()
        .map(|part| heading(&h, part).top())
        .collect();
    assert!(tops.is_sorted(), "{tops:?}");
}

/// The main action stands on the line of the state, the quiet ones under it, all above the
/// summary and the first section.
#[test]
fn the_actions_stand_above_the_first_card() {
    let h = claim_window();
    let state = on_page(&h, "Challenged: a result disagrees");
    let main = on_page(&h, "Start a claim draft");
    assert!(
        (main.center().y - state.center().y).abs() < 4.0 && main.left() > state.right(),
        "{main:?} {state:?}"
    );
    let summary = h
        .query_all_by_label_contains("Summary.")
        .map(|node| node.rect())
        .next()
        .expect("the summary");
    let first = heading(&h, "What it says");
    for words in [
        "Compare with version 1",
        "History of this claim",
        "Where is this used?",
        "What if I narrow the claim?",
    ] {
        let action = on_page(&h, words);
        assert!(
            action.top() >= main.bottom(),
            "{words}: {action:?} {main:?}"
        );
        assert!(action.bottom() <= summary.top(), "{words}: {action:?}");
    }
    assert!(summary.bottom() <= first.top(), "{summary:?} {first:?}");
}

/// The code of the claim opens the page: the first line of the head, at the left edge of the title.
#[test]
fn the_code_of_the_claim_ends_the_head_strip() {
    let h = claim_window();
    let code = on_page(&h, "Claim C-017, version 2");
    let since = on_page(&h, "\u{b7} current since step R-023");
    let title = heading(&h, &claim_of(&demo(), "seed-grid").statement);
    assert!(code.bottom() <= title.top(), "{code:?} {title:?}");
    assert!(title.top() - code.bottom() < 24.0, "{code:?} {title:?}");
    assert!(
        (code.left() - title.left()).abs() < 1.0,
        "{code:?} {title:?}"
    );
    assert!(
        (code.center().y - since.center().y).abs() < 1.0 && since.left() > code.right(),
        "{code:?} {since:?}"
    );
}

/// The page alone, in a room of `width`, for a summary made to say other things.
fn page_of(s: Summary, l: Lang, width: f32) -> Harness<'static, ()> {
    let w = demo();
    let key = ClaimKey::new(&w.view.experiments[&s.experiment]);
    let mut h = Harness::builder()
        .with_size(egui::vec2(width, 3200.))
        .with_context_setup(crate::theme::apply)
        .build_ui(move |ui| {
            let named = mentions(&w, &s.node, &s.alias);
            let drawn = drawing(&w, &key);
            view::page(ui, l, &w, &key, &s, &named, drawn.as_ref(), |_| {});
        });
    h.run();
    h
}

fn said(h: &Harness<'static, ()>, words: &str) -> bool {
    h.query_all_by_label_contains(words).next().is_some()
}

fn inside(h: &Harness<'static, ()>, words: &str, width: f32) {
    for node in h.query_all_by_label_contains(words) {
        let rect = node.rect();
        assert!(rect.right() <= width, "{words}: {rect:?} at {width}");
    }
}

#[test]
fn the_summary_says_only_what_the_records_hold() {
    let w = demo();
    let text = view::summary_text(Lang(false), &claim_of(&w, "seed-grid")).words();
    assert_eq!(
        text,
        "Summary. PULSE calculates that point S013 is over the limit (+0.34% against 0.2%). \
         Result F-057 disagrees. The only supporting result, F-042, covers 9 of 17 grid points. \
         Each supporting result uses the same input data as a disagreeing one, so they are not \
         separate confirmations. No check database is open, so a judgement cannot be shown."
    );
    let key = ClaimKey::new(&w.view.experiments["synapse-budget"]);
    let none = summary(&w, None, &key).unwrap();
    let text = view::summary_text(Lang(false), &none).words();
    assert!(
        text.starts_with("Summary. This experiment has no history file, so no status is written"),
        "{text}"
    );
    assert!(
        !text.contains("Result") && !text.contains("finding"),
        "{text}"
    );
}

#[test]
fn a_claim_without_history_still_has_every_section() {
    let w = demo();
    let key = ClaimKey::new(&w.view.experiments["synapse-budget"]);
    for l in [Lang(false), Lang(true)] {
        let h = page_of(summary(&w, Some(&[]), &key).unwrap(), l, 800.);
        for words in [
            l.t("No status written down", "Nie zapisano stanu"),
            l.t("What it says", "Co mówi"),
            l.t("Where it is used", "Gdzie jest użyta"),
            l.t(
                "No findings linked to this revision",
                "Brak wyników powiązanych",
            ),
            l.t(
                "No local check of this version",
                "Nie zapisano lokalnego sprawdzenia",
            ),
        ] {
            assert!(said(&h, words), "{words}");
        }
        assert!(!said(&h, l.t("current since step", "obowiązuje od etapu")));
    }
}

#[test]
fn one_result_alone_reads_as_a_whole_sentence() {
    let w = demo();
    let mut s = claim_of(&w, "seed-grid");
    s.findings.retain(|f| f.relation.role == "supports");
    s.no_separate = unconfirmed(&s.findings);
    let text = view::summary_text(Lang(false), &s).words();
    assert!(!text.contains("disagrees"), "{text}");
    assert!(
        text.contains("Only one result speaks for the claim"),
        "{text}"
    );
    let polish = view::summary_text(Lang(true), &s).words();
    assert!(
        polish.contains("Jedyny wynik za tezą, F-042, obejmuje"),
        "{polish}"
    );
}

#[test]
fn several_points_over_the_limit_are_counted_and_three_named() {
    let w = demo();
    let mut s = claim_of(&w, "seed-grid");
    s.over = (1..=5).map(|n| (format!("S00{n}"), 0.5)).collect();
    let text = view::summary_text(Lang(false), &s).words();
    assert!(
        text.contains("PULSE calculates points over the limit of 0.2%: 5 of 17."),
        "{text}"
    );
    let h = page_of(s, Lang(false), 800.);
    assert!(said(&h, "PULSE calculates point S003"));
    assert!(!said(&h, "PULSE calculates point S004"));
    assert!(said(&h, "More points over the limit: 2."));
}

#[test]
fn a_long_statement_stays_inside_a_narrow_page() {
    let w = demo();
    let mut s = claim_of(&w, "seed-grid");
    s.statement =
        "For every input of the declared range the relative error stays small. ".repeat(12);
    s.scope = Some("the whole declared range, at every measured and unmeasured point ".repeat(6));
    let h = page_of(s, Lang(false), 420.);
    for words in [
        "For every input",
        "the whole declared range",
        "Start a claim draft",
    ] {
        assert!(said(&h, words), "{words}");
        inside(&h, words, 420.);
    }
}

#[test]
fn back_from_a_result_returns_to_the_link_in_the_sentence() {
    let mut h = claim_window();
    let link = |h: &Harness<'static, PulseApp>, at: usize| {
        h.query_all_by_role_and_label(egui::accesskit::Role::Link, "F-057")
            .filter(|node| node.rect().left() > 300.0 && node.rect().right() < 2200.0 - 315.0)
            .nth(at)
            .map(|node| (node.rect(), node.is_focused()))
            .expect("the link")
    };
    // The one in the summary, and the one in the list of references.
    for at in [0, 2] {
        h.query_all_by_role_and_label(egui::accesskit::Role::Link, "F-057")
            .filter(|node| node.rect().left() > 300.0 && node.rect().right() < 2200.0 - 315.0)
            .nth(at)
            .expect("the link")
            .focus();
        h.run();
        h.key_press(egui::Key::Enter);
        h.run();
        assert!(h.query_all_by_label_contains("Summary.").next().is_none());
        h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowLeft);
        h.run();
        assert!(link(&h, at).1, "link {at} has not the focus again");
    }
}

/// The demo holds no record that names the claim, so these are written into it.
#[test]
fn records_that_name_the_claim_are_references_with_a_card_and_pages() {
    let mut w = demo();
    for n in 0..45 {
        let id = format!("notes/N-{n:02}.md");
        let document = pulse::solution::Document {
            node: "seed".into(),
            repo: "seed-data".into(),
            path: id.clone(),
            id: id.clone(),
            kind: "markdown".into(),
            fields: Default::default(),
            raw: "It rests on C-017.".into(),
            links: Default::default(),
            measurement: None,
        };
        w.view
            .documents
            .insert(format!("demo/seed/seed-data/{id}"), document);
    }
    let mut h = window_on(w);
    let link = egui::accesskit::Role::Link;
    h.get_by_role_and_label(link, "notes/N-39.md");
    assert!(h.query_by_role_and_label(link, "notes/N-40.md").is_none());
    h.get_by_label("1 / 2");
    h.get_by_role_and_label(link, "notes/N-00.md").focus();
    h.run_steps(60);
    h.get_by_role_and_label(link, "Open this page");
    h.key_press(egui::Key::Escape);
    h.run_steps(8);
    h.get_by_label("Next").focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    h.get_by_label("2 / 2");
    h.get_by_role_and_label(link, "notes/N-44.md");
    assert!(h.query_by_role_and_label(link, "notes/N-00.md").is_none());
}

#[test]
fn quick_look_opens_from_a_link_in_a_sentence() {
    let mut h = claim_window();
    let link = egui::accesskit::Role::Link;
    h.query_all_by_role_and_label(link, "F-057")
        .find(|node| node.rect().left() > 300.0 && node.rect().right() < 2200.0 - 315.0)
        .expect("the link in the summary")
        .focus();
    h.run_steps(60);
    // The card offers it; then the preview of the result is open beside the page.
    h.get_by_role_and_label(link, "Quick look").click();
    h.run_steps(8);
    assert!(h
        .query_all_by_role_and_label(link, "Quick look")
        .next()
        .is_none());
    assert!(h.query_all_by_label("Quick look").next().is_some());
    assert!(h.query_all_by_label_contains("Summary.").next().is_some());
}

#[test]
fn back_from_a_result_returns_to_the_row_of_the_table() {
    let mut h = claim_window();
    // A row of the table is a link named by its cells.
    let row = |h: &Harness<'static, PulseApp>| {
        h.query_all_by_label_contains("F-057 \u{b7} ")
            .next()
            .map(|node| node.is_focused())
    };
    h.query_all_by_label_contains("F-057 \u{b7} ")
        .next()
        .expect("the row")
        .focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    assert!(h.query_all_by_label_contains("Summary.").next().is_none());
    h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowLeft);
    h.run();
    assert_eq!(row(&h), Some(true));
}

/// The window as the program draws it, on the claim page: the harness alone puts 8 px around a ui.
/// It is tall, so that the whole page is in sight.
fn whole_window(width: f32) -> Harness<'static, PulseApp> {
    let w = demo();
    let key = ClaimKey::new(&w.view.experiments["seed-grid"]);
    let mut app = PulseApp::new(None);
    let studio = &mut app.model.solution;
    studio.active = true;
    studio.install(Box::new(w), false);
    let mut h = Harness::builder()
        .with_size(egui::vec2(width, 3600.0))
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(20)
        .with_accessibility_check(false)
        .build_ui_state(
            |ui, app: &mut PulseApp| {
                let rect = ui.ctx().content_rect();
                let mut window = ui.new_child(egui::UiBuilder::new().max_rect(rect));
                window.set_clip_rect(rect);
                app.draw(&mut window);
            },
            app,
        );
    testkit::settle(&mut h);
    let workbench = &mut h.state_mut().model.solution.workbench;
    workbench.open(Page::Claim(key), None);
    h.run();
    h
}

#[test]
fn the_claim_page_of_the_window_breaks_no_rule_in_the_readable_theme() {
    use crate::solution::look::layout_rules::{check, keyboard};
    crate::theme::with_local(crate::theme::readable(), || {
        // The mockup's windows, with both side panels open.
        for width in [1440.0, 1920.0] {
            let mut h = whole_window(width);
            // The room of the pages: between the two sides, under the tabs, over the bottom panel.
            let page = egui::Rect::from_min_max(
                egui::pos2(364.0, 72.0),
                egui::pos2(width - 320.0, 3600.0 - 260.0),
            );
            let title = heading(&h, &claim_of(&demo(), "seed-grid").statement);
            assert!(
                title.left() > page.left() && title.right() < page.right(),
                "{width}: {title:?}"
            );
            let mut found = check(&h, page);
            found.extend(keyboard(&mut h));
            let found: Vec<_> = found
                .iter()
                .filter(|violation| page.contains(violation.rect.center()))
                .map(ToString::to_string)
                .collect();
            assert!(found.is_empty(), "width {width}\n{}", found.join("\n"));
        }
    });
}

/// With the margin of a document alone, the references have room beside the text at 1920.
#[test]
fn the_references_stand_beside_the_text_at_1920() {
    crate::theme::with_local(crate::theme::readable(), || {
        for (width, beside) in [(1440.0, false), (1920.0, true)] {
            let h = whole_window(width);
            let text = heading(&h, "What it says");
            let references = heading(&h, "References");
            assert_eq!(
                references.left() > text.left() + 700.0,
                beside,
                "{width}: {references:?} {text:?}"
            );
        }
    });
}

/// The drawing is walked with the arrows; Enter opens the page of the point, and back returns to it.
#[test]
fn a_point_of_the_drawing_opens_its_page_and_back_returns() {
    let mut h = claim_window();
    let name = "Difference from exp(s) at each point";
    let drawing = egui::accesskit::Role::Slider;
    h.get_by_role_and_label(drawing, name).focus();
    h.run();
    h.key_press(egui::Key::ArrowRight);
    h.run();
    h.key_press(egui::Key::Enter);
    h.run_steps(8);
    assert!(h.query_all_by_label_contains("Summary.").next().is_none());
    h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowLeft);
    h.run_steps(8);
    assert!(h.get_by_role_and_label(drawing, name).is_focused());
}

/// The three answers about a judgement: no database, none written down, and some.
#[test]
fn the_summary_says_whether_anybody_has_judged_this_version() {
    let w = demo();
    let mut s = claim_of(&w, "seed-grid");
    let mut said = |judgements| {
        s.judgements = judgements;
        view::summary_text(Lang(false), &s).words()
    };
    assert!(said(None).ends_with("No check database is open, so a judgement cannot be shown."));
    assert!(said(Some(0)).ends_with("Nobody has written down a judgement of version 2."));
    assert!(said(Some(1)).ends_with("It is about one point, not the whole claim."));
    assert!(
        said(Some(3)).contains("Judgements of version 2 written down: 3. Each is about one point")
    );
}

/// Without a check that waits, the head fills no button; with one, the filled button is "Judge"
/// and it leads to the review of that check.
#[test]
fn the_filled_button_is_the_judgement_that_waits() {
    let w = demo();
    let h = page_of(claim_of(&w, "seed-grid"), Lang(false), 800.);
    assert!(h.query_by_label("Judge").is_none());
    let mut s = claim_of(&w, "seed-grid");
    s.waiting = Some(ReviewKey {
        node: "seed".into(),
        task: "task".into(),
        attempt: "attempt".into(),
        finding: "finding".into(),
        sample: "S013".into(),
    });
    let h = page_of(s, Lang(false), 800.);
    h.get_by_label("Judge");
    h.get_by_label("Start a claim draft");
}

/// Section 1 tells the current version once, earlier ones in a sentence each, with words of the
/// file in quotation marks of the page's language; section 4 names the results that share data.
#[test]
fn versions_are_told_once_and_file_words_are_quoted() {
    let w = demo();
    let h = page_of(claim_of(&w, "seed-grid"), Lang(false), 800.);
    for words in [
        "Claim version 2 applies to: \u{201c}entire restricted interval\u{201d}, since step R-023.",
        "Claim version 1: \u{201c}sampled points\u{201d}, from step R-014.",
        "disagrees: \u{201c}S013\u{201d}.",
        "It tests H-03: \u{201c}one observable only\u{201d}.",
        "F-042 and F-057 use the same input data.",
    ] {
        assert!(said(&h, words), "{words}");
    }
    assert_eq!(
        h.query_all_by_label_contains("entire restricted interval")
            .count(),
        1
    );
    assert!(!said(&h, "Steps listed in the history file"));
    let h = page_of(claim_of(&w, "seed-grid"), Lang(true), 800.);
    assert!(said(&h, "\u{201e}entire restricted interval\u{201d}"));
}

#[test]
fn the_step_count_is_a_hint_of_the_history_link() {
    let w = demo();
    let h = page_of(claim_of(&w, "seed-grid"), Lang(false), 800.);
    let link = h.get_by_label("History of this claim");
    let description = link.accesskit_node().description();
    assert!(description.is_some_and(|words| words.starts_with("Steps listed in the history file:")));
}

/// The fingerprints wait under a head that the keyboard opens.
#[test]
fn files_and_fingerprints_are_folded_until_the_keyboard_opens_them() {
    let w = demo();
    let mut h = page_of(claim_of(&w, "seed-grid"), Lang(false), 800.);
    assert!(h.query_by_label("SHA-256").is_none());
    h.get_by_label("Files and fingerprints").focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    h.get_by_label("SHA-256");
    h.get_by_label("Source revision");
}
