//! The end part of the claim page: the records it names and the notes on where facts come from.
use super::{
    super::page_sections::section as part,
    sections,
    text::{self, CALCULATED, DESCRIBED},
    view::Out,
    *,
};
use crate::solution::look::{
    document::{notes, references, section, Note, Reference, Style},
    view_pane,
};

/// A record in the list of references, in words.
struct Entry {
    code: String,
    name: String,
    about: String,
    /// Empty when there is nothing to open.
    target: String,
}

fn of_results(l: Lang, s: &Summary) -> impl Iterator<Item = Entry> + '_ {
    s.findings.iter().map(move |finding| {
        let code = finding.relation.finding.clone();
        let view = s.views.iter().find(|view| view.name == finding.view);
        let about = match view {
            Some(view) if view.over == 0 => format!(
                "{}: {}.",
                l.t("Points within the limit", "Punkty w granicy"),
                view.points
            ),
            Some(view) => format!(
                "{}: {} {} {}.",
                l.t("Points over the limit", "Punkty ponad granicą"),
                view.over,
                l.t("of", "z"),
                view.points
            ),
            None => String::new(),
        };
        Entry {
            name: format!(
                "{} {}.",
                l.t("Result from the set of points", "Wynik z zestawu punktów"),
                sections::quoted(l, &finding.view)
            ),
            about,
            target: text::finding(&code),
            code,
        }
    })
}

fn entries(
    l: Lang,
    w: &SolutionView,
    s: &Summary,
    named: &[String],
    shown: std::ops::Range<usize>,
) -> Vec<Entry> {
    let mut entries: Vec<_> = of_results(l, s).collect();
    entries.push(Entry {
        code: s.dataset.clone(),
        name: format!(
            "{} {}.",
            l.t("Data set, version", "Zbiór danych, wersja"),
            s.dataset_revision
        ),
        about: format!(
            "{}, {} {}.",
            s.dataset_file,
            l.t("rows:", "wiersze:"),
            s.rows
        ),
        target: text::DATA.to_owned(),
    });
    for (target, _, _) in &s.tests {
        let found = sections::record(w, &s.node, target);
        entries.push(Entry {
            code: target.clone(),
            name: l.t("The claim tests it.", "Teza to sprawdza.").to_owned(),
            about: match found {
                Some(_) => String::new(),
                None => l.t("No record of it.", "Brak jego zapisu.").to_owned(),
            },
            target: found.map(text::document).unwrap_or_default(),
        });
    }
    for key in &named[shown] {
        let Some(doc) = w.view.documents.get(key) else {
            continue;
        };
        let project = w
            .manifest
            .nodes
            .iter()
            .find(|node| node.id == doc.node)
            .map_or(doc.node.as_str(), |node| node.name.as_str());
        entries.push(Entry {
            code: doc.id.clone(),
            name: doc
                .fields
                .get("title")
                .map_or_else(|| doc.path.clone(), Clone::clone),
            about: format!("{project} · {}", doc.repo),
            target: text::document(key),
        });
    }
    entries
}

#[allow(clippy::too_many_arguments)]
pub(super) fn show(
    ui: &mut Ui,
    style: &Style,
    l: Lang,
    w: &SolutionView,
    key: &ClaimKey,
    s: &Summary,
    named: &[String],
    out: &mut Out,
) {
    let title = l.t("References", "Odnośniki");
    part(ui, title, crate::icons::Icon::Relations);
    section(ui, style, "", title, |ui| {
        let shown = widgets::page(ui, l, "claim-mentions", named.len());
        let entries = entries(l, w, s, named, shown);
        let hints: Vec<_> = entries
            .iter()
            .map(|entry| text::hint(l, s, &entry.target))
            .collect();
        let items: Vec<_> = entries
            .iter()
            .zip(&hints)
            .map(|(entry, hint)| Reference {
                hover: hint,
                code: &entry.code,
                name: &entry.name,
                about: &entry.about,
                target: &entry.target,
            })
            .collect();
        for (entry, link) in entries.iter().zip(references(ui, style, &items)) {
            if let Some(link) = link {
                out.links.push((text::target(key, s, &entry.target), link));
            }
        }
        // The fingerprints of the data file and of the sources it was read from, on demand.
        let folded = l.t("Files and fingerprints", "Pliki i odciski");
        view_pane::show_words_folded(ui, "claim-fingerprints", folded, None, false, |ui| {
            let gap = Style::px(style.small_gap);
            ui.spacing_mut().item_spacing = egui::vec2(gap, gap);
            identifier(ui, "SHA-256", &s.dataset_sha256);
            if let Some(revision) = &s.source_revision {
                identifier(ui, l.t("Source revision", "Wersja źródła"), revision);
            }
        });
    });
    let calculated = l.t(
        "Calculated by PULSE from the data file as it was read.",
        "Obliczone przez PULSE z odczytanego pliku danych.",
    );
    let described = l.t(
        "Written in the project's history file; PULSE has not run or checked it.",
        "Zapisane w pliku historii projektu; PULSE tego nie uruchomił ani nie sprawdził.",
    );
    let mut said = vec![Note {
        mark: CALCULATED,
        words: calculated,
    }];
    if s.history == History::Listed {
        said.push(Note {
            mark: DESCRIBED,
            words: described,
        });
    }
    notes(ui, style, &said);
}
