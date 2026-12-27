use super::{
    actions::*,
    files::{self, FileUse, SourceStatus},
    names, *,
};
use crate::solution::look;
use pulse::solution::Provider;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::solution::board) enum Surface {
    Page,
    Preview,
}

struct Details {
    title: String,
    kind: String,
    status: Option<String>,
    summary: Vec<String>,
    links: Vec<(String, TreeTarget, Action)>,
    source: Vec<String>,
}

pub(in crate::solution::board) fn title(l: Lang, w: &SolutionView, target: &TreeTarget) -> String {
    match target {
        TreeTarget::Lab => study(w, &w.manifest.entry)
            .filter(|node| node.kind == Kind::Group)
            .map_or_else(|| w.manifest.lab_id.clone(), |node| node.name.clone()),
        TreeTarget::Study(node) => {
            study(w, node).map_or_else(|| node.clone(), |node| node.name.clone())
        }
        TreeTarget::Group(_, group) => topic::group_title(l, group).into(),
        TreeTarget::Claim(key) => key.label(),
        TreeTarget::Document(key) => w
            .view
            .documents
            .get(key)
            .map_or_else(|| key.clone(), |doc| topic::document_text(doc).0),
        TreeTarget::Question(id) => {
            question(w, id).map_or_else(|| id.clone(), |(_, q)| q.id.clone())
        }
        TreeTarget::Experiment(id) | TreeTarget::Finding(_, id) | TreeTarget::View(_, id) => {
            id.clone()
        }
        TreeTarget::Run(_, run) => run.run.clone(),
        TreeTarget::Dataset(id) => w.view.experiments.get(id).map_or_else(
            || {
                experiment_ref(w, id)
                    .map_or_else(|| id.clone(), |reference| reference.dataset.clone())
            },
            |exp| {
                format!(
                    "{}@{}",
                    exp.evaluation.dataset.alias, exp.evaluation.dataset.revision
                )
            },
        ),
        TreeTarget::DeclaredData(_, key) => w
            .view
            .declared_data
            .get(key)
            .map_or_else(|| key.clone(), |data| data.title.clone()),
        TreeTarget::Binding(_, repo, root) => {
            let name = files::folder_name(w, repo);
            if root == "." || root.is_empty() {
                name.to_owned()
            } else {
                format!("{name}/{root}")
            }
        }
        TreeTarget::Directory(_, _, path) | TreeTarget::File(_, _, path) => {
            path.rsplit('/').next().unwrap_or(path).to_owned()
        }
    }
}

fn kind(l: Lang, w: &SolutionView, target: &TreeTarget) -> &'static str {
    match target {
        TreeTarget::Lab => l.t("Laboratory", "Laboratorium"),
        TreeTarget::Study(node) if study(w, node).is_some_and(|node| node.kind == Kind::Group) => {
            l.t("Research group", "Grupa badawcza")
        }
        TreeTarget::Study(_) => l.t("Project", "Projekt"),
        TreeTarget::Group(..) => l.t("Topic group", "Grupa tematyczna"),
        TreeTarget::Claim(_) => l.t("Claim", "Teza"),
        TreeTarget::Document(_) => l.t("Research document", "Dokument badawczy"),
        TreeTarget::Question(_) => l.t("Research question", "Pytanie badawcze"),
        TreeTarget::Experiment(_) => l.t("Experiment", "Eksperyment"),
        TreeTarget::Run(..) => l.t("Run from history", "Przebieg z historii"),
        TreeTarget::Finding(..) => l.t("Finding from history", "Wynik z historii"),
        TreeTarget::Dataset(_) | TreeTarget::DeclaredData(..) => l.t("Dataset", "Zbiór danych"),
        TreeTarget::View(..) => l.t("Data view", "Widok danych"),
        TreeTarget::Binding(..) => l.t("Folder binding", "Powiązanie katalogu"),
        TreeTarget::Directory(..) => l.t("Directory", "Katalog"),
        TreeTarget::File(..) => l.t("File", "Plik"),
    }
}

impl Details {
    fn new(l: Lang, w: &SolutionView, target: &TreeTarget) -> Self {
        Self {
            title: title(l, w, target),
            kind: if let TreeTarget::Claim(key) = target {
                let project = study(w, &key.node).map_or(key.node.as_str(), |node| &node.name);
                format!("{} · {project}", kind(l, w, target))
            } else {
                kind(l, w, target).into()
            },
            status: None,
            summary: Vec::new(),
            links: Vec::new(),
            source: Vec::new(),
        }
    }

    fn link(&mut self, l: Lang, w: &SolutionView, target: TreeTarget) {
        self.links
            .push((title(l, w, &target), target, Action::Open));
    }

    fn pin(&mut self, l: Lang, revision: &str, hash: &str) {
        self.source.push(format!(
            "{} · {revision}",
            l.t("Source revision", "Wersja źródła")
        ));
        self.source
            .push(format!("{} · {hash}", l.t("File stamp", "Skrót pliku")));
    }
}

/// Says in the window's words that something was not read; what the system or the check said
/// goes with the technical lines.
fn not_read(model: &mut Details, l: Lang, reason: Option<&str>, words: (&str, &str)) {
    let Some(reason) = reason else {
        return;
    };
    if reason == "unmapped" {
        model.status = Some(l.t("Source is not mapped", "Źródło bez mapowania").into());
    } else {
        model.status = Some(l.t(words.0, words.1).into());
        model.source.push(reason.to_owned());
    }
}

const EXPERIMENT_UNREAD: (&str, &str) = (
    "This experiment cannot be read.",
    "Nie da się odczytać tego eksperymentu.",
);

/// The system's own words about a folder that could not be read.
fn keep_reason(model: &mut Details, availability: SourceStatus<'_>) {
    if let SourceStatus::Unavailable(Some(reason)) = availability {
        model.source.push(reason.to_owned());
    }
}

fn status(l: Lang, availability: SourceStatus<'_>) -> String {
    match availability {
        SourceStatus::Available => l
            .t(
                "Source available in this read",
                "Źródło dostępne w tym odczycie",
            )
            .into(),
        SourceStatus::Unmapped => l.t("Source is not mapped", "Źródło bez mapowania").into(),
        SourceStatus::Unavailable(_) => l.t("Source unavailable", "Źródło niedostępne").into(),
        SourceStatus::UnknownSubroot => l
            .t(
                "Subfolder availability is unknown",
                "Dostępność podkatalogu nieustalona",
            )
            .into(),
    }
}

pub(in crate::solution::board) fn connections(
    w: &SolutionView,
    l: Lang,
    target: &TreeTarget,
) -> Vec<(String, TreeTarget, Action)> {
    resolve(l, w, target).links
}

fn resolve(l: Lang, w: &SolutionView, target: &TreeTarget) -> Details {
    let mut model = Details::new(l, w, target);
    match target {
        TreeTarget::Lab => {
            model.summary.push(format!(
                "{} / {}",
                w.manifest.lab_id, w.manifest.solution_id
            ));
            model.summary.push(format!(
                "{} / {} {}",
                w.manifest
                    .repositories
                    .len()
                    .saturating_sub(w.view.unavailable.len()),
                w.manifest.repositories.len(),
                l.t("sources available", "dostępnych źródeł"),
            ));
        }
        TreeTarget::Study(id) => {
            if let Some(node) = study(w, id) {
                model.summary.push(node.id.clone());
                for exp in w.manifest.experiments.iter().filter(|exp| exp.node == *id) {
                    if let Some((_, question)) = question(w, &exp.id) {
                        model.summary.push(question.text.clone());
                    }
                    if model.status.is_none() {
                        let reason = w.view.experiment_problems.get(&exp.id);
                        not_read(&mut model, l, reason.map(String::as_str), EXPERIMENT_UNREAD);
                    }
                }
                for binding in files::bindings(w, id) {
                    model.link(l, w, binding.target);
                }
            }
        }
        TreeTarget::Group(node, _) => {
            model.link(l, w, TreeTarget::Study(node.clone()));
        }
        TreeTarget::Document(key) => {
            if let Some(doc) = w.view.documents.get(key) {
                model
                    .summary
                    .push(format!("{} · {}", doc.id, l.kind(&doc.kind)));
                model.source.push(key.clone());
                if let Some(description) = doc
                    .fields
                    .get("description")
                    .or_else(|| doc.fields.get("summary"))
                {
                    model.summary.push(description.clone());
                } else if let Some(excerpt) = topic::document_text(doc).1 {
                    model.summary.push(excerpt);
                }
                if let Some(id) = &doc.measurement {
                    if w.view.series.contains_key(id) {
                        model.link(l, w, TreeTarget::Dataset(id.clone()));
                    }
                }
                for mention in doc.links.values() {
                    if let pulse::solution::Mention::Resolved { key } = mention {
                        model.link(l, w, TreeTarget::Document(key.clone()));
                    }
                }
            }
        }
        TreeTarget::Claim(key) => {
            if let Some(exp) = key.resolve(w) {
                model.summary.push(exp.evaluation.claim.text.clone());
                if let Some(scope) = workbench::authored_scope(exp) {
                    model.summary.push(scope.into());
                }
                for relation in lineage::claim_findings(exp) {
                    model.links.push((
                        format!("{} · {}", relation.source, relation.role),
                        TreeTarget::Finding(key.clone(), relation.source.clone()),
                        Action::Open,
                    ));
                }
                if let Some(experiment::history::HistoryProjection::Unavailable {
                    reason, ..
                }) = &exp.history
                {
                    let words = (
                        "The history file could not be read.",
                        "Nie udało się odczytać pliku historii.",
                    );
                    not_read(&mut model, l, Some(reason), words);
                }
            }
        }
        TreeTarget::Question(id) | TreeTarget::Experiment(id) => {
            if let Some(exp) = experiment_ref(w, id) {
                if let Some((_, question)) = question(w, id) {
                    model.summary.push(question.text.clone());
                    if matches!(target, TreeTarget::Experiment(_)) {
                        model.link(l, w, TreeTarget::Question(id.clone()));
                    }
                }
                if let Some(protocol) = exp.lineage.as_ref().and_then(|note| note.protocol.as_ref())
                {
                    model.summary.push(format!(
                        "{}@{} · {}",
                        protocol.id, protocol.revision, protocol.description
                    ));
                }
                let reason = w.view.experiment_problems.get(id).map(String::as_str);
                not_read(&mut model, l, reason, EXPERIMENT_UNREAD);
                if let Some(projected) = w.view.experiments.get(id) {
                    let evaluation = &projected.evaluation;
                    let unit = match evaluation.method.unit() {
                        "percent" => "%",
                        unit => unit,
                    };
                    model.summary.push(format!(
                        "{} · {} {} {unit}",
                        evaluation.method.id(),
                        l.t("Read threshold", "Odczytany próg"),
                        evaluation.threshold,
                    ));
                    model.link(l, w, TreeTarget::Claim(ClaimKey::new(projected)));
                    model.link(l, w, TreeTarget::Dataset(id.clone()));
                }
            }
        }
        TreeTarget::Run(..)
        | TreeTarget::Finding(..)
        | TreeTarget::Dataset(_)
        | TreeTarget::DeclaredData(..)
        | TreeTarget::View(..) => {
            research_details(&mut model, l, w, target);
        }
        TreeTarget::Binding(..) | TreeTarget::Directory(..) | TreeTarget::File(..) => {
            file_details(&mut model, l, w, target);
        }
    }
    if let Some((project, repo, path)) = source(w, target) {
        if !matches!(target, TreeTarget::File(..)) {
            model.source.push(format!("{project} · {repo} / {path}"));
            if let Some(version) = w.receipt.versions.get(repo) {
                if let Some(stamp) = version.files.get(path) {
                    model.pin(l, &version.revision, &stamp.hash);
                }
            }
        }
    }
    let naming = names::naming(w, target);
    let words = [naming.name, naming.summary];
    model
        .summary
        .splice(0..0, words.into_iter().flatten().map(str::to_owned));
    model
}

fn research_details(model: &mut Details, l: Lang, w: &SolutionView, target: &TreeTarget) {
    match target {
        TreeTarget::Run(key, run) => {
            if let Some((_, entry)) = key.resolve(w).and_then(|exp| run.declared_run(exp)) {
                model.summary.push(entry.at.clone());
                if let Some(sample) = &entry.sample {
                    model.summary.push(format!("{} · {sample}", entry.view));
                }
                model.link(
                    l,
                    w,
                    TreeTarget::Finding(key.clone(), entry.finding.clone()),
                );
                model.link(
                    l,
                    w,
                    TreeTarget::View(key.experiment.clone(), entry.view.clone()),
                );
            }
        }
        TreeTarget::Finding(key, id) => {
            if let Some(exp) = key.resolve(w) {
                if let Some((run, pin)) =
                    lineage::experiment_runs(exp).find(|(run, _)| &run.finding == id)
                {
                    model.summary.push(format!("{} · {}", run.id, run.view));
                    if let Some((record, _)) = pin.declared_run(exp) {
                        for relation in record
                            .relations
                            .iter()
                            .filter(|relation| relation.source == *id)
                        {
                            model.summary.push(format!(
                                "{} · {} · {}",
                                relation.role, relation.target, relation.qualification
                            ));
                        }
                    }
                    model.link(l, w, TreeTarget::Run(key.clone(), pin));
                }
            }
        }
        TreeTarget::Dataset(id) => {
            if let Some(exp) = w.view.experiments.get(id) {
                model.summary.push(format!(
                    "{} {}",
                    exp.evaluation.samples.len(),
                    l.t("samples", "próbek")
                ));
                for view in exp.evaluation.views.keys() {
                    model.link(l, w, TreeTarget::View(id.clone(), view.clone()));
                }
            } else if let Some((series, stats)) = w.view.series_with_stats(id) {
                model.summary.push(format!(
                    "{} {}",
                    series.samples.len(),
                    l.t("samples", "próbek")
                ));
                if let Some(median) = stats.median {
                    model.summary.push(format!(
                        "{} {median} {}",
                        l.t("Median", "Mediana"),
                        series.unit
                    ));
                }
                model.source.push(id.clone());
                for key in w.view.consumers.get(id).into_iter().flatten() {
                    model.link(l, w, TreeTarget::Document(key.clone()));
                }
            }
        }
        TreeTarget::DeclaredData(_, key) => {
            if let Some(data) = w.view.declared_data.get(key) {
                model
                    .summary
                    .push(crate::solution::board::data_schema::shape_words(
                        l,
                        &data.shape.kind,
                    ));
                if !data.diagnostics.is_empty() {
                    model.status = Some(format!(
                        "{} · {}",
                        l.t("Schema diagnostics", "Diagnostyka schematu"),
                        data.diagnostics.len()
                    ));
                }
                model.source.push(data.descriptor_path.clone());
            }
        }
        TreeTarget::View(exp, view) => {
            if let Some(result) = w
                .view
                .experiments
                .get(exp)
                .and_then(|exp| exp.evaluation.views.get(view))
            {
                model.summary.push(format!(
                    "{} {}",
                    result.ids.len(),
                    l.t("selected samples", "wybranych próbek")
                ));
                if !result.exceedances.is_empty() {
                    model.status = Some(format!(
                        "{} {}",
                        result.exceedances.len(),
                        l.t("recomputed exceedances", "przeliczonych przekroczeń")
                    ));
                }
                model.link(l, w, TreeTarget::Dataset(exp.clone()));
            }
        }
        _ => {}
    }
}

/// A loaded experiment's data passed the fingerprint check of its description file.
fn dataset_file(
    model: &mut Details,
    l: Lang,
    id: &str,
    exp: &pulse::solution::experiment::Experiment,
) {
    model.summary.push(format!(
        "{} {} · {} {} · {}",
        l.t("Data set", "Zbiór danych"),
        exp.evaluation.dataset.alias,
        exp.evaluation.samples.len(),
        l.t("rows", "wierszy"),
        l.t(
            "matches the fingerprint in its description file",
            "zgodny z odciskiem z pliku opisu"
        )
    ));
    model.links.push((
        l.t("Open the chart and table", "Otwórz wykres i tabelę")
            .into(),
        TreeTarget::Experiment(id.into()),
        Action::OpenRelated(PageKind::Data),
    ));
}

fn file_details(model: &mut Details, l: Lang, w: &SolutionView, target: &TreeTarget) {
    match target {
        TreeTarget::Binding(project, repo, root) => {
            model.source.push(format!("{project} · {repo} / {root}"));
            if let Some(info) = files::binding_info(w, project, repo, root) {
                keep_reason(model, info.status);
                model.status = Some(status(l, info.status));
                model.summary.push(
                    info.roles
                        .into_iter()
                        .map(|role| l.role(role))
                        .collect::<Vec<_>>()
                        .join(" · "),
                );
                for (projects, label) in [
                    (
                        info.same_root_projects,
                        l.t("Same folder", "Ten sam katalog"),
                    ),
                    (
                        info.other_root_projects,
                        l.t("Other folder", "Inny katalog"),
                    ),
                ] {
                    for project in projects {
                        let target = TreeTarget::Study(project.into());
                        model.links.push((
                            format!("{label} · {}", title(l, w, &target)),
                            target,
                            Action::Open,
                        ));
                    }
                }
            }
        }
        TreeTarget::Directory(project, repo, path) => {
            model.source.push(format!("{project} · {repo} / {path}"));
            if let Some(availability) = files::directory_status(w, project, repo, path) {
                keep_reason(model, availability);
                model.status = Some(status(l, availability));
            }
        }
        TreeTarget::File(project, repo, path) => {
            if let Some(file) = files::file_info(w, project, repo, path) {
                keep_reason(model, file.status);
                model.status = Some(status(l, file.status));
                let provider = match file.provider {
                    Provider::Git => "Git",
                    Provider::Folder => l.t("Folder", "Katalog"),
                };
                model.summary.push(format!("{provider} · {} B", file.bytes));
                model.source.push(format!("{project} · {repo} / {path}"));
                model.pin(l, file.revision, file.hash);
                let mut document_preview = false;
                for usage in file.uses {
                    document_preview |= matches!(usage, FileUse::Document(_));
                    let (label, target) = match usage {
                        FileUse::Document(key) => (
                            l.t("Document", "Dokument"),
                            TreeTarget::Document(key.into()),
                        ),
                        FileUse::DocumentData(key) => (
                            l.t("Document data", "Dane dokumentu"),
                            TreeTarget::Document(key.into()),
                        ),
                        FileUse::ExperimentManifest(id) => (
                            l.t("Contract", "Kontrakt"),
                            TreeTarget::Experiment(id.into()),
                        ),
                        FileUse::ExperimentDataset(id) if w.view.experiments.contains_key(id) => (
                            l.t("Dataset", "Zbiór danych"),
                            TreeTarget::Dataset(id.into()),
                        ),
                        FileUse::ExperimentDataset(id) => (
                            l.t("Declared input", "Zadeklarowane wejście"),
                            TreeTarget::Experiment(id.into()),
                        ),
                        FileUse::ExperimentHistory(id) => (
                            l.t("Declared history", "Zadeklarowana historia"),
                            TreeTarget::Experiment(id.into()),
                        ),
                    };
                    let action = match usage {
                        FileUse::DocumentData(_) => Action::OpenRelated(PageKind::Data),
                        FileUse::ExperimentHistory(id) if w.view.experiments.contains_key(id) => {
                            Action::OpenRelated(PageKind::History)
                        }
                        _ => Action::Open,
                    };
                    model.links.push((
                        format!("{label} · {}", title(l, w, &target)),
                        target,
                        action,
                    ));
                    if let FileUse::ExperimentDataset(id) = usage {
                        if let Some(exp) = w.view.experiments.get(id) {
                            dataset_file(model, l, id, exp);
                        }
                    }
                }
                let declared = declared_keys(w, project, repo, path);
                for key in &declared {
                    let target = TreeTarget::DeclaredData(project.into(), (*key).into());
                    model.links.push((
                        format!(
                            "{} · {}",
                            l.t("Declared data schema", "Zadeklarowany schemat danych"),
                            title(l, w, &target)
                        ),
                        target,
                        Action::Open,
                    ));
                }
                if model.links.is_empty() {
                    model.summary.push(
                        l.t(
                            "No known use in this project",
                            "Brak znanego użycia w tym projekcie",
                        )
                        .into(),
                    );
                }
                let has_chart = model
                    .links
                    .iter()
                    .any(|(_, _, action)| *action == Action::OpenRelated(PageKind::Data));
                if !document_preview && declared.is_empty() && !has_chart {
                    model.summary.push(
                        l.t(
                            "Content preview unavailable. Showing pinned metadata.",
                            "Podgląd treści niedostępny. Wyświetlono przypięte metadane.",
                        )
                        .into(),
                    );
                }
            }
        }
        _ => {}
    }
}

pub(in crate::solution::board) fn draw(
    ui: &mut Ui,
    l: Lang,
    w: &SolutionView,
    target: &TreeTarget,
    surface: Surface,
) -> Option<(TreeTarget, Action, egui::Id)> {
    let data = resolve(l, w, target);
    let mut invoked = None;
    let interactive = surface != Surface::Preview;
    if interactive {
        look::page_title(ui, &data.kind, &data.title, |_| {});
    } else {
        ui.weak(data.kind);
    }
    if let Some(message) = data.status {
        ui.label(message);
    }
    for line in data.summary.into_iter().take(4) {
        ui.label(line);
    }
    if !data.links.is_empty() {
        look::hairline(ui);
        look::label(ui, l.t("Connections", "Powiązania"));
        let range = if interactive {
            widgets::page_with_labels(
                ui,
                ("explorer-connections", format!("{target:?}")),
                data.links.len(),
                l.t("Previous connections", "Poprzednie powiązania"),
                l.t("Next connections", "Następne powiązania"),
            )
        } else {
            0..data.links.len().min(4)
        };
        for (label, linked, action) in &data.links[range] {
            if interactive {
                let link = widgets::reveal_focus(ui.link(label));
                if link.clicked() {
                    invoked = Some((linked.clone(), *action, link.id));
                }
            } else {
                ui.label(label);
            }
        }
    }
    if !data.source.is_empty() {
        look::hairline(ui);
        look::label(ui, l.t("Provenance", "Pochodzenie"));
        for line in data.source {
            ui.label(line);
        }
    }
    invoked
}

fn draw_actions(
    ui: &mut Ui,
    l: Lang,
    w: &SolutionView,
    target: &TreeTarget,
) -> Option<(TreeTarget, Action, egui::Id)> {
    let mut invoked = None;
    // A folder says what the two actions do to it; their names stay those of every item.
    let folder = matches!(target, TreeTarget::Binding(..));
    let (open, setup) = if folder {
        (
            l.t("Show its files", "Pokaż jego pliki"),
            l.t("Choose another folder", "Wybierz inny folder"),
        )
    } else {
        (l.t("Open", "Otwórz"), l.t("Setup", "Konfiguracja"))
    };
    let head = crate::solution::workbench_layout::details_head_drawn(ui.ctx());
    // A folder that is not there asks to be found; there are no files to show.
    let lost = matches!(target, TreeTarget::Binding(_, repo, root)
        if super::binding_availability(w, repo, root) == Some(false));
    let setup = if lost {
        l.t("Find the folder…", "Wskaż folder…")
    } else {
        setup
    };
    let shown: Vec<_> = [
        (
            Action::Open,
            open,
            l.t("Open selected item", "Otwórz wybraną pozycję"),
        ),
        (
            Action::Peek,
            l.t("Peek", "Podejrzyj"),
            l.t("Peek selected item", "Podejrzyj wybraną pozycję"),
        ),
        (
            Action::Uses,
            l.t("Uses", "Użycia"),
            l.t("Find uses", "Znajdź użycia"),
        ),
        (
            Action::Source,
            l.t("Source", "Źródło"),
            l.t("Show source", "Pokaż źródło"),
        ),
        (
            Action::Setup,
            setup,
            l.t("Open source setup", "Otwórz konfigurację źródła"),
        ),
    ]
    .into_iter()
    .filter_map(|(action, label, name)| {
        // Outside a folder the tools in the head of the panel stand for these three.
        let in_head = head && matches!(action, Action::Open | Action::Peek | Action::Uses);
        // Peek stays in the head alone; so does opening a folder that is not there.
        if in_head && (!folder || action == Action::Peek || (lost && action == Action::Open)) {
            return None;
        }
        // Setup is on the folder and in the window's own menu, not on each file.
        if action == Action::Setup && matches!(target, TreeTarget::File(..)) {
            return None;
        }
        // A folder keeps its buttons; the tool in the head owns the shared name.
        let name = if in_head { label } else { name };
        if action == Action::Source && matches!(target, TreeTarget::File(..)) {
            return None;
        }
        let enabled = dispatch(w, target, action).is_some();
        if !enabled && matches!(action, Action::Uses | Action::Source | Action::Setup) {
            return None;
        }
        Some((action, label, name, enabled))
    })
    .collect();
    if shown.is_empty() {
        return None;
    }
    ui.horizontal_wrapped(|ui| {
        for (action, label, name, enabled) in shown {
            let style = if lost && action == Action::Setup {
                look::ButtonStyle::Primary
            } else {
                look::ButtonStyle::Soft
            };
            let button = ui
                .add_enabled(enabled, |ui: &mut Ui| look::button(ui, label, style))
                .accessible_name(name);
            if button.clicked() {
                invoked = Some((target.clone(), action, button.id));
            }
        }
    });
    invoked
}

mod inspector;
pub(in crate::solution::board) use inspector::pane;

#[cfg(test)]
mod tests;
