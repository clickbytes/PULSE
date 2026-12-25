use super::*;
use egui_kittest::{kittest::Queryable, Harness};
use pulse::{
    rules::{Claim, Coverage, Dataset, Scope, View},
    solution::experiment::Artifact,
};

fn signed_fixture() -> Experiment {
    let rows = (0..96).map(|i| {
        let id = format!("S-{i:03}");
        let value = f64::from(i - 47);
        let input = SampleInput::Budget {
            latency_ms: f64::from(i),
            limit_ms: 47.,
        };
        (
            id.clone(),
            Sample {
                identity: format!("synthetic/study/D-1@1#{id}"),
                value,
                input,
                exceeds: value > 25.,
            },
        )
    });
    let samples: std::collections::BTreeMap<_, _> = rows.collect();
    let view = |ids: Vec<String>| {
        let coverage = Coverage {
            samples: ids.len(),
            grid_points_declared: None,
            grid_points_in_view: None,
        };
        let exceedances = ids
            .iter()
            .enumerate()
            .filter_map(|(i, id)| samples[id].exceeds.then_some(i))
            .collect();
        let max_abs = ids
            .iter()
            .map(|id| samples[id].value.abs())
            .fold(0., f64::max);
        View {
            ids,
            coverage,
            max_abs,
            exceedances,
        }
    };
    let views = [
        ("all".into(), view(samples.keys().cloned().collect())),
        (
            "subset".into(),
            view(samples.keys().take(17).cloned().collect()),
        ),
    ]
    .into();
    Experiment {
        id: "fixture".into(),
        node: "study".into(),
        repo: "data".into(),
        manifest: Artifact {
            path: "manifest.json".into(),
            hash: "manifest-digest".into(),
        },
        dataset: Artifact {
            path: "values.csv".into(),
            hash: "data-digest".into(),
        },
        history: None,
        evaluation: Evaluation {
            declared_grid: None,
            scope: Scope {
                lab: "synthetic".into(),
                project: "study".into(),
            },
            claim: Claim {
                alias: "C-1".into(),
                revision: 1,
                text: "Sample observations".into(),
            },
            dataset: Dataset {
                alias: "D-1".into(),
                revision: 1,
                sha256: "dataset-hash".into(),
                key: "id".into(),
            },
            method: Method::BudgetV1,
            threshold: 25.,
            samples,
            views,
        },
    }
}

#[test]
fn restored_experiment_page_follows_its_sample_once() {
    let fixture = signed_fixture();
    let cursor = ExperimentFocus {
        id: "fixture".into(),
        view: "all".into(),
        sample: Some("S-084".into()),
        rank: Some(84),
    };
    let mut h = Harness::builder()
        .with_size(egui::vec2(460., 950.))
        .with_context_setup(crate::theme::apply)
        .build_ui_state(
            move |ui, (shown, cursor): &mut (bool, ExperimentFocus)| {
                if *shown {
                    experiment(
                        ui,
                        Lang(false),
                        &fixture,
                        "revision",
                        cursor,
                        false,
                        Place::Card,
                        None,
                    );
                }
            },
            (true, cursor),
        );
    h.run();
    h.get_by_label("3 / 3");
    h.get_by_label("■ S-084 · +37 ms");
    h.get_by_label("Previous").click_accesskit();
    h.run();
    h.run_steps(3);
    h.get_by_label("2 / 3");
    assert!(h.query_by_label("■ S-084 · +37 ms").is_none());
    h.get_by_label("synthetic/study/D-1@1#S-084");

    h.state_mut().0 = false;
    h.run_steps(2);
    h.state_mut().0 = true;
    h.run();
    h.get_by_label("3 / 3");
    h.get_by_label("■ S-084 · +37 ms");

    h.get_by_label("subset · 17").click_accesskit();
    h.run();
    h.get_by_label("Absent from this view · S-084");
    assert!(h.query_by_label("synthetic/study/D-1@1#S-084").is_none());
    h.get_by_label("all · 96").click_accesskit();
    h.run();
    h.get_by_label("3 / 3");
    let row = h.get_by_label("■ S-085 · +38 ms");
    row.focus();
    h.run();
    assert!(h.get_by_label("■ S-085 · +38 ms").is_focused());
    h.key_press(egui::Key::Enter);
    h.run();
    assert_eq!(h.state().1.sample.as_deref(), Some("S-085"));
    h.get_by_label("synthetic/study/D-1@1#S-085");
}

#[test]
fn sample_label_uses_the_monospace_id_font_only_for_the_id() {
    let ctx = egui::Context::default();
    let mut out = ctx.run_ui(Default::default(), |ui| {
        let label = sample_text(ui, "■ ", "S-001", " · -1 ms", theme::ROSE());
        assert_eq!(label.text, "■ S-001 · -1 ms");
        let id = label
            .sections
            .iter()
            .find(|section| {
                &label.text[section.byte_range.start.0..section.byte_range.end.0] == "S-001"
            })
            .unwrap();
        assert_eq!(id.format.font_id, crate::widgets::id_font());
        let value = label.sections.last().unwrap();
        assert_eq!(
            value.format.font_id,
            egui::TextStyle::Body.resolve(ui.style())
        );
    });
    out.textures_delta.clear();
}

#[test]
fn signed_rows_never_collapse_into_vertical_text_at_a_pane_boundary() {
    for width in [298., 405., 556., 760.] {
        let fixture = signed_fixture();
        let mut h = Harness::builder()
            .with_size(egui::vec2(width, 2600.))
            .with_context_setup(crate::theme::apply)
            .build_ui_state(
                move |ui, cursor: &mut ExperimentFocus| {
                    experiment(
                        ui,
                        Lang(false),
                        &fixture,
                        "revision",
                        cursor,
                        false,
                        Place::Card,
                        None,
                    );
                },
                ExperimentFocus {
                    id: "fixture".into(),
                    view: "all".into(),
                    ..Default::default()
                },
            );
        h.run();
        for index in 0..40 {
            let label = format!("S-{index:03} · {} ms", index - 47);
            let rect = h.get_by_label(&label).rect();
            assert!(
                rect.left() >= 0.
                    && rect.right() <= width + 1.
                    && rect.height() <= 42.
                    && rect.width() >= 110.,
                "{width}, {label}, {rect:?}"
            );
        }
    }
}
