use super::{
    super::claim_compare::{described, status_ink},
    super::page_sections::section,
    sections, why, *,
};
use crate::fonts::{sized, Role};
use crate::icons::Icon;
use crate::solution::look::{self, ButtonStyle, Ink};

/// The finding picked on the page and the id that restores focus to what picked it.
pub(super) type Picked = Option<(String, egui::Id)>;

const STATEMENT: f32 = 19.0;

/// The claim page. A picked finding is returned with the id that restores focus;
/// other links go through `page_out`, and a draft through `draft_request`.
pub(in crate::solution::board) fn show(b: &mut Board<'_>, ui: &mut Ui, key: &ClaimKey) -> Picked {
    let l = b.l;
    let w = b.w;
    let Some(s) = summary(w, b.tasks.map(|tasks| tasks.all()), key) else {
        ui.colored_label(theme::AMBER(), l.t("Claim unavailable", "Teza niedostępna"));
        return None;
    };
    body(b, ui, key, &s)
}

fn body(b: &mut Board<'_>, ui: &mut Ui, key: &ClaimKey, s: &Summary) -> Picked {
    let l = b.l;
    header(ui, l, s);
    let mut picked = None;
    facts(b, ui, key, s, &mut picked);
    why::show(ui, l, s);
    why::worth_knowing(ui, l, s);
    actions(b, ui, key, s);
    let applies = l.t("Where it applies", "Gdzie obowiązuje");
    section(ui, applies, Icon::Aim);
    look::card(ui, Some(Icon::Aim), applies, None, |ui| {
        sections::scope(ui, l, s)
    });
    let tested = l.t("How it is tested", "Jak się ją sprawdza");
    section(ui, tested, Icon::Check);
    look::card(ui, Some(Icon::Check), tested, None, |ui| {
        sections::tested(ui, l, s)
    });
    let assumed = l.t("Assumptions", "Założenia");
    section(ui, assumed, Icon::Conflicts);
    look::card(ui, Some(Icon::Conflicts), assumed, None, |ui| {
        ui.weak(l.t(
            "Not written down: the experiment file has no field for assumptions.",
            "Nie zapisano: plik eksperymentu nie ma pola na założenia.",
        ));
    });
    let balanced = l.t(
        "For and against · declared findings",
        "Za i przeciw · zadeklarowane wyniki",
    );
    section(ui, balanced, Icon::Network);
    look::card(
        ui,
        Some(Icon::Network),
        balanced,
        Some(s.findings.len()),
        |ui| sections::balance(b, ui, key, s, &mut picked),
    );
    let rests = l.t("What it rests on", "Na czym się opiera");
    section(ui, rests, crate::icons::of(crate::icons::Thing::Data));
    look::card(
        ui,
        Some(crate::icons::of(crate::icons::Thing::Data)),
        rests,
        None,
        |ui| sections::basis(b, ui, s),
    );
    let used = l.t("Where it is used", "Gdzie jest użyta");
    section(ui, used, Icon::Relations);
    look::card(ui, Some(Icon::Relations), used, None, |ui| {
        sections::uses(b, ui, s)
    });
    if !s.versions.is_empty() {
        let versions = l.t("Versions", "Wersje");
        section(ui, versions, Icon::History);
        look::card(ui, Some(Icon::History), versions, None, |ui| {
            sections::versions(ui, l, s)
        });
    }
    picked
}

/// Which claim and since when, its status and its code, then its words as the title.
fn header(ui: &mut Ui, l: Lang, s: &Summary) {
    let states = |ui: &mut Ui| {
        let muted = |words: String| look::text(words, 12.0, false).color(theme::TEXT_3());
        ui.label(muted(format!(
            "{} {}, {} {}",
            l.t("Claim", "Teza"),
            s.alias,
            l.t("version", "wersja"),
            s.revision
        )));
        if let Some(since) = &s.since {
            ui.label(muted(format!(
                "· {} {since}",
                l.t("current since step", "obowiązuje od etapu")
            )));
        }
        match &s.step {
            Some(step) => {
                let word = versions::status_word(l, &step.status, s.disagrees());
                look::pill(ui, word, status_ink(&step.status, s.disagrees()));
                described(ui, l);
            }
            None => {
                let none = l.t("No status written down", "Nie zapisano stanu");
                look::pill(ui, none, Ink::Muted);
            }
        }
        if let Some(step) = &s.changed_after {
            let words = format!(
                "{} {step}",
                l.t(
                    "Changed after a challenged step:",
                    "Zmieniona po etapie z podważeniem:"
                )
            );
            look::pill(ui, &words, Ink::Amber);
        }
    };
    // The code ends the strip at the right, as the mockup's spacer puts it.
    look::row::strip_with_end(ui, states, |ui| {
        look::token(ui, &s.alias, Ink::Claim);
    });
    let statement = egui::RichText::new(&s.statement)
        .font(sized(Role::Title, STATEMENT))
        .color(theme::TEXT());
    ui.add(egui::Label::new(statement).wrap());
    if s.other_wording {
        let words = l.t(
            "A local check saved a different wording under this version number",
            "Lokalne sprawdzenie zapisało inną treść pod tym numerem wersji",
        );
        look::notice(ui, Ink::Amber, "", words);
    }
}

/// One line of what the records count, each part a way to the thing counted.
fn facts(b: &mut Board<'_>, ui: &mut Ui, key: &ClaimKey, s: &Summary, picked: &mut Picked) {
    let l = b.l;
    let w = b.w;
    let of_role = |role: &'static str| s.findings.iter().filter(move |f| f.relation.role == role);
    let mut first = true;
    let mut part = |ui: &mut Ui, words: &str| {
        if !std::mem::take(&mut first) {
            ui.weak("|");
        }
        look::button(ui, words, ButtonStyle::Link)
    };
    look::row::strip(ui, |ui| {
        let supports = of_role("supports").count();
        if let Some(finding) = of_role("supports").next() {
            let mut words = match supports {
                1 => l.t("1 result supports it", "1 wynik za").to_owned(),
                n => format!("{} {n}", l.t("Results that support it:", "Wyniki za:")),
            };
            if s.no_separate == Some(Unconfirmed::SameAsDisagreeing) {
                words.push(' ');
                words.push_str(l.t(
                    "(on the same data as the one that disagrees)",
                    "(na tych samych danych co wynik przeciw)",
                ));
            }
            let response = part(ui, &words);
            if response.clicked() {
                *picked = Some((finding.relation.finding.clone(), response.id));
            }
        }
        let disagrees = of_role("challenges").count();
        if let Some(finding) = of_role("challenges").next() {
            let words = match disagrees {
                1 => l.t("1 disagrees", "1 przeciw").to_owned(),
                n => format!("{} {n}", l.t("Results that disagree:", "Wyniki przeciw:")),
            };
            let response = part(ui, &words);
            if response.clicked() {
                *picked = Some((finding.relation.finding.clone(), response.id));
            }
        }
        let support = of_role("supports")
            .filter_map(|finding| Some((finding.points, finding.of?)))
            .max();
        if let Some((points, of)) = support {
            let words = format!(
                "{} {points} {} {of} {}",
                l.t("Support covers", "Wyniki za obejmują"),
                l.t("of", "z"),
                l.t("grid points", "punktów siatki")
            );
            let response = part(ui, &words);
            let target = TreeTarget::Dataset(s.experiment.clone());
            if response.clicked() {
                if let Some(page) = explorer::open_page(w, &target) {
                    b.page_out = Some((page, response.id));
                }
            }
        }
        if s.steps > 0 {
            let words = format!("{} {}", l.t("History steps:", "Etapy historii:"), s.steps);
            let response = part(ui, &words);
            if response.clicked() {
                if let Some(experiment) = key.resolve(w) {
                    let location = versions::location(experiment);
                    let page = Page::Workspace(PageKind::History, location);
                    b.page_out = Some((page, response.id));
                }
            }
        }
    });
}

fn actions(b: &mut Board<'_>, ui: &mut Ui, key: &ClaimKey, s: &Summary) {
    let l = b.l;
    let w = b.w;
    look::row::tools(ui, |ui| {
        if let Some(previous) = s.previous {
            let words = format!(
                "{} {previous}",
                l.t("Compare with version", "Porównaj z wersją")
            );
            let page = Page::ClaimCompare(key.clone());
            action(b, ui, Icon::Branch, &words, page);
        }
        if let Some(experiment) = key.resolve(w) {
            if s.history != History::Missing {
                let words = l.t("History of this claim", "Historia tej tezy");
                let page = Page::Workspace(PageKind::History, versions::location(experiment));
                action(b, ui, Icon::Clock, words, page);
            }
            let words = l.t("Where is this used?", "Gdzie to jest użyte?");
            let page = Page::Workspace(PageKind::Graph, versions::location(experiment));
            action(b, ui, Icon::Network, words, page);
        }
        if let Some(page) = versions::consequences(w, key) {
            let words = l.t("What if I narrow the claim?", "Co, jeśli zawężę tezę?");
            action(b, ui, Icon::Conflicts, words, page);
        }
        let draft = l.t("Start a claim draft", "Zacznij szkic tezy");
        if look::button(ui, draft, ButtonStyle::Outline)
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

fn action(b: &mut Board<'_>, ui: &mut Ui, icon: Icon, words: &str, page: Page) {
    let response = look::button_with_icon(ui, icon, words, ButtonStyle::Soft);
    if response.clicked() {
        b.page_out = Some((page, response.id));
    }
}
