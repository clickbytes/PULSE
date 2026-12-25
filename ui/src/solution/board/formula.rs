use super::*;
use crate::solution::look;
use pulse::{
    command::{ExperimentFocus, Location},
    rules::Method,
    solution::experiment::Experiment,
};

pub(super) fn location(exp: &Experiment) -> Location {
    Location {
        node: exp.node.clone(),
        experiment: Some(ExperimentFocus {
            id: exp.id.clone(),
            ..Default::default()
        }),
        ..Default::default()
    }
}

pub(super) fn open_button(ui: &mut Ui, l: Lang, exp: &Experiment) -> Option<(Page, egui::Id)> {
    let words = l.t("Open formula", "Otwórz formułę");
    let response = look::button(ui, words, look::ButtonStyle::Outline);
    response.clicked().then(|| {
        (
            Page::Workspace(PageKind::Formula, location(exp)),
            response.id,
        )
    })
}

pub(super) fn show(
    ui: &mut Ui,
    l: Lang,
    w: &SolutionView,
    loc: &Location,
) -> Option<(Page, egui::Id)> {
    let Some(exp) = loc.experiment.as_ref().and_then(|focus| {
        w.view
            .experiments
            .get(&focus.id)
            .filter(|exp| exp.node == loc.node)
    }) else {
        ui.label(l.t(
            "Formula unavailable for this project",
            "Formuła niedostępna dla tego projektu",
        ));
        return None;
    };
    let evaluation = &exp.evaluation;
    let method = evaluation.method;
    let (threshold, inputs, assumption) = match method {
        Method::ExpV1 => (
            format!("|Δ| ≤ {} %", evaluation.threshold),
            l.t("s and observed ratio are dimensionless", "s i zaobserwowany iloraz są bezwymiarowe"),
            l.t("The reference is exp(s). The limit applies to the absolute deviation.", "Odniesieniem jest exp(s). Próg dotyczy odchylenia bezwzględnego."),
        ),
        Method::BudgetV1 => (
            format!("Δ ≤ {} ms", evaluation.threshold),
            l.t("latency_ms and the per-sample limit_ms are in milliseconds", "latency_ms i limit_ms każdej próbki są w milisekundach"),
            l.t("Each sample supplies its own time budget. Only deviations above the threshold exceed the rule.", "Każda próbka określa własny budżet czasu. Regułę przekraczają odchylenia powyżej progu."),
        ),
    };
    let caption = format!(
        "{} · {} · {}",
        evaluation.scope.project,
        exp.id,
        method.id()
    );
    look::page_title(ui, &caption, PageKind::Formula.title(l), |_| {});
    card(ui, l.t("Rule and parameters", "Reguła i parametry"), |ui| {
        look::formula(ui, &format!("Δ = {}", method.formula()));
        ui.label(format!("{} · {threshold}", l.t("Threshold", "Próg")));
        ui.label(inputs);
        ui.label(assumption);
        if let Some(grid) = evaluation.declared_grid {
            ui.label(format!(
                "{} · {} … {} · {} {}",
                l.t("Declared grid", "Deklarowana siatka"),
                grid.start,
                grid.end,
                l.t("step", "krok"),
                grid.step
            ));
        }
    });
    card(ui, l.t("Pinned sources", "Przypięte źródła"), |ui| {
        if let Some(version) = w.receipt.versions.get(&exp.repo) {
            identifier(
                ui,
                l.t("Source revision", "Wersja źródła"),
                &version.revision,
            );
        }
        for (caption, source) in [
            (l.t("Rule contract", "Kontrakt reguły"), &exp.manifest),
            (l.t("Dataset", "Zbiór danych"), &exp.dataset),
        ] {
            ui.label(format!("{caption} · {} / {}", exp.repo, source.path));
            identifier(ui, l.t("File stamp", "Skrót pliku"), &source.hash);
        }
    });
    let mut next = None;
    card(ui, l.t("Uses", "Użycia"), |ui| {
        let key = workbench::ClaimKey::new(exp);
        let claim = widgets::reveal_focus(ui.link(key.label()));
        if claim.clicked() {
            next = Some((Page::Claim(key), claim.id));
        }
        for view in evaluation.views.keys() {
            let link =
                widgets::reveal_focus(ui.link(format!("{} · {view}", PageKind::Data.title(l))));
            if link.clicked() {
                let mut loc = location(exp);
                if let Some(focus) = &mut loc.experiment {
                    focus.view.clone_from(view);
                }
                next = Some((Page::Workspace(PageKind::Data, loc), link.id));
            }
        }
    });
    next
}
