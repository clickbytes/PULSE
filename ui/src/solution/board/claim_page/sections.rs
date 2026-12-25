//! The cards under the summary: for and against, scope, the test, the data, uses, versions.
use super::{
    super::claim_compare::{described, finding_token, link, role_pill},
    view::Picked,
    *,
};
use crate::solution::look::{self, ButtonStyle, Ink};

/// A link to a thing that has a card: the card opens from it by hover and keyboard focus.
fn chip(b: &mut Board<'_>, ui: &mut Ui, label: &str, page: Page, target: TreeTarget) {
    let response = look::button(ui, label, ButtonStyle::Soft);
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

pub(super) fn balance(
    b: &mut Board<'_>,
    ui: &mut Ui,
    key: &ClaimKey,
    s: &Summary,
    picked: &mut Picked,
) {
    let (l, w) = (b.l, b.w);
    if s.findings.is_empty() {
        if let History::Unavailable(reason) = &s.history {
            let caption = l.t(
                "Declared history unavailable",
                "Zadeklarowana historia jest niedostępna",
            );
            look::notice(ui, Ink::Amber, caption, reason);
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
            look::row::line(
                ui,
                |ui| {
                    let response = finding_token(ui, &relation.finding, &relation.role);
                    if response.clicked() {
                        *picked = Some((relation.finding.clone(), response.id));
                    }
                    let target = TreeTarget::Finding(key.clone(), relation.finding.clone());
                    match thing_card::attach(ui, l, w, &response, &target) {
                        Some(thing_card::CardAction::Open) => {
                            *picked = Some((relation.finding.clone(), response.id));
                        }
                        Some(thing_card::CardAction::QuickLook) => {
                            b.detail_action = Some((target, explorer::Action::Peek));
                        }
                        _ => {}
                    }
                    role_pill(ui, l, &relation.role);
                    ui.weak(&relation.qualification);
                    ui.end_row();
                    ui.weak(format!(
                        "{} {} · {} {} · {}",
                        l.t("Run", "Przebieg"),
                        finding.run,
                        l.t("view", "widok"),
                        finding.view,
                        coverage(l, finding.points, finding.of)
                    ));
                },
                |ui| described(ui, l),
            );
        });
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
}

pub(super) fn scope(ui: &mut Ui, l: Lang, s: &Summary) {
    match &s.scope {
        Some(scope) => {
            let applies = l.t("Applies to", "Dotyczy");
            look::key_value(ui, applies, scope, |ui| described(ui, l));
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

pub(super) fn tested(ui: &mut Ui, l: Lang, s: &Summary) {
    let rule = versions::criterion(l, s.method, s.threshold);
    look::row::line(
        ui,
        |ui| {
            ui.label(rule);
        },
        |_| {},
    );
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
}

pub(super) fn basis(b: &mut Board<'_>, ui: &mut Ui, s: &Summary) {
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
            look::row::strip(ui, |ui| {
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

pub(super) fn uses(b: &mut Board<'_>, ui: &mut Ui, s: &Summary) {
    let l = b.l;
    let w = b.w;
    for (target, qualification, written) in &s.tests {
        look::row::strip(ui, |ui| {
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

pub(super) fn versions(ui: &mut Ui, l: Lang, s: &Summary) {
    for (revision, scope, from) in s.versions.iter().rev() {
        look::row::line(
            ui,
            |ui| {
                ui.label(format!(
                    "{} {revision}",
                    l.t("Claim version", "Wersja tezy")
                ));
                ui.weak(format!(
                    "{scope} · {} {from}",
                    l.t("since step", "od etapu")
                ));
                if *revision == s.revision {
                    look::pill(ui, l.t("current", "obecna"), Ink::Muted);
                }
            },
            |ui| described(ui, l),
        );
    }
}
