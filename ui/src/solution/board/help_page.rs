//! Help: the words, first steps, the parts of the window, the marks and the keys. The words of
//! the page and the selected thing the reader came from are marked.
use super::claim_compare::status_word;
use super::page_sections;
use super::parts_overlay::PartId;
use super::*;
use crate::icons::Icon;
use crate::solution::look;
use crate::solution::workbench_palette;
use pulse::command::Location;

mod words;
use words::{marks, Term};

#[cfg(test)]
mod tests;

const CAME: &str = "workbench-help-came-from";

/// What was on screen before help.
#[derive(Clone, Debug, Default, PartialEq)]
struct Came {
    page: Option<PageKind>,
    thing: Option<TreeTarget>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Ask {
    Start,
    WindowGuide,
    Parts,
}

/// Called every frame with what is on screen, so that help can begin there however it is opened.
pub(super) fn track(ctx: &egui::Context, page: PageKind, selection: Option<&TreeTarget>) {
    if page == PageKind::Help {
        return;
    }
    let came = Came {
        page: Some(page),
        thing: selection.cloned(),
    };
    ctx.data_mut(|data| data.insert_temp(egui::Id::unique(CAME), came));
}

fn came(ctx: &egui::Context) -> Came {
    ctx.data(|data| data.get_temp(egui::Id::unique(CAME)))
        .unwrap_or_default()
}

fn thing_term(thing: &TreeTarget) -> Option<Term> {
    Some(match thing {
        TreeTarget::Lab => Term::Lab,
        TreeTarget::Study(_) => Term::Project,
        TreeTarget::Group(..) => return None,
        TreeTarget::Claim(_) => Term::Claim,
        TreeTarget::Document(_) => Term::Record,
        TreeTarget::Question(_) => Term::Question,
        TreeTarget::Experiment(_) => Term::Experiment,
        TreeTarget::Run(..) => Term::Run,
        TreeTarget::Finding(..) => Term::Result,
        TreeTarget::Dataset(_) => Term::DataSet,
        TreeTarget::DeclaredData(..) => Term::Described,
        TreeTarget::View(..) => Term::Grid,
        TreeTarget::Binding(..) | TreeTarget::Directory(..) | TreeTarget::File(..) => Term::Folders,
    })
}

fn page_term(page: PageKind) -> Option<Term> {
    Some(match page {
        PageKind::Lab => Term::Lab,
        PageKind::Project => Term::Project,
        PageKind::Claim | PageKind::Impact => Term::Claim,
        PageKind::Record => Term::Record,
        PageKind::Finding => Term::Result,
        PageKind::Run => Term::Run,
        PageKind::Data => Term::DataSet,
        PageKind::Formula => Term::Rule,
        PageKind::History | PageKind::Compare => Term::Version,
        PageKind::Review => Term::Judgement,
        _ => return None,
    })
}

/// The words that explain where the reader was: the selected thing first, then the page.
fn entries(came: &Came) -> Vec<Term> {
    let mut terms: Vec<Term> = came
        .thing
        .as_ref()
        .and_then(thing_term)
        .into_iter()
        .collect();
    if let Some(term) = came.page.and_then(page_term) {
        if !terms.contains(&term) {
            terms.push(term);
        }
    }
    terms
}

pub(super) fn show(b: &mut Board<'_>, ui: &mut Ui) {
    let came = came(ui.ctx());
    let thing = came
        .thing
        .as_ref()
        .map(|thing| explorer::title(b.l, b.w, thing));
    let Some((ask, origin)) = draw(ui, b.l, &came, thing.as_deref()) else {
        return;
    };
    let kind = match ask {
        Ask::Parts => {
            b.show_parts_request = true;
            return;
        }
        Ask::Start => PageKind::Start,
        Ask::WindowGuide => PageKind::Framework,
    };
    let location = Location {
        node: b.w.manifest.entry.clone(),
        ..Default::default()
    };
    b.page_out = Some((Page::Workspace(kind, location), origin));
}

fn draw(ui: &mut Ui, l: Lang, came: &Came, thing: Option<&str>) -> Option<(Ask, egui::Id)> {
    let mut asked = None;
    let mut button = |ui: &mut Ui, label: &str, ask: Ask| {
        let response = look::button(ui, label, look::ButtonStyle::Soft);
        if response.clicked() {
            asked = Some((ask, response.id));
        }
    };
    let caption = l.t(
        "Plain words for the screens of PULSE",
        "Proste słowa do ekranów PULSE",
    );
    head(ui, caption, PageKind::Help.title(l), |_| {});
    let here = entries(came);
    section(ui, l.t("What do these words mean?", "Co znaczą te słowa?"));
    for term in Term::ALL {
        let (word, meaning) = term.words(l);
        entry(ui, word, meaning, here.contains(&term));
    }

    section(ui, l.t("First steps", "Pierwsze kroki"));
    for (number, (question, answer)) in first_steps(l).into_iter().enumerate() {
        ui.strong(format!("{}. {question}", number + 1));
        ui.label(answer);
    }
    button(ui, l.t("Open Start", "Otwórz Początek"), Ask::Start);

    where_from(ui, l, came, thing, &here);

    section(
        ui,
        l.t(
            "What each part of the window is for",
            "Do czego służy każda część okna",
        ),
    );
    ui.horizontal_wrapped(|ui| {
        button(
            ui,
            l.t("Show the parts on the window", "Pokaż części na oknie"),
            Ask::Parts,
        );
        button(
            ui,
            l.t("How the window is built", "Jak zbudowane jest okno"),
            Ask::WindowGuide,
        );
    });
    let parts = [PartId::TopBar, PartId::Rail]
        .into_iter()
        .chain(Panel::all().map(PartId::Panel))
        .chain([PartId::Status]);
    for part in parts {
        entry(ui, &part.name(l), part.about(l), false);
    }
    look::label(ui, l.t("Pages", "Strony"));
    for kind in PageKind::all() {
        entry(ui, kind.title(l), kind.about(l), came.page == Some(kind));
    }

    section(
        ui,
        l.t("What the marks and states mean", "Co znaczą znaki i stany"),
    );
    for (mark, meaning) in marks(l) {
        entry(ui, &mark, meaning, false);
    }

    section(ui, l.t("Keyboard shortcuts", "Skróty klawiszowe"));
    for (title, shortcut) in workbench_palette::shortcuts(l) {
        let keys = workbench_palette::keys_worded(ui.ctx(), &shortcut);
        entry(ui, &keys, &title, false);
    }
    asked
}

fn where_from(ui: &mut Ui, l: Lang, came: &Came, thing: Option<&str>, here: &[Term]) {
    let Some(page) = came.page else { return };
    section(ui, l.t("Where you were", "Poprzednie miejsce"));
    entry(
        ui,
        &format!("{}: {}", l.t("Page", "Strona"), page.title(l)),
        page.about(l),
        false,
    );
    if let Some(thing) = thing {
        ui.label(format!("{}: {thing}", l.t("Selected", "Zaznaczone")));
    }
    for term in here {
        let (word, meaning) = term.words(l);
        entry(ui, word, meaning, true);
    }
}

/// The head of a page about the window: its title on a raised ground.
pub(super) fn head(ui: &mut Ui, caption: &str, title: &str, tools: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(theme::RAISED())
        .inner_margin(egui::Margin::symmetric(18, 11))
        .show(ui, |ui| {
            look::page_title(ui, caption, title, tools);
        });
}

/// A heading with its sign, listed under "On this page".
pub(super) fn heading(ui: &mut Ui, title: &str, icon: Icon) {
    ui.add_space(14.);
    page_sections::section(ui, title, icon);
    ui.horizontal(|ui| {
        let size = egui::vec2(16., 16.);
        let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        crate::icons::paint(ui, icon, rect, theme::ACCENT_TEXT());
        ui.heading(title);
    });
}

fn section(ui: &mut Ui, title: &str) {
    heading(ui, title, Icon::Flask);
    look::hairline(ui);
}

fn entry(ui: &mut Ui, word: &str, meaning: &str, here: bool) {
    ui.horizontal_wrapped(|ui| {
        if here {
            ui.colored_label(theme::ACCENT_TEXT(), word);
        } else {
            ui.strong(word);
        }
        ui.weak(meaning);
    });
    look::hairline(ui);
}

pub(super) fn first_steps(l: Lang) -> [(&'static str, &'static str); 5] {
    [
        (
            l.t("What am I looking at?", "Co właściwie widzę?"),
            l.t(
                "The title says what it is. A code next to it is only its name in the files.",
                "Tytuł mówi, co to jest. Kod obok to tylko nazwa w plikach.",
            ),
        ),
        (
            l.t("Can I rely on this?", "Czy można na tym polegać?"),
            l.t(
                "On a claim or result page open “Can I rely on this?”. ○ means it is not written down.",
                "Na stronie tezy albo wyniku otwórz „Czy można na tym polegać?”. ○ oznacza, że tego nie zapisano.",
            ),
        ),
        (
            l.t("What is wrong or missing?", "Co jest źle albo czego brakuje?"),
            l.t(
                "Open “Needs attention” at the bottom. Missing information can be fixed; what needs your decision needs a reason.",
                "Otwórz „Wymaga uwagi” na dole. Braki można uzupełnić; sprawa do decyzji wymaga powodu.",
            ),
        ),
        (
            l.t("What should I do now?", "Co teraz zrobić?"),
            l.t(
                "“Continue where you left off” on Start, or “To review” on the left: what waits for your judgement.",
                "„Wznów pracę” na stronie Początek albo „Do oceny” po lewej: to, co czeka na twoją ocenę.",
            ),
        ),
        (
            l.t("What happens if I click?", "Co się stanie, gdy kliknę?"),
            l.t(
                "Read the words next to a button: they say what it does. A judgement is saved only with a reason; a draft is not final.",
                "Przeczytaj słowa przy przycisku: mówią, co zrobi. Ocena zapisuje się tylko z powodem; szkic nie jest ostateczny.",
            ),
        ),
    ]
}
