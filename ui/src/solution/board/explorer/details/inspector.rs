//! The Details pane: the tree selection, else the open page. What the item is, whether it can be
//! relied on, what it links to and, folded at the end, where it comes from.
use super::*;
use crate::icons;
use crate::solution::board::{
    checks_overview, claim_compare as versions, claim_page, problems, project_status,
    start_summary, trust,
};
use crate::solution::look::{view_pane, Ink};
use crate::solution::workbench_layout::{set_details_can, take_details_tool, DetailsTool};

mod links;
mod point;
mod sources;

/// What the pane is about, and whether it was taken from the open page.
pub(in crate::solution::board) fn pane(b: &mut Board<'_>, ui: &mut Ui) {
    let selected = b.tree_selection.clone();
    let follows = selected.is_none();
    ui.push_id("details", |ui| {
        if follows {
            if let Some(focus) = point::focus(b) {
                // A point has no tools: a click must not wait for the next thing shown.
                set_details_can(ui.ctx(), [false; 3]);
                let _ = take_details_tool(ui.ctx());
                point::show(b, ui, &focus);
                return;
            }
        }
        let target = selected.unwrap_or_else(|| followed(b));
        item(b, ui, &target, follows);
    });
}

fn followed(b: &Board<'_>) -> TreeTarget {
    let page = b.open_page.as_ref();
    if matches!(
        page,
        Some(Page::Workspace(PageKind::Start | PageKind::Lab, _))
    ) {
        return TreeTarget::Lab;
    }
    if let Some(Page::Workspace(PageKind::History, at)) = page {
        let shown = at.experiment.as_ref();
        if let Some(experiment) = shown.and_then(|focus| b.w.view.experiments.get(&focus.id)) {
            return TreeTarget::Claim(ClaimKey::new(experiment));
        }
    }
    active_target(b.w, page, &b.nav.current)
}

fn item(b: &mut Board<'_>, ui: &mut Ui, target: &TreeTarget, follows: bool) {
    let (l, w) = (b.l, b.w);
    let data = resolve(l, w, target);
    let place = match target {
        TreeTarget::Binding(project, ..) => Some(format!(
            "{} {}",
            l.t("Folder in", "Folder w"),
            title(l, w, &TreeTarget::Study(project.clone()))
        )),
        TreeTarget::Finding(key, _) => Some(format!(
            "{} {}",
            l.t("Result in", "Wynik w"),
            title(l, w, &TreeTarget::Study(key.node.clone()))
        )),
        _ => None,
    };
    // A file, a folder and a project say their states after their sentence.
    let states_in_head = !matches!(
        target,
        TreeTarget::Binding(..) | TreeTarget::File(..) | TreeTarget::Study(_)
    );
    let kind = place.as_deref().unwrap_or(&data.kind);
    head(b, ui, target, kind, states_in_head);
    // The tools in the head of the panel act on the thing shown here, and only those it has
    // a use for can be pressed.
    let can = [Action::Open, Action::Peek, Action::Uses]
        .map(|action| dispatch(w, target, action).is_some());
    set_details_can(ui.ctx(), can);
    if let Some(tool) = take_details_tool(ui.ctx()) {
        let action = match tool {
            DetailsTool::Open => Action::Open,
            DetailsTool::Peek => Action::Peek,
            DetailsTool::Uses => Action::Uses,
        };
        if dispatch(w, target, action).is_some() {
            b.detail_action = Some((target.clone(), action));
        }
    }
    match target {
        TreeTarget::Lab | TreeTarget::Study(_) => {
            glance(b, ui, target, &data, follows);
        }
        TreeTarget::Binding(..) | TreeTarget::File(..) => sources::intro(b, ui, target, &data),
        TreeTarget::Finding(key, finding) => about_finding(b, ui, target, &data, key, finding),
        TreeTarget::Experiment(id) if w.view.experiments.contains_key(id) => {
            about_experiment(b, ui, target, &data, id);
        }
        _ => about(b, ui, target, &data, follows),
    }
    match target {
        // The data set of one file has the rows of that file.
        TreeTarget::Dataset(id) => {
            if let Some(exp) = w.view.experiments.get(id) {
                sources::file(ui, l, w, &exp.node, &exp.repo, &exp.dataset.path);
            }
        }
        TreeTarget::Binding(project, repo, root) => {
            sources::folder(ui, l, w, project, repo, root);
        }
        TreeTarget::File(project, repo, path) => sources::file(ui, l, w, project, repo, path),
        _ => {}
    }
    trust::section(b, ui, target, trust::Room::Details);
    if let Some((target, action)) = links::show(b, ui, target, &data.links) {
        b.detail_action = Some((target, action));
    }
    let folded = folded_lines(w, target, &data);
    origin_of(b, ui, &sentence(l, w, target), &folded);
    if matches!(target, TreeTarget::File(..)) {
        let chart = data.links.iter().find(|link| sources::opens_chart(link));
        if let Some((words, to, action)) = chart {
            look::row::tools(ui, |ui| {
                if look::button(ui, words, look::ButtonStyle::Soft).clicked() {
                    b.detail_action = Some((to.clone(), *action));
                }
            });
        }
    }
    // The lab and a project lead on the same whether chosen in the tree or followed.
    sources::followed_actions(b, ui, target);
    if !follows {
        if let Some((target, action, _)) = draw_actions(ui, l, w, target) {
            b.detail_action = Some((target, action));
        }
    }
}

/// A directory is its path, revision and stamp; elsewhere they are folded away.
fn shows_source(target: &TreeTarget) -> bool {
    matches!(target, TreeTarget::Directory(..))
}

/// What stands in the closed part at the end. A file and a folder keep their technical lines
/// there: the status, the size and the roles, then the path, revision and stamp.
fn folded_lines(w: &SolutionView, target: &TreeTarget, data: &Details) -> Vec<String> {
    let mut lines = Vec::new();
    if let TreeTarget::Binding(..) | TreeTarget::File(..) = target {
        if sources::available(w, target) {
            lines.extend(data.status.clone());
        }
        // The sentence of a file without a known use is already on the panel.
        let said = |line: &&String| {
            !(line.starts_with("No known use") || line.starts_with("Brak znanego użycia"))
        };
        lines.extend(data.summary.iter().filter(said).cloned());
    }
    if let TreeTarget::Experiment(id) = target {
        if let Some(exp) = w.view.experiments.get(id) {
            let protocol = experiment_ref(w, id)
                .and_then(|reference| reference.lineage.as_ref())
                .and_then(|note| note.protocol.as_ref());
            if let Some(protocol) = protocol {
                lines.push(format!("{}@{}", protocol.id, protocol.revision));
            }
            lines.push(exp.evaluation.method.id().to_owned());
        }
    }
    if !shows_source(target) {
        lines.extend(data.source.iter().cloned());
    }
    lines
}

fn code<'a>(w: &'a SolutionView, target: &'a TreeTarget) -> Option<&'a str> {
    match target {
        TreeTarget::Claim(key) => key
            .resolve(w)
            .map(|exp| exp.evaluation.claim.alias.as_str()),
        TreeTarget::Finding(_, id) | TreeTarget::Question(id) | TreeTarget::Experiment(id) => {
            Some(id)
        }
        TreeTarget::Run(_, run) => Some(&run.run),
        TreeTarget::Dataset(id) => w
            .view
            .experiments
            .get(id)
            .map(|exp| exp.evaluation.dataset.alias.as_str()),
        _ => None,
    }
}

/// `.token` and `.pill` are 22 px high; a line of the head is as tall as they are, not as a button.
const HEAD_LINE: f32 = 22.0;

/// The line that names the thing and, under it, the line of its states: the parts below start
/// at one height however long the states are.
fn head_lines(ui: &mut Ui, name: impl FnOnce(&mut Ui), states: &[(&str, Ink)]) {
    let line = look::tall(HEAD_LINE);
    let least = std::mem::replace(&mut ui.spacing_mut().interact_size.y, line);
    look::row::strip(ui, name);
    if !states.is_empty() {
        look::row::strip(ui, |ui| {
            for (words, ink) in states {
                look::pill(ui, words, *ink);
            }
        });
    }
    ui.spacing_mut().interact_size.y = least;
}

fn head(b: &mut Board<'_>, ui: &mut Ui, target: &TreeTarget, kind: &str, stated: bool) {
    let pills = if stated { pills(b, target) } else { Vec::new() };
    let states: Vec<(&str, Ink)> = pills
        .iter()
        .map(|(words, ink)| (words.as_str(), *ink))
        .collect();
    let name = |ui: &mut Ui| {
        if let Some(code) = code(b.w, target) {
            look::token(ui, code, Ink::Text);
        } else {
            // The sign its row has in the tree.
            let icon = crate::solution::board::explorer::view::icon_in(b.w, target);
            let (rect, _) = ui.allocate_exact_size(egui::vec2(14., 14.), egui::Sense::hover());
            icons::paint(ui, icon, rect, theme::TEXT_2());
        }
        ui.weak(kind);
    };
    head_lines(ui, name, &states);
}

/// Only states that a file or a read says; nothing is said where nothing is wrong.
fn pills(b: &Board<'_>, target: &TreeTarget) -> Vec<(String, Ink)> {
    let (l, w) = (b.l, b.w);
    let mut pills = Vec::new();
    match target {
        TreeTarget::Claim(key) => {
            let tasks = b.tasks.map(|tasks| tasks.all());
            if let Some(summary) = claim_page::summary(w, tasks, key) {
                if let Some(step) = summary.step.as_ref().filter(|_| summary.disagrees()) {
                    let word = versions::status_word(l, &step.status, true);
                    pills.push((word.to_owned(), Ink::Rose));
                }
            }
        }
        TreeTarget::Study(node) => {
            if challenged(w, node) {
                let words = l.t("Its claim is challenged", "Jego teza jest podważona");
                pills.push((words.to_owned(), Ink::Rose));
            } else if let Some(words) = over_limit(l, w, node) {
                pills.push((words, Ink::Rose));
            }
            if made_up(w, Some(node)) {
                pills.push((made_up_words(l), Ink::Amber));
            }
        }
        TreeTarget::Dataset(id) => {
            let node = w.view.experiments.get(id).map(|exp| exp.node.as_str());
            if node.is_some() && made_up(w, node) {
                pills.push((made_up_words(l), Ink::Amber));
            }
        }
        TreeTarget::Finding(key, finding) => {
            let said = key
                .resolve(w)
                .and_then(|exp| said_relation(l, exp, finding));
            if let Some((_, words)) = said {
                pills.push((words, Ink::Muted));
            }
        }
        TreeTarget::Binding(_, repo, root)
            if binding_availability(w, repo, root) == Some(false) =>
        {
            pills.push((l.t("Not found", "Nie znaleziono").to_owned(), Ink::Amber));
        }
        TreeTarget::Binding(_, repo, root) if binding_availability(w, repo, root) == Some(true) => {
            pills.push((l.t("Found", "Znaleziono").to_owned(), Ink::Muted));
        }
        // A loaded experiment's data passed the fingerprint check of its description file.
        TreeTarget::File(project, repo, path)
            if sources::measured(w, project, repo, path).is_some() =>
        {
            let words = l.t("Matches its description", "Zgodny z opisem");
            pills.push((words.to_owned(), Ink::Muted));
        }
        _ => {}
    }
    pills
}

fn made_up_words(l: Lang) -> String {
    l.t("Made-up test data", "Zmyślone dane testowe").to_owned()
}

fn challenged(w: &SolutionView, node: &str) -> bool {
    w.view
        .experiments
        .values()
        .filter(|exp| exp.node == node)
        .any(|exp| lineage::claim_findings(exp).any(|relation| relation.role == "challenges"))
}

fn made_up(w: &SolutionView, node: Option<&str>) -> bool {
    start_summary::says_made_up(w)
        && w.view
            .experiments
            .values()
            .filter(|exp| node.is_none_or(|node| exp.node == node))
            .any(start_summary::says_synthetic)
}

/// How many points of the project's data are over their limit, in words.
fn over_limit(l: Lang, w: &SolutionView, node: &str) -> Option<String> {
    let over = w
        .view
        .experiments
        .values()
        .filter(|exp| exp.node == node)
        .flat_map(|exp| exp.evaluation.samples.values())
        .filter(|sample| sample.exceeds)
        .count();
    match over {
        0 => None,
        _ if l.0 => Some(format!("Punkty ponad limitem: {over}")),
        1 => Some("1 point is over the limit".to_owned()),
        _ => Some(format!("{over} points are over the limit")),
    }
}

/// Everything the run of a result says about it, also about earlier versions of the claim.
fn relations<'a>(
    exp: &'a pulse::solution::experiment::Experiment,
    finding: &str,
) -> Vec<&'a pulse::solution::experiment::history::AuthoredRelation> {
    let run = lineage::experiment_runs(exp).find(|(run, _)| run.finding == finding);
    let Some((record, _)) = run.and_then(|(_, pin)| pin.declared_run(exp)) else {
        return Vec::new();
    };
    record
        .relations
        .iter()
        .filter(|relation| relation.source == finding)
        .collect()
}

/// The relation the pill says, the one to the current version first, in the words of the result
/// page.
fn said_relation<'a>(
    l: Lang,
    exp: &'a pulse::solution::experiment::Experiment,
    finding: &str,
) -> Option<(
    &'a pulse::solution::experiment::history::AuthoredRelation,
    String,
)> {
    let claim = &exp.evaluation.claim;
    let current = claim.revision.to_string();
    let mut all = relations(exp, finding);
    all.sort_by_key(|relation| {
        relation.target.rsplit_once('@').map(|(_, n)| n) != Some(current.as_str())
    });
    all.into_iter().find_map(|relation| {
        let (alias, version) = relation.target.rsplit_once('@')?;
        let words = match relation.role.as_str() {
            "challenges" => l.t("disagrees with claim", "nie zgadza się z tezą"),
            "supports" => l.t("supports claim", "wspiera tezę"),
            _ => return None,
        };
        let version_word = l.t("version", "wersja");
        (alias == claim.alias).then(|| {
            (
                relation,
                format!("{words} {alias}, {version_word} {version}"),
            )
        })
    })
}

/// A result's name and summary where the lab file gives them; the history gives no version.
fn about_finding(
    b: &mut Board<'_>,
    ui: &mut Ui,
    target: &TreeTarget,
    data: &Details,
    key: &ClaimKey,
    finding: &str,
) {
    let (l, w) = (b.l, b.w);
    let naming = names::naming(w, target);
    let title = l.t("About this item", "O tym elemencie");
    view_pane::show_words(ui, "details-about", title, None, true, |ui| {
        // Without a written name the result is told as its page tells it.
        let run = key.resolve(w).and_then(|exp| {
            lineage::experiment_runs(exp)
                .find(|(run, _)| run.finding == finding)
                .map(|(run, _)| (exp, run))
        });
        match (naming.name, run) {
            (None, Some((exp, run))) => lineage::finding_words(ui, l, exp, run),
            (name, _) => title_line(ui, w, target, name.unwrap_or(&data.title)),
        }
        if let Some(words) = naming.summary {
            ui.label(words);
        }
        if let Some(status) = &data.status {
            ui.label(status);
        }
        let none = l.t("no version", "brak wersji");
        look::key_value(ui, l.t("Version", "Wersja"), none, |_| {});
        let Some(exp) = key.resolve(w) else {
            return;
        };
        if let Some((run, _)) =
            lineage::experiment_runs(exp).find(|(run, _)| run.finding == finding)
        {
            let words = if l.0 {
                format!(
                    "wynik przebiegu {} ({}), który jest tylko opisany",
                    run.id, run.view
                )
            } else {
                format!(
                    "a result of the run {} ({}), which is only described",
                    run.id, run.view
                )
            };
            weak(ui, words);
        }
        // The pill says the role and version of one relation; any other is said in full.
        let said = said_relation(l, exp, finding).map(|(relation, _)| relation);
        for relation in relations(exp, finding) {
            if said.is_some_and(|said| std::ptr::eq(said, relation)) {
                // A qualification that is only the name of a point says that it is one.
                let words = &relation.qualification;
                if exp.evaluation.samples.contains_key(words) {
                    weak(ui, format!("{} {words}", l.t("point", "punkt")));
                } else {
                    weak(ui, words.clone());
                }
            } else {
                let (role, target) = (&relation.role, &relation.target);
                weak(
                    ui,
                    format!("{role} · {target} · {}", relation.qualification),
                );
            }
        }
    });
}

/// An experiment as rows: what it checks, by which rule and how often it was run.
fn about_experiment(b: &mut Board<'_>, ui: &mut Ui, target: &TreeTarget, data: &Details, id: &str) {
    let (l, w) = (b.l, b.w);
    let naming = names::naming(w, target);
    let title = l.t("About this item", "O tym elemencie");
    view_pane::show_words(ui, "details-about", title, None, true, |ui| {
        title_line(ui, w, target, naming.name.unwrap_or(&data.title));
        if let Some(words) = naming.summary {
            ui.label(words);
        }
        if let Some(status) = &data.status {
            ui.label(status);
        }
        if let Some((_, question)) = question(w, id) {
            ui.label(&question.text);
        }
        let protocol = experiment_ref(w, id)
            .and_then(|reference| reference.lineage.as_ref())
            .and_then(|note| note.protocol.as_ref());
        if let Some(protocol) = protocol {
            weak(ui, protocol.description.clone());
        }
        let Some(exp) = w.view.experiments.get(id) else {
            return;
        };
        let evaluation = &exp.evaluation;
        let rule = versions::criterion(l, evaluation.method, evaluation.threshold);
        look::key_value(ui, l.t("Rule", "Reguła"), &rule, |_| {});
        let runs = lineage::experiment_runs(exp).count();
        if runs > 0 {
            let value = format!("{runs}, {}", l.t("only described", "tylko opisane"));
            look::key_value(ui, l.t("Runs", "Przebiegi"), &value, |_| {});
        }
        if naming.name.is_some() {
            let key = l.t("Name in the lab file", "Nazwa w pliku laboratorium");
            look::key_value(ui, key, id, |_| {});
        }
    });
}

fn weak(ui: &mut Ui, words: impl Into<String>) {
    ui.add(egui::Label::new(egui::RichText::new(words).color(theme::TEXT_2())).wrap());
}

/// The first line of "About", left out where the code above already says it.
fn title_line(ui: &mut Ui, w: &SolutionView, target: &TreeTarget, words: &str) {
    if code(w, target) != Some(words) {
        strong(ui, words);
    }
}

fn strong(ui: &mut Ui, words: &str) {
    ui.add(egui::Label::new(egui::RichText::new(words).strong()).wrap());
}

/// The words the lab file gives first, then the exact text and the version facts.
fn about(b: &mut Board<'_>, ui: &mut Ui, target: &TreeTarget, data: &Details, follows: bool) {
    let (l, w) = (b.l, b.w);
    let naming = names::naming(w, target);
    let named = [naming.name, naming.summary]
        .iter()
        .filter(|words| words.is_some())
        .count();
    let title = l.t("About this item", "O tym elemencie");
    view_pane::show_words(ui, "details-about", title, None, true, |ui| {
        // A page about a record shows its words itself; they are not repeated beside it.
        let shown = follows && matches!(target, TreeTarget::Document(_));
        let id = match target {
            TreeTarget::Document(key) if shown => w.view.documents.get(key).map(|doc| &doc.id),
            _ => None,
        };
        // A claim without a name is called by its text; its code already stands in the head.
        let text = data
            .summary
            .get(named)
            .filter(|_| naming.name.is_none() && matches!(target, TreeTarget::Claim(_)));
        let first = text.map(String::as_str).or(id.map(String::as_str));
        title_line(
            ui,
            w,
            target,
            naming.name.unwrap_or(first.unwrap_or(&data.title)),
        );
        if let Some(words) = naming.summary {
            ui.label(words);
        }
        if let Some(status) = &data.status {
            ui.label(status);
        }
        if let TreeTarget::Dataset(id) = target {
            if let Some(exp) = w.view.experiments.get(id) {
                let path = &exp.dataset.path;
                weak(ui, path.rsplit('/').next().unwrap_or(path));
            }
        }
        let lines = if shown { 0 } else { 4 };
        let said = named + usize::from(text.is_some());
        for line in data.summary.iter().skip(said).take(lines) {
            ui.label(line);
        }
        if let TreeTarget::Claim(key) = target {
            claim_version(b, ui, key);
        }
        if shows_source(target) {
            for line in &data.source {
                weak(ui, line);
            }
        }
    });
}

fn claim_version(b: &mut Board<'_>, ui: &mut Ui, key: &ClaimKey) {
    let (l, w) = (b.l, b.w);
    let tasks = b.tasks.map(|tasks| tasks.all());
    let Some(summary) = claim_page::summary(w, tasks, key) else {
        return;
    };
    let value = format!("{} {}", l.t("version", "wersja"), summary.revision);
    look::key_value(ui, l.t("Version", "Wersja"), &value, |_| {});
    if let Some(since) = &summary.since {
        weak(
            ui,
            format!(
                "{} {since}",
                l.t("current since step", "obowiązuje od etapu")
            ),
        );
    }
    if let Some(previous) = summary.previous {
        let from = key
            .resolve(w)
            .and_then(versions::declared)
            .and_then(|record| versions::since(record, previous));
        let mut words = format!("{} {previous}", l.t("version", "wersja"));
        if let Some(step) = from {
            words = format!("{words} {} {}", l.t("from step", "od etapu"), step.id);
        }
        weak(ui, words);
    }
}

/// For the lab and a project: a few rows of counts read from the files.
fn glance(b: &mut Board<'_>, ui: &mut Ui, target: &TreeTarget, data: &Details, follows: bool) {
    let (l, w) = (b.l, b.w);
    strong(ui, &data.title);
    match target {
        TreeTarget::Lab => weak(
            ui,
            l.t(
                "A lab is a set of projects that you open together.",
                "Laboratorium to zestaw projektów otwieranych razem.",
            ),
        ),
        TreeTarget::Study(node) => {
            if !follows {
                project_status::show(ui, l, w, b.start_changes, node);
            }
            if let Some(status) = &data.status {
                ui.label(status);
            }
            for line in data.summary.iter().skip(1).take(3) {
                weak(ui, line);
            }
            let pills = pills(b, target);
            if !pills.is_empty() {
                look::row::strip(ui, |ui| {
                    for (words, ink) in &pills {
                        look::pill(ui, words, *ink);
                    }
                });
            }
        }
        _ => {}
    }
    look::label(ui, l.t("At a glance", "W skrócie"));
    let row = |ui: &mut Ui, key: &str, value: String| {
        look::key_value(ui, key, &value, |_| {});
    };
    match target {
        TreeTarget::Lab => {
            let projects = w
                .manifest
                .nodes
                .iter()
                .filter(|node| node.kind == Kind::Research)
                .count();
            let total = w.manifest.repositories.len();
            row(ui, l.t("Projects", "Projekty"), projects.to_string());
            row(
                ui,
                l.t("Folders found", "Znalezione foldery"),
                format!(
                    "{} {} {total}",
                    total.saturating_sub(w.view.unavailable.len()),
                    l.t("of", "z")
                ),
            );
            if let Some(file) = b.lab_file.as_deref() {
                row(ui, l.t("Lab file", "Plik laboratorium"), file.to_owned());
            }
        }
        TreeTarget::Study(node) => {
            let tasks = b.tasks.map(|tasks| tasks.all());
            let rows = problems::cached(ui, w, tasks, b.staleness, l);
            let of = |family| {
                rows.iter()
                    .filter(|row| row.family == family && row.projects.contains(node))
                    .count()
                    .to_string()
            };
            row(
                ui,
                l.t("Needs your decision", "Wymaga Twojej decyzji"),
                of(problems::Family::Decision),
            );
            row(
                ui,
                l.t("Missing information", "Brakujące informacje"),
                of(problems::Family::Record),
            );
            let scope = w.manifest.scope(node);
            let checks = checks_overview::collect(w, tasks, &scope, b.staleness);
            if !checks.is_empty() {
                let words = checks_overview::counted_words(l, &checks);
                let name = l.t("Checks of this project", "Sprawdzenia tego projektu");
                row(ui, name, words);
            }
            let data: Vec<_> = w
                .view
                .experiments
                .values()
                .filter(|exp| exp.node == *node)
                .collect();
            if !data.is_empty() {
                let points: usize = data.iter().map(|exp| exp.evaluation.samples.len()).sum();
                let mut words = if l.0 {
                    format!("punkty: {points}")
                } else {
                    format!("{points} points")
                };
                if made_up(w, Some(node)) {
                    words = format!("{words}, {}", l.t("made-up test data", "zmyślone dane"));
                }
                row(ui, l.t("Data", "Dane"), words);
            }
        }
        _ => {}
    }
}

fn sentence(l: Lang, w: &SolutionView, target: &TreeTarget) -> String {
    let file = |repo: &str, path: &str| format!("{repo}/{path}");
    let history = l.t(
        "Written in the history file of the experiment. PULSE did not run it.",
        "Zapisane w pliku historii eksperymentu. PULSE tego nie uruchamiał.",
    );
    match target {
        TreeTarget::Lab => l.t(
            "The lab file. It lists the projects and their folders.",
            "Plik laboratorium. Wymienia projekty i ich foldery.",
        ),
        TreeTarget::Study(_) | TreeTarget::Group(..) | TreeTarget::Question(_) => {
            l.t("The lab file.", "Plik laboratorium.")
        }
        TreeTarget::Claim(key) => {
            let Some(exp) = key.resolve(w) else {
                return String::new();
            };
            let unit = match exp.evaluation.method.unit() {
                "percent" => "%",
                unit => unit,
            };
            return format!(
                "{} {}. {} {}, {} {} {unit}.",
                l.t("Written in", "Zapisane w"),
                file(&exp.repo, &exp.manifest.path),
                l.t("PULSE checks it with the rule", "PULSE sprawdza to regułą"),
                exp.evaluation.method.id(),
                l.t("limit", "limit"),
                exp.evaluation.threshold,
            );
        }
        TreeTarget::Experiment(id) | TreeTarget::Dataset(id) | TreeTarget::View(id, _) => {
            let Some(exp) = w.view.experiments.get(id) else {
                return l.t("The files of the project.", "Pliki projektu.").into();
            };
            return format!(
                "{} {}; {} {}.",
                l.t("Data read from", "Dane odczytane z"),
                file(&exp.repo, &exp.dataset.path),
                l.t("described in", "opisane w"),
                file(&exp.repo, &exp.manifest.path),
            );
        }
        TreeTarget::Run(..) | TreeTarget::Finding(..) => history,
        TreeTarget::File(_, repo, _) => {
            let name = files::folder_name(w, repo);
            return format!("{} {name}.", l.t("Folder", "Folder"));
        }
        TreeTarget::Binding(..) => l.t(
            "The lab file and your list of folders on this computer.",
            "Plik laboratorium i Twoja lista folderów na tym komputerze.",
        ),
        TreeTarget::Document(_) | TreeTarget::DeclaredData(..) | TreeTarget::Directory(..) => l.t(
            "Read from the files of the project's folder.",
            "Odczytane z plików folderu projektu.",
        ),
    }
    .into()
}

/// One sentence, then what identifies this read, closed until asked for.
fn origin_of(b: &mut Board<'_>, ui: &mut Ui, sentence: &str, source: &[String]) {
    let l = b.l;
    look::hairline(ui);
    look::label(ui, l.t("Where this comes from", "Skąd to pochodzi"));
    ui.add(egui::Label::new(sentence).wrap());
    let title = l.t(
        "Session, checksums and files",
        "Sesja, sumy kontrolne i pliki",
    );
    let fold = egui::CollapsingHeader::new(title)
        .id_salt("details-provenance")
        .show(ui, |ui| {
            for line in source {
                weak(ui, line);
            }
            b.provenance(ui);
        });
    widgets::reveal_focus(fold.header_response);
}
