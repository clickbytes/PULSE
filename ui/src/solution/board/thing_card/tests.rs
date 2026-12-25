use super::{
    content::{collect, point_line},
    hover::{place, step, Signals, Verdict, Watch, WIDTH},
    *,
};
use crate::{solution::board::workbench::ClaimKey, theme};
use eframe::egui::{accesskit::Role, Id, Pos2, Rect};
use egui_kittest::{kittest::Queryable, Harness};
use pulse::solution::{Mapping, Workspace};
use std::path::Path;

const EN: Lang = Lang(false);
const PL: Lang = Lang(true);

fn seed() -> Workspace {
    load("history.solution.json")
}

fn load(file: &str) -> Workspace {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let example = root.join("docs/examples/experiments");
    let mut mapping: Mapping =
        serde_json::from_slice(&std::fs::read(example.join("local.json")).unwrap()).unwrap();
    for mount in mapping.values_mut() {
        mount.path = root.join(&mount.path);
    }
    Workspace::load(
        std::fs::read_to_string(example.join(file)).unwrap(),
        &mapping,
    )
    .unwrap()
}

fn claim_key(w: &Workspace) -> ClaimKey {
    ClaimKey::new(&w.view.experiments["seed-grid"])
}

#[test]
fn a_claim_card_states_version_status_exact_words_and_connections() {
    let w = seed();
    let card = collect(EN, &w, &TreeTarget::Claim(claim_key(&w)));
    assert_eq!((card.kind, card.id.as_str()), ("Claim", "C-017"));
    assert_eq!(card.version.as_deref(), Some("Version 2"));
    assert_eq!(
        card.status.as_deref(),
        Some("Challenged: a result disagrees")
    );
    assert!(card.warn && !card.described_only);
    assert_eq!(
        card.exact,
        [w.view.experiments["seed-grid"]
            .evaluation
            .claim
            .text
            .clone()]
    );
    assert!(card.links.iter().any(|link| link.contains("F-057")));
}

#[test]
fn a_result_card_says_what_it_disagrees_with_and_that_it_is_only_described() {
    let w = seed();
    let target = TreeTarget::Finding(claim_key(&w), "F-057".into());
    let card = collect(EN, &w, &target);
    assert_eq!((card.kind, card.id.as_str()), ("Result", "F-057"));
    assert_eq!(card.version, None);
    assert_eq!(
        card.status.as_deref(),
        Some("Disagrees with claim C-017, version 2")
    );
    assert!(card.described_only && card.warn);
    let title = card.title.unwrap();
    assert!(title.starts_with("Point S013, view fine: "), "{title}");
    assert!(title.ends_with("over the limit"), "{title}");
    assert_eq!(card.exact, ["S013"]);
    assert_eq!(
        collect(PL, &w, &target).status.as_deref(),
        Some("Nie zgadza się z tezą C-017, wersja 2")
    );
}

#[test]
fn a_question_and_an_experiment_show_their_written_words() {
    let w = seed();
    let question = collect(EN, &w, &TreeTarget::Question("seed-grid".into()));
    assert_eq!(question.id, "Q-grid");
    assert_eq!((question.version, question.status), (None, None));
    assert!(question.exact[0].starts_with("Does evaluating"));
    let experiment = collect(EN, &w, &TreeTarget::Experiment("seed-grid".into()));
    assert_eq!(
        experiment.version.as_deref(),
        Some("Protocol grid-comparison, version 1")
    );
    assert!(experiment.exact[0].starts_with("Compare the coarse"));
    assert!(!has_card(&TreeTarget::Lab));
}

#[test]
fn a_named_claim_shows_its_name_and_plain_summary() {
    let w = load("named.solution.json");
    let card = collect(EN, &w, &TreeTarget::Claim(claim_key(&w)));
    assert_eq!(card.name.as_deref(), Some("Follows exp(s) within 0.2%"));
    assert_eq!(card.id, "C-017");
    assert!(card.summary.unwrap().contains("0.2% away"));
    assert_eq!(card.written_for, None);
}

fn row_rect(x: f32, y: f32) -> Rect {
    Rect::from_min_size(egui::pos2(x, y), egui::vec2(220.0, 24.0))
}

#[test]
fn the_card_never_covers_its_row() {
    let screen = Rect::from_min_size(Pos2::ZERO, egui::vec2(1280.0, 800.0));
    let narrow = Rect::from_min_size(Pos2::ZERO, egui::vec2(390.0, 700.0));
    for (screen, row) in [
        (screen, row_rect(10.0, 40.0)),
        (screen, row_rect(10.0, 770.0)),
        (screen, row_rect(1050.0, 300.0)),
        (narrow, row_rect(10.0, 40.0)),
        (narrow, row_rect(10.0, 660.0)),
    ] {
        for wanted in [0.0, 200.0, 600.0] {
            let size = egui::vec2(WIDTH, wanted);
            let (at, height) = place(screen, row, size);
            let size = egui::vec2(WIDTH, wanted.min(height));
            let card = Rect::from_min_size(at, size);
            assert!(!card.intersects(row), "{row:?} {wanted}: {card:?}");
            assert!(screen.expand(0.5).contains_rect(card) || wanted == 0.0);
        }
    }
}

fn signals(id: u64, now: f64, pass: u64) -> Signals {
    Signals {
        row: Id::unique(id),
        rect: row_rect(10.0, id as f32 * 30.0),
        hover: true,
        focus: false,
        in_card: false,
        activated: false,
        moving: false,
        pressed: false,
        escape: false,
        now,
        pass,
    }
}

#[test]
fn it_opens_after_a_rest_and_not_while_scrolling_or_dragging() {
    let mut watch = Watch::default();
    assert!(matches!(
        step(&mut watch, signals(1, 0.0, 1)),
        Verdict::Wait(_)
    ));
    let moving = Signals {
        moving: true,
        ..signals(1, 0.6, 2)
    };
    assert_eq!(step(&mut watch, moving), Verdict::Shut);
    assert!(matches!(
        step(&mut watch, signals(1, 0.7, 3)),
        Verdict::Wait(_)
    ));
    assert_eq!(step(&mut watch, signals(1, 1.3, 4)), Verdict::Open);
}

#[test]
fn escape_keeps_it_shut_until_the_row_is_left() {
    let mut watch = Watch::default();
    let focused = |now, pass| Signals {
        hover: false,
        focus: true,
        ..signals(1, now, pass)
    };
    step(&mut watch, focused(0.0, 1));
    assert_eq!(step(&mut watch, focused(0.6, 2)), Verdict::Open);
    let escape = Signals {
        focus: false,
        escape: true,
        ..focused(0.7, 3)
    };
    assert_eq!(
        step(&mut watch, escape),
        Verdict::Dismissed { refocus: true }
    );
    assert_eq!(step(&mut watch, focused(2.0, 4)), Verdict::Shut);
    let away = Signals {
        focus: false,
        ..focused(2.1, 5)
    };
    assert_eq!(step(&mut watch, away), Verdict::Shut);
    assert!(matches!(
        step(&mut watch, focused(2.2, 6)),
        Verdict::Wait(_)
    ));
}

#[test]
fn leaving_closes_after_a_grace_time_for_reaching_the_card() {
    let mut watch = Watch::default();
    step(&mut watch, signals(1, 0.0, 1));
    step(&mut watch, signals(1, 0.6, 2));
    let away = |now, pass| Signals {
        hover: false,
        ..signals(1, now, pass)
    };
    assert_eq!(step(&mut watch, away(0.7, 3)), Verdict::Open);
    assert_eq!(step(&mut watch, away(1.1, 4)), Verdict::Shut);
}

#[test]
fn keyboard_focus_opens_the_card_and_escape_returns_to_the_row() {
    let w = seed();
    let target = TreeTarget::Claim(claim_key(&w));
    let mut h = Harness::builder()
        .with_context_setup(theme::apply)
        .with_size(egui::vec2(900.0, 700.0))
        .with_step_dt(0.25)
        .build_ui(move |ui| {
            let row = ui.button("row C-017");
            attach(ui, EN, &w, &row, &target);
        });
    h.get_by_label("row C-017").focus();
    h.run_steps(8);
    h.get_by_role_and_label(Role::Link, "Open this page");
    h.get_by_label("Exact words");
    h.key_press(egui::Key::Escape);
    h.run_steps(4);
    assert!(h.query_by_label("Exact words").is_none());
    assert!(h.get_by_label("row C-017").is_focused());
}

#[test]
fn a_time_within_its_budget_says_how_far_under_it_is() {
    let w = seed();
    let experiment = &w.view.experiments["synapse-budget"];
    assert_eq!(
        point_line(EN, experiment, "all", Some("S013")),
        "Point S013, view all: 4 ms against a budget of 5 ms, 1 ms under budget, within the limit"
    );
    assert_eq!(
        point_line(EN, experiment, "all", Some("S002")),
        "Point S002, view all: 16 ms against a budget of 12 ms, 4 ms over budget, over the limit"
    );
    assert!(point_line(PL, experiment, "all", Some("S013")).contains("1 ms poniżej budżetu"));
}

#[test]
fn the_card_is_read_once_per_opening() {
    let w = seed();
    let target = TreeTarget::Claim(claim_key(&w));
    let mut h = Harness::builder()
        .with_context_setup(theme::apply)
        .with_size(egui::vec2(900.0, 700.0))
        .with_step_dt(0.25)
        .build_ui_state(
            move |ui, w: &mut Workspace| {
                let row = ui.button("row C-017");
                attach(ui, EN, w, &row, &target);
                let _ = ui.button("elsewhere");
            },
            w,
        );
    h.get_by_label("row C-017").focus();
    h.run_steps(8);
    h.get_by_label("Exact words");
    let experiment = h.state_mut().view.experiments.get_mut("seed-grid").unwrap();
    experiment.evaluation.claim.text = "Rewritten".into();
    h.run_steps(4);
    assert!(
        h.query_by_label("Rewritten").is_none(),
        "read again while open"
    );
    h.get_by_label("elsewhere").focus();
    h.run_steps(8);
    assert!(h.query_by_label("Exact words").is_none());
    h.get_by_label("row C-017").focus();
    h.run_steps(8);
    h.get_by_label("Rewritten");
}
