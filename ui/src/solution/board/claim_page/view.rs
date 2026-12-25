use super::{
    super::claim_compare::{described, link},
    super::figures,
    *,
};

/// A link to a thing that has a card: the card opens from it by hover and keyboard focus.
fn chip(b: &mut Board<'_>, ui: &mut Ui, label: &str, page: Page, target: TreeTarget) {
    let response = widgets::reveal_focus(ui.button(label));
    if response.clicked() {
        b.page_out = Some((page.clone(), response.id));
    }
    match thing_card::attach(ui, b.l, b.w, &response, &target) {
        Some(thing_card::CardAction::Open) => b.page_out = Some((page, response.id)),
        Some(thing_card::CardAction::QuickLook) => {
            b.detail_action = Some((target, explorer::Action::Peek));
        }
        _ => {}
    }
}

fn coverage(l: Lang, points: usize, of: Option<usize>) -> String {
    match of {
        Some(of) => format!(
            "{points} {} {of} {}",
            l.t("of", "z"),
            l.t("grid points", "punktów siatki")
        ),
        None => format!("{} · {points}", l.t("Points", "Punkty")),
    }
}

/// The claim page. A picked finding is returned with the id that restores focus;
/// other links go through `page_out`, and a draft through `draft_request`.
pub(in crate::solution::board) fn show(
    b: &mut Board<'_>,
    ui: &mut Ui,
    key: &ClaimKey,
) -> Option<(String, egui::Id)> {
    let l = b.l;
    let w = b.w;
    let Some(s) = summary(w, b.tasks.map(|tasks| tasks.all()), key) else {
        ui.colored_label(theme::AMBER(), l.t("Claim unavailable", "Teza niedostępna"));
        return None;
    };
    header(ui, l, &s);
    actions(b, ui, key, &s);
    let mut picked = None;
    card(
        ui,
        l.t(
            "For and against · declared findings",
            "Za i przeciw · zadeklarowane wyniki",
        ),
        |ui| picked = balance(b, ui, key, &s),
    );
    why(ui, l, &s);
    card(ui, l.t("Where it applies", "Gdzie obowiązuje"), |ui| {
        scope(ui, l, &s)
    });
    card(ui, l.t("How it is tested", "Jak się ją sprawdza"), |ui| {
        ui.label(versions::criterion(l, s.method, s.threshold));
        ui.weak(format!(
            "{} {} · {}",
            l.t("Rule", "Reguła"),
            s.method.id(),
            s.method.formula()
        ));
        ui.weak(format!(
            "{} · {}",
            l.t("Set in", "Zapisana w"),
            s.contract_file
        ));
    });
    card(ui, l.t("Assumptions", "Założenia"), |ui| {
        ui.weak(l.t(
            "Not written down: the experiment file has no field for assumptions.",
            "Nie zapisano: plik eksperymentu nie ma pola na założenia.",
        ));
    });
    card(ui, l.t("What it rests on", "Na czym się opiera"), |ui| {
        basis(b, ui, &s)
    });
    card(ui, l.t("Where it is used", "Gdzie jest użyta"), |ui| {
        uses(b, ui, &s)
    });
    picked
}

fn header(ui: &mut Ui, l: Lang, s: &Summary) {
    ui.weak(&s.project);
    crate::widgets::record_title(ui, &format!("{} {}", l.t("Claim", "Teza"), s.alias));
    ui.strong(format!("{} {}", l.t("Revision", "Rewizja"), s.revision));
    ui.label(&s.statement);
    ui.horizontal_wrapped(|ui| {
        match &s.step {
            Some(step) => {
                let word = versions::status_word(l, &step.status, s.disagrees());
                if step.status == "Contested" {
                    ui.colored_label(theme::ROSE(), word);
                } else {
                    ui.strong(word);
                }
                described(ui, l);
            }
            None => {
                ui.weak(l.t("No status written down", "Nie zapisano stanu"));
            }
        }
        if let Some(since) = &s.since {
            ui.weak(format!(
                "{} {since}",
                l.t("current since step", "obowiązuje od etapu")
            ));
        }
    });
    if let Some(step) = &s.changed_after {
        ui.colored_label(
            theme::AMBER(),
            format!(
                "{} {step}",
                l.t(
                    "Changed after a challenged step:",
                    "Zmieniona po etapie z podważeniem:"
                )
            ),
        );
    }
    if s.no_separate.is_some() {
        ui.colored_label(
            theme::AMBER(),
            l.t(
                "No separate confirmation yet",
                "Brak niezależnego potwierdzenia",
            ),
        );
    }
    if s.other_wording {
        ui.colored_label(
            theme::AMBER(),
            l.t(
                "A local check saved a different wording under this version number",
                "Lokalne sprawdzenie zapisało inną treść pod tym numerem wersji",
            ),
        );
    }
}

fn actions(b: &mut Board<'_>, ui: &mut Ui, key: &ClaimKey, s: &Summary) {
    let l = b.l;
    let w = b.w;
    ui.horizontal_wrapped(|ui| {
        if let Some(previous) = s.previous {
            link(
                b,
                ui,
                &format!(
                    "{} {previous}",
                    l.t("Compare with version", "Porównaj z wersją")
                ),
                Page::ClaimCompare(key.clone()),
            );
        }
        if s.history != History::Missing {
            if let Some(experiment) = key.resolve(w) {
                link(
                    b,
                    ui,
                    l.t("History of this claim", "Historia tej tezy"),
                    Page::Workspace(PageKind::History, versions::location(experiment)),
                );
            }
        }
        if let Some(experiment) = key.resolve(w) {
            link(
                b,
                ui,
                l.t("Where is this used?", "Gdzie to jest użyte?"),
                Page::Workspace(PageKind::Graph, versions::location(experiment)),
            );
        }
        if let Some(page) = versions::consequences(w, key) {
            link(
                b,
                ui,
                l.t("What if I narrow the claim?", "Co, jeśli zawężę tezę?"),
                page,
            );
        }
        if widgets::reveal_focus(ui.button(l.t("Start a claim draft", "Zacznij szkic tezy")))
            .on_hover_text(l.t(
                "Opens the draft form. The published claim is not changed.",
                "Otwiera formularz szkicu. Opublikowana teza się nie zmienia.",
            ))
            .clicked()
        {
            b.draft_request = true;
        }
    });
}

fn balance(
    b: &mut Board<'_>,
    ui: &mut Ui,
    key: &ClaimKey,
    s: &Summary,
) -> Option<(String, egui::Id)> {
    let (l, w) = (b.l, b.w);
    let mut picked = None;
    if s.findings.is_empty() {
        if let History::Unavailable(reason) = &s.history {
            ui.colored_label(
                theme::AMBER(),
                l.t(
                    "Declared history unavailable",
                    "Zadeklarowana historia jest niedostępna",
                ),
            );
            ui.label(reason);
        } else {
            ui.weak(l.t(
                "No findings linked to this revision",
                "Brak wyników powiązanych z tą rewizją",
            ));
        }
    }
    for finding in &s.findings {
        let relation = &finding.relation;
        ui.push_id((&relation.finding, &relation.role), |ui| {
            ui.horizontal_wrapped(|ui| {
                let response = widgets::reveal_focus(ui.link(&relation.finding));
                if response.clicked() {
                    picked = Some((relation.finding.clone(), response.id));
                }
                let target = TreeTarget::Finding(key.clone(), relation.finding.clone());
                match thing_card::attach(ui, l, w, &response, &target) {
                    Some(thing_card::CardAction::Open) => {
                        picked = Some((relation.finding.clone(), response.id));
                    }
                    Some(thing_card::CardAction::QuickLook) => {
                        b.detail_action = Some((target, explorer::Action::Peek));
                    }
                    _ => {}
                }
                ui.label(versions::role_word(l, &relation.role));
                ui.weak(&relation.qualification);
            });
            ui.weak(format!(
                "{} {} · {} {} · {}",
                l.t("Run", "Przebieg"),
                finding.run,
                l.t("view", "widok"),
                finding.view,
                coverage(l, finding.points, finding.of)
            ));
        });
    }
    picked
}

fn why(ui: &mut Ui, l: Lang, s: &Summary) {
    let title = match &s.step {
        Some(step) => format!(
            "{} “{}”",
            l.t("Why it says", "Dlaczego stan to"),
            versions::status_word(l, &step.status, s.disagrees())
        ),
        None => l
            .t("Why no status is shown", "Dlaczego nie ma stanu")
            .into(),
    };
    card(ui, &title, |ui| {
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
                ui.label(format!(
                    "{} {}: “{}”",
                    l.t("The history file says at step", "Plik historii na etapie"),
                    step.id,
                    step.text
                ));
            }
            (History::Listed, None) => {}
        }
        for finding in &s.findings {
            if finding.relation.role == "challenges" {
                ui.label(format!(
                    "{} {} {}: “{}”",
                    l.t("Result", "Wynik"),
                    finding.relation.finding,
                    l.t("disagrees", "się nie zgadza"),
                    finding.relation.qualification
                ));
            }
        }
        computed(ui, l, s);
        if let Some(reason) = s.no_separate {
            ui.label(reason.text(l));
        }
        match s.checks {
            None => {
                ui.weak(l.t(
                    "No local check database is open, so saved checks are not shown.",
                    "Nie otwarto lokalnej bazy sprawdzeń, więc zapisanych sprawdzeń nie widać.",
                ));
            }
            Some((0, _)) => {
                ui.weak(l.t(
                    "No local check of this version is saved.",
                    "Nie zapisano lokalnego sprawdzenia tej wersji.",
                ));
            }
            Some((points, assessed)) => {
                ui.weak(format!(
                    "{}: {points}. {}: {assessed}. {}",
                    l.t(
                        "Points in local checks of this version",
                        "Punkty w lokalnych sprawdzeniach tej wersji"
                    ),
                    l.t("Assessed by a person", "Ocenione przez człowieka"),
                    l.t(
                        "An assessment judges one point, not the whole claim.",
                        "Ocena dotyczy jednego punktu, a nie całej tezy."
                    )
                ));
            }
        }
    });
}

fn computed(ui: &mut Ui, l: Lang, s: &Summary) {
    if s.over.is_empty() {
        ui.label(l.t(
            "PULSE finds no point of this data set over the limit.",
            "PULSE nie znajduje w tym zbiorze punktu ponad granicą.",
        ));
        return;
    }
    for (id, value) in s.over.iter().take(3) {
        let (value, limit) = figures::against(s.method, *value, s.threshold);
        ui.label(format!(
            "{} {id}: {value}, {} {limit}.",
            l.t("PULSE calculates point", "PULSE wylicza dla punktu"),
            l.t("over the limit of", "ponad granicą")
        ));
    }
    if s.over.len() > 3 {
        ui.weak(format!(
            "{} · {}",
            l.t("More points over the limit", "Więcej punktów ponad granicą"),
            s.over.len() - 3
        ));
    }
}

fn scope(ui: &mut Ui, l: Lang, s: &Summary) {
    match &s.scope {
        Some(scope) => {
            ui.label(scope);
            described(ui, l);
        }
        None => {
            ui.weak(l.t(
                "Not written down separately from the wording above.",
                "Nie zapisano osobno, poza treścią powyżej.",
            ));
        }
    }
    if let Some(grid) = s.grid {
        ui.weak(format!(
            "{} {} {} {}, {} {}",
            l.t(
                "The experiment declares a grid from",
                "Eksperyment deklaruje siatkę od"
            ),
            versions::number(grid.start),
            l.t("to", "do"),
            versions::number(grid.end),
            l.t("in steps of", "co"),
            versions::number(grid.step)
        ));
    }
}

fn basis(b: &mut Board<'_>, ui: &mut Ui, s: &Summary) {
    let l = b.l;
    let w = b.w;
    ui.label(format!(
        "{} {}, {} {}",
        l.t("Data set", "Zbiór danych"),
        s.dataset,
        l.t("version", "wersja"),
        s.dataset_revision
    ));
    ui.weak(format!(
        "{} · {} {}",
        s.dataset_file,
        l.t("rows:", "wiersze:"),
        s.rows
    ));
    identifier(ui, "SHA-256", &s.dataset_sha256);
    if let Some(revision) = &s.source_revision {
        identifier(ui, l.t("Source revision", "Wersja źródła"), revision);
    }
    let target = TreeTarget::Dataset(s.experiment.clone());
    if let Some(page) = explorer::open_page(w, &target) {
        let label = l.t("Open the data set", "Otwórz zbiór danych");
        chip(b, ui, label, page, target);
    }
    for view in &s.views {
        ui.push_id(&view.name, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(format!(
                    "{} {} · {} · {} {}",
                    l.t("View", "Widok"),
                    view.name,
                    coverage(l, view.points, view.of),
                    l.t("over the limit:", "ponad granicą:"),
                    view.over
                ));
                let target = TreeTarget::View(s.experiment.clone(), view.name.clone());
                if let Some(page) = explorer::open_page(w, &target) {
                    link(
                        b,
                        ui,
                        &format!("{} {}", l.t("Open view", "Otwórz widok"), view.name),
                        page,
                    );
                }
            });
        });
    }
    ui.weak(l.t(
        "Within the limit at the points checked does not prove it holds everywhere.",
        "W granicy w sprawdzonych punktach nie znaczy, że wszędzie.",
    ));
}

fn uses(b: &mut Board<'_>, ui: &mut Ui, s: &Summary) {
    let l = b.l;
    let w = b.w;
    for (target, qualification, written) in &s.tests {
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("{} {target}", l.t("Tests", "Sprawdza")));
            ui.weak(qualification);
            if !written {
                ui.weak(l.t("No record of it", "Brak jego zapisu"));
            }
        });
    }
    let named = versions::kept(
        ui.ctx(),
        versions::read_of(w),
        ("mentions", &s.node, &s.alias),
        || mentions(w, &s.node, &s.alias),
    );
    if named.is_empty() {
        ui.weak(l.t(
            "No record of this project names the claim",
            "Żaden zapis tego projektu nie wymienia tezy",
        ));
    }
    let range = widgets::page(ui, l, "claim-mentions", named.len());
    for key in &named[range] {
        let Some(doc) = w.view.documents.get(key) else {
            continue;
        };
        let target = TreeTarget::Document(key.clone());
        if let Some(page) = explorer::open_page(w, &target) {
            let label = b.label(doc);
            ui.push_id(key, |ui| chip(b, ui, &label, page, target));
        }
    }
}
