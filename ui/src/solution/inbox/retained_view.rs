//! Present a finding's input pins and one explicitly chosen reconstruction.
use super::*;
use pulse::verification::{
    retained::{InputReport, InputStatus, Report, Target},
    CheckResult, Observation,
};
use widgets::{card, identifier, paired};

pub(super) fn show(ui: &mut Ui, l: Lang, report: &Report) {
    ui.push_id(
        (
            "retained-evidence",
            &report.session,
            &report.manifest_hash,
            &report.primary.expected.hash,
            &report.data.expected.hash,
        ),
        |ui| {
            ui.strong(l.t("Retained evidence", "Zachowane dowody"));
            identifier(
                ui,
                l.t("Inspected snapshot", "Sprawdzony zapis"),
                &report.session,
            );
            ui.weak(l.t(
                "Inspect again to check the archive bytes currently on disk.",
                "Sprawdź ponownie, aby odczytać bieżące bajty archiwum z dysku.",
            ));
            identifier(
                ui,
                l.t("Manifest digest", "Skrót manifestu"),
                &report.manifest_hash,
            );
            let (primary, data) = match &report.target {
                Target::Document { key, sample } => {
                    ui.label(key);
                    identifier(ui, l.t("Sample", "Próbka"), sample);
                    (
                        l.t("Recorded document pin", "Utrwalona wersja dokumentu"),
                        l.t("Recorded measurement pin", "Utrwalona wersja pomiaru"),
                    )
                }
                Target::Experiment {
                    id,
                    node,
                    view,
                    identity,
                    ..
                } => {
                    ui.label(identity);
                    ui.weak(format!("{node} · {id} · {view}"));
                    (
                        l.t("Recorded contract pin", "Utrwalona wersja kontraktu"),
                        l.t("Recorded dataset pin", "Utrwalona wersja zbioru danych"),
                    )
                }
            };
            paired(ui, |ui, column| {
                let (title, input) = if column == 0 {
                    (primary, &report.primary)
                } else {
                    (data, &report.data)
                };
                card(ui, title, |ui| source(ui, l, input));
            });
            let exact = matches!(report.primary.status, InputStatus::AvailableExact)
                && matches!(report.data.status, InputStatus::AvailableExact);
            if let Some(observation) = report.observation.as_ref().filter(|_| exact) {
                card(
                    ui,
                    l.t(
                        "Observation reconstructed from this snapshot",
                        "Obserwacja odtworzona z tego zapisu",
                    ),
                    |ui| result(ui, l, observation, report.comparison),
                );
            } else {
                ui.colored_label(
                    theme::AMBER(),
                    l.t(
                        "Exact reconstruction unavailable",
                        "Dokładne odtworzenie jest niedostępne",
                    ),
                );
            }
            if let Some(reason) = &report.reason {
                ui.weak(reason);
            }
        },
    );
}

fn source(ui: &mut Ui, l: Lang, input: &InputReport) {
    let expected = &input.expected;
    ui.label(format!("{}/{}", expected.repository, expected.path));
    identifier(
        ui,
        l.t("Expected revision", "Oczekiwana rewizja"),
        &expected.revision,
    );
    identifier(
        ui,
        l.t("Expected digest", "Oczekiwany skrót"),
        &expected.hash,
    );
    ui.weak(format!(
        "{} · {}",
        l.t("Expected bytes", "Oczekiwana liczba bajtów"),
        expected.bytes
    ));
    let (label, color) = match input.status {
        InputStatus::AvailableExact => (
            l.t("Exact source available", "Dokładne źródło jest dostępne"),
            ui.visuals().text_color(),
        ),
        InputStatus::Changed => (
            l.t(
                "Source differs from recorded pin",
                "Źródło różni się od utrwalonej wersji",
            ),
            theme::AMBER(),
        ),
        InputStatus::Missing => (
            l.t("Recorded source missing", "Brak utrwalonego źródła"),
            theme::AMBER(),
        ),
    };
    ui.colored_label(color, label);
    if let Some(reason) = &input.reason {
        ui.weak(reason);
    }
}

fn result(ui: &mut Ui, l: Lang, observation: &Observation, comparison: &str) {
    fields(ui, l, observation, comparison, false);
}

pub(super) fn recorded(ui: &mut Ui, l: Lang, observation: &Observation) {
    ui.strong(l.t("Recorded observation", "Zapisana obserwacja"));
    let comparison = observation
        .method
        .map_or("upper", |method| method.comparison());
    fields(ui, l, observation, comparison, true);
}

fn fields(ui: &mut Ui, l: Lang, observation: &Observation, comparison: &str, recorded: bool) {
    let comparison = match comparison {
        "absolute" => l.t("Absolute magnitude", "Wartość bezwzględna"),
        "upper" => l.t("Signed upper limit", "Górna granica wartości ze znakiem"),
        other => other,
    };
    let policy = if recorded {
        l.t("Recorded comparison policy", "Zapisana reguła porównania")
    } else {
        l.t("Comparison policy", "Reguła porównania")
    };
    ui.label(format!("{policy} · {comparison}"));
    if let Some(method) = observation.method {
        ui.monospace(method.id());
    }
    let value = observation.value.map_or_else(
        || l.t("unavailable", "niedostępna").to_owned(),
        |value| format!("{value:+?} {}", observation.unit),
    );
    let signed = if recorded {
        l.t("Recorded signed value", "Zapisana wartość ze znakiem")
    } else {
        l.t("Signed value", "Wartość ze znakiem")
    };
    ui.label(format!("{signed} · {value}"));
    let threshold = if recorded {
        l.t("Recorded threshold", "Zapisany próg")
    } else {
        l.t("Threshold", "Próg")
    };
    ui.label(format!(
        "{} · {:?} {}",
        threshold, observation.threshold, observation.unit,
    ));
    let band = match observation.result {
        CheckResult::AboveThreshold => l.t("Above the threshold", "Powyżej progu"),
        CheckResult::AtOrBelowThreshold => l.t("At or below the threshold", "Na progu lub poniżej"),
        CheckResult::Unavailable => l.t("Sample result unavailable", "Wynik próbki niedostępny"),
    };
    if recorded {
        ui.label(format!(
            "{} · {band}",
            l.t("Recorded result", "Zapisany wynik")
        ));
    } else {
        ui.strong(band);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{kittest::Queryable, Harness};
    use pulse::{rules::Method, verification::FrozenInput};

    fn source(path: &str, hash: &str) -> InputReport {
        InputReport {
            expected: FrozenInput {
                repository: "rules".into(),
                path: path.into(),
                revision: "captured-folder-revision".into(),
                hash: hash.into(),
                bytes: 32,
            },
            status: InputStatus::AvailableExact,
            reason: None,
        }
    }

    fn report() -> Report {
        Report {
            session: "selected-retained-session".into(),
            manifest_hash: "selected-manifest-digest".into(),
            target: Target::Experiment {
                id: "budget-grid".into(),
                node: "independent-study".into(),
                view: "full".into(),
                sample: "S013".into(),
                identity: "systems/synapse/D-031@1#S013".into(),
            },
            primary: source("bundle/contract.json", "contract-digest-0123456789"),
            data: source("bundle/rows.csv", "dataset-digest-0123456789"),
            comparison: "upper",
            observation: Some(Observation {
                input_hash: "recorded-input".into(),
                value: Some(-1.23456789012345),
                unit: "ms".into(),
                threshold: 0.,
                result: CheckResult::AtOrBelowThreshold,
                method: Some(Method::BudgetV1),
            }),
            reason: None,
        }
    }

    fn window(width: f32, l: Lang, report: Report) -> Harness<'static, Report> {
        Harness::builder()
            .with_size(egui::vec2(width, 740.))
            .with_context_setup(theme::apply)
            .with_accessibility_check(true)
            .build_ui_state(
                move |ui, value| {
                    egui::ScrollArea::vertical().show(ui, |ui| show(ui, l, value));
                },
                report,
            )
    }

    fn assert_copies_by_keyboard(h: &mut Harness<'_, Report>, digest: &str) {
        let short = &digest[..18];
        h.get_by_label(short).focus();
        h.run();
        assert!(h.get_by_label(short).is_focused());
        assert!(h.get_by_label(short).rect().max.x <= 410.);
        // The harness processes each queued event in a separate frame.
        // Read the copy command after key-down, before key-up replaces that output.
        let enter = |pressed| egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        h.event(enter(true));
        h.step();
        assert!(h
            .output()
            .platform_output
            .commands
            .contains(&egui::OutputCommand::CopyText(digest.to_owned())));
        h.event(enter(false));
        h.step();
    }

    #[test]
    fn narrow_english_stacks_pins_and_copies_full_digest_by_keyboard() {
        let report = report();
        let primary_digest = report.primary.expected.hash.clone();
        let data_digest = report.data.expected.hash.clone();
        let mut h = window(410., Lang(false), report);
        let contract = h.get_by_label("Recorded contract pin").rect();
        let dataset = h.get_by_label("Recorded dataset pin").rect();
        assert!(contract.max.y < dataset.min.y);
        h.get_by_label("systems/synapse/D-031@1#S013");
        h.get_by_label("Observation reconstructed from this snapshot");
        h.get_by_label("Signed value · -1.23456789012345 ms");
        h.get_by_label("Comparison policy · Signed upper limit");
        h.get_by_label("Threshold · 0.0 ms");
        assert_eq!(h.query_all_by_label("Expected bytes · 32").count(), 2);
        h.get_by_label("At or below the threshold");

        assert_copies_by_keyboard(&mut h, &primary_digest);
        assert_copies_by_keyboard(&mut h, &data_digest);
    }

    #[test]
    fn wide_polish_reports_both_failed_pins_without_a_reconstructed_result() {
        let mut report = report();
        report.target = Target::Document {
            key: "lab/study/papers/claims/C-0013.md".into(),
            sample: "A-10".into(),
        };
        report.primary.status = InputStatus::Changed;
        report.primary.reason = Some("different revision".into());
        report.data.status = InputStatus::Missing;
        report.data.reason = Some("retained blob unavailable".into());
        let h = window(1180., Lang(true), report);
        let document = h.get_by_label("Utrwalona wersja dokumentu").rect();
        let measurement = h.get_by_label("Utrwalona wersja pomiaru").rect();
        assert!(document.max.x < measurement.min.x);
        assert!((document.min.y - measurement.min.y).abs() < 1.);
        h.get_by_label("Źródło różni się od utrwalonej wersji");
        h.get_by_label("Brak utrwalonego źródła");
        h.get_by_label("different revision");
        h.get_by_label("retained blob unavailable");
        h.get_by_label("Dokładne odtworzenie jest niedostępne");
        assert!(h
            .query_by_label("Obserwacja odtworzona z tego zapisu")
            .is_none());
    }
}
