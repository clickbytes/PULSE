//! "Why it says": what the status rests on, row by row with where each comes from.
use super::{
    super::claim_compare::{calculated, described},
    super::figures,
    super::page_sections::section,
    *,
};
use crate::icons::Icon;
use crate::solution::look::{
    self,
    sign::{sign, Sign},
    Ink,
};

const SIGN: f32 = 14.0;

/// One reason: a sign, the words, and at the right edge where they come from.
fn reason(ui: &mut Ui, shape: Sign, ink: egui::Color32, words: &str, origin: impl FnOnce(&mut Ui)) {
    look::row::line(
        ui,
        |ui| {
            let size = egui::vec2(SIGN, SIGN);
            let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
            sign(ui, rect, shape, ink);
            ui.add(egui::Label::new(words).wrap());
        },
        origin,
    );
}

pub(super) fn show(ui: &mut Ui, l: Lang, s: &Summary) {
    let title = match &s.step {
        Some(step) => {
            let word = versions::status_word(l, &step.status, s.disagrees()).to_string();
            format!(
                "{} “{}”",
                l.t("Why it says", "Dlaczego stan to"),
                word.split(':').next().unwrap_or_default()
            )
        }
        None => l
            .t("Why no status is shown", "Dlaczego nie ma stanu")
            .into(),
    };
    look::shade::show(ui, |ui| {
        section(ui, &title, Icon::Evidence);
        look::label(ui, &title);
        match (&s.history, &s.step) {
            (History::Missing, _) => {
                ui.label(l.t(
                    "This experiment has no history file, so no status is written down.",
                    "Ten eksperyment nie ma pliku historii, więc stanu nie zapisano.",
                ));
            }
            (History::Unavailable(_), _) => {
                ui.label(l.t(
                    "The history file could not be read.",
                    "Nie udało się odczytać pliku historii.",
                ));
            }
            (History::Listed, Some(step)) => {
                let words = format!(
                    "{} {}: “{}”",
                    l.t("The history file says at step", "Plik historii na etapie"),
                    step.id,
                    step.text
                );
                reason(ui, Sign::Declared, theme::ACCENT_TEXT(), &words, |ui| {
                    described(ui, l)
                });
            }
            (History::Listed, None) => {}
        }
        for finding in &s.findings {
            if finding.relation.role == "challenges" {
                let words = format!(
                    "{} {} {}: “{}”",
                    l.t("Result", "Wynik"),
                    finding.relation.finding,
                    l.t("disagrees", "się nie zgadza"),
                    finding.relation.qualification
                );
                reason(ui, Sign::Warning, theme::ROSE(), &words, |ui| {
                    described(ui, l)
                });
            }
        }
        computed(ui, l, s);
        if let Some(reason) = s.no_separate {
            let words = reason.text(l);
            self::reason(ui, Sign::Info, theme::TEXT_3(), words, |_| {});
        }
    });
}

fn computed(ui: &mut Ui, l: Lang, s: &Summary) {
    if s.over.is_empty() {
        let words = l.t(
            "PULSE finds no point of this data set over the limit.",
            "PULSE nie znajduje w tym zbiorze punktu ponad granicą.",
        );
        reason(ui, Sign::Within, theme::GREEN(), words, |ui| {
            calculated(ui, l)
        });
        return;
    }
    for (id, value) in s.over.iter().take(3) {
        let (value, limit) = figures::against(s.method, *value, s.threshold);
        let words = format!(
            "{} {id}: {value}, {} {limit}.",
            l.t("PULSE calculates point", "PULSE wylicza dla punktu"),
            l.t("over the limit of", "ponad granicą")
        );
        reason(ui, Sign::Above, theme::ROSE(), &words, |ui| {
            calculated(ui, l)
        });
    }
    if s.over.len() > 3 {
        ui.weak(format!(
            "{} · {}",
            l.t("More points over the limit", "Więcej punktów ponad granicą"),
            s.over.len() - 3
        ));
    }
}

/// What limits the status without deciding it. Nothing is said when the records give nothing.
pub(super) fn worth_knowing(ui: &mut Ui, l: Lang, s: &Summary) {
    if s.changed_after.is_none() && s.no_separate.is_none() && s.older.is_empty() {
        return;
    }
    look::row::tools(ui, |ui| {
        look::label(ui, l.t("Worth knowing", "Warto wiedzieć"));
        if s.no_separate.is_some() {
            let words = l.t(
                "No separate confirmation yet",
                "Brak niezależnego potwierdzenia",
            );
            look::pill(ui, words, Ink::Amber);
        }
    });
    if let Some((since, step)) = s.since.as_ref().zip(s.changed_after.as_ref()) {
        let words = format!(
            "{} {since}, {} {step} {}",
            l.t("The claim was changed at step", "Tezę zmieniono na etapie"),
            l.t("after step", "po tym, jak etap"),
            l.t("was listed as challenged.", "opisano jako podważenie.")
        );
        reason(ui, Sign::Changed, theme::AMBER(), &words, |ui| {
            described(ui, l)
        });
    }
    for (status, step, finding) in &s.older {
        let words = format!("{}.", problems::older_words(l, status, step, finding));
        reason(ui, Sign::Stale, theme::AMBER(), &words, |ui| {
            described(ui, l)
        });
    }
}
