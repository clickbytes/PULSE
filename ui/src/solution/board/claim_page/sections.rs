//! The five numbered sections of the claim page.
use super::{
    super::claim_compare::role_word,
    text::{self, Links, Text, CALCULATED, DESCRIBED},
    view::Out,
    *,
};
use crate::solution::look::{
    self,
    document::{bare, equation, figure, table_opening, Caption, Figure, Style},
    table::{Cell, Column},
    ButtonStyle, Ink,
};

/// The words of a file without the full stop they may end with, before a comma or a stop.
fn unstopped(words: &str) -> &str {
    let words = words.trim_end();
    words.strip_suffix('.').unwrap_or(words)
}

/// Words of a file, as a quotation in the language of the page, without the stop they end with.
pub(super) fn quoted(l: Lang, words: &str) -> String {
    let words = unstopped(words);
    match l.0 {
        false => format!("\u{201c}{words}\u{201d}"),
        true => format!("\u{201e}{words}\u{201d}"),
    }
}

/// How much of the grid a view holds.
pub(super) fn coverage(l: Lang, points: usize, of: Option<usize>) -> String {
    match of {
        Some(of) => format!(
            "{points} {} {of} {}",
            l.t("of", "z"),
            l.t("grid points", "punktów siatki")
        ),
        None => format!("{}: {points}", l.t("points", "punkty")),
    }
}

/// The value of a view nearest to breaking the rule. A difference in either direction is a size,
/// so it has no sign; time over a budget keeps it, because under the budget is not over it.
fn largest(method: Method, value: f64, limit: f64) -> String {
    let words = figures::against(method, value, limit).0;
    match method {
        Method::ExpV1 => words.trim_start_matches('+').to_owned(),
        Method::BudgetV1 => words,
    }
}

pub(super) fn says(
    ui: &mut Ui,
    style: &Style,
    l: Lang,
    key: &ClaimKey,
    s: &Summary,
    links: &mut Links,
) {
    let mut draw = |ui: &mut Ui, text: Text| text.draw(ui, style, l, key, s, links);
    // The words end with their own stop inside the marks.
    let exact = match l.0 {
        false => format!("The exact words are: \u{201c}{}\u{201d}", s.statement),
        true => format!(
            "Dok\u{142}adne s\u{142}owa: \u{201e}{}\u{201d}",
            s.statement
        ),
    };
    draw(ui, Text::new().say(exact));
    if s.scope.is_none() {
        let words = match s.history {
            History::Unavailable(_) => l.t(
                "The history file, which may say where it applies, could not be read.",
                "Nie udało się odczytać pliku historii, który może mówić, gdzie obowiązuje.",
            ),
            _ => l.t(
                "Where it applies is not written down separately from the wording above.",
                "Gdzie obowiązuje, nie zapisano osobno, poza treścią powyżej.",
            ),
        };
        draw(ui, Text::new().say(words));
    }
    if let Some(words) = current_version(l, s) {
        draw(ui, Text::new().say(words).note(DESCRIBED));
    }
    for (revision, scope, from) in s.versions.iter().rev() {
        if *revision == s.revision {
            continue;
        }
        let words = format!(
            "{} {revision}: {}, {} {from}.",
            l.t("Claim version", "Wersja tezy"),
            quoted(l, scope),
            l.t("from step", "od etapu")
        );
        draw(ui, Text::new().say(words).note(DESCRIBED));
    }
    if let Some(grid) = s.grid {
        let words = format!(
            "{} {} {} {}, {} {}.",
            l.t(
                "The experiment declares a grid from",
                "Eksperyment deklaruje siatkę od"
            ),
            versions::number(grid.start),
            l.t("to", "do"),
            versions::number(grid.end),
            l.t("in steps of", "co"),
            versions::number(grid.step)
        );
        draw(ui, Text::new().say(words));
    }
    if let Some(step) = &s.step {
        let words = format!(
            "{} {}: {}",
            l.t("The history file says at step", "Plik historii na etapie"),
            step.id,
            match l.0 {
                false => format!("\u{201c}{}\u{201d}", step.text),
                true => format!("\u{201e}{}\u{201d}", step.text),
            }
        );
        draw(ui, Text::new().say(words).note(DESCRIBED));
    }
}

/// Where the current version applies, since which step and after what, in one sentence.
fn current_version(l: Lang, s: &Summary) -> Option<String> {
    if s.scope.is_none() && s.since.is_none() && s.changed_after.is_none() {
        return None;
    }
    let mut words = format!("{} {}", l.t("Claim version", "Wersja tezy"), s.revision);
    match &s.scope {
        Some(scope) => words.push_str(&format!(
            " {} {}",
            l.t("applies to:", "dotyczy:"),
            quoted(l, scope)
        )),
        None => words.push_str(l.t(" applies", " obowiązuje")),
    }
    if let Some(since) = &s.since {
        words.push_str(&format!(", {} {since}", l.t("since step", "od etapu")));
    }
    words.push('.');
    if let Some(step) = &s.changed_after {
        words.push_str(&format!(
            " {} {step}.",
            l.t(
                "Changed after a challenged step:",
                "Zmieniona po etapie z podważeniem:"
            )
        ));
    }
    Some(words)
}

pub(super) fn tested(
    ui: &mut Ui,
    style: &Style,
    l: Lang,
    key: &ClaimKey,
    s: &Summary,
    links: &mut Links,
) {
    let rule = versions::criterion(l, s.method, s.threshold);
    Text::new().say(rule).draw(ui, style, l, key, s, links);
    equation(ui, style, s.method.formula(), "1");
    let set = format!(
        "{} {} {} {}.",
        l.t("Rule", "Reguła"),
        s.method.id(),
        l.t("is set in", "jest zapisana w"),
        s.contract_file
    );
    Text::new().say(set).draw(ui, style, l, key, s, links);
    let assumed = l.t(
        "Assumptions are not written down: the experiment file has no field for them.",
        "Założeń nie zapisano: plik eksperymentu nie ma na nie pola.",
    );
    Text::new().say(assumed).draw(ui, style, l, key, s, links);
}

/// One row of the table of results, in words.
struct Row {
    name: String,
    points: String,
    largest: String,
    limit: String,
    says: String,
    ink: Option<Ink>,
    finding: Option<String>,
}

fn rows(l: Lang, s: &Summary) -> Vec<Row> {
    let row = |name: String, view: &ViewRow, says: String, ink, finding| {
        let mut most = largest(s.method, view.largest, s.threshold);
        if let Some(at) = &view.largest_at {
            most = format!("{most} {} {at}", l.t("at", "w"));
        }
        Row {
            name,
            points: match view.of {
                Some(of) => format!("{} {} {of}", view.points, l.t("of", "z")),
                None => view.points.to_string(),
            },
            largest: most,
            limit: figures::limit(s.method, s.threshold),
            says,
            ink,
            finding,
        }
    };
    let found = s.findings.iter().filter_map(|finding| {
        let view = s.views.iter().find(|view| view.name == finding.view)?;
        let role = finding.relation.role.as_str();
        let ink = match role {
            "supports" => Some(Ink::Green),
            "challenges" => Some(Ink::Rose),
            _ => None,
        };
        let name = format!("{} · {}", finding.relation.finding, finding.view);
        let says = role_word(l, role).to_owned();
        let code = finding.relation.finding.clone();
        Some(row(name, view, says, ink, Some(code)))
    });
    let rest = s
        .views
        .iter()
        .filter(|view| !s.findings.iter().any(|finding| finding.view == view.name))
        .map(|view| {
            let name = format!("{} {}", l.t("View", "Widok"), view.name);
            let says = match s.history {
                History::Unavailable(_) => l.t(
                    "The history file could not be read",
                    "Nie udało się odczytać pliku historii",
                ),
                _ => l.t("No result written down", "Nie zapisano wyniku"),
            };
            row(name, view, says.to_owned(), None, None)
        });
    found.chain(rest).collect()
}

fn results_table(ui: &mut Ui, style: &Style, l: Lang, s: &Summary, out: &mut Out) {
    let rows = rows(l, s);
    if rows.is_empty() {
        return;
    }
    // The numbers of the table are PULSE's; which result bears on the claim is the file's.
    let caption = match s.findings.is_empty() {
        false => format!(
            "{} {} {}",
            l.t("Results that bear on version", "Wyniki dotyczące wersji"),
            s.revision,
            l.t(
                "of the claim, as the history file names them; the numbers are PULSE's.",
                "tezy, tak jak nazywa je plik historii; liczby wylicza PULSE."
            )
        ),
        true => l
            .t(
                "What each view of the data holds.",
                "Co zawiera każdy widok danych.",
            )
            .to_owned(),
    };
    let of = Figure {
        label: l.t("Table 1.", "Tabela 1."),
        caption: &caption,
        note: Some(CALCULATED),
        place: Caption::Above,
    };
    let column = |title, right| Column { title, right };
    let columns = [
        column(l.t("Result", "Wynik"), false),
        column(l.t("Points", "Punkty"), true),
        column(
            match s.method {
                Method::ExpV1 => l.t("Largest difference", "Największa różnica"),
                Method::BudgetV1 => l.t("Highest latency minus budget", "Najwyżej ponad budżet"),
            },
            true,
        ),
        column(l.t("Limit", "Granica"), true),
        column(l.t("It says", "Ocena"), false),
    ];
    let cells: Vec<Vec<Cell<'_>>> = rows
        .iter()
        .map(|row| {
            let cell = |words, ink| Cell {
                words,
                ink,
                sign: None,
            };
            vec![
                cell(&row.name, None),
                cell(&row.points, None),
                cell(&row.largest, None),
                cell(&row.limit, None),
                cell(&row.says, row.ink),
            ]
        })
        .collect();
    let opens = |at: usize| rows[at].finding.is_some();
    let picked = figure(ui, style, &of, |ui| {
        table_opening(ui, style, &columns, &cells, opens)
    });
    if let Some(finding) = picked.and_then(|at| rows[at].finding.clone()) {
        out.row = Some(finding);
    }
}

/// The drawing, and the point picked in it with the id that takes the focus back.
fn drawing_figure(
    ui: &mut Ui,
    style: &Style,
    l: Lang,
    s: &Summary,
    drawn: &Drawing,
) -> Option<(usize, egui::Id)> {
    let mut caption = String::new();
    if let [(id, _)] = s.over.as_slice() {
        caption = format!(
            "{} {id} {} ",
            l.t("Point", "Punkt"),
            l.t("is over the limit.", "jest ponad granicą.")
        );
    }
    caption.push_str(&format!(
        "{} {}. {} ±{}. {}: {}.",
        l.t(
            "Difference from exp(s) in %, by s. Points shown:",
            "Różnica od exp(s) w %, według s. Pokazane punkty:"
        ),
        drawn.xs.len(),
        l.t("Dashed lines: the limit", "Linie przerywane: granica"),
        figures::limit(s.method, s.threshold),
        l.t("Data", "Dane"),
        s.dataset
    ));
    let of = Figure {
        label: l.t("Figure 1.", "Rysunek 1."),
        caption: &caption,
        note: Some(CALCULATED),
        place: Caption::Below,
    };
    let names: Vec<_> = drawn
        .lines
        .iter()
        .map(|(view, values)| {
            let held = values.iter().filter(|value| !value.is_nan()).count();
            match l.0 {
                false => format!("{view}, {held} points"),
                true => format!("{view}, punktów: {held}"),
            }
        })
        .collect();
    let series: Vec<_> = drawn
        .lines
        .iter()
        .zip(&names)
        .map(|((_, values), name)| look::Series { name, values })
        .collect();
    let limit = figures::limit(s.method, s.threshold);
    let limits = [
        (s.threshold, limit.clone()),
        (-s.threshold, format!("-{limit}")),
    ];
    let name = l.t(
        "Difference from exp(s) at each point",
        "Różnica od exp(s) w każdym punkcie",
    );
    figure(ui, style, &of, |ui| {
        let plotted = bare(
            ui,
            &look::Plot {
                name,
                xs: &drawn.xs,
                ticks: &[],
                bounds: None,
                series: &series,
                limits: &limits,
                over: &drawn.over,
                chosen: None,
            },
        );
        plotted.picked.map(|at| (at, plotted.response.id))
    })
}

/// The page of a point, in the widest view that holds it.
fn point_page(s: &Summary, drawn: &Drawing, at: usize) -> Option<Page> {
    let view = drawn
        .lines
        .iter()
        .find(|(_, values)| values.get(at).is_some_and(|value| !value.is_nan()))?;
    Some(Page::Workspace(
        PageKind::Data,
        Location {
            node: s.node.clone(),
            experiment: Some(ExperimentFocus {
                id: s.experiment.clone(),
                view: view.0.clone(),
                sample: Some(drawn.ids.get(at)?.clone()),
                ..Default::default()
            }),
            ..Default::default()
        },
    ))
}

/// Points over the limit, the first three by name.
fn over_the_limit(l: Lang, s: &Summary) -> Vec<Text> {
    let mut said: Vec<_> = s
        .over
        .iter()
        .take(3)
        .map(|(id, value)| {
            let (value, limit) = figures::against(s.method, *value, s.threshold);
            let words = format!(
                "{} {id}: {value}, {} {limit}.",
                l.t("PULSE calculates point", "PULSE wylicza dla punktu"),
                l.t("over the limit of", "ponad granicą")
            );
            Text::new().say(words).note(CALCULATED)
        })
        .collect();
    if s.over.len() > 3 {
        let words = format!(
            "{}: {}.",
            l.t("More points over the limit", "Więcej punktów ponad granicą"),
            s.over.len() - 3
        );
        said.push(Text::new().say(words).note(CALCULATED));
    }
    said
}

fn local_checks(l: Lang, s: &Summary) -> String {
    match s.checks {
        None => l
            .t(
                "No local check database is open, so saved checks are not shown.",
                "Nie otwarto lokalnej bazy sprawdzeń, więc zapisanych sprawdzeń nie widać.",
            )
            .to_owned(),
        Some((0, _)) => l
            .t(
                "No local check of this version is saved.",
                "Nie zapisano lokalnego sprawdzenia tej wersji.",
            )
            .to_owned(),
        Some((points, assessed)) => format!(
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
        ),
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn balance(
    ui: &mut Ui,
    style: &Style,
    l: Lang,
    w: &SolutionView,
    key: &ClaimKey,
    s: &Summary,
    drawn: Option<&Drawing>,
    out: &mut Out,
) {
    if s.findings.is_empty() {
        match &s.history {
            History::Unavailable(reason) => {
                let caption = l.t(
                    "Declared history unavailable",
                    "Zadeklarowana historia jest niedostępna",
                );
                look::notice(ui, Ink::Amber, caption, reason);
            }
            _ => {
                let none = l.t(
                    "No findings linked to this revision",
                    "Brak wyników powiązanych z tą rewizją",
                );
                Text::new()
                    .say(none)
                    .draw(ui, style, l, key, s, &mut out.links);
            }
        }
    }
    results_table(ui, style, l, s, out);
    for finding in &s.findings {
        let relation = &finding.relation;
        let does = match relation.role.as_str() {
            "supports" => l.t("supports it", "wspiera tezę"),
            "challenges" => l.t("disagrees", "się nie zgadza"),
            other => other,
        };
        let qualified = match unstopped(&relation.qualification) {
            "" => ".".to_owned(),
            words => format!(": {}.", quoted(l, words)),
        };
        Text::new()
            .say(l.t("Result", "Wynik"))
            .link(&relation.finding, text::finding(&relation.finding))
            .say(format!(
                "{does}{qualified} {} {}, {} {}.",
                l.t("Run", "Przebieg"),
                finding.run,
                l.t("view", "widok"),
                finding.view
            ))
            .note(DESCRIBED)
            .say(format!(
                "{} {}.",
                l.t("That view holds", "Ten widok zawiera"),
                coverage(l, finding.points, finding.of)
            ))
            .note(CALCULATED)
            .draw(ui, style, l, key, s, &mut out.links);
    }
    if let Some(drawn) = drawn {
        if let Some((at, id)) = drawing_figure(ui, style, l, s, drawn) {
            out.point = point_page(s, drawn, at).map(|page| (page, id));
        }
    }
    for said in over_the_limit(l, s) {
        said.draw(ui, style, l, key, s, &mut out.links);
    }
    look::row::tools(ui, |ui| {
        for view in &s.views {
            let target = TreeTarget::View(s.experiment.clone(), view.name.clone());
            if let Some(page) = explorer::open_page(w, &target) {
                let words = format!("{} {}", l.t("Open view", "Otwórz widok"), view.name);
                let response = look::button(ui, &words, ButtonStyle::Soft);
                out.pages.push((page, response));
            }
        }
    });
    Text::new()
        .say(local_checks(l, s))
        .draw(ui, style, l, key, s, &mut out.links);
}

pub(super) fn limits(
    ui: &mut Ui,
    style: &Style,
    l: Lang,
    key: &ClaimKey,
    s: &Summary,
    links: &mut Links,
) {
    let mut draw = |ui: &mut Ui, text: Text| text.draw(ui, style, l, key, s, links);
    for (status, step, finding) in &s.older {
        let words = format!("{}.", problems::older_words(l, status, step, finding));
        draw(ui, Text::new().say(words).note(DESCRIBED));
    }
    if s.no_separate.is_some() {
        let none = l.t(
            "No separate confirmation yet.",
            "Brak niezależnego potwierdzenia.",
        );
        let mut said = Text::new().lead(none);
        let pairs = sharing(&s.findings);
        for (a, b) in &pairs {
            let (a, b) = (&a.relation.finding, &b.relation.finding);
            said = said
                .link(a, text::finding(a))
                .say(l.t("and", "i"))
                .link(b, text::finding(b))
                .say(l.t(
                    "use the same input data.",
                    "korzystają z tych samych danych.",
                ));
        }
        if pairs.is_empty() {
            for only in s
                .findings
                .iter()
                .filter(|finding| finding.relation.role == "supports")
            {
                let code = &only.relation.finding;
                said = said.link(code, text::finding(code)).say(l.t(
                    "is the only result that supports it.",
                    "to jedyny wynik za tezą.",
                ));
            }
        }
        draw(ui, said.note(DESCRIBED));
    }
    let rests = Text::new()
        .say(l.t("It rests on data set", "Opiera się na zbiorze danych"))
        .link(&s.dataset, text::DATA)
        .join(format!(
            ", {} {}, {} {}.",
            l.t("version", "wersja"),
            s.dataset_revision,
            l.t("rows:", "wiersze:"),
            s.rows
        ));
    draw(ui, rests);
    for view in &s.views {
        let words = format!(
            "{} {}: {}, {} {}.",
            l.t("View", "Widok"),
            view.name,
            coverage(l, view.points, view.of),
            l.t("over the limit:", "ponad granicą:"),
            view.over
        );
        draw(ui, Text::new().say(words).note(CALCULATED));
    }
    let proves = l.t(
        "Within the limit at the points checked does not prove it holds everywhere.",
        "W granicy w sprawdzonych punktach nie znaczy, że wszędzie.",
    );
    draw(ui, Text::new().say(proves));
}

/// The record of this project a declared relation names, when it is written.
pub(super) fn record<'a>(w: &'a SolutionView, node: &str, id: &str) -> Option<&'a str> {
    w.view
        .documents
        .iter()
        .find(|(_, doc)| doc.node == node && doc.id == id)
        .map(|(key, _)| key.as_str())
}

#[allow(clippy::too_many_arguments)]
pub(super) fn uses(
    ui: &mut Ui,
    style: &Style,
    l: Lang,
    w: &SolutionView,
    key: &ClaimKey,
    s: &Summary,
    named: &[String],
    links: &mut Links,
) {
    for (target, qualification, _) in &s.tests {
        let said = Text::new().say(l.t("It tests", "Sprawdza"));
        let said = match record(w, &s.node, target) {
            Some(found) => said.link(target, text::document(found)),
            None => said.say(target.as_str()),
        };
        let mut said = said
            .join(match unstopped(qualification) {
                "" => ".".to_owned(),
                words => format!(": {}.", quoted(l, words)),
            })
            .note(DESCRIBED);
        // That no record is here is what PULSE found, not what the history file says.
        if record(w, &s.node, target).is_none() {
            said = said.say(l.t("No record of it.", "Brak jego zapisu."));
        }
        said.draw(ui, style, l, key, s, links);
    }
    let words = match named.len() {
        0 => l
            .t(
                "No record of this project names the claim.",
                "Żaden zapis tego projektu nie wymienia tezy.",
            )
            .to_owned(),
        1 => l
            .t(
                "One record of this project names the claim. It is listed under References.",
                "Jeden zapis tego projektu wymienia tezę. Jest wymieniony w Odnośnikach.",
            )
            .to_owned(),
        n => format!(
            "{} {n}. {}",
            l.t(
                "Records of this project that name the claim:",
                "Zapisy tego projektu, które wymieniają tezę:"
            ),
            l.t(
                "They are listed under References.",
                "Są wymienione w Odnośnikach."
            )
        ),
    };
    Text::new().say(words).draw(ui, style, l, key, s, links);
}
