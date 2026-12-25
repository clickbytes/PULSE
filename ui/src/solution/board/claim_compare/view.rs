use super::*;

pub(in crate::solution::board) fn link(b: &mut Board<'_>, ui: &mut Ui, label: &str, page: Page) {
    let response = widgets::reveal_focus(ui.button(label));
    if response.clicked() {
        b.page_out = Some((page, response.id));
    }
}

/// Marks what only the history file says.
pub(in crate::solution::board) fn described(ui: &mut Ui, l: Lang) {
    ui.weak(l.t("only described", "tylko opisane"))
        .on_hover_text(l.t(
            "Written in the project's history file; PULSE has not run or checked it.",
            "Zapisane w pliku historii projektu; PULSE tego nie uruchomił ani nie sprawdził.",
        ));
}

pub(in crate::solution::board) fn show(b: &mut Board<'_>, ui: &mut Ui, key: &ClaimKey) {
    let l = b.l;
    let w = b.w;
    let Some(comparison) = compare(w, b.tasks.map(|tasks| tasks.all()), key) else {
        ui.colored_label(theme::AMBER(), l.t("Claim unavailable", "Teza niedostępna"));
        return;
    };
    let current = &comparison.current;
    let title = format!(
        "{} {} · {}",
        l.t("Claim", "Teza"),
        comparison.alias,
        l.t("comparison of versions", "porównanie wersji")
    );
    crate::widgets::record_title(ui, &title);
    ui.horizontal_wrapped(|ui| {
        link(
            b,
            ui,
            l.t("Back to the claim", "Wróć do tezy"),
            Page::Claim(key.clone()),
        );
        if let Some(page) = consequences(w, key) {
            link(
                b,
                ui,
                l.t(
                    "What if the claim is narrowed?",
                    "Co, jeśli teza zostanie zawężona?",
                ),
                page,
            );
        }
    });
    let Some(previous) = &comparison.previous else {
        ui.label(l.t(
            "This is the first version of the claim. There is nothing earlier to compare with.",
            "To pierwsza wersja tezy. Nie ma wcześniejszej, z którą można porównać.",
        ));
        return;
    };
    if let Some(reason) = &comparison.history_problem {
        ui.colored_label(
            theme::AMBER(),
            l.t(
                "Declared history unavailable",
                "Zadeklarowana historia jest niedostępna",
            ),
        );
        ui.label(reason);
    }
    ui.weak(l.t(
        "Each side shows only what is recorded for that version.",
        "Każda strona pokazuje tylko to, co zapisano dla danej wersji.",
    ));
    if let Some(step) = &comparison.changed_after {
        ui.colored_label(
            theme::AMBER(),
            format!(
                "{} {step} {} {}.",
                l.t("Step", "Etap"),
                l.t(
                    "is listed as challenged and comes before",
                    "jest opisany jako podważenie i poprzedza"
                ),
                version(l, current.revision)
            ),
        );
    }
    if ui.available_width() >= 560. {
        ui.columns(2, |columns| {
            side(&mut columns[0], l, previous);
            side(&mut columns[1], l, current);
        });
    } else {
        side(ui, l, previous);
        side(ui, l, current);
    }
    card(ui, l.t("What changed", "Co się zmieniło"), |ui| {
        ui.strong(l.t("Where it applies", "Gdzie obowiązuje"));
        ui.push_id("scope", |ui| {
            difference(
                ui,
                l,
                (previous.revision, previous.scope.iter().cloned().collect()),
                (current.revision, current.scope.iter().cloned().collect()),
            );
        });
        ui.strong(l.t("What it says", "Treść"));
        ui.push_id("statement", |ui| {
            difference(
                ui,
                l,
                (previous.revision, previous.statements.clone()),
                (current.revision, current.statements.clone()),
            );
        });
        ui.strong(l.t("How it is tested", "Jak się ją sprawdza"));
        ui.push_id("criterion", |ui| {
            let texts = |side: &Side| -> Vec<String> {
                side.criteria
                    .iter()
                    .map(|(method, limit)| criterion(l, *method, *limit))
                    .collect()
            };
            difference(
                ui,
                l,
                (previous.revision, texts(previous)),
                (current.revision, texts(current)),
            );
        });
    });
    card(
        ui,
        l.t("Results added or lost", "Wyniki dodane i utracone"),
        |ui| evidence(b, ui, key, &comparison, previous),
    );
}

fn side(ui: &mut Ui, l: Lang, side: &Side) {
    ui.push_id(side.revision, |ui| {
        card(ui, &version(l, side.revision), |ui| {
            match &side.step {
                Some(step) => {
                    ui.label(format!("{} {}", l.t("Since step", "Od etapu"), step.id));
                }
                None => {
                    ui.weak(l.t("No history step written down", "Brak zapisanego etapu"));
                }
            }
            if let Some(last) = &side.last {
                let disagrees = side
                    .results
                    .iter()
                    .flatten()
                    .any(|row| row.role == "challenges");
                ui.label(format!(
                    "{}: {} · {} {}",
                    l.t(
                        "Last recorded status while current",
                        "Ostatni zapisany stan, gdy obowiązywała"
                    ),
                    status_word(l, &last.status, disagrees),
                    l.t("at step", "na etapie"),
                    last.id
                ));
                ui.weak(&last.text);
                described(ui, l);
            }
            ui.label(format!(
                "{} · {}",
                l.t("Where it applies", "Gdzie obowiązuje"),
                side.scope
                    .as_deref()
                    .unwrap_or_else(|| l.t("not written down", "nie zapisano"))
            ));
            if side.statements.is_empty() {
                ui.weak(l.t(
                    "The wording of this version is not written down.",
                    "Treści tej wersji nie zapisano.",
                ));
            }
            for statement in &side.statements {
                ui.label(statement);
            }
            if side.checked_points > 0 {
                ui.weak(format!(
                    "{} · {}",
                    l.t(
                        "Points in local checks of this version",
                        "Punkty w lokalnych sprawdzeniach tej wersji"
                    ),
                    side.checked_points
                ));
            }
        });
    });
}

fn difference(ui: &mut Ui, l: Lang, before: (i64, Vec<String>), after: (i64, Vec<String>)) {
    let (old_revision, old) = before;
    let (new_revision, new) = after;
    if let ([old], [new]) = (old.as_slice(), new.as_slice()) {
        if old == new {
            ui.label(format!("{} · {new}", l.t("Unchanged", "Bez zmian")));
            return;
        }
        // The two texts are the whole input, so the read does not matter here.
        let parts = kept(ui.ctx(), Default::default(), ("words", old, new), || {
            words(old, new)
        });
        ui.horizontal_wrapped(|ui| {
            for part in parts.iter() {
                match part {
                    Part::Same(text) => ui.label(text),
                    Part::Removed(text) => ui.label(
                        egui::RichText::new(text)
                            .color(theme::ROSE())
                            .strikethrough(),
                    ),
                    Part::Added(text) => ui.label(egui::RichText::new(text).color(theme::GREEN())),
                };
            }
        });
        for part in parts.iter() {
            match part {
                Part::Same(_) => {}
                Part::Removed(text) => {
                    ui.weak(format!("{}: {text}", l.t("Removed", "Usunięto")));
                }
                Part::Added(text) => {
                    ui.weak(format!("{}: {text}", l.t("Added", "Dodano")));
                }
            }
        }
        return;
    }
    if old.is_empty() || new.is_empty() {
        ui.weak(l.t(
            "Cannot be compared: one side is not written down.",
            "Nie można porównać: jednej ze stron nie zapisano.",
        ));
    } else {
        ui.colored_label(
            theme::AMBER(),
            l.t(
                "Several different texts are recorded under one version number.",
                "Pod jednym numerem wersji zapisano kilka różnych tekstów.",
            ),
        );
    }
    for (revision, texts) in [(old_revision, old), (new_revision, new)] {
        if texts.is_empty() {
            ui.label(format!(
                "{} · {}",
                version(l, revision),
                l.t("not written down", "nie zapisano")
            ));
        }
        for text in texts {
            ui.label(format!("{} · {text}", version(l, revision)));
        }
    }
}

fn evidence(
    b: &mut Board<'_>,
    ui: &mut Ui,
    key: &ClaimKey,
    comparison: &Comparison,
    previous: &Side,
) {
    let l = b.l;
    for side in [previous, &comparison.current] {
        if side.results.is_none() {
            ui.weak(format!(
                "{} · {}",
                version(l, side.revision),
                l.t(
                    "which results belong to it is not written down",
                    "nie zapisano, które wyniki jej dotyczą"
                )
            ));
        }
    }
    if previous.results.is_some()
        && comparison.current.results.is_some()
        && comparison.added.is_empty()
        && comparison.lost.is_empty()
    {
        ui.weak(l.t(
            "No difference in the linked results",
            "Brak różnic w powiązanych wynikach",
        ));
    }
    let added = comparison
        .added
        .iter()
        .map(|row| (l.t("Added", "Dodano"), row));
    let lost = comparison
        .lost
        .iter()
        .map(|row| (l.t("Not carried over", "Nie przeniesiono"), row));
    for (change, row) in added.chain(lost) {
        ui.push_id((change, &row.finding, &row.role), |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(change);
                let response = widgets::reveal_focus(ui.link(&row.finding));
                if response.clicked() {
                    b.page_out =
                        Some((Page::Finding(key.clone(), row.finding.clone()), response.id));
                }
                ui.label(role_word(l, &row.role));
                ui.weak(&row.qualification);
            });
        });
    }
    ui.weak(l.t(
        "Each result is linked to one version. Whether it says anything about the other is for a person to decide.",
        "Każdy wynik jest powiązany z jedną wersją. Czy mówi coś o drugiej, rozstrzyga człowiek.",
    ));
}
