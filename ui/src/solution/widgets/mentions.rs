//! Alias resolution is limited to the records loaded for this study.
use super::*;

pub(in crate::solution) fn mentions(
    ui: &mut Ui,
    l: Lang,
    w: &SolutionView,
    d: &Document,
    mut row: impl FnMut(&mut Ui, &str),
) {
    if d.links.is_empty() {
        return;
    }
    card(ui, l.t("Mentions", "Wzmianki"), |ui| {
        if let Some(repo) = missing_record_source(w, &d.node) {
            let warning = l.t(
                "Other matches may exist · unavailable record source",
                "Możliwe są inne dopasowania · niedostępne źródło rekordów",
            );
            ui.colored_label(theme::AMBER(), format!("{warning} · {repo}"));
        }
        let range = page_with_labels(
            ui,
            ("mention-page", &d.node, &d.repo, &d.path),
            d.links.len(),
            l.t("Previous mentions", "Poprzednie wzmianki"),
            l.t("Next mentions", "Następne wzmianki"),
        );
        ui.weak(format!(
            "{}–{} / {} {}",
            range.start + 1,
            range.end,
            d.links.len(),
            l.t("mentions", "wzmianek"),
        ));
        for (alias, mention) in d.links.iter().skip(range.start).take(range.len()) {
            match mention {
                Mention::Missing => {
                    ui.weak(format!("{alias} · {}", l.t("Unavailable", "Niedostępne")));
                }
                Mention::Resolved { key } => row(ui, key),
                Mention::Ambiguous { candidates } => {
                    ui.weak(format!(
                        "{alias} · {candidates} {}",
                        l.t("candidates in Relationships", "kandydatów w Relacjach")
                    ));
                }
            }
        }
    });
}

fn missing_record_source<'a>(w: &'a SolutionView, study: &str) -> Option<&'a str> {
    if w.view.unavailable.is_empty() {
        return None;
    }
    let node = w.manifest.nodes.iter().find(|node| node.id == study)?;
    node.bindings
        .iter()
        .find(|b| b.role.records() && w.view.unavailable.contains_key(&b.repo))
        .map(|b| b.repo.as_str())
}
