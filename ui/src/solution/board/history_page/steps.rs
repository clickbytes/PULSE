use super::*;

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
    card(ui, &title, |ui| {
        widgets::follow_selection(
            ui,
            "history-step-anchor",
            "history-steps",
            Some(shown.index),
        );
        for i in widgets::page(ui, l, "history-steps", len) {
            let step = &shown.axis.steps[i];
            ui.push_id(&step.id, |ui| {
                ui.separator();
                let disagrees = i <= shown.index
                    && state(&shown.axis, i).is_some_and(|at| !at.disagreeing.is_empty());
                let label = format!(
                    "{} {} · {}",
                    l.t("Step", "Etap"),
                    step.id,
                    versions::status_word(l, &step.status, disagrees)
                );
                let choice = ui.selectable_label(i == shown.index, label);
                if widgets::reveal_focus(choice).clicked() {
                    *picked = Some(i);
                }
                if i > shown.index {
                    ui.weak(l.t("After the chosen step", "Po wybranym etapie"));
                    return;
                }
                widgets::excerpt(
                    ui,
                    &step.text,
                    l.t("Show the whole note", "Pokaż całą notatkę"),
                    l.t("Hide the whole note", "Zwiń notatkę"),
                );
                changes(b, ui, shown, i);
            });
        }
    });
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
                versions::status_word(l, &before.status, false),
                versions::status_word(l, &step.status, false)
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
    ui.horizontal_wrapped(|ui| {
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
        Some(target) => versions::link(b, ui, run, Page::Run(shown.key.clone(), target)),
        None => {
            ui.label(run);
        }
    }
}

fn finding_link(b: &mut Board<'_>, ui: &mut Ui, shown: &Shown<'_>, finding: &str) {
    let page = Page::Finding(shown.key.clone(), finding.to_owned());
    versions::link(b, ui, finding, page);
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
            ui.horizontal_wrapped(|ui| {
                finding_link(b, ui, shown, &row.relation.finding);
                ui.label(versions::role_word(l, &row.relation.role));
                run_link(b, ui, shown, &row.run);
            });
            ui.weak(&row.relation.qualification);
            shared(ui, l, row.shared_with.as_deref());
        },
    );
}
