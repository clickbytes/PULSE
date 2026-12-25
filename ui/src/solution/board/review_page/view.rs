use super::{
    evidence::{Card, Change},
    *,
};
use crate::solution::board::review_queue::{
    actor, busy_note, freeze_current, judgeable, kept, listed, queue_button,
};
use pulse::verification::{Assessment, Task};

const TWO_COLUMNS: f32 = 720.;

fn open(b: &mut Board<'_>, ui: &mut Ui, label: &str, page: Page) {
    claim_compare::link(b, ui, label, page);
}

fn choice(ui: &mut Ui, selected: bool, label: &str) -> bool {
    widgets::reveal_focus(ui.selectable_label(selected, label)).clicked()
}

fn no_database(b: &mut Board<'_>, ui: &mut Ui) {
    let l = b.l;
    ui.label(l.t(
        "No local check database is open, so this item cannot be shown.",
        "Nie otwarto lokalnej bazy sprawdzeń, więc nie można pokazać tej pozycji.",
    ));
    let button = ui.button(l.t("Open local checks", "Otwórz lokalne sprawdzenia"));
    if widgets::reveal_focus(button).clicked() {
        b.open_checks = true;
    }
}

pub(in crate::solution::board) fn show(b: &mut Board<'_>, ui: &mut Ui, key: &ReviewKey) {
    let l = b.l;
    let w = b.w;
    let Some(tasks) = b.tasks.map(|tasks| tasks.all()) else {
        no_database(b, ui);
        return;
    };
    let made = (problems::made(w, Some(tasks), b.staleness, l), key.clone());
    let slot = egui::Id::unique(("review-card", &key.task, &key.attempt, &key.finding));
    let card = kept(ui, slot, made, || {
        evidence::collect(w, tasks, b.staleness, key, l)
    });
    let Some(card) = &*card else {
        ui.colored_label(
            theme::AMBER(),
            l.t(
                "The open check database does not hold this item.",
                "Otwarta baza sprawdzeń nie zawiera tej pozycji.",
            ),
        );
        return;
    };
    let waiting = judgeable(&listed(b, ui));
    header(b, ui, card, waiting);
    let id = egui::Id::unique(("review-form", &key.task, &key.attempt, &key.finding));
    let mut form: Form = ui.data(|data| data.get_temp(id)).unwrap_or_default();
    if ui.available_width() >= TWO_COLUMNS {
        ui.columns(2, |columns| {
            sides(b, &mut columns[0], card, key, &mut form);
            judgement(b, &mut columns[1], card, key, tasks, &mut form);
        });
    } else {
        sides(b, ui, card, key, &mut form);
        ui.separator();
        judgement(b, ui, card, key, tasks, &mut form);
    }
    ui.data_mut(|data| data.insert_temp(id, form));
}

fn header(b: &mut Board<'_>, ui: &mut Ui, card: &Card, waiting: usize) {
    let l = b.l;
    ui.weak(format!(
        "{} · {waiting} {}",
        l.t("To review", "Do oceny"),
        l.t("waiting for your judgement", "czeka na twoją ocenę")
    ));
    let state = match (&card.judged, card.outdated) {
        (None, _) => l
            .t("waiting for your judgement", "czeka na twoją ocenę")
            .to_owned(),
        (Some(_), Some(cause)) => format!(
            "{} · {}",
            l.t("judged", "ocenione"),
            old_results::headline(l, cause)
        ),
        (Some(_), None) => l.t("judged", "ocenione").to_owned(),
    };
    ui.horizontal_wrapped(|ui| {
        ui.colored_label(theme::AMBER(), state);
        ui.weak(&card.kind);
    });
    crate::widgets::record_title(ui, &card.title);
    ui.label(&card.why);
    if let Some(claim) = &card.claim {
        open(
            b,
            ui,
            l.t("Open the claim", "Otwórz tezę"),
            Page::Claim(claim.clone()),
        );
    }
}

fn sides(b: &mut Board<'_>, ui: &mut Ui, card: &Card, key: &ReviewKey, form: &mut Form) {
    let l = b.l;
    ui.horizontal_wrapped(|ui| {
        for (tab, label) in [
            (Tab::Changes, l.t("What changed", "Co się zmieniło")),
            (Tab::Data, l.t("Original data", "Oryginalne dane")),
            (Tab::Log, l.t("Change log", "Dziennik zmian")),
        ] {
            if choice(ui, form.tab == tab, label) {
                form.tab = tab;
            }
        }
    });
    ui.weak(l.t(
        "Like checking the crossings-out on paper: the changes alone are not enough, you also want the original data and the log of changes.",
        "Jak przy skreśleniach na papierze: same zmiany nie wystarczą, potrzebne są też oryginalne dane i dziennik zmian.",
    ));
    match form.tab {
        Tab::Changes => changes(b, ui, card),
        Tab::Data => original(b, ui, card),
        Tab::Log => log(b, ui, card, &key.node),
    }
}

fn changes(b: &mut Board<'_>, ui: &mut Ui, card: &Card) {
    let l = b.l;
    for (index, line) in card.changes.iter().enumerate() {
        let (word, color) = match line.change {
            Change::Unchanged => (
                l.t("Unchanged", "Bez zmian"),
                ui.visuals().weak_text_color(),
            ),
            Change::Added => (l.t("Added", "Dodane"), theme::GREEN()),
            Change::Removed => (l.t("Removed", "Usunięte"), theme::ROSE()),
            Change::Checked => (
                l.t("As checked", "Przy sprawdzeniu"),
                ui.visuals().weak_text_color(),
            ),
            Change::Unknown => (l.t("Not known", "Nie wiadomo"), theme::AMBER()),
        };
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(color, format!("{word}:"));
            ui.label(&line.text);
        });
        if let Some(detail) = &line.detail {
            let label = l.t("Exact values", "Dokładne wartości");
            if widgets::disclosure(ui, ("change-detail", index), label) {
                ui.weak(detail);
            }
        }
    }
    ui.separator();
    ui.strong(format!(
        "{} ({})",
        l.t("For and against", "Za i przeciw"),
        card.declared.len()
    ));
    if card.claim.is_none() {
        ui.weak(l.t(
            "Results for the checked version are not read: it is not the version in the current files.",
            "Wyników sprawdzonej wersji nie odczytano: w bieżących plikach jest inna wersja lub jej brak.",
        ));
    } else if card.declared.is_empty() {
        ui.weak(l.t(
            "No result is written down for or against this version.",
            "Dla tej wersji nie zapisano wyników za ani przeciw.",
        ));
    }
    for result in &card.declared {
        ui.push_id(&result.finding, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(&result.text);
                if let Some(claim) = &card.claim {
                    let label = format!("{} {}", l.t("Open", "Otwórz"), result.finding);
                    open(
                        b,
                        ui,
                        &label,
                        Page::Finding(claim.clone(), result.finding.clone()),
                    );
                }
            });
        });
    }
}

fn original(b: &mut Board<'_>, ui: &mut Ui, card: &Card) {
    let l = b.l;
    let data = &card.original;
    if let Some(saved) = &card.frozen {
        ui.strong(l.t("Saved with the check", "Zapisane ze sprawdzeniem"));
        ui.label(saved);
        ui.separator();
        ui.strong(l.t(
            "The current file, for comparison",
            "Bieżący plik, do porównania",
        ));
    }
    if !data.header.is_empty() {
        ui.label(&data.header);
    }
    if let Some(fingerprint) = &data.fingerprint {
        identifier(ui, l.t("File fingerprint", "Odcisk pliku"), fingerprint);
    }
    match data.matches {
        Some(true) => {
            ui.weak(l.t(
                "The file is the one the check read.",
                "To ten sam plik, który czytało sprawdzenie.",
            ));
        }
        Some(false) => {
            ui.colored_label(
                theme::AMBER(),
                l.t(
                    "The file differs from the one the check read. These rows are the current ones, not what was checked.",
                    "Plik różni się od tego, który czytało sprawdzenie. To są bieżące wiersze, nie to, co sprawdzono.",
                ),
            );
        }
        None if !data.rows.is_empty() => {
            ui.colored_label(
                theme::AMBER(),
                l.t(
                    "It is not known whether this is the file the check read. These rows are the current ones.",
                    "Nie wiadomo, czy to plik, który czytało sprawdzenie. To są bieżące wiersze.",
                ),
            );
        }
        None => {}
    }
    if let Some(problem) = &data.problem {
        ui.colored_label(theme::AMBER(), problem);
    }
    for row in &data.rows {
        ui.push_id(&row.sample, |ui| {
            ui.separator();
            if row.here {
                ui.strong(&row.text);
            } else {
                ui.label(&row.text);
            }
            if let Some(page) = &row.page {
                open(b, ui, l.t("Open", "Otwórz"), page.clone());
            }
        });
    }
    if !data.rows.is_empty() {
        ui.weak(l.t(
            "These lines come straight from the files, not from a summary.",
            "Te wiersze pochodzą wprost z plików, nie z podsumowania.",
        ));
    }
}

/// Says only what was searched.
pub(super) fn journal_note(l: Lang, loaded: bool) -> &'static str {
    match loaded {
        false => decisions::no_journal(l),
        true => l.t(
            "No judgement in force on a document or study of this project was found in the review journal read here.",
            "W odczytanym dzienniku ocen nie znaleziono obowiązującej oceny dokumentu ani badania tego projektu.",
        ),
    }
}

fn log(b: &mut Board<'_>, ui: &mut Ui, card: &Card, project: &str) {
    let l = b.l;
    let w = b.w;
    for (index, entry) in card.log.iter().enumerate() {
        ui.push_id(("log", index), |ui| {
            ui.separator();
            ui.label(&entry.text);
            if let Some(page) = &entry.page {
                open(b, ui, l.t("Open", "Otwórz"), page.clone());
            }
        });
    }
    ui.separator();
    let journal: Vec<_> = decisions::journal(b.graph)
        .into_iter()
        .filter(|(endpoint, _)| {
            decisions::endpoint_project(w, endpoint).as_deref() == Some(project)
        })
        .collect();
    if journal.is_empty() {
        let loaded = decisions::journal_loaded(w, b.graph);
        ui.weak(journal_note(l, loaded));
        return;
    }
    ui.strong(l.t("Review journal, this project", "Dziennik ocen, ten projekt"));
    for (_, entry) in &journal[widgets::page(ui, l, "review-journal", journal.len())] {
        ui.label(format!(
            "{} · {} · {}: {}",
            decisions::utc(entry.occurred_at),
            entry.reviewer,
            decisions::role_word(l, entry.role),
            entry.reason
        ));
    }
}

fn stored(l: Lang, ui: &mut Ui, assessment: &Assessment) {
    ui.strong(format!(
        "{} · {}",
        decisions::decision_word(l, assessment.decision),
        assessment.reviewer
    ));
    ui.label(format!(
        "{}: {}",
        l.t("Reason", "Uzasadnienie"),
        assessment.reason
    ));
    let record = &assessment.record;
    let looked = record.reviewed.as_ref().map(|reviewed| {
        reviewed
            .iter()
            .map(|material| material_word(l, *material))
            .collect::<Vec<_>>()
            .join(", ")
    });
    let absent = l.t("not written down", "nie zapisano");
    ui.label(format!(
        "{}: {}",
        l.t("Looked at", "Obejrzano"),
        looked.as_deref().unwrap_or(absent)
    ));
    ui.label(format!(
        "{}: {}",
        l.t("The signature means", "Znaczenie podpisu"),
        record
            .meaning
            .map_or(absent, |meaning| meaning_word(l, meaning))
    ));
    ui.label(format!(
        "{}: {}",
        l.t("Mistake", "Błąd"),
        record.result.as_ref().map_or(absent, |result| mistake_word(
            l,
            matches!(result, ReviewResult::IssuesFound { .. })
        ))
    ));
}

/// A new check of the current data; the old judgement stays as it was saved.
fn check_again(b: &mut Board<'_>, ui: &mut Ui, task: &Task) {
    let l = b.l;
    let name = actor(b, ui);
    let label = l.t(
        "Queue a check of the current data",
        "Zleć sprawdzenie bieżących danych",
    );
    ui.push_id(&task.id, |ui| {
        queue_button(b, ui, label, &name, |w| freeze_current(w, &task.target));
    });
}

fn judgement(
    b: &mut Board<'_>,
    ui: &mut Ui,
    card: &Card,
    key: &ReviewKey,
    tasks: &[Task],
    form: &mut Form,
) {
    let l = b.l;
    let heading = egui::Id::unique(("review-judged", &key.task, &key.attempt));
    let title = egui::RichText::new(l.t("Your judgement", "Twoja ocena")).strong();
    widgets::anchor(ui, heading, title, card.judged.is_some());
    if let Some(assessment) = &card.judged {
        stored(l, ui, assessment);
        ui.weak(l.t(
            "A stored judgement cannot be changed here.",
            "Zapisanej oceny nie można tu zmienić.",
        ));
        if let Some(cause) = card.outdated {
            ui.colored_label(
                theme::AMBER(),
                format!(
                    "{}. {}",
                    old_results::headline(l, cause),
                    l.t(
                        "The saved judgement covers what was read then, not the current files.",
                        "Zapisana ocena dotyczy tego, co wtedy odczytano, nie bieżących plików."
                    )
                ),
            );
            let task = tasks.iter().find(|task| task.id == key.task);
            if let Some(task) = task.filter(|_| cause != old_results::Cause::Missing) {
                check_again(b, ui, task);
            }
        }
        return;
    }
    if let Some(cause) = card.outdated {
        ui.colored_label(
            theme::AMBER(),
            format!(
                "{}. {}",
                old_results::headline(l, cause),
                l.t(
                    "A judgement saved now covers what was checked then, not the current files.",
                    "Zapisana teraz ocena dotyczy tego, co wtedy sprawdzono, nie bieżących plików."
                )
            ),
        );
    }
    let name = actor(b, ui);
    match &card.frozen {
        Some(saved) => {
            ui.label(saved);
        }
        None => {
            ui.colored_label(
                theme::AMBER(),
                l.t(
                    "The check holds no value for this point, so there is no original data to look at.",
                    "Sprawdzenie nie przechowuje wartości tego punktu, więc nie ma oryginalnych danych do obejrzenia.",
                ),
            );
        }
    }
    ui.label(l.t("What did you look at?", "Co obejrzano?"));
    ui.horizontal_wrapped(|ui| {
        for material in MATERIALS {
            let chosen = form.reviewed.contains(&material);
            let available = material != ReviewedMaterial::RawData || card.frozen.is_some();
            let mut ticked = chosen && available;
            let checkbox = egui::Checkbox::new(&mut ticked, material_word(l, material));
            widgets::reveal_focus(ui.add_enabled(available, checkbox));
            if ticked && !chosen {
                form.reviewed.insert(material);
            } else if !ticked && chosen {
                form.reviewed.remove(&material);
            }
        }
    });
    ui.label(l.t("Your signature means:", "Twój podpis oznacza:"));
    ui.horizontal_wrapped(|ui| {
        for meaning in MEANINGS {
            if choice(ui, form.meaning == Some(meaning), meaning_word(l, meaning)) {
                form.meaning = Some(meaning);
            }
        }
    });
    ui.label(l.t(
        "Did you find a mistake in this result?",
        "Czy w tym wyniku znaleziono błąd?",
    ));
    ui.horizontal_wrapped(|ui| {
        for mistake in [false, true] {
            if choice(ui, form.mistake == Some(mistake), mistake_word(l, mistake)) {
                form.mistake = Some(mistake);
            }
        }
    });
    widgets::text_field(
        ui,
        l.t("Why? (required)", "Dlaczego? (wymagane)"),
        &mut form.reason,
        3,
    );
    if card.over {
        let (value, limit) = figures::observed(&card.recorded);
        ui.colored_label(
            theme::AMBER(),
            format!(
                "{} {} {} ({}, {} {limit}).",
                l.t("Note: point", "Uwaga: punkt"),
                key.sample,
                l.t("is over the limit", "jest ponad granicą"),
                value.unwrap_or_default(),
                l.t("limit", "granica"),
            ),
        );
    }
    ui.label(form.saves(l));
    let missing = form.missing(l, &name);
    if !missing.is_empty() {
        ui.weak(format!(
            "{}: {}.",
            l.t("Still needed before saving", "Do zapisania brakuje"),
            missing.join(", ")
        ));
    }
    if b.busy {
        ui.weak(busy_note(l));
    }
    ui.horizontal_wrapped(|ui| {
        for decision in [Decision::Accept, Decision::Dismiss] {
            let button = egui::Button::new(button_word(l, decision, card.over));
            let response = ui.add_enabled(missing.is_empty() && !b.busy, button);
            if widgets::reveal_focus(response).clicked() {
                b.store_action = form.action(key, &name, decision);
                widgets::refocus(ui, heading);
            }
        }
        ui.add_enabled(
            false,
            egui::Button::new(l.t("Not enough to decide", "Za mało, by rozstrzygnąć")),
        );
    });
    ui.weak(l.t(
        "“Not enough to decide” cannot be saved: the check database holds only counted or not counted. Leave the item unjudged and it stays in the list.",
        "„Za mało, by rozstrzygnąć” nie da się zapisać: baza sprawdzeń przechowuje tylko „zaliczony” albo „niezaliczony”. Bez oceny pozycja zostaje na liście.",
    ));
    ui.weak(l.t(
        "Saved once in the check database on this computer. The claim and the files are not changed.",
        "Zapisywane raz w bazie sprawdzeń na tym komputerze. Teza i pliki się nie zmieniają.",
    ));
}
