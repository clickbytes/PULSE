use super::super::page_sections::section;
use super::*;
use crate::solution::look::{
    self,
    timeline::{timeline, timeline_item, TimelineItem},
    Ink,
};

pub(super) fn steps(b: &mut Board<'_>, ui: &mut Ui, shown: &Shown<'_>, picked: &mut Option<usize>) {
    let l = b.l;
    let len = shown.axis.steps.len();
    let title = format!(
        "{} · {len}",
        l.t(
            "Steps in the order of the file",
            "Etapy w kolejności z pliku"
        )
    );
    section(ui, &title, crate::icons::Icon::History);
    ui.weak(l.t(
        "Pick a step to compare it with the one before.",
        "Wybierz etap, aby porównać go z poprzednim.",
    ));
    ui.scope(|ui| {
        widgets::follow_selection(
            ui,
            "history-step-anchor",
            "history-steps",
            Some(shown.index),
        );
        let range = widgets::page(ui, l, "history-steps", len);
        timeline(ui, |ui| {
            // Close enough that the last of eight steps stands above the bottom panel.
            ui.spacing_mut().item_spacing.y = 2.0;
            for i in range {
                let step = &shown.axis.steps[i];
                ui.push_id(&step.id, |ui| {
                    let status = status_at(l, shown, i);
                    let name = format!("{} {} · {status}", l.t("Step", "Etap"), step.id);
                    let note = format!("“{}”", step.text);
                    let item = TimelineItem {
                        token: &step.id,
                        title: &status,
                        text: &note,
                        selected: i == shown.index,
                    };
                    let response = timeline_item(ui, &item);
                    // The chip shows the number; the name of the control still says it.
                    response.widget_info(|| {
                        egui::WidgetInfo::selected(
                            egui::Role::Button,
                            ui.is_enabled(),
                            item.selected,
                            &name,
                        )
                    });
                    if response.clicked() {
                        *picked = Some(i);
                    }
                    ui.spacing_mut().item_spacing.y = 6.0;
                    if i > shown.index {
                        ui.weak(l.t("After the chosen step", "Po wybranym etapie"));
                    } else if i == shown.index {
                        changes(b, ui, shown, i);
                    }
                });
            }
        });
    });
}

/// The words of a step's status, said alike by the step and by the line about its change. A step
/// after the chosen one is worded without what was recorded at it.
fn status_at(l: Lang, shown: &Shown<'_>, i: usize) -> String {
    let disagrees =
        i <= shown.index && state(&shown.axis, i).is_some_and(|at| !at.disagreeing.is_empty());
    versions::status_word(l, &shown.axis.steps[i].status, disagrees).to_owned()
}

fn changes(b: &mut Board<'_>, ui: &mut Ui, shown: &Shown<'_>, i: usize) {
    let l = b.l;
    let step = &shown.axis.steps[i];
    let before = i.checked_sub(1).and_then(|i| state(&shown.axis, i));
    match &before {
        None => {
            ui.weak(l.t("First listed step", "Pierwszy etap na liście"));
        }
        Some(before) if before.status != step.status => {
            ui.weak(format!(
                "{}: {} → {}",
                l.t("State changed", "Zmiana stanu"),
                status_at(l, shown, i - 1),
                status_at(l, shown, i)
            ));
        }
        Some(_) => {
            ui.weak(l.t("State unchanged", "Stan bez zmian"));
        }
    }
    for begins in &step.begins {
        ui.label(format!(
            "{} {} · {}: {}",
            versions::version(l, begins.revision),
            l.t("begins", "zaczyna się"),
            l.t("applies to", "obowiązuje dla"),
            begins.scope
        ));
        if let Some(old) = before.as_ref().and_then(|at| at.version.as_ref()) {
            ui.weak(format!(
                "{} · {}: {}",
                versions::version(l, old.revision),
                l.t("applied to", "obowiązywała dla"),
                old.scope
            ));
        }
    }
    for found in &step.runs {
        ui.push_id(&found.run, |ui| run_row(b, ui, shown, found));
    }
    if step.begins.is_empty() && step.runs.is_empty() {
        ui.weak(l.t(
            "No new version or run is written down at this step",
            "Na tym etapie nie zapisano nowej wersji ani przebiegu",
        ));
    }
}

fn run_row(b: &mut Board<'_>, ui: &mut Ui, shown: &Shown<'_>, found: &Found) {
    let l = b.l;
    look::row::strip(ui, |ui| {
        ui.label(l.t("Run", "Przebieg"));
        run_link(b, ui, shown, &found.run);
        ui.label(l.t("result", "wynik"));
        finding_link(b, ui, shown, &found.finding);
        if let Some(sample) = &found.sample {
            ui.weak(format!("{} {sample}", l.t("point", "punkt")));
        }
    });
    for (revision, relation) in &found.bearing {
        ui.weak(format!(
            "{} · {} · {}",
            versions::role_word(l, &relation.role),
            versions::version(l, *revision),
            relation.qualification
        ));
    }
    if found.bearing.is_empty() {
        ui.weak(l.t(
            "Linked to no version of the claim",
            "Nie powiązano z żadną wersją tezy",
        ));
    }
    shared(ui, l, found.shared_with.as_deref());
}

fn shared(ui: &mut Ui, l: Lang, run: Option<&str>) {
    if let Some(run) = run {
        ui.weak(format!(
            "{} {run}",
            l.t(
                "Uses the same declared inputs as run",
                "Korzysta z tych samych zadeklarowanych wejść co przebieg"
            )
        ));
    }
}

fn run_link(b: &mut Board<'_>, ui: &mut Ui, shown: &Shown<'_>, run: &str) {
    let target = lineage::experiment_runs(shown.experiment)
        .find(|(row, _)| row.id == run)
        .map(|(_, target)| target);
    match target {
        Some(target) => {
            let response = look::token_link(ui, run, Ink::Run);
            if response.clicked() {
                b.page_out = Some((Page::Run(shown.key.clone(), target), response.id));
            }
        }
        None => {
            look::token(ui, run, Ink::Muted);
        }
    }
}

fn finding_link(b: &mut Board<'_>, ui: &mut Ui, shown: &Shown<'_>, finding: &str) {
    let response = look::token_link(ui, finding, Ink::Finding);
    if response.clicked() {
        let page = Page::Finding(shown.key.clone(), finding.to_owned());
        b.page_out = Some((page, response.id));
    }
}

pub(super) fn counted(
    b: &mut Board<'_>,
    ui: &mut Ui,
    shown: &Shown<'_>,
    row: &Counted,
    revision: i64,
) {
    let l = b.l;
    ui.push_id(
        (
            &row.run,
            &row.relation.finding,
            &row.relation.role,
            revision,
        ),
        |ui| {
            look::row::line(
                ui,
                |ui| {
                    finding_link(b, ui, shown, &row.relation.finding);
                    versions::role_pill(ui, l, &row.relation.role);
                    run_link(b, ui, shown, &row.run);
                    ui.end_row();
                    ui.weak(&row.relation.qualification);
                    shared(ui, l, row.shared_with.as_deref());
                },
                |ui| versions::described(ui, l),
            );
        },
    );
}
