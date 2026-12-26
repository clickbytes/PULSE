use super::super::page_sections::section;
use super::*;
use crate::icons::Icon;
use crate::solution::look::columns::Width;
use crate::solution::look::{
    self,
    diff::{diff, Change},
    ButtonStyle, Ink, Origin,
};

pub(in crate::solution::board) fn link(b: &mut Board<'_>, ui: &mut Ui, label: &str, page: Page) {
    let response = look::button(ui, label, ButtonStyle::Soft);
    if response.clicked() {
        b.page_out = Some((page, response.id));
    }
}

/// Marks what only the history file says.
pub(in crate::solution::board) fn described(ui: &mut Ui, l: Lang) {
    look::origin(ui, Origin::Declared, l.t("only described", "tylko opisane")).on_hover_text(l.t(
        "Written in the project's history file; PULSE has not run or checked it.",
        "Zapisane w pliku historii projektu; PULSE tego nie uruchomił ani nie sprawdził.",
    ));
}

/// Marks a place where nothing is written down.
pub(in crate::solution::board) fn missing(ui: &mut Ui, l: Lang) {
    look::origin(ui, Origin::Absent, l.t("missing", "brak"));
}

/// Marks what PULSE worked out itself from the data.
pub(in crate::solution::board) fn calculated(ui: &mut Ui, l: Lang) {
    look::origin(ui, Origin::Computed, l.t("calculated", "obliczone")).on_hover_text(l.t(
        "Calculated by PULSE from the data file as it was read.",
        "Obliczone przez PULSE z odczytanego pliku danych.",
    ));
}

/// The code of a result, which opens it.
pub(in crate::solution::board) fn finding_token(
    ui: &mut Ui,
    finding: &str,
    role: &str,
) -> egui::Response {
    let ink = if role == "challenges" {
        Ink::Conflict
    } else {
        Ink::Finding
    };
    let response = look::token_link(ui, finding, ink);
    // It leads to the page of the result, so it is a link to whoever reads the screen.
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, finding));
    response
}

pub(in crate::solution::board) fn role_pill(ui: &mut Ui, l: Lang, role: &str) {
    let ink = match role {
        "supports" => Ink::Green,
        "challenges" => Ink::Rose,
        _ => Ink::Muted,
    };
    look::pill(ui, role_word(l, role), ink);
}

pub(in crate::solution::board) fn status_ink(status: &str, disagrees: bool) -> Ink {
    match status {
        "Contested" if disagrees => Ink::Rose,
        "Contested" | "Revised" => Ink::Amber,
        "Supported" => Ink::Green,
        _ => Ink::Muted,
    }
}

const TITLE: f32 = 19.0;
const HEAD_TITLE: f32 = 17.0;
/// From this width the buttons of the head stand at its right edge.
const HEAD_APART: f32 = 640.0;
/// The size of a name and its value.
const PAIR: f32 = 13.0;
/// Under this width the two versions stand one after the other.
const SIDE_BY_SIDE: f32 = 560.0;
const SIDES: [Width; 2] = [Width::Share(1.), Width::Share(1.)];

pub(in crate::solution::board) fn show(b: &mut Board<'_>, ui: &mut Ui, key: &ClaimKey) {
    let l = b.l;
    let w = b.w;
    let Some(comparison) = compare(w, b.tasks.map(|tasks| tasks.all()), key) else {
        ui.colored_label(theme::AMBER(), l.t("Claim unavailable", "Teza niedostępna"));
        return;
    };
    body(b, ui, key, &comparison);
}

/// The code of the claim, the ways onward, and the two versions as the title.
fn head(b: &mut Board<'_>, ui: &mut Ui, key: &ClaimKey, comparison: &Comparison) {
    let (l, w) = (b.l, b.w);
    let current = comparison.current.revision;
    let code = |ui: &mut Ui| {
        look::token(ui, &comparison.alias, Ink::Claim);
        ui.weak(l.t("comparison of versions", "porównanie wersji"));
    };
    let open = format!(
        "{} {current}",
        l.t("Open claim version", "Otwórz tezę, wersja")
    );
    let narrow = l.t(
        "What if the claim is narrowed?",
        "Co, jeśli teza zostanie zawężona?",
    );
    let narrowed = consequences(w, key);
    if ui.available_width() >= HEAD_APART {
        look::row::strip_with_end(ui, code, |ui| {
            // Drawn from the right edge, so the last one comes first.
            if let Some(page) = narrowed {
                link(b, ui, narrow, page);
            }
            link(b, ui, &open, Page::Claim(key.clone()));
        });
    } else {
        look::row::tools(ui, |ui| {
            code(ui);
            link(b, ui, &open, Page::Claim(key.clone()));
            if let Some(page) = narrowed {
                link(b, ui, narrow, page);
            }
        });
    }
    let claim = format!("{} {}", l.t("Claim", "Teza"), comparison.alias);
    let title = match &comparison.previous {
        Some(previous) => format!(
            "{claim} · {} ↔ {}",
            version(l, previous.revision),
            version(l, current)
        ),
        None => format!("{claim} · {}", version(l, current)),
    };
    let title = egui::RichText::new(title)
        .font(crate::fonts::sized(crate::fonts::Role::Title, TITLE))
        .color(theme::TEXT());
    ui.add(egui::Label::new(title).wrap());
}

fn body(b: &mut Board<'_>, ui: &mut Ui, key: &ClaimKey, comparison: &Comparison) {
    let l = b.l;
    head(b, ui, key, comparison);
    let current = &comparison.current;
    let Some(previous) = &comparison.previous else {
        ui.label(l.t(
            "This is the first version of the claim. There is nothing earlier to compare with.",
            "To pierwsza wersja tezy. Nie ma wcześniejszej, z którą można porównać.",
        ));
        return;
    };
    if let Some(reason) = &comparison.history_problem {
        look::notice(
            ui,
            Ink::Amber,
            l.t(
                "Declared history unavailable",
                "Zadeklarowana historia jest niedostępna",
            ),
            reason,
        );
    }
    ui.weak(l.t(
        "Each side shows only what is recorded for that version.",
        "Każda strona pokazuje tylko to, co zapisano dla danej wersji.",
    ));
    sides(ui, l, comparison, previous);
    let changed = l.t("What changed", "Co się zmieniło");
    look::card(ui, None, changed, None, |ui| {
        look::label(ui, l.t("Where it applies", "Gdzie obowiązuje"));
        ui.push_id("scope", |ui| {
            difference(
                ui,
                l,
                (previous.revision, previous.scope.iter().cloned().collect()),
                (current.revision, current.scope.iter().cloned().collect()),
            );
        });
        look::label(ui, l.t("What it says", "Treść"));
        ui.push_id("statement", |ui| {
            difference(
                ui,
                l,
                (previous.revision, previous.statements.clone()),
                (current.revision, current.statements.clone()),
            );
        });
        look::label(ui, l.t("How it is tested", "Jak się ją sprawdza"));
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
    let results = l.t("Results that differ", "Wyniki, które się różnią");
    section(ui, results, crate::icons::of(crate::icons::Thing::Result));
    look::card(ui, None, results, None, |ui| {
        evidence(b, ui, key, comparison, previous)
    });
}

/// One line of the comparison: what both versions say about the same thing.
#[derive(Clone, Copy)]
enum Row {
    Head,
    Step,
    Scope,
    Statement,
    Tested,
    Status,
}

const PARTS: [Row; 6] = [
    Row::Head,
    Row::Step,
    Row::Scope,
    Row::Statement,
    Row::Tested,
    Row::Status,
];

/// The two versions level with each other, line by line; one after the other when narrow.
fn sides(ui: &mut Ui, l: Lang, comparison: &Comparison, previous: &Side) {
    let current = &comparison.current;
    let changed = comparison.changed_after.as_deref();
    let cell = |ui: &mut Ui, side: &Side, part: Row| {
        let after = changed.filter(|_| side.revision == current.revision);
        ui.push_id((side.revision, part as u8), |ui| {
            line(ui, l, &comparison.alias, side, part, after);
        });
    };
    if ui.available_width() >= SIDE_BY_SIDE {
        for part in PARTS {
            outline(ui, l, part);
            look::columns::columns(ui, &SIDES, 16.0, |ui, i| {
                cell(ui, [previous, current][i], part);
            });
            look::hairline(ui);
        }
    } else {
        for side in [previous, current] {
            for part in PARTS {
                if side.revision == previous.revision {
                    outline(ui, l, part);
                }
                cell(ui, side, part);
            }
            look::hairline(ui);
        }
    }
}

/// A name at the left, its value and mark at the right; a long value wraps there, not under.
fn pair(ui: &mut Ui, name: &str, value: &str, mark: impl FnOnce(&mut Ui)) {
    let words = |words: &str| egui::RichText::new(words).size(PAIR).color(theme::TEXT());
    let font = egui::FontId::proportional(PAIR);
    let taken = ui
        .painter()
        .layout_no_wrap(name.to_owned(), font, theme::TEXT())
        .size()
        .x;
    look::row::line(
        ui,
        |ui| {
            ui.add(egui::Label::new(words(name)).wrap());
        },
        |ui| {
            let room = (ui.available_width() - taken - 2.0 * PAIR).max(ui.available_width() / 2.0);
            let right = egui::Layout::right_to_left(egui::Align::Min);
            ui.allocate_ui_with_layout(egui::vec2(room, 0.0), right, |ui| {
                mark(ui);
                ui.add(egui::Label::new(words(value)).wrap());
            });
        },
    );
}

/// The lines "On this page" lists, said before they are drawn.
fn outline(ui: &mut Ui, l: Lang, part: Row) {
    let (title, icon) = match part {
        Row::Scope => (
            l.t("Where it applies", "Gdzie obowiązuje"),
            crate::icons::of(crate::icons::Thing::Claim),
        ),
        Row::Statement => (l.t("What it says", "Treść"), Icon::Evidence),
        Row::Tested => (l.t("How it is tested", "Jak się ją sprawdza"), Icon::Check),
        _ => return,
    };
    section(ui, title, icon);
}

fn line(ui: &mut Ui, l: Lang, alias: &str, side: &Side, part: Row, after: Option<&str>) {
    let absent = l.t("not written down", "nie zapisano");
    match part {
        Row::Head => {
            let title = format!(
                "{} {alias}, {} {}",
                l.t("Claim", "Teza"),
                l.t("version", "wersja"),
                side.revision
            );
            look::row::strip_with_end(
                ui,
                |ui| {
                    let size = egui::vec2(16.0, 16.0);
                    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                    let sign = crate::icons::of(crate::icons::Thing::Claim);
                    crate::icons::paint(ui, sign, rect, Ink::Claim.color());
                    let title = egui::RichText::new(title)
                        .font(crate::fonts::sized(crate::fonts::Role::Title, HEAD_TITLE))
                        .color(theme::TEXT());
                    ui.add(egui::Label::new(title).wrap());
                },
                |ui| {
                    look::pill(ui, &version(l, side.revision), Ink::Muted);
                },
            );
        }
        Row::Step => {
            let name = l.t("Step", "Etap");
            match &side.step {
                Some(step) => {
                    let value = format!("{} {}", l.t("since step", "od etapu"), step.id);
                    pair(ui, name, &value, |ui| described(ui, l));
                    ui.weak(&step.text);
                }
                None => {
                    pair(ui, name, absent, |ui| missing(ui, l));
                }
            }
        }
        Row::Scope => {
            let name = l.t("Where it applies", "Gdzie obowiązuje");
            let scope = side.scope.as_deref();
            pair(ui, name, scope.unwrap_or(absent), |ui| match scope {
                Some(_) => described(ui, l),
                None => missing(ui, l),
            });
            let Some(step) = &side.step else {
                return;
            };
            match after {
                Some(contested) => {
                    let words = format!(
                        "{} · {contested} → {}",
                        l.t("after data", "po danych"),
                        step.id
                    );
                    look::pill(ui, &words, Ink::Amber);
                    ui.weak(format!(
                        "{} {contested} {} {}.",
                        l.t("Step", "Etap"),
                        l.t(
                            "is listed as challenged and comes before",
                            "jest opisany jako podważenie i poprzedza"
                        ),
                        version(l, side.revision)
                    ));
                }
                None => {
                    let words = l.t("order declared", "kolejność zadeklarowana");
                    look::pill(ui, words, Ink::Muted);
                }
            }
        }
        Row::Statement => {
            ui.weak(l.t("What it says", "Treść"));
            if side.statements.is_empty() {
                ui.label(l.t(
                    "The wording of this version is not written down.",
                    "Treści tej wersji nie zapisano.",
                ));
                missing(ui, l);
            }
            for statement in &side.statements {
                ui.label(statement);
            }
        }
        Row::Tested => {
            ui.weak(l.t("How it is tested", "Jak się ją sprawdza"));
            if side.criteria.is_empty() {
                ui.label(absent);
                missing(ui, l);
            }
            for (method, limit) in &side.criteria {
                ui.label(criterion(l, *method, *limit));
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
        }
        Row::Status => {
            ui.weak(l.t(
                "Last recorded status while current",
                "Ostatni zapisany stan, gdy obowiązywała",
            ));
            let Some(last) = &side.last else {
                ui.label(absent);
                return;
            };
            let disagrees = side
                .results
                .iter()
                .flatten()
                .any(|row| row.role == "challenges");
            ui.label(format!(
                "{} · {} {}",
                status_word(l, &last.status, disagrees),
                l.t("at step", "na etapie"),
                last.id
            ));
            ui.weak(&last.text);
            described(ui, l);
        }
    }
}

fn difference(ui: &mut Ui, l: Lang, before: (i64, Vec<String>), after: (i64, Vec<String>)) {
    let (old_revision, old) = before;
    let (new_revision, new) = after;
    if let ([old], [new]) = (old.as_slice(), new.as_slice()) {
        if old == new {
            let words = format!("{} · {new}", l.t("Unchanged", "Bez zmian"));
            diff(ui, Change::Same, &words);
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
                    let words = format!("{}: {text}", l.t("Removed", "Usunięto"));
                    diff(ui, Change::Minus, &words);
                }
                Part::Added(text) => {
                    let words = format!("{}: {text}", l.t("Added", "Dodano"));
                    diff(ui, Change::Plus, &words);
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
        look::notice(
            ui,
            Ink::Amber,
            "",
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
            look::row::line(
                ui,
                |ui| {
                    ui.label(change);
                    let response = finding_token(ui, &row.finding, &row.role);
                    if response.clicked() {
                        b.page_out =
                            Some((Page::Finding(key.clone(), row.finding.clone()), response.id));
                    }
                    role_pill(ui, l, &row.role);
                    ui.weak(&row.qualification);
                },
                |ui| described(ui, l),
            );
        });
    }
    ui.weak(l.t(
        "Each result is linked to one version. Whether it says anything about the other is for a person to decide.",
        "Każdy wynik jest powiązany z jedną wersją. Czy mówi coś o drugiej, rozstrzyga człowiek.",
    ));
}
