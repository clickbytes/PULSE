//! What changed since the check, and the rows it read.
use super::*;

pub(super) fn changes(b: &mut Board<'_>, ui: &mut Ui, card: &Card) {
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
        let shade = egui::Frame::new()
            .fill(look::mix(color, theme::PANEL(), 0.1))
            .inner_margin(egui::Margin::symmetric(15, 9))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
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
            });
        let edge = shade.response.rect;
        ui.painter().vline(
            edge.left() + 1.0,
            edge.y_range(),
            egui::Stroke::new(2.0, color),
        );
    }
    let words = format!(
        "{} ({})",
        l.t("For and against", "Za i przeciw"),
        card.declared.len()
    );
    look::label(ui, &words);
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

pub(super) fn original(b: &mut Board<'_>, ui: &mut Ui, card: &Card) {
    let l = b.l;
    let data = &card.original;
    if let Some(saved) = &card.frozen {
        look::label(ui, l.t("Saved with the check", "Zapisane ze sprawdzeniem"));
        ui.label(saved);
        look::hairline(ui);
        look::label(
            ui,
            l.t(
                "The current file, for comparison",
                "Bieżący plik, do porównania",
            ),
        );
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
            look::notice(ui, Ink::Amber, "", l.t(
                    "The file differs from the one the check read. These rows are the current ones, not what was checked.",
                    "Plik różni się od tego, który czytało sprawdzenie. To są bieżące wiersze, nie to, co sprawdzono.",
                ),
            );
        }
        None if !data.rows.is_empty() => {
            look::notice(ui, Ink::Amber, "", l.t(
                    "It is not known whether this is the file the check read. These rows are the current ones.",
                    "Nie wiadomo, czy to plik, który czytało sprawdzenie. To są bieżące wiersze.",
                ),
            );
        }
        None => {}
    }
    if let Some(problem) = &data.problem {
        look::notice(ui, Ink::Amber, "", problem);
    }
    for row in &data.rows {
        ui.push_id(&row.sample, |ui| {
            look::hairline(ui);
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
