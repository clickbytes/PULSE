use super::*;
use crate::{solution::testkit, PulseApp};
use egui_kittest::{kittest::Queryable, Harness};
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
    let w = demo();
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
            "Where it applies",
            "How it is tested",
            "Assumptions",
            "For and against",
            "Versions",
        ]
    );
    // These cards are no parts of the list, and are still on the page.
    for card in [
        "Why it says “Challenged”",
        "For and against · declared findings",
        "What it rests on",
        "Where it is used",
    ] {
        assert!(h.query_all_by_label(card).next().is_some(), "{card}");
    }
}

#[test]
fn the_actions_stand_above_the_first_card() {
    let h = claim_window();
    let action = h.get_by_label("Compare with version 1").rect();
    let card = h
        .query_all_by_label("Where it applies")
        .map(|node| node.rect())
        .filter(|rect| rect.left() >= action.left() - 5.0)
        .min_by(|a, b| a.top().total_cmp(&b.top()))
        .expect("the card title");
    assert!(action.bottom() <= card.top(), "{action:?} {card:?}");
}

#[test]
fn the_code_of_the_claim_stands_under_the_head_strip() {
    let h = claim_window();
    let foot = h.ctx.content_rect().bottom() - crate::solution::look::status_bar::HEIGHT;
    let lead = h
        .query_all_by_label("Claim C-017, version 2")
        .map(|node| node.rect())
        .find(|rect| rect.center().y < foot)
        .expect("the start of the strip");
    let words = &claim_of(&demo(), "seed-grid").statement;
    let statement = h
        .query_all_by_label(words)
        .map(|node| node.rect())
        .filter(|rect| rect.top() > lead.top() && rect.left() < 2200.0 - 315.0)
        .min_by(|a, b| a.top().total_cmp(&b.top()))
        .expect("the statement");
    let codes: Vec<_> = h
        .query_all_by_label("C-017")
        .map(|node| node.rect())
        // The Details panel on the right is not part of the page.
        .filter(|rect| rect.left() >= lead.left() && rect.right() < 2200.0 - 315.0)
        .filter(|rect| rect.center().y > lead.top() - 8.0 && rect.center().y < statement.top())
        .collect();
    let [code] = codes.as_slice() else {
        panic!("one code above the statement, got {codes:?}");
    };
    assert!(
        code.top() >= lead.bottom() - 1.0,
        "{code:?} is not below {lead:?}"
    );
    assert!(
        (code.left() - lead.left()).abs() < 4.0,
        "{code:?} is not left-aligned with {lead:?}"
    );
}
