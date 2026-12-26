use super::{
    super::claim_compare::{described, finding_token, link, missing},
    super::map_page,
    super::page_sections::section,
    narrow::{self, Choice, Verdict},
    saved_checks::inputs,
    *,
};
use crate::icons::{self, Icon, Thing};
use crate::solution::look::columns::Width;
use crate::solution::look::{self, ButtonStyle, Ink};
use pulse::solution::staleness::SharedKey;

const TITLE: f32 = 17.0;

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
        let words = l.t("Claim unavailable", "Teza niedostępna");
        look::notice(ui, Ink::Amber, "", words);
        return;
    };
    let s = &impact.summary;
    let title = format!(
        "{} {}?",
        l.t(
            "What changes if you narrow claim",
            "Co się zmieni, gdy zawęzisz tezę"
        ),
        s.alias
    );
    let title = egui::RichText::new(title)
        .font(crate::fonts::sized(crate::fonts::Role::Title, TITLE))
        .color(theme::TEXT());
    ui.add(egui::Label::new(title).wrap());
    body(b, ui, key, impact);
}

/// What the page is for, the range, the two ways on, then everything it would touch.
fn body(b: &mut Board<'_>, ui: &mut Ui, key: &ClaimKey, impact: &Impact) {
    let l = b.l;
    let s = &impact.summary;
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
    // The ways on stand before the long list, so that they are on the first screen.
    let narrower = l.t("The narrower range", "Węższy zakres");
    part(ui, narrower, icons::of(Thing::Data));
    let chosen = range_fields(ui, l, impact);
    buttons(b, ui, key, impact, chosen);
    let touched = l.t("What it would touch", "Czego to dotyczy");
    part(ui, touched, Icon::Relations);
    rows(b, ui, key, impact, chosen);
    let saved = l.t(
        "Inputs of saved checks",
        "Dane wejściowe zapisanych sprawdzeń",
    );
    section(ui, saved, Icon::Check);
    look::card(ui, None, saved, None, |ui| inputs(b, ui, impact));
    if !impact.shared.is_empty() {
        let same = l.t("Same data", "Te same dane");
        section(ui, same, icons::of(Thing::Data));
        look::card(ui, None, same, None, |ui| shared(ui, l, impact));
    }
    mentioned(b, ui, impact);
}

/// A heading of the page, listed under "On this page".
fn part(ui: &mut Ui, title: &str, icon: Icon) {
    section(ui, title, icon);
    look::label(ui, title);
}

fn buttons(
    b: &mut Board<'_>,
    ui: &mut Ui,
    key: &ClaimKey,
    impact: &Impact,
    range: Option<(f64, f64)>,
) {
    let l = b.l;
    let s = &impact.summary;
    look::row::tools(ui, |ui| {
        let label = match range {
            Some(_) => l.t(
                "Start a claim draft with this range",
                "Zacznij szkic z tym zakresem",
            ),
            None => l.t("Start a claim draft", "Zacznij szkic tezy"),
        };
        if look::button(ui, label, ButtonStyle::Primary)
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
        let back = l.t("Cancel", "Anuluj");
        let response = look::button(ui, back, ButtonStyle::Outline).on_hover_text(l.t(
            "Back to the claim. Nothing was saved.",
            "Powrót do tezy. Nic nie zapisano.",
        ));
        if response.clicked() {
            b.page_out = Some((Page::Claim(key.clone()), response.id));
        }
    });
    ui.weak(l.t(
        "This opens a draft only. No link to a result is removed.",
        "To otwiera tylko szkic. Żadne powiązanie z wynikiem nie znika.",
    ));
}

/// Records of the project that name the claim, after everything that decides.
fn mentioned(b: &mut Board<'_>, ui: &mut Ui, impact: &Impact) {
    let l = b.l;
    let w = b.w;
    let s = &impact.summary;
    let mentions = versions::kept(
        ui.ctx(),
        versions::read_of(w),
        ("mentions", &s.node, &s.alias),
        || claim_page::mentions(w, &s.node, &s.alias),
    );
    if !mentions.is_empty() {
        let records = l.t("Records that name it", "Zapisy, które ją wymieniają");
        part(ui, records, Icon::Evidence);
    }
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
    let two = [Width::Share(1.), Width::Share(1.)];
    look::columns::columns(ui, &two, 16.0, |ui, i| {
        let (label, value, end) = if i == 0 {
            let label = l.t("Narrower range from s =", "Węższy zakres od s =");
            (label, &mut typed.from, present.0)
        } else {
            let label = l.t("Narrower range to s =", "Węższy zakres do s =");
            (label, &mut typed.to, present.1)
        };
        let label = ui.label(label);
        let field = egui::TextEdit::singleline(value)
            .desired_width(f32::INFINITY)
            .hint_text(end.to_string());
        widgets::reveal_focus(ui.add(field).labelled_by(label.id));
    });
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

/// One thing a narrower claim would touch: its sign, the sentence and where it comes from. The
/// sentence wraps, because a consequence said only here must not be cut.
fn item(
    ui: &mut Ui,
    sign: Icon,
    ink: Ink,
    words: impl FnOnce(&mut Ui),
    origin: impl FnOnce(&mut Ui),
) {
    look::row::strip_with_end(
        ui,
        |ui| {
            let size = egui::vec2(15.0, 15.0);
            let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
            icons::paint(ui, sign, rect, ink.color());
            // One block beside the sign, so that a second line starts under the words.
            let room = egui::vec2(
                ui.available_size_before_wrap().x,
                ui.spacing().interact_size.y,
            );
            let block = egui::Layout::left_to_right(egui::Align::Center).with_main_wrap(true);
            ui.allocate_ui_with_layout(room, block, words);
        },
        origin,
    );
}

/// The links of the present version, what follows from a new one, and the other projects.
fn rows(
    b: &mut Board<'_>,
    ui: &mut Ui,
    key: &ClaimKey,
    impact: &Impact,
    range: Option<(f64, f64)>,
) {
    let l = b.l;
    let s = &impact.summary;
    if impact.links.is_empty() {
        ui.weak(l.t(
            "No findings linked to this revision",
            "Brak wyników powiązanych z tą rewizją",
        ));
    }
    for row in &impact.links {
        ui.push_id((&row.finding, &row.role), |ui| {
            let (sign, ink, how) = match row.role.as_str() {
                "challenges" => (
                    Icon::Conflicts,
                    Ink::Conflict,
                    l.t("disagrees with claim", "nie zgadza się z tezą"),
                ),
                "supports" => (
                    icons::of(Thing::Result),
                    Ink::Finding,
                    l.t("supports claim", "wspiera tezę"),
                ),
                other => (icons::of(Thing::Result), Ink::Finding, other),
            };
            item(
                ui,
                sign,
                ink,
                |ui| {
                    ui.label(l.t("Result", "Wynik"));
                    let response = finding_token(ui, &row.finding, &row.role);
                    if response.clicked() {
                        b.page_out =
                            Some((Page::Finding(key.clone(), row.finding.clone()), response.id));
                    }
                    ui.label(format!("{how} {}", s.alias));
                    ui.weak(format!(
                        "“{}” · {} {}",
                        row.qualification,
                        l.t("stays with version", "zostaje przy wersji"),
                        s.revision
                    ));
                },
                |ui| described(ui, l),
            );
            if let Some(range) = range {
                effect(ui, l, row, range);
            }
        });
    }
    tested(b, ui, key, impact, range);
    stays(ui, l, impact);
    others(ui, l, impact);
}

/// What the history file says that the claim tests.
fn tested(
    b: &mut Board<'_>,
    ui: &mut Ui,
    key: &ClaimKey,
    impact: &Impact,
    range: Option<(f64, f64)>,
) {
    let (l, w) = (b.l, b.w);
    let s = &impact.summary;
    for (target, qualification, written) in &s.tests {
        let page = key
            .resolve(w)
            .and_then(|experiment| map_page::tested_page(w, experiment, target));
        ui.push_id(("tests", target), |ui| {
            item(
                ui,
                icons::of(Thing::Hypothesis),
                Ink::Question,
                |ui| {
                    ui.label(format!(
                        "{} {} {}",
                        l.t("Claim", "Teza"),
                        s.alias,
                        l.t("tests", "sprawdza")
                    ));
                    match page {
                        Some(page) => {
                            let response = look::token_link(ui, target, Ink::Question);
                            if response.clicked() {
                                b.page_out = Some((page, response.id));
                            }
                        }
                        None => {
                            ui.label(target).on_hover_text(map_page::unwritten(l));
                        }
                    }
                    ui.weak(qualification);
                    if !written {
                        ui.weak(l.t("No record of it", "Brak jego zapisu"));
                    }
                },
                |ui| described(ui, l),
            );
        });
        if range.is_some() {
            ui.weak(l.t(
                "Cannot be told from points what a narrower range does to this link.",
                "Z punktów nie da się powiedzieć, co węższy zakres robi z tym powiązaniem.",
            ));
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
    item(
        ui,
        Icon::Clock,
        Ink::Muted,
        |ui| {
            ui.label(format!(
                "{} {} {}",
                l.t("Version", "Wersja"),
                s.revision + 1,
                l.t(
                    "would start with no results behind it.",
                    "zaczęłaby bez żadnych wyników."
                )
            ));
        },
        |_| {},
    );
    if let Some(step) = &s.step {
        item(
            ui,
            Icon::Evidence,
            Ink::Muted,
            |ui| {
                ui.label(format!(
                    "“{}” {} {} {} {}",
                    versions::status_word(l, &step.status, s.disagrees()),
                    l.t("at step", "z etapu"),
                    step.id,
                    l.t("stays with version", "zostaje przy wersji"),
                    s.revision
                ));
                ui.weak(l.t(
                    "It is not carried over to a new version.",
                    "Nie przechodzi na nową wersję.",
                ));
            },
            |ui| described(ui, l),
        );
    }
    item(
        ui,
        Icon::Check,
        Ink::Muted,
        |ui| match s.checks {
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
        },
        |_| {},
    );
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
    let project = icons::of(Thing::Project);
    item(
        ui,
        project,
        Ink::Muted,
        |ui| {
            ui.label(l.t(
                "No claim of another project is known to depend on it.",
                "Nie wiadomo o tezie innego projektu, która od niej zależy.",
            ));
            ui.weak(l.t(
                "PULSE holds no “depends on” link from this claim to another project, so none can be listed.",
                "PULSE nie ma powiązania „zależy od” z tej tezy do innego projektu, więc żadnego nie pokaże.",
            ));
        },
        |ui| missing(ui, l),
    );
    for neighbour in &impact.neighbours {
        item(
            ui,
            project,
            Ink::Muted,
            |ui| {
                ui.label(format!(
                    "{} {} {}",
                    neighbour.project,
                    l.t("has its own claim", "ma własną tezę"),
                    impact.summary.alias
                ));
                ui.weak(format!(
                    "“{}” {}",
                    neighbour.statement,
                    l.t(
                        "Same name, another project: not a dependent.",
                        "Ta sama nazwa, inny projekt: to nie jest teza zależna."
                    )
                ));
            },
            |_| {},
        );
    }
}
