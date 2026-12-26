//! A record as a page: its head, the body by sections, its fields and supporting records. It
//! stays on its own record whatever is selected.
use super::super::{records::kind_ink, Cx};
use crate::{
    solution::{
        look::{self, ButtonStyle, Ink},
        widgets::Lang,
    },
    theme, Model, PanelAction,
};
use eframe::egui::{self, Ui};
use pulse::command::Command;
use pulse::view::{Inspector, Presence};

/// The kind of a record in words; a kind this window does not know keeps its own name.
pub(in crate::solution::repo) fn kind_name(l: Lang, kind: &str) -> String {
    let words = match kind {
        "claims" | "claim" => l.t("claim", "teza"),
        "registry claim" => l.t("registry claim", "teza z rejestru"),
        "questions" | "question" => l.t("question", "pytanie"),
        "experiments" | "experiment" => l.t("experiment", "eksperyment"),
        "runs" | "run" => l.t("run", "przebieg"),
        "datasets" | "dataset" => l.t("data set", "zbiór danych"),
        "findings" | "finding" => l.t("finding", "wynik"),
        "conflicts" | "conflict" => l.t("conflict", "konflikt"),
        "sources" | "source" => l.t("source", "źródło"),
        "tasks" | "task" => l.t("task", "zadanie"),
        "decisions" | "decision" => l.t("decision", "decyzja"),
        "iterations" | "iteration" => l.t("iteration", "iteracja"),
        "hypotheses" | "hypothesis" => l.t("hypothesis", "hipoteza"),
        "absent" => l.t("absent", "brak rekordu"),
        other => other,
    };
    words.to_owned()
}

fn say(ui: &mut Ui, ink: Ink, words: &str) {
    look::notice(ui, ink, "", words);
}

pub(super) fn show(ui: &mut Ui, cx: &mut Cx<'_>, id: &str) {
    ui.spacing_mut().item_spacing = ui.ctx().global_style().spacing.item_spacing;
    let l = cx.l;
    let m = &*cx.m;
    let out = &mut *cx.out;
    let acts = &mut *cx.acts;
    let answer = m
        .records
        .get(id)
        .filter(|(rev, _)| rev == &m.ui.revision)
        .map(|(_, answer)| answer);
    let loading = m
        .pending_record
        .as_ref()
        .filter(|(rev, r)| r == id && rev == &m.ui.revision)
        .map(|(rev, _)| {
            format!(
                "{} {id} {} {}\u{2026}",
                l.t("loading", "wczytywanie"),
                l.t("at", "w"),
                m.rev_short(rev)
            )
        });
    if let Some(words) = &loading {
        look::stack::note(ui, |ui| ui.label(crate::panels::muted(words.as_str())));
    }
    let Some(answer) = answer else {
        if loading.is_none() {
            let words = format!("{} {id}\u{2026}", l.t("Loading", "Wczytywanie"));
            look::empty(ui, &words);
        }
        return;
    };
    if loading.is_some() {
        // The old page stays, greyed, until the new answer replaces it.
        ui.disable();
    }
    let record = match answer {
        Ok(record) if record.id == id => record,
        Ok(_) => {
            let words = l.t(
                "Record identity mismatch for",
                "Niezgodny identyfikator rekordu",
            );
            say(ui, Ink::Rose, &format!("{words} {id}"));
            return;
        }
        Err(error) => {
            let words = l.t("Error loading", "Błąd wczytywania");
            say(ui, Ink::Rose, &format!("{words} {id}: {error}"));
            return;
        }
    };
    if let Presence::Absent { at } = &record.presence {
        let words = l.t("is absent at", "nie istnieje w");
        say(ui, Ink::Rose, &format!("{id} {words} {at}"));
        return;
    }
    egui::ScrollArea::vertical()
        .id_salt((
            "record-document",
            m.repo.as_deref(),
            record.commit.as_str(),
            id,
        ))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            look::stack::page(ui, |ui| {
                head(ui, l, record, id, out, acts);
                body(ui, l, record);
                fields(ui, l, record);
                supporting(ui, l, m, record, out);
            });
        });
}

fn head(
    ui: &mut Ui,
    l: Lang,
    record: &Inspector,
    id: &str,
    out: &mut Vec<Command>,
    acts: &mut Vec<PanelAction>,
) {
    let caption = match &record.kind {
        Some(kind) => format!("{} · {id}", kind_name(l, kind)),
        None => id.to_owned(),
    };
    let title = record.title.as_deref().unwrap_or(id);
    look::page_title(ui, &caption, title, |ui| {
        let select = l.t("Select record", "Wybierz rekord");
        let hover = l.t(
            "Select this record in the current research context",
            "Wybierz ten rekord",
        );
        if look::button(ui, select, ButtonStyle::Primary)
            .on_hover_text(hover)
            .clicked()
        {
            out.push(Command::Select(id.to_owned()));
        }
        let relations = format!("{} · {id}", l.t("Show relations", "Pokaż powiązania"));
        let hover = l.t(
            "Show relations for this document",
            "Pokaż powiązania tego dokumentu",
        );
        if look::button(ui, &relations, ButtonStyle::Outline)
            .on_hover_text(hover)
            .clicked()
        {
            acts.push(PanelAction::ShowRelations(id.to_owned()));
        }
    });
    ui.horizontal_wrapped(|ui| {
        if let Some(status) = &record.status {
            look::pill(ui, status, super::super::queue::status_ink(status));
        }
        let commit = crate::panels::muted(record.commit.as_str());
        crate::widgets::copy_identifier(ui, commit, &record.commit);
    });
    for warning in &record.warnings {
        look::notice(ui, Ink::Amber, l.t("Warning", "Ostrzeżenie"), warning);
    }
}

/// The body split at its "## " headings; the text before the first one has no heading.
fn sections(markdown: &str) -> Vec<(String, String)> {
    let mut all = vec![(String::new(), String::new())];
    for line in markdown.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            all.push((heading.trim().to_owned(), String::new()));
        } else if let Some((_, content)) = all.last_mut() {
            content.push_str(line);
            content.push('\n');
        }
    }
    all
}

fn paragraph(ui: &mut Ui, words: &str) {
    ui.add(egui::Label::new(theme::paragraph(words, theme::TEXT())).wrap());
    ui.add_space(theme::space::S());
}

fn body(ui: &mut Ui, l: Lang, record: &Inspector) {
    let body = record.body.as_deref().unwrap_or("");
    if !body.trim().is_empty() {
        for (title, content) in sections(body) {
            if !title.is_empty() {
                look::label(ui, &title);
            }
            for words in content.split("\n\n").map(str::trim) {
                if !words.is_empty() {
                    paragraph(ui, words);
                }
            }
        }
    } else if let Some(statement) = &record.statement {
        look::label(ui, l.t("Statement", "Stwierdzenie"));
        paragraph(ui, statement);
    } else {
        look::empty(
            ui,
            l.t(
                "No document body is available at this revision.",
                "W tej rewizji dokument nie ma treści.",
            ),
        );
    }
}

fn fields(ui: &mut Ui, l: Lang, record: &Inspector) {
    if record.fields.is_empty() {
        return;
    }
    let title = l.t("Record fields", "Pola rekordu");
    look::card(ui, None, title, Some(record.fields.len()), |ui| {
        look::stack::fold(ui, |ui| {
            for (key, value) in &record.fields {
                look::key_value(ui, key, value, |_| {});
            }
        });
    });
}

fn supporting(ui: &mut Ui, l: Lang, m: &Model, record: &Inspector, out: &mut Vec<Command>) {
    if record.support.is_empty() {
        return;
    }
    let title = l.t("Supporting records", "Rekordy wspierające");
    look::card(ui, None, title, Some(record.support.len()), |ui| {
        look::stack::fold(ui, |ui| {
            for item in &record.support {
                let kind = item.kind.clone().or_else(|| m.record_kind(&item.id));
                let ink = kind.as_deref().map_or(Ink::Muted, kind_ink);
                ui.horizontal_wrapped(|ui| {
                    if look::token_link(ui, &item.id, ink).clicked() {
                        out.push(Command::Select(item.id.clone()));
                    }
                    if let Some(title) = item.title.as_deref().filter(|t| !t.is_empty()) {
                        ui.label(crate::panels::muted(title));
                    }
                    if item.missing {
                        let words = l.t("missing at this revision", "brak w tej rewizji");
                        ui.label(egui::RichText::new(words).color(theme::ROSE()));
                    } else if let Some(status) = &item.status {
                        look::pill(ui, status, super::super::queue::status_ink(status));
                    }
                });
            }
        });
    });
}
