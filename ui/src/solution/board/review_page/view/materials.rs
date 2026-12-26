//! What changed since the check, and the rows it read.
use super::*;

pub(super) fn changes(b: &mut Board<'_>, ui: &mut Ui, card: &Card) {
    let l = b.l;
    let title = l.t("What changed", "Co się zmieniło");
    section(ui, title, Icon::Branch);
    // A card is never a head alone: when nothing differs, the lines that say so are its body.
    let only_aside = card.changes.iter().all(|line| line.aside);
    look::card(ui, Some(Icon::Branch), title, None, |ui| {
        // The blocks stand against each other, as the lines of one comparison.
        ui.spacing_mut().item_spacing.y = 0.0;
        if card.changes.is_empty() {
            ui.weak(l.t(
                "No difference is listed for this check.",
                "Dla tego sprawdzenia nie wypisano żadnych różnic.",
            ));
        }
        let shown = card.changes.iter().enumerate();
        for (index, line) in shown.filter(|(_, line)| only_aside || !line.aside) {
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
                    ui.spacing_mut().item_spacing.y = 4.0;
                    ui.horizontal_wrapped(|ui| {
                        ui.colored_label(color, format!("{word}:"));
                        let said = ui.label(&line.text);
                        if let Some(exact) = &line.exact {
                            said.on_hover_text(exact);
                        }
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
    });
    let title = l.t("For and against", "Za i przeciw");
    section(ui, title, Icon::Network);
    let count = Some(card.declared.len());
    look::card(ui, Some(Icon::Network), title, count, |ui| {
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
                look::row::strip(ui, |ui| {
                    ui.weak(claim_compare::role_word(l, &result.role));
                    ui.label(&result.text);
                    if let Some(claim) = &card.claim {
                        let token = claim_compare::finding_token(ui, &result.finding, &result.role);
                        if token.clicked() {
                            let page = Page::Finding(claim.clone(), result.finding.clone());
                            b.page_out = Some((page, token.id));
                        }
                    }
                    claim_compare::described(ui, l);
                });
                look::hairline(ui);
            });
        }
    });
    let below = card.changes.iter().filter(|line| line.aside && !only_aside);
    for line in below {
        ui.weak(&line.text);
    }
}

/// `opened` is the frame in which the person turned to the data.
pub(super) fn original(b: &mut Board<'_>, ui: &mut Ui, card: &Card, opened: bool) {
    let l = b.l;
    let data = &card.original;
    let title = l.t("Original data", "Oryginalne dane");
    let count = data.rows.len() + usize::from(!data.header.is_empty());
    section(ui, title, Icon::Grid);
    look::card(ui, Some(Icon::Grid), title, Some(count), |ui| {
        // With the same file the rows below are what was checked, and the form shows the saved values.
        let differs = data.matches != Some(true);
        if let Some(saved) = card.frozen.as_ref().filter(|_| differs) {
            look::label(ui, l.t("Saved with the check", "Zapisane ze sprawdzeniem"));
            ui.label(saved).on_hover_text(&card.frozen_exact);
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
            let shown = ui.push_id(&row.sample, |ui| {
                look::hairline(ui);
                let said = if row.here {
                    ui.strong(&row.text)
                } else {
                    ui.label(&row.text)
                };
                said.on_hover_text(&row.exact);
                if let Some(page) = &row.page {
                    look::row::strip_with_end(
                        ui,
                        |_| {},
                        |ui| {
                            small_link(b, ui, l.t("Open", "Otwórz"), page.clone());
                        },
                    );
                }
            });
            // The point in question is what the person came to read.
            if opened && row.here {
                shown.response.scroll_to_me(None);
            }
        }
        if !data.rows.is_empty() {
            ui.weak(l.t(
                "These lines come straight from the files, not from a summary.",
                "Te wiersze pochodzą wprost z plików, nie z podsumowania.",
            ));
        }
    });
}
