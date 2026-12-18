use super::*;
use egui_kittest::kittest::NodeT;
use std::path::PathBuf;

const DRAFT: &str = r#"{
    "formatVersion": 1,
    "framework": "research-boilerplate",
    "labId": "latency-lab",
    "solutionId": "arrival-time",
    "entry": "program",
    "repositories": [
        {"id": "papers", "name": "Protocol and records"},
        {"id": "reports", "name": "Shared measurements"}
    ],
    "nodes": [
        {"id": "program", "name": "Arrival time replication", "kind": "group",
         "children": ["primary", "replica"]},
        {"id": "primary", "name": "Primary laboratory study", "kind": "research",
         "bindings": [{"repo": "papers", "role": "main", "root": "."},
                      {"repo": "reports", "role": "data", "root": "series/a"}]},
        {"id": "replica", "name": "Independent replication", "kind": "research",
         "bindings": [{"repo": "papers", "role": "main", "root": "."},
                      {"repo": "reports", "role": "data", "root": "series/a"}]}
    ]
}"#;

fn key(h: &mut Harness<'_, Wizard>, label: &str) {
    h.get_by_label(label).focus();
    h.run();
    assert!(h.get_by_label(label).is_focused());
    h.key_press(egui::Key::Enter);
    h.run();
}

fn visible_control(
    h: &mut Harness<'_, Wizard>,
    label: &str,
    width: f32,
    role: egui::accesskit::Role,
) {
    let pick = |h: &Harness<'_, Wizard>| {
        h.query_all_by_label(label)
            .any(|node| node.accesskit_node().role() == role)
    };
    assert!(pick(h), "missing control {label}");
    h.query_all_by_label(label)
        .find(|node| node.accesskit_node().role() == role)
        .unwrap()
        .focus();
    h.run();
    let node = h
        .query_all_by_label(label)
        .find(|node| node.accesskit_node().role() == role)
        .unwrap();
    assert!(node.is_focused(), "{label}");
    let rect = node.rect();
    assert!(rect.min.x >= 0. && rect.max.x <= width, "{label}: {rect:?}");
    assert!(rect.min.y >= 0. && rect.max.y <= 760., "{label}: {rect:?}");
}

#[test]
#[ignore = "opt-in wizard PNG exports; requires a usable local wgpu adapter"]
fn render_wizard_authoring_and_review() {
    let storage =
        PathBuf::from(std::env::var_os("LOCALAPPDATA").expect("LOCALAPPDATA is required"))
            .join("pulse");
    std::fs::create_dir_all(&storage).unwrap();
    let output = tempfile::Builder::new()
        .prefix("wizard-visual-")
        .tempdir_in(storage)
        .unwrap()
        .keep();
    println!("wizard renders: {}", output.display());

    for width in [440, 1180] {
        for (locale, l) in [("en", Lang(false)), ("pl", Lang(true))] {
            let wizard = Wizard::new(DRAFT, Mapping::new()).unwrap();
            let mut h = Harness::builder()
                .with_size(egui::vec2(width as f32, 760.))
                .with_theme(egui::Theme::Dark)
                .with_context_setup(theme::apply)
                .with_accessibility_check(true)
                .build_ui_state(
                    move |ui, wizard| {
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            if matches!(wizard.show(ui, l), Some(Action::Review)) {
                                wizard.review().unwrap();
                            }
                        });
                    },
                    wizard,
                );
            key(&mut h, "Primary laboratory study · primary");
            let repositories = h.get_by_label(l.t("Repositories", "Repozytoria")).rect();
            let studies = h
                .get_by_label(l.t("Studies and groups", "Badania i grupy"))
                .rect();
            if width == 440 {
                assert!(repositories.max.y < studies.min.y);
            } else {
                assert!(repositories.max.x < studies.min.x);
                assert!((repositories.min.y - studies.min.y).abs() < 1.);
            }
            visible_control(
                &mut h,
                l.t("Add binding", "Dodaj powiązanie"),
                width as f32,
                egui::accesskit::Role::Button,
            );
            write_png(&mut h, &output, locale, "form", width);

            key(&mut h, l.t("Edit dashboard", "Edytuj pulpit"));
            key(&mut h, l.t("Hide · Tasks", "Ukryj · Zadania"));
            visible_control(
                &mut h,
                l.t(
                    "Move down · Research overview",
                    "Przesuń niżej · Przegląd badania",
                ),
                width as f32,
                egui::accesskit::Role::Button,
            );
            write_png(&mut h, &output, locale, "dashboard", width);
            key(&mut h, l.t("Discard change", "Odrzuć zmianę"));
            key(&mut h, l.t("Experiments", "Eksperymenty"));
            key(&mut h, l.t("Add experiment", "Dodaj eksperyment"));
            key(&mut h, l.t("Authored question", "Pytanie badawcze"));
            key(&mut h, l.t("Authored protocol", "Protokół badawczy"));
            visible_control(
                &mut h,
                l.t("Experiment ID", "ID eksperymentu"),
                width as f32,
                egui::accesskit::Role::TextInput,
            );
            write_png(&mut h, &output, locale, "experiment", width);
            visible_control(
                &mut h,
                l.t("Apply change", "Zastosuj zmianę"),
                width as f32,
                egui::accesskit::Role::Button,
            );
            if width == 440 {
                write_png(&mut h, &output, locale, "experiment-action", width);
            }
            key(&mut h, l.t("Discard change", "Odrzuć zmianę"));
            key(&mut h, l.t("Review structure", "Sprawdź strukturę"));
            h.get_by_label(l.t("Validated structure", "Sprawdzona struktura"));
            write_png(&mut h, &output, locale, "review", width);

            let label = format!("{} · reports", l.t("Local path", "Ścieżka lokalna"));
            visible_control(
                &mut h,
                &label,
                width as f32,
                egui::accesskit::Role::TextInput,
            );
            if width == 440 {
                write_png(&mut h, &output, locale, "review-sources", width);
            }
            visible_control(
                &mut h,
                l.t("Preview without saving", "Podgląd bez zapisu"),
                width as f32,
                egui::accesskit::Role::Button,
            );
        }
    }
}

fn write_png(
    h: &mut Harness<'_, Wizard>,
    output: &std::path::Path,
    locale: &str,
    phase: &str,
    width: u32,
) {
    h.run();
    let image = h.render().expect("wizard wgpu PNG render");
    assert_eq!(image.dimensions(), (width, 760));
    image
        .save(output.join(format!("wizard-{phase}-{locale}-{width}x760.png")))
        .unwrap();
}
