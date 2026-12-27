//! The claim page as a document: its head, its summary, the sections and the end part.
use super::{
    super::claim_compare::status_ink,
    super::page_sections::section as part,
    end, sections,
    text::{self, Links, Text, CALCULATED, DESCRIBED},
    *,
};
use crate::icons::Icon;
use crate::solution::look::{
    self,
    document::{beside_level, document_with_end, section, title, State, Style, Title},
    sign::Sign,
    ButtonStyle, Ink,
};

/// The finding picked on the page and the id that restores focus to what picked it.
pub(super) type Picked = Option<(String, egui::Id)>;

/// What the drawing of the page collects, handled when the whole page is drawn.
#[derive(Default)]
pub(super) struct Out {
    pub links: Links,
    pub pages: Vec<(Page, egui::Response)>,
    /// The finding picked in the table, which gives no response of its own.
    pub row: Option<String>,
    /// The page of the point picked in the drawing, and the id of the drawing.
    pub point: Option<(Page, egui::Id)>,
    pub draft: bool,
}

/// The claim page. A picked finding is returned with the id that restores focus;
/// other links go through `page_out`, and a draft through `draft_request`.
pub(in crate::solution::board) fn show(b: &mut Board<'_>, ui: &mut Ui, key: &ClaimKey) -> Picked {
    let l = b.l;
    let w = b.w;
    let Some(s) = summary(w, b.tasks.map(|tasks| tasks.all()), key) else {
        ui.colored_label(theme::AMBER(), l.t("Claim unavailable", "Teza niedostępna"));
        return None;
    };
    let ctx = ui.ctx().clone();
    let named = versions::kept(
        &ctx,
        versions::read_of(w),
        ("mentions", &s.node, &s.alias),
        || mentions(w, &s.node, &s.alias),
    );
    let drawn = versions::kept(
        &ctx,
        versions::read_of(w),
        ("claim-drawing", &s.experiment),
        || drawing(w, key),
    );
    let drawn = drawn.as_ref().as_ref();
    let out = page(ui, l, w, key, &s, &named, drawn, |ui| {
        trust::section(
            b,
            ui,
            &TreeTarget::Claim(key.clone()),
            trust::Room::Document,
        );
    });
    apply(b, ui, &s, out)
}

/// The whole page from the summary of the claim; what was picked on it comes back. `after` is
/// drawn in the column of the text, under its last section.
#[allow(clippy::too_many_arguments)]
pub(super) fn page(
    ui: &mut Ui,
    l: Lang,
    w: &SolutionView,
    key: &ClaimKey,
    s: &Summary,
    named: &[String],
    drawn: Option<&Drawing>,
    after: impl FnOnce(&mut Ui),
) -> Out {
    let usual = ui.spacing().item_spacing;
    let (mut out, end) = document_with_end(
        ui,
        &Style::default(),
        |ui| {
            let mut out = Out::default();
            body(ui, l, w, key, s, named, drawn, &mut out);
            // What is not written as a document keeps the gaps of the window.
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing = usual;
                after(ui);
            });
            out
        },
        |ui, style| {
            let mut out = Out::default();
            end::show(ui, style, l, w, key, s, named, &mut out);
            out
        },
    );
    out.links.extend(end.links);
    out
}

fn apply(b: &mut Board<'_>, ui: &mut Ui, s: &Summary, out: Out) -> Picked {
    let (l, w) = (b.l, b.w);
    let mut picked = out.row.map(|finding| {
        let id = ui.memory(|m| m.focused());
        (finding, id.unwrap_or_else(|| egui::Id::unique(&s.alias)))
    });
    for (target, response) in out.links {
        let mut open = response.clicked();
        match thing_card::attach(ui, l, w, &response, &target) {
            Some(thing_card::CardAction::Open) => open = true,
            Some(thing_card::CardAction::QuickLook) => {
                b.detail_action = Some((target.clone(), explorer::Action::Peek));
            }
            _ => {}
        }
        if !open {
            continue;
        }
        match &target {
            TreeTarget::Finding(_, finding) => picked = Some((finding.clone(), response.id)),
            other => {
                if let Some(page) = explorer::open_page(w, other) {
                    b.page_out = Some((page, response.id));
                }
            }
        }
    }
    if let Some(point) = out.point {
        b.page_out = Some(point);
    }
    for (page, response) in out.pages {
        if response.clicked() {
            b.page_out = Some((page, response.id));
        }
    }
    if out.draft {
        b.draft_request = true;
    }
    picked
}

#[allow(clippy::too_many_arguments)]
fn body(
    ui: &mut Ui,
    l: Lang,
    w: &SolutionView,
    key: &ClaimKey,
    s: &Summary,
    named: &[String],
    drawn: Option<&Drawing>,
    out: &mut Out,
) {
    let style = Style::default();
    header(ui, &style, l, s, out);
    tools(ui, l, w, key, s, out);
    beside_level(ui);
    summary_text(l, s).draw(ui, &style, l, key, s, &mut out.links);

    let mut chapter = |ui: &mut Ui,
                       number: &str,
                       name: &str,
                       icon: Icon,
                       add: &mut dyn FnMut(&mut Ui, &mut Out)| {
        part(ui, name, icon);
        section(ui, &style, number, name, |ui| add(ui, out));
    };
    let says = l.t("What it says", "Co mówi");
    chapter(ui, "1", says, Icon::Evidence, &mut |ui, out| {
        sections::says(ui, &style, l, key, s, &mut out.links);
    });
    let tested = l.t("How it is tested", "Jak się ją sprawdza");
    chapter(ui, "2", tested, Icon::Check, &mut |ui, out| {
        sections::tested(ui, &style, l, key, s, &mut out.links);
    });
    let balance = l.t("For and against", "Za i przeciw");
    chapter(ui, "3", balance, Icon::Network, &mut |ui, out| {
        sections::balance(ui, &style, l, w, key, s, drawn, out);
    });
    let limits = l.t("Limits", "Ograniczenia");
    chapter(ui, "4", limits, Icon::Conflicts, &mut |ui, out| {
        sections::limits(ui, &style, l, key, s, &mut out.links);
    });
    let used = l.t("Where it is used", "Gdzie jest użyta");
    chapter(ui, "5", used, Icon::Relations, &mut |ui, out| {
        sections::uses(ui, &style, l, w, key, s, named, &mut out.links);
    });
}

/// Which claim and since when, its words as the title, its state and the main action.
fn header(ui: &mut Ui, style: &Style, l: Lang, s: &Summary, out: &mut Out) {
    let caption = format!(
        "{} {}, {} {}",
        l.t("Claim", "Teza"),
        s.alias,
        l.t("version", "wersja"),
        s.revision
    );
    let since = s.since.as_ref().map(|step| {
        format!(
            "· {} {step}",
            l.t("current since step", "obowiązuje od etapu")
        )
    });
    let described = (
        DESCRIBED,
        l.t(
            "Only described: written in the history file",
            "Tylko opisane: zapisane w pliku historii",
        ),
    );
    let supported = s
        .findings
        .iter()
        .any(|finding| finding.relation.role == "supports");
    let (words, ink, note) = match &s.step {
        // The head does not say results support the claim when the page lists none that does.
        Some(step) if step.status == "Supported" && !supported => (
            l.t(
                "The history file calls it supported",
                "Plik historii nazywa ją wspartą",
            )
            .to_owned(),
            Ink::Muted,
            Some(described),
        ),
        Some(step) => (
            versions::status_word(l, &step.status, s.disagrees()).to_owned(),
            status_ink(&step.status, s.disagrees()),
            Some(described),
        ),
        None => match s.history {
            History::Unavailable(_) => (
                l.t(
                    "The history file could not be read",
                    "Nie udało się odczytać pliku historii",
                )
                .to_owned(),
                Ink::Amber,
                None,
            ),
            _ => (
                l.t("No status written down", "Nie zapisano stanu")
                    .to_owned(),
                Ink::Muted,
                None,
            ),
        },
    };
    let sign = match ink {
        Ink::Rose => Sign::Warning,
        Ink::Amber => Sign::Changed,
        Ink::Green => Sign::Within,
        _ => Sign::Info,
    };
    let head = Title {
        caption: &caption,
        after: since.as_deref(),
        title: &s.statement,
        state: Some(State {
            words: &words,
            ink,
            sign,
            note,
        }),
    };
    title(ui, style, &head, |ui| {
        if let Some(waiting) = &s.waiting {
            let judge = look::button(ui, l.t("Judge", "Oceń"), ButtonStyle::Primary).on_hover_text(
                format!(
                    "{} {}",
                    l.t(
                        "A local check waits for your judgement: point",
                        "Lokalne sprawdzenie czeka na twoją ocenę: punkt"
                    ),
                    waiting.sample
                ),
            );
            out.pages.push((Page::Review(waiting.clone()), judge));
        }
        let draft = l.t("Start a claim draft", "Zacznij szkic tezy");
        out.draft |= look::button(ui, draft, ButtonStyle::Outline)
            .on_hover_text(l.t(
                "Opens the draft form. The published claim is not changed.",
                "Otwiera formularz szkicu. Opublikowana teza się nie zmienia.",
            ))
            .clicked();
    });
    if s.other_wording {
        let words = l.t(
            "A local check saved a different wording under this version number",
            "Lokalne sprawdzenie zapisało inną treść pod tym numerem wersji",
        );
        look::notice(ui, Ink::Amber, "", words);
    }
}

/// The quiet actions, under the head: words alone, so that they start where the text starts and
/// the four of them stand on one line.
fn tools(ui: &mut Ui, l: Lang, w: &SolutionView, key: &ClaimKey, s: &Summary, out: &mut Out) {
    // The words of each action, what the pointer and a screen reader add, and where it leads.
    let mut actions: Vec<(String, Option<String>, Page)> = Vec::new();
    if let Some(previous) = s.previous {
        let words = format!(
            "{} {previous}",
            l.t("Compare with version", "Porównaj z wersją")
        );
        actions.push((words, None, Page::ClaimCompare(key.clone())));
    }
    if let Some(experiment) = key.resolve(w) {
        if s.history != History::Missing {
            let words = l.t("History of this claim", "Historia tej tezy");
            let page = Page::Workspace(PageKind::History, versions::location(experiment));
            let steps = (s.steps > 0).then(|| {
                format!(
                    "{} {}",
                    l.t(
                        "Steps listed in the history file:",
                        "Etapy wymienione w pliku historii:"
                    ),
                    s.steps
                )
            });
            actions.push((words.to_owned(), steps, page));
        }
        let words = l.t("Where is this used?", "Gdzie to jest użyte?");
        let page = Page::Workspace(PageKind::Graph, versions::location(experiment));
        actions.push((words.to_owned(), None, page));
    }
    if let Some(page) = versions::consequences(w, key) {
        let words = l.t("What if I narrow the claim?", "Co, jeśli zawężę tezę?");
        actions.push((words.to_owned(), None, page));
    }
    // A line of buttons is as high as they are; a row takes the height it starts with from
    // the room around it.
    let control = std::mem::take(&mut ui.spacing_mut().interact_size.y);
    ui.horizontal_wrapped(|ui| {
        let gap = Style::px(theme::space::L());
        ui.spacing_mut().item_spacing = egui::vec2(gap, Style::px(theme::space::XS()));
        for (words, hint, page) in actions {
            let mut response = look::button(ui, &words, ButtonStyle::Link);
            if let Some(hint) = hint {
                ui.ctx()
                    .accesskit_node_builder(response.id, |node| node.set_description(&*hint));
                response = response.on_hover_text(hint);
            }
            out.pages.push((page, response));
        }
    });
    ui.spacing_mut().interact_size.y = control;
}

/// What the records say about the claim, in sentences. A fact that is missing makes no sentence
/// or the plain sentence that it is not written down.
pub(super) fn summary_text(l: Lang, s: &Summary) -> Text {
    let mut text = Text::new().lead(l.t("Summary.", "Streszczenie."));
    match &s.history {
        History::Missing => {
            text = text.say(l.t(
                "This experiment has no history file, so no status is written down.",
                "Ten eksperyment nie ma pliku historii, więc stanu nie zapisano.",
            ));
        }
        History::Unavailable(_) => {
            text = text.say(l.t(
                "The history file could not be read.",
                "Nie udało się odczytać pliku historii.",
            ));
        }
        History::Listed => {}
    }
    let limit = figures::limit(s.method, s.threshold);
    text = match s.over.as_slice() {
        [] => text.say(l.t(
            "PULSE finds no point of this data set over the limit.",
            "PULSE nie znajduje w tym zbiorze punktu ponad granicą.",
        )),
        [(id, value)] => {
            let (value, limit) = figures::against(s.method, *value, s.threshold);
            text.say(format!(
                "{} {id} {} ({value} {} {limit}).",
                l.t("PULSE calculates that point", "PULSE wylicza, że punkt"),
                l.t("is over the limit", "jest ponad granicą"),
                l.t("against", "wobec")
            ))
        }
        over => text.say(format!(
            "{} {limit}: {} {} {}.",
            l.t(
                "PULSE calculates points over the limit of",
                "PULSE wylicza punkty ponad granicą"
            ),
            over.len(),
            l.t("of", "z"),
            s.rows
        )),
    };
    text = text.note(CALCULATED);
    let of_role = |role: &str| -> Vec<&Finding> {
        s.findings
            .iter()
            .filter(|finding| finding.relation.role == role)
            .collect()
    };
    let codes = |rows: &[&Finding]| -> Vec<String> {
        rows.iter()
            .map(|finding| finding.relation.finding.clone())
            .collect()
    };
    let against = codes(&of_role("challenges"));
    let against: Vec<&str> = against.iter().map(String::as_str).collect();
    match against.as_slice() {
        [] => {}
        [one] => {
            text = text
                .say(l.t("Result", "Wynik"))
                .link(*one, text::finding(one))
                .say(l.t("disagrees.", "się nie zgadza."))
                .note(DESCRIBED);
        }
        many => {
            text = text
                .say(l.t("Results that disagree:", "Wyniki przeciw:"))
                .list(many)
                .note(DESCRIBED);
        }
    }
    let supports = of_role("supports");
    match supports.as_slice() {
        [] if !s.findings.is_empty() => {
            text = text.say(l.t(
                "No result supports this version.",
                "Żaden wynik nie wspiera tej wersji.",
            ));
        }
        [] => {
            if s.history == History::Listed {
                text = text.say(l.t(
                    "No findings linked to this revision.",
                    "Brak wyników powiązanych z tą rewizją.",
                ));
            }
        }
        [one] => {
            let code = &one.relation.finding;
            let covers = match one.of {
                Some(_) => sections::coverage(l, one.points, one.of),
                None => format!("{} {}", l.t("points:", "punkty:"), one.points),
            };
            text = text
                .say(l.t("The only supporting result,", "Jedyny wynik za tezą,"))
                .link(code, text::finding(code))
                .join(",")
                .note(DESCRIBED)
                .say(format!("{} {covers}.", l.t("covers", "obejmuje")))
                .note(CALCULATED);
        }
        _ => {
            let codes = codes(&supports);
            let codes: Vec<&str> = codes.iter().map(String::as_str).collect();
            text = text
                .say(l.t("Results that support it:", "Wyniki za:"))
                .list(&codes)
                .note(DESCRIBED);
        }
    }
    if let Some(reason) = s.no_separate {
        text = text.say(reason.text(l)).note(DESCRIBED);
    }
    text.say(judgement(l, s))
}

/// Whether anybody has judged this version, from the local check database.
fn judgement(l: Lang, s: &Summary) -> String {
    let revision = s.revision;
    match s.judgements {
        None => l
            .t(
                "No check database is open, so a judgement cannot be shown.",
                "Nie otwarto bazy sprawdzeń, więc nie można pokazać oceny.",
            )
            .to_owned(),
        Some(0) => match l.0 {
            false => format!("Nobody has written down a judgement of version {revision}."),
            true => format!("Nikt nie zapisał oceny wersji {revision}."),
        },
        Some(1) => match l.0 {
            false => format!(
                "One judgement of version {revision} is written down. It is about one point, not the whole claim."
            ),
            true => format!(
                "Zapisano jedną ocenę wersji {revision}. Dotyczy jednego punktu, a nie całej tezy."
            ),
        },
        Some(count) => match l.0 {
            false => format!(
                "Judgements of version {revision} written down: {count}. Each is about one point, not the whole claim."
            ),
            true => format!(
                "Zapisane oceny wersji {revision}: {count}. Każda dotyczy jednego punktu, a nie całej tezy."
            ),
        },
    }
}
