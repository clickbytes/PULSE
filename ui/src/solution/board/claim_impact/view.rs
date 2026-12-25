use super::{
    super::claim_compare::link,
    narrow::{self, Choice, Verdict},
    saved_checks::inputs,
    *,
};
use pulse::solution::staleness::SharedKey;

#[derive(Clone, Default)]
struct Typed {
    from: String,
    to: String,
}

pub(in crate::solution::board) fn show(b: &mut Board<'_>, ui: &mut Ui, key: &ClaimKey) {
    let l = b.l;
    let w = b.w;
    let tasks: Option<&[Task]> = b.tasks.map(|tasks| tasks.all());
    let cached = versions::kept(
        ui.ctx(),
        versions::read_with_records(b),
        ("impact", &key.node, &key.experiment),
        || collect(w, tasks, b.staleness, key),
    );
    let Some(impact) = &*cached else {
        ui.colored_label(theme::AMBER(), l.t("Claim unavailable", "Teza niedostępna"));
        return;
    };
    let s = &impact.summary;
    crate::widgets::record_title(
        ui,
        &format!(
            "{} {}?",
            l.t(
                "What changes if you narrow claim",
                "Co się zmieni, gdy zawęzisz tezę"
            ),
            s.alias
        ),
    );
    ui.label(format!(
        "{} {}. {}",
        l.t(
            "Nothing is saved from this page. The links below belong to version",
            "Ta strona niczego nie zapisuje. Powiązania poniżej należą do wersji"
        ),
        s.revision,
        l.t(
            "A new version would need a decision for each.",
            "Nowa wersja wymagałaby decyzji o każdym z nich."
        )
    ));
    ui.weak(&s.statement);
    let typed: Typed = ui
        .data(|data| data.get_temp(typed_id(s)))
        .unwrap_or_default();
    let range =
        impact.range.and_then(
            |present| match narrow::choice(&typed.from, &typed.to, present) {
                Choice::Range(from, to) => Some((from, to)),
                _ => None,
            },
        );
    ui.horizontal_wrapped(|ui| {
        let label = match range {
            Some(_) => l.t(
                "Start a claim draft with this range",
                "Zacznij szkic z tym zakresem",
            ),
            None => l.t("Start a claim draft", "Zacznij szkic tezy"),
        };
        if widgets::reveal_focus(ui.button(label))
            .on_hover_text(l.t(
                "Opens the draft form; a chosen range becomes its scope. No link to a result is removed.",
                "Otwiera formularz szkicu; wybrany zakres staje się jego zakresem. Żadne powiązanie z wynikiem nie znika.",
            ))
            .clicked()
        {
            match range {
                Some(range) => {
                    b.draft_scope = Some((s.node.clone(), narrow::scope_text(range)));
                }
                None => b.draft_request = true,
            }
        }
        link(
            b,
            ui,
            l.t("Back to the claim", "Wróć do tezy"),
            Page::Claim(key.clone()),
        );
    });
    let mut chosen = None;
    card(ui, l.t("A narrower range", "Węższy zakres"), |ui| {
        chosen = range_fields(ui, l, impact);
    });
    let title = format!(
        "{} {}",
        l.t("Links of version", "Powiązania wersji"),
        s.revision
    );
    card(ui, &title, |ui| linked(b, ui, key, impact, chosen));
    let title = format!(
        "{} {}",
        l.t("Stays with version", "Zostaje w wersji"),
        s.revision
    );
    card(ui, &title, |ui| stays(ui, l, impact));
    card(
        ui,
        l.t(
            "Inputs of saved checks",
            "Dane wejściowe zapisanych sprawdzeń",
        ),
        |ui| inputs(b, ui, impact),
    );
    if !impact.shared.is_empty() {
        card(ui, l.t("Same data", "Te same dane"), |ui| {
            shared(ui, l, impact)
        });
    }
    card(ui, l.t("Other projects", "Inne projekty"), |ui| {
        others(ui, l, impact)
    });
}

fn typed_id(s: &Summary) -> egui::Id {
    egui::Id::unique(("claim-impact-range", &s.experiment, s.revision))
}

fn range_fields(ui: &mut Ui, l: Lang, impact: &Impact) -> Option<(f64, f64)> {
    let Some(present) = impact.range else {
        ui.label(l.t(
            "Cannot be told: the points of this claim have no position in a range.",
            "Nie da się powiedzieć: punkty tej tezy nie mają położenia w zakresie.",
        ));
        return None;
    };
    let s = &impact.summary;
    for line in range_lines(l, impact) {
        ui.weak(line);
    }
    let id = typed_id(s);
    let mut typed: Typed = ui.data(|data| data.get_temp(id)).unwrap_or_default();
    widgets::field(
        ui,
        l.t("Narrower range from s =", "Węższy zakres od s ="),
        &mut typed.from,
    );
    widgets::field(
        ui,
        l.t("Narrower range to s =", "Węższy zakres do s ="),
        &mut typed.to,
    );
    let choice = narrow::choice(&typed.from, &typed.to, present);
    ui.data_mut(|data| data.insert_temp(id, typed));
    let message = match choice {
        Choice::Range(from, to) => return Some((from, to)),
        Choice::NotChosen => l.t(
            "The new range is not chosen yet.",
            "Nowego zakresu jeszcze nie wybrano.",
        ),
        Choice::Unreadable => l.t("This is not a number.", "To nie jest liczba."),
        Choice::Empty => l.t(
            "The start is above the end.",
            "Początek leży powyżej końca.",
        ),
        Choice::NotNarrower => l.t(
            "This range is not narrower than the present one.",
            "Ten zakres nie jest węższy od obecnego.",
        ),
    };
    ui.colored_label(theme::AMBER(), message);
    None
}

fn linked(
    b: &mut Board<'_>,
    ui: &mut Ui,
    key: &ClaimKey,
    impact: &Impact,
    range: Option<(f64, f64)>,
) {
    let l = b.l;
    let w = b.w;
    if impact.links.is_empty() {
        ui.weak(l.t(
            "No findings linked to this revision",
            "Brak wyników powiązanych z tą rewizją",
        ));
    }
    for row in &impact.links {
        ui.push_id((&row.finding, &row.role), |ui| {
            ui.horizontal_wrapped(|ui| {
                let response = widgets::reveal_focus(ui.link(&row.finding));
                if response.clicked() {
                    b.page_out =
                        Some((Page::Finding(key.clone(), row.finding.clone()), response.id));
                }
                ui.label(versions::role_word(l, &row.role));
                ui.weak(&row.qualification);
                ui.weak(l.t("only described", "tylko opisane"));
            });
            if let Some(range) = range {
                effect(ui, l, row, range);
            }
        });
    }
    for (target, qualification, written) in &impact.summary.tests {
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("{} {target}", l.t("Tests", "Sprawdza")));
            ui.weak(qualification);
            if !written {
                ui.weak(l.t("No record of it", "Brak jego zapisu"));
            }
        });
        if range.is_some() {
            ui.weak(l.t(
                "Cannot be told from points what a narrower range does to this link.",
                "Z punktów nie da się powiedzieć, co węższy zakres robi z tym powiązaniem.",
            ));
        }
    }
    let s = &impact.summary;
    let mentions = versions::kept(
        ui.ctx(),
        versions::read_of(w),
        ("mentions", &s.node, &s.alias),
        || claim_page::mentions(w, &s.node, &s.alias),
    );
    let pages = widgets::page(ui, l, "claim-impact-mentions", mentions.len());
    for key in &mentions[pages] {
        let Some(doc) = w.view.documents.get(key) else {
            continue;
        };
        if let Some(page) = explorer::open_page(w, &TreeTarget::Document(key.clone())) {
            let label = format!("{} · {}", l.t("Named in", "Wymieniona w"), b.label(doc));
            ui.push_id(key, |ui| link(b, ui, &label, page));
        }
    }
}

fn effect(ui: &mut Ui, l: Lang, row: &Link, range: (f64, f64)) {
    ui.label(match narrow::verdict(row, range) {
        Verdict::CannotTell => l
            .t(
                "Cannot be told which of its points fall outside.",
                "Nie da się powiedzieć, które jego punkty wypadają poza zakres.",
            )
            .into(),
        Verdict::AllInside(of) => format!(
            "{}: {of}.",
            l.t(
                "All points it used stay inside",
                "Wszystkie jego punkty zostają w zakresie"
            )
        ),
        Verdict::AllOutside(of) => format!(
            "{}: {of}.",
            l.t(
                "All points it used fall outside",
                "Wszystkie jego punkty wypadają poza zakres"
            )
        ),
        Verdict::SomeOutside { outside, of } => format!(
            "{}: {outside} {} {of}.",
            l.t(
                "Points it used that fall outside",
                "Jego punkty poza zakresem"
            ),
            l.t("of", "z")
        ),
    });
    if row.role != "challenges" {
        return;
    }
    let names: Vec<_> = row.decisive.iter().map(|point| point.id.as_str()).collect();
    let names = names.join(", ");
    match narrow::disagreement_stays(row, range) {
        Some(true) => ui.colored_label(
            theme::ROSE(),
            format!(
                "{} ({names}). {}",
                l.t(
                    "A point that disagrees stays inside",
                    "Punkt niezgodny zostaje w zakresie"
                ),
                l.t("The disagreement stays.", "Niezgodność pozostaje.")
            ),
        ),
        Some(false) => ui.colored_label(
            theme::AMBER(),
            format!(
                "{} ({names}). {}",
                l.t(
                    "The points that disagree fall outside",
                    "Punkty niezgodne wypadają poza zakres"
                ),
                l.t(
                    "The result is not removed: it would need to be judged again.",
                    "Wynik nie znika: trzeba go ocenić od nowa."
                )
            ),
        ),
        None => ui.weak(l.t(
            "Cannot be told what this does to the disagreement.",
            "Nie da się powiedzieć, co to robi z niezgodnością.",
        )),
    };
}

fn stays(ui: &mut Ui, l: Lang, impact: &Impact) {
    let s = &impact.summary;
    ui.label(format!(
        "{} {} {}",
        l.t("Version", "Wersja"),
        s.revision + 1,
        l.t(
            "would start with no results behind it.",
            "zaczęłaby bez żadnych wyników."
        )
    ));
    if let Some(step) = &s.step {
        ui.label(format!(
            "“{}” {} {} {}.",
            versions::status_word(l, &step.status, s.disagrees()),
            l.t("at step", "na etapie"),
            step.id,
            l.t(
                "is not carried over to a new version",
                "nie przechodzi na nową wersję"
            )
        ));
    }
    match s.checks {
        None => {
            ui.weak(l.t(
                "No local check database is open, so saved checks are not shown.",
                "Nie otwarto lokalnej bazy sprawdzeń, więc zapisanych sprawdzeń nie widać.",
            ));
        }
        Some((points, assessed)) => {
            ui.label(format!(
                "{}: {points}. {}: {assessed}.",
                l.t(
                    "Points in saved checks of this version",
                    "Punkty w zapisanych sprawdzeniach tej wersji"
                ),
                l.t("Assessed by a person", "Ocenione przez człowieka")
            ));
        }
    }
}

fn shared(ui: &mut Ui, l: Lang, impact: &Impact) {
    ui.label(l.t(
        "These findings use the same data, so they are not separate confirmations.",
        "Te ustalenia korzystają z tych samych danych, więc nie są osobnymi potwierdzeniami.",
    ));
    let pages = widgets::page(ui, l, "claim-impact-shared", impact.shared.len());
    for group in &impact.shared[pages] {
        let data = match &group.key {
            SharedKey::Point {
                repository,
                path,
                sample,
            } => format!("{} {sample} · {repository}/{path}", l.t("Point", "Punkt")),
            SharedKey::Data { .. } => l.t("The same data file", "Ten sam plik danych").into(),
        };
        let findings: Vec<_> = group.findings.iter().map(|f| f.finding.as_str()).collect();
        ui.weak(format!("{data}: {}", findings.join(", ")));
    }
}

fn others(ui: &mut Ui, l: Lang, impact: &Impact) {
    ui.label(l.t(
        "PULSE holds no “depends on” link from this claim to another project, so none can be listed.",
        "PULSE nie ma powiązania „zależy od” z tej tezy do innego projektu, więc żadnego nie pokaże.",
    ));
    for neighbour in &impact.neighbours {
        ui.weak(format!(
            "{} {} {}: “{}” {}",
            neighbour.project,
            l.t("has its own claim", "ma własną tezę"),
            impact.summary.alias,
            neighbour.statement,
            l.t(
                "Same name, another project: not a dependent.",
                "Ta sama nazwa, inny projekt: to nie jest teza zależna."
            )
        ));
    }
}
