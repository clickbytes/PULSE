use super::*;
use crate::{solution::testkit::settle, PulseApp};
use egui_kittest::{kittest::Queryable, Harness};

fn example() -> Box<SolutionView> {
    let mut map: Mapping = serde_json::from_str(include_str!(
        "../../../../docs/examples/experiments/local.json"
    ))
    .unwrap();
    for m in map.values_mut() {
        m.path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join(&m.path);
    }
    Box::new(
        Workspace::load(
            include_str!("../../../../docs/examples/experiments/annotated.solution.json").into(),
            &map,
        )
        .unwrap(),
    )
}
#[test]
fn shared_rows_are_not_distinct_runs_and_the_exceedance_opens_its_exact_view() {
    let mut app = PulseApp::new(None);
    let s = &mut app.model.solution;
    s.active = true;
    s.install(example(), false);
    let mut h = Harness::builder()
        .with_size(egui::vec2(740., 840.))
        .with_accessibility_check(true)
        .with_max_steps(45)
        .build_ui_state(|ui, a: &mut PulseApp| a.draw(ui), app);
    h.run();
    let press = |h: &mut Harness<'_, PulseApp>, label: &str| {
        h.get_by_label(label).focus();
        h.run();
        h.key_press(egui::Key::Enter);
        settle(h);
    };
    press(&mut h, "Show protocol and coverage");
    h.get_by_label("Shared rows · 9 / 17");
    h.get_by_label("9 / 17 rows · 0 over limit");
    h.get_by_label("17 / 17 rows · 1 over limit");
    h.get_by_label("spacing 0.005");
    h.get_by_label("spacing 0.0025");
    press(&mut h, "Inspect · fine · S013");
    let selection = h
        .state()
        .model
        .solution
        .nav
        .current
        .experiment
        .as_ref()
        .unwrap();
    assert_eq!(selection.view, "fine");
    assert_eq!(selection.visible_sample(), Some("S013"));
    press(&mut h, "SYNAPSE · synapse-budget");
    assert!(h.query_by_label("Shared rows · 9 / 17").is_none());
    press(&mut h, "Show protocol and coverage");
    h.get_by_label("3 / 3 rows · 1 over limit");
    h.get_by_label("Inspect · all · S002");
    assert!(h.query_by_label("Inspect · fine · S013").is_none());
    h.state_mut().model.solution.install(example(), false);
    h.run();
    assert!(h.state().model.solution.lineage.report.is_none());
}
