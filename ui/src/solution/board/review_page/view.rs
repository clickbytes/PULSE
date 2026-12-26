use super::{
    evidence::{Card, Change, Entry, Mark},
    *,
};
use crate::{
    icons::Icon,
    solution::{
        board::page_sections::section,
        look::{self, columns::Width, Ink},
    },
};

mod materials;
use crate::solution::board::review_queue::{
    actor, busy_note, freeze_current, judgeable, kept, listed, queue_button,
};
use pulse::verification::{Assessment, Task};

const TWO_COLUMNS: f32 = 600.;

/// A way onward that takes no more room than its words.
fn small_link(b: &mut Board<'_>, ui: &mut Ui, label: &str, page: Page) -> egui::Response {
    let response = look::button(ui, label, look::ButtonStyle::Link);
    if response.clicked() {
        b.page_out = Some((page, response.id));
    }
    response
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
    body(b, ui, key);
}

fn body(b: &mut Board<'_>, ui: &mut Ui, key: &ReviewKey) {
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
    // The switch stands apart from the sentence of the head.
    ui.add_space(8.0);
    let id = egui::Id::unique(("review-form", &key.task, &key.attempt, &key.finding));
    let mut form: Form = ui.data(|data| data.get_temp(id)).unwrap_or_default();
    if ui.available_width() >= TWO_COLUMNS {
        // Not `ui.columns`: it justifies, and the words get stretched apart.
        let widths = [Width::Share(1.1), Width::Share(0.9)];
        look::columns::columns(ui, &widths, 18.0, |ui, column| {
            if column == 0 {
                sides(b, ui, card, key, &mut form);
            } else {
                judgement(b, ui, card, key, tasks, &mut form);
            }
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
    look::row::strip_with_end(
        ui,
        |ui| {
            ui.weak(l.t("To review", "Do oceny"));
        },
        |ui| {
            ui.weak(format!(
                "{waiting} {}",
                l.t("waiting for your judgement", "czeka na twoją ocenę")
            ));
        },
    );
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
        look::pill(ui, &state, Ink::Amber);
        ui.weak(&card.kind);
        let Some(pinned) = &card.pinned else {
            return;
        };
        ui.weak("·");
        match &card.claim {
            Some(claim) => {
                small_link(b, ui, pinned, Page::Claim(claim.clone()))
                    .on_hover_text(l.t("Open the claim", "Otwórz tezę"));
            }
            None => {
                ui.weak(pinned);
            }
        }
    });
    section(ui, &card.title, Icon::Target);
    ui.label(look::text(&card.title, 17.0, true).color(theme::TEXT()));
    ui.label(&card.why);
}

fn sides(b: &mut Board<'_>, ui: &mut Ui, card: &Card, key: &ReviewKey, form: &mut Form) {
    let l = b.l;
    let tabs = [Tab::Changes, Tab::Data, Tab::Log];
    let labels = [
        l.t("What changed", "Co się zmieniło"),
        l.t("Original data", "Oryginalne dane"),
        l.t("Change log", "Dziennik zmian"),
    ];
    let on = tabs
        .iter()
        .position(|tab| *tab == form.tab)
        .unwrap_or_default();
    let picked = look::segmented(ui, &labels, on);
    if let Some(chosen) = picked {
        form.tab = tabs[chosen];
    }
    ui.weak(l.t(
        "Like checking the crossings-out on paper: the changes alone are not enough, you also want the original data and the log of changes.",
        "Jak przy skreśleniach na papierze: same zmiany nie wystarczą, potrzebne są też oryginalne dane i dziennik zmian.",
    ));
    match form.tab {
        Tab::Changes => materials::changes(b, ui, card),
        Tab::Data => materials::original(b, ui, card, picked.is_some()),
        Tab::Log => log(b, ui, card, &key.node),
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

fn log_row(b: &mut Board<'_>, ui: &mut Ui, at: usize, entry: &Entry) {
    let l = b.l;
    ui.push_id(("log", at), |ui| {
        ui.add(egui::Label::new(&entry.text).wrap());
        look::row::strip_with_end(
            ui,
            |_| {},
            |ui| {
                // Laid from the right edge, so the link comes first.
                if let Some(page) = &entry.page {
                    small_link(b, ui, l.t("Open", "Otwórz"), page.clone());
                }
                match entry.mark {
                    Mark::Described => claim_compare::described(ui, l),
                    Mark::Missing => {
                        look::origin(ui, look::Origin::Absent, l.t("missing", "brak"));
                    }
                    Mark::Stored => {}
                }
            },
        );
        look::hairline(ui);
    });
}

fn log(b: &mut Board<'_>, ui: &mut Ui, card: &Card, project: &str) {
    let l = b.l;
    let w = b.w;
    let (first, rest): (Vec<&Entry>, Vec<&Entry>) = card.log.iter().partition(|entry| entry.first);
    let title = l.t("Change log", "Dziennik zmian");
    section(ui, title, Icon::Clock);
    look::card(ui, Some(Icon::Clock), title, Some(first.len()), |ui| {
        for (at, entry) in first.iter().enumerate() {
            log_row(b, ui, at, entry);
        }
        if card.log.iter().any(|entry| entry.mark == Mark::Described) {
            ui.weak(l.t(
                "The history file gives no date and no author for these lines.",
                "Plik historii nie podaje dat ani autorów tych wierszy.",
            ));
        }
        if rest.is_empty() {
            return;
        }
        let words = format!(
            "{} ({})",
            l.t(
                "Earlier steps and checks",
                "Wcześniejsze kroki i sprawdzenia"
            ),
            rest.len()
        );
        let fold = widgets::folding(words).id_salt(("review-log-rest", project));
        fold.show(ui, |ui| {
            for (at, entry) in rest.iter().enumerate() {
                log_row(b, ui, first.len() + at, entry);
            }
        });
    });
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
    look::label(
        ui,
        l.t("Review journal, this project", "Dziennik ocen, ten projekt"),
    );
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
    let words = l.t("Your judgement", "Twoja ocena");
    section(ui, words, Icon::Check);
    let title = look::text(words, 15.0, true).color(theme::TEXT());
    widgets::anchor(ui, heading, title, card.judged.is_some());
    look::hairline(ui);
    if let Some(assessment) = &card.judged {
        stored(l, ui, assessment);
        ui.weak(l.t(
            "A stored judgement cannot be changed here.",
            "Zapisanej oceny nie można tu zmienić.",
        ));
        if let Some(cause) = card.outdated {
            look::notice(
                ui,
                Ink::Amber,
                "",
                &format!(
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
        look::notice(
            ui,
            Ink::Amber,
            "",
            &format!(
                "{}. {}",
                old_results::headline(l, cause),
                l.t(
                    "A judgement saved now covers what was checked then, not the current files.",
                    "Zapisana teraz ocena dotyczy tego, co wtedy sprawdzono, nie bieżących plików."
                )
            ),
        );
    }
    // The name and its field on one line.
    let name = ui
        .horizontal_wrapped(|ui| {
            ui.spacing_mut().text_edit_width = 180.0;
            actor(b, ui)
        })
        .inner;
    match &card.frozen {
        Some(saved) => {
            ui.label(saved).on_hover_text(&card.frozen_exact);
        }
        None => {
            look::notice(ui, Ink::Amber, "", l.t(
                    "The check holds no value for this point, so there is no original data to look at.",
                    "Sprawdzenie nie przechowuje wartości tego punktu, więc nie ma oryginalnych danych do obejrzenia.",
                ),
            );
        }
    }
    look::label(ui, l.t("What did you look at?", "Co obejrzano?"));
    ui.horizontal_wrapped(|ui| {
        for material in MATERIALS {
            let chosen = form.reviewed.contains(&material);
            let available = material != ReviewedMaterial::RawData || card.frozen.is_some();
            // What cannot be looked at is never counted as looked at.
            if chosen && !available {
                form.reviewed.remove(&material);
            }
            let ticked = chosen && available;
            let word = material_word(l, material);
            let toggle = |ui: &mut Ui| look::toggle_button(ui, word, ticked);
            if ui.add_enabled(available, toggle).clicked() {
                if ticked {
                    form.reviewed.remove(&material);
                } else {
                    form.reviewed.insert(material);
                }
            }
        }
    });
    look::label(ui, l.t("Your signature means:", "Twój podpis oznacza:"));
    let words = MEANINGS.map(|meaning| meaning_word(l, meaning));
    let on = MEANINGS
        .iter()
        .position(|meaning| form.meaning == Some(*meaning))
        .unwrap_or(MEANINGS.len());
    if let Some(chosen) = look::segmented(ui, &words, on) {
        form.meaning = Some(MEANINGS[chosen]);
    }
    look::label(
        ui,
        l.t(
            "Did you find a mistake in this result?",
            "Czy w tym wyniku znaleziono błąd?",
        ),
    );
    let words = [mistake_word(l, false), mistake_word(l, true)];
    let on = form.mistake.map_or(words.len(), usize::from);
    if let Some(chosen) = look::segmented(ui, &words, on) {
        form.mistake = Some(chosen == 1);
    }
    let asked = ui.label(l.t("Why? (required)", "Dlaczego? (wymagane)"));
    let editor = egui::TextEdit::multiline(&mut form.reason)
        .desired_rows(3)
        .desired_width(f32::INFINITY)
        .hint_text(l.t(
            "Write why, in a sentence or two",
            "Napisz dlaczego, w jednym lub dwóch zdaniach",
        ));
    let written = widgets::reveal_focus(ui.add(editor).labelled_by(asked.id));
    let mut writing = written.gained_focus() || written.changed();
    if card.over {
        let (value, limit) = figures::observed(&card.recorded);
        look::notice(
            ui,
            Ink::Amber,
            "",
            &format!(
                "{} {} {} ({}, {} {limit}).",
                l.t("Note: point", "Uwaga: punkt"),
                key.sample,
                l.t("is over the limit", "jest ponad granicą"),
                value.unwrap_or_default(),
                l.t("limit", "granica"),
            ),
        );
    }
    if let Some(sentence) = form.saves(l) {
        ui.label(sentence);
    }
    let missing = form.missing(l, &name);
    let buttons = ui.horizontal_wrapped(|ui| {
        for decision in [Decision::Accept, Decision::Dismiss] {
            let words = button_word(l, decision, card.over);
            let style = match decision {
                Decision::Accept => look::ButtonStyle::Primary,
                _ => look::ButtonStyle::Outline,
            };
            let response = ui.add_enabled(missing.is_empty() && !b.busy, |ui: &mut Ui| {
                look::button(ui, words, style)
            });
            writing |= response.gained_focus();
            if response.clicked() {
                b.store_action = form.action(key, &name, decision);
                widgets::refocus(ui, heading);
            }
        }
        ui.add_enabled(false, |ui: &mut Ui| {
            let words = l.t("Not enough to decide", "Za mało, by rozstrzygnąć");
            look::button(ui, words, look::ButtonStyle::Outline)
        });
    });
    // Whoever writes the reason or picks a button sees the box and the buttons together; where
    // they do not both fit, the buttons win.
    if writing {
        let pressed = buttons.response.rect;
        let both = asked.rect.union(pressed);
        let fits = both.height() <= ui.clip_rect().height();
        ui.scroll_to_rect(if fits { both } else { pressed }, None);
    }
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
    ui.weak(l.t(
        "“Not enough to decide” cannot be saved: the check database holds only counted or not counted. Leave the item unjudged and it stays in the list.",
        "„Za mało, by rozstrzygnąć” nie da się zapisać: baza sprawdzeń przechowuje tylko „zaliczony” albo „niezaliczony”. Bez oceny pozycja zostaje na liście.",
    ));
    ui.weak(l.t(
        "Saved once in the check database on this computer. The claim and the files are not changed.",
        "Zapisywane raz w bazie sprawdzeń na tym komputerze. Teza i pliki się nie zmieniają.",
    ));
}
