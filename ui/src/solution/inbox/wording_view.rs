use super::*;
use pulse::verification::editorial::wording::{ClaimComparison, ClaimWording, ScopeWording};
use widgets::{card, excerpt, identifier, paired};

pub(super) fn show(ui: &mut Ui, l: Lang, c: &ClaimComparison) {
    ui.push_id(
        (
            "claim-wording",
            &c.session,
            &c.manifest_hash,
            &c.assessed.source.hash,
            &c.selected.source.hash,
        ),
        |ui| {
            identifier(ui, l.t("Selected snapshot", "Wybrany zapis"), &c.session);
            identifier(
                ui,
                l.t("Selected manifest digest", "Skrót wybranego manifestu"),
                &c.manifest_hash,
            );
            ui.weak(l.t(
                "The selected snapshot identifies a version. This comparison does not establish revision order.",
                "Wybrany zapis wskazuje wersję. To porównanie nie ustala kolejności rewizji.",
            ));
            if c.reused_claim_revision {
                ui.colored_label(
                    theme::AMBER(),
                    l.t(
                        "The experiment wording differs under the same claim revision.",
                        "Brzmienie tezy różni się mimo tego samego numeru rewizji.",
                    ),
                );
            }
            paired(ui, |ui, column| {
                let assessed = column == 0;
                let wording = if assessed { &c.assessed } else { &c.selected };
                let title = if assessed {
                    l.t("Reviewed claim", "Oceniona teza")
                } else {
                    l.t(
                        "Selected comparison claim",
                        "Wybrana teza do porównania",
                    )
                };
                card(ui, title, |ui| side(ui, l, wording, assessed));
            });
        },
    );
}

fn side(ui: &mut Ui, l: Lang, wording: &ClaimWording, assessed: bool) {
    let source = &wording.source;
    ui.label(format!("{}/{}", source.repository, source.path));
    identifier(
        ui,
        l.t("Source revision", "Rewizja źródła"),
        &source.revision,
    );
    identifier(ui, l.t("Source digest", "Skrót źródła"), &source.hash);
    if let Some(revision) = wording.claim_revision {
        ui.label(format!(
            "{} · {revision}",
            l.t("Claim revision", "Rewizja tezy")
        ));
    }

    let (statement, show_statement, hide_statement) = if assessed {
        (
            l.t("Frozen statement", "Utrwalona treść tezy"),
            l.t(
                "Show full reviewed statement",
                "Pokaż pełną treść ocenionej tezy",
            ),
            l.t(
                "Hide full reviewed statement",
                "Zwiń pełną treść ocenionej tezy",
            ),
        )
    } else {
        (
            l.t(
                "Statement from selected snapshot",
                "Treść tezy z wybranego zapisu",
            ),
            l.t(
                "Show full selected statement",
                "Pokaż pełną treść wybranej tezy",
            ),
            l.t(
                "Hide full selected statement",
                "Zwiń pełną treść wybranej tezy",
            ),
        )
    };
    ui.strong(statement);
    ui.push_id("statement", |ui| {
        excerpt(ui, &wording.statement, show_statement, hide_statement);
    });

    ui.strong(l.t("Scope", "Zakres"));
    match &wording.scope {
        ScopeWording::Explicit(text) => {
            ui.weak(l.t(
                "Explicit Scope section from the exact source above.",
                "Jawna sekcja zakresu z dokładnej wersji źródła wskazanej powyżej.",
            ));
            let (show, hide) = if assessed {
                (
                    l.t(
                        "Show full reviewed scope",
                        "Pokaż pełny zakres ocenionej tezy",
                    ),
                    l.t(
                        "Hide full reviewed scope",
                        "Zwiń pełny zakres ocenionej tezy",
                    ),
                )
            } else {
                (
                    l.t(
                        "Show full selected scope",
                        "Pokaż pełny zakres wybranej tezy",
                    ),
                    l.t(
                        "Hide full selected scope",
                        "Zwiń pełny zakres wybranej tezy",
                    ),
                )
            };
            ui.push_id("scope", |ui| excerpt(ui, text, show, hide));
        }
        missing => {
            ui.weak(match missing {
                ScopeWording::Absent => l.t(
                    "The exact document has no Scope section.",
                    "Dokument w tej wersji nie zawiera sekcji zakresu.",
                ),
                ScopeWording::Ambiguous => l.t(
                    "The exact document has ambiguous Scope wording.",
                    "Sekcja zakresu w tej wersji dokumentu jest niejednoznaczna.",
                ),
                ScopeWording::Unavailable => l.t(
                    "The exact source for this Scope is unavailable.",
                    "Dokładna wersja źródła zakresu jest niedostępna.",
                ),
                ScopeWording::NotRepresented => l.t(
                    "This experiment schema has no claim Scope field.",
                    "Schemat eksperymentu nie zawiera pola zakresu tezy.",
                ),
                ScopeWording::Explicit(_) => unreachable!(),
            });
        }
    }
}

#[cfg(test)]
mod tests;
