//! The records tree, in the left panel: the repository's name with the way to another project,
//! the records by kind, and the two knowledge counts.
use super::Cx;
use crate::solution::look::{
    self,
    tree::{tree_item, TreeItem},
    view_pane, Ink,
};
use crate::{
    icons::{self, Icon},
    theme, PanelAction,
};
use eframe::egui::{self, Ui};
use pulse::command::Command;
use pulse::projects::Health;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// A kind with more records than this starts folded.
const FOLD_OVER: usize = 12;

#[derive(Default)]
pub(super) struct State {
    /// The list of projects under the repository's name is unfolded.
    switching: bool,
    records_folded: bool,
    knowledge_folded: bool,
    /// Project, then kind: whether it is open, kept only where a person chose.
    folds: HashMap<PathBuf, HashMap<String, bool>>,
}

impl State {
    fn is_open(&self, repo: &Path, kind: &str, count: usize) -> bool {
        self.folds
            .get(repo)
            .and_then(|kinds| kinds.get(kind))
            .copied()
            .unwrap_or(count <= FOLD_OVER)
    }
}

/// The colour of a kind of record, for every part of this window.
pub(super) fn kind_ink(kind: &str) -> Ink {
    match kind {
        "claims" | "claim" | "registry claim" | "hypotheses" | "hypothesis" => Ink::Claim,
        "questions" | "question" => Ink::Question,
        "experiments" | "experiment" => Ink::Experiment,
        "runs" | "run" => Ink::Run,
        "datasets" | "dataset" => Ink::Data,
        "findings" | "finding" => Ink::Finding,
        "conflicts" | "conflict" => Ink::Conflict,
        "sources" | "source" => Ink::Other,
        "tasks" | "task" => Ink::Blue,
        "decisions" | "decision" => Ink::Amber,
        "absent" => Ink::Rose,
        _ => Ink::Muted,
    }
}

pub(super) fn show(ui: &mut Ui, state: &mut State, cx: &mut Cx<'_>) {
    let Some(repo) = cx.m.repo.clone() else {
        return;
    };
    // The heads and the rows touch, so that the lines of the tree stay unbroken.
    ui.spacing_mut().item_spacing.y = 0.0;
    ui.spacing_mut().scroll = egui::style::ScrollStyle::thin();
    egui::ScrollArea::vertical()
        .id_salt("repo-records")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            projects(ui, state, cx, &repo);
            records(ui, state, cx, &repo);
            knowledge(ui, state, cx);
        });
}

/// A plain row: no fold, no marks, not selected.
fn row<'a>(
    level: usize,
    icon: Icon,
    ink: Ink,
    name: &'a str,
    code: Option<&'a str>,
) -> TreeItem<'a> {
    TreeItem {
        level,
        fold: None,
        icon,
        ink,
        name,
        code,
        marks: &[],
        selected: false,
        quiet: false,
        strong: false,
    }
}

/// `name` shortened to what a pane's head shows whole. A head that cuts its title adds a hover
/// text of its own, and this one has the full path there.
fn fitted(ui: &Ui, name: String) -> String {
    // What `view_pane::head` keeps for its fold arrow and its insets.
    let room = ui.available_width() - 28.0;
    let cut =
        |words: &str| look::capitals_galley(ui, words, 11.0, 0.5, theme::TEXT_2(), room).elided;
    if !cut(&name) {
        return name;
    }
    let mut short = name;
    while short.pop().is_some() && cut(&format!("{short}\u{2026}")) {}
    format!("{short}\u{2026}")
}

/// The head names the open repository; unfolded, it lists the other projects.
fn projects(ui: &mut Ui, state: &mut State, cx: &mut Cx<'_>, repo: &Path) {
    let l = cx.l;
    let name = fitted(ui, crate::panels::folder_name(repo));
    if view_pane::head(ui, &name, None, state.switching, true)
        .on_hover_text(repo.display().to_string())
        .clicked()
    {
        state.switching = !state.switching;
        ui.ctx().request_repaint();
    }
    if !state.switching {
        return;
    }
    let entries = &cx.m.project_scan.entries;
    let open = (0..entries.len()).find(|&i| cx.m.project_is_open.get(i).copied().unwrap_or(false));
    // The open project counts also when it is not in the saved list.
    let shown = entries.len() + usize::from(open.is_none());
    ui.add_space(6.0);
    let caption = format!("{} \u{b7} {shown}", l.t("Projects", "Projekty"));
    ui.horizontal(|ui| {
        ui.add_space(8.0);
        look::capitals(ui, &caption, 10.5, 0.5, theme::TEXT_3());
    });
    ui.add_space(4.0);
    for (i, entry) in entries.iter().enumerate() {
        if open == Some(i) {
            continue;
        }
        let ok = entry.health == Health::Repository;
        let ink = if ok { Ink::Muted } else { Ink::Rose };
        let broken = (!ok).then(|| l.t("cannot open", "nie można otworzyć"));
        let mut item = row(0, Icon::Projects, ink, &entry.name, broken);
        item.quiet = !ok;
        let response = ui
            .push_id(("project", &entry.path), |ui| tree_item(ui, &item).0)
            .inner
            .on_hover_text(entry.path.display().to_string());
        if response.clicked() && ok {
            cx.projects.open = Some(entry.path.clone());
            state.switching = false;
        }
    }
    if entries.len() == usize::from(open.is_some()) {
        look::empty(
            ui,
            l.t(
                "No other projects in the list. Ctrl+O adds them.",
                "Brak innych projektów na liście. Dodasz je przez Ctrl+O.",
            ),
        );
    }
    let add = row(
        0,
        Icon::Plus,
        Ink::Accent,
        l.t("Add project", "Dodaj projekt"),
        None,
    );
    let hint = l.t(
        "pin a folder to the list (Ctrl+O)",
        "przypnij folder do listy (Ctrl+O)",
    );
    if tree_item(ui, &add).0.on_hover_text(hint).clicked() {
        cx.projects.add_project = true;
    }
}

/// Every record of the open commit, by kind.
fn records(ui: &mut Ui, state: &mut State, cx: &mut Cx<'_>, repo: &Path) {
    let l = cx.l;
    let total = match &cx.m.outline {
        Some((_, Ok(outline))) => Some(outline.total.to_string()),
        _ => None,
    };
    let title = l.t("All records", "Wszystkie rekordy");
    let open = !state.records_folded;
    if view_pane::head(ui, title, total.as_deref(), open, false).clicked() {
        state.records_folded = open;
        ui.ctx().request_repaint();
    }
    if state.records_folded {
        return;
    }
    let outline = match &cx.m.outline {
        // The tree is asked for after the queue, so it may still be on its way.
        None => {
            look::empty(ui, l.t("reading records\u{2026}", "czytam rekordy\u{2026}"));
            return;
        }
        Some((_, Err(e))) => {
            look::notice(ui, Ink::Rose, l.t("records", "rekordy"), e);
            return;
        }
        Some((_, Ok(outline))) => outline,
    };
    // The head shows no "0", so an empty repository is said in words.
    if outline.total == 0 {
        look::empty(ui, l.t("No records yet.", "Nie ma jeszcze rekordów."));
    }
    for group in &outline.groups {
        let open = state.is_open(repo, &group.kind, group.items.len());
        let kind = l.kind(&group.kind);
        let name = format!("{kind} ({})", group.items.len());
        let verb = if open {
            l.t("Collapse", "Zwiń")
        } else {
            l.t("Expand", "Rozwiń")
        };
        let words = format!("{verb} {kind}");
        let mut item = row(0, Icon::Folder, Ink::Muted, &name, None);
        item.fold = Some((open, &words));
        let (response, turned) = ui
            .push_id(("kind", &group.kind), |ui| tree_item(ui, &item))
            .inner;
        if turned || response.clicked() {
            state
                .folds
                .entry(repo.to_path_buf())
                .or_default()
                .insert(group.kind.clone(), !open);
            ui.ctx().request_repaint();
        }
        if !open {
            continue;
        }
        for record in &group.items {
            let mut item = row(
                1,
                icons::for_kind(&group.kind),
                kind_ink(&group.kind),
                &record.id,
                Some(&record.title),
            );
            item.selected = cx.m.ui.selected.as_deref() == Some(record.id.as_str());
            let response = ui
                .push_id(("record", &record.id), |ui| tree_item(ui, &item).0)
                .inner
                .on_hover_text(&record.title);
            if response.clicked() {
                cx.out.push(Command::Select(record.id.clone()));
            }
            if response.double_clicked() {
                cx.acts.push(PanelAction::OpenRecord(record.id.clone()));
            }
        }
    }
}

/// The two counts of the queue's filters, from the unfiltered queue, so a filter does not change
/// them. The queue shows no number for "Ready".
fn knowledge(ui: &mut Ui, state: &mut State, cx: &mut Cx<'_>) {
    let l = cx.l;
    let open = !state.knowledge_folded;
    if view_pane::head(ui, l.t("Knowledge", "Wiedza"), None, open, false).clicked() {
        state.knowledge_folded = open;
        ui.ctx().request_repaint();
    }
    if state.knowledge_folded {
        return;
    }
    let base = cx.m.base.as_ref().map(|(_, answer)| answer);
    let counts = match base {
        Some(Ok(queue)) => Some((
            queue.rows.iter().filter(|r| r.needs_author()).count(),
            queue.rows.iter().filter(|r| r.ready).count(),
        )),
        _ => None,
    };
    // In brackets, as a kind's count: the tree does not draw a code as narrow as one digit.
    let words = |count: Option<usize>| match count {
        Some(count) => format!("({count})"),
        None => "(?)".to_string(),
    };
    let author = words(counts.map(|(author, _)| author));
    let ready = words(counts.map(|(_, ready)| ready));
    let needs = l.t("Needs author", "Czeka na autora");
    tree_item(ui, &row(0, Icon::Target, Ink::Amber, needs, Some(&author)));
    let done = l.t("Ready", "Gotowe");
    tree_item(ui, &row(0, Icon::Check, Ink::Green, done, Some(&ready)));
    if let Some(Err(e)) = base {
        look::notice(ui, Ink::Rose, l.t("count unavailable", "brak liczby"), e);
    }
}
