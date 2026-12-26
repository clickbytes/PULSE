//! Research subjects projected from one pinned workspace.
use super::*;
use pulse::solution::{
    experiment::{history::HistoryProjection, ExperimentRef},
    Node as ManifestNode,
};
use std::collections::{BTreeMap, BTreeSet};

#[cfg(test)]
mod tests;

const GROUPS: [&str; 8] = [
    "questions",
    "claims",
    "experiments",
    "data",
    "findings",
    "decisions",
    "documents",
    "sources",
];

/// Whether the group is one of the kinds, not a stand-in for a missing record.
pub(super) fn known(group: &str) -> bool {
    group == "runs" || GROUPS.contains(&group)
}

pub(super) fn group_title(l: Lang, group: &str) -> &str {
    match group {
        "questions" => l.t("Questions", "Pytania"),
        "claims" => l.t("Claims", "Tezy"),
        "experiments" => l.t("Experiments", "Eksperymenty"),
        "runs" => l.t("Runs", "Przebiegi"),
        "data" => l.t("Data", "Dane"),
        "findings" => l.t("Findings", "Wyniki"),
        "decisions" => l.t("Decisions", "Decyzje"),
        "documents" => l.t("Documents", "Dokumenty"),
        "sources" => l.t("Folders and references", "Foldery i referencje"),
        _ => group,
    }
}

pub(super) fn build(w: &SolutionView) -> Vec<Node> {
    let nodes: BTreeMap<_, _> = w
        .manifest
        .nodes
        .iter()
        .map(|n| (n.id.as_str(), n))
        .collect();
    let Some(entry) = nodes.get(w.manifest.entry.as_str()) else {
        return Vec::new();
    };
    let mut documents: BTreeMap<&str, Vec<_>> = BTreeMap::new();
    for (key, document) in &w.view.documents {
        documents
            .entry(&document.node)
            .or_default()
            .push((key.as_str(), document));
    }
    let mut experiments: BTreeMap<&str, Vec<_>> = BTreeMap::new();
    for reference in &w.manifest.experiments {
        experiments
            .entry(&reference.node)
            .or_default()
            .push(reference);
    }
    let mut series: BTreeMap<&str, Vec<_>> = BTreeMap::new();
    for key in w.view.series.keys().chain(w.view.declared_data.keys()) {
        if let Some((repo, path)) = key.split_once('/') {
            series.entry(repo).or_default().push((path, key.as_str()));
        }
    }

    // The validated manifest is a DAG. Build each vertex once, keeping a shared child
    // for every edge so nested joins do not eagerly enumerate all occurrence paths.
    // The renderer gives each occurrence its own path through these shared children.
    let mut built: BTreeMap<&str, Arc<Node>> = BTreeMap::new();
    let mut stack = vec![(*entry, false)];
    while let Some((node, children_ready)) = stack.pop() {
        if built.contains_key(node.id.as_str()) {
            continue;
        }
        if !children_ready {
            stack.push((node, true));
            stack.extend(
                node.children
                    .iter()
                    .rev()
                    .map(|id| (nodes[id.as_str()], false)),
            );
            continue;
        }
        let mut row = Node::new(TreeTarget::Study(node.id.clone()), &node.name);
        if node.kind == Kind::Research {
            row.children = project_rows(
                w,
                node,
                documents.get(node.id.as_str()).map_or(&[], Vec::as_slice),
                experiments.get(node.id.as_str()).map_or(&[], Vec::as_slice),
                &series,
            );
        }
        row.children.extend(
            node.children
                .iter()
                .map(|id| Arc::clone(&built[id.as_str()])),
        );
        built.insert(node.id.as_str(), Arc::new(row));
    }

    let row = &built[entry.id.as_str()];
    if entry.kind == Kind::Research {
        vec![row.as_ref().clone()]
    } else {
        row.children
            .iter()
            .map(|child| child.as_ref().clone())
            .collect()
    }
}

fn project_rows(
    w: &SolutionView,
    project: &ManifestNode,
    documents: &[(&str, &Document)],
    experiments: &[&ExperimentRef],
    series: &BTreeMap<&str, Vec<(&str, &str)>>,
) -> Vec<Arc<Node>> {
    let mut rows: BTreeMap<&'static str, Vec<Node>> = BTreeMap::new();
    for (key, document) in documents {
        let group = match document.kind.as_str() {
            "questions" => "questions",
            "claims" => "claims",
            "decisions" => "decisions",
            _ => "documents",
        };
        let (title, summary) = document_text(document);
        let mut row = Node::new(TreeTarget::Document((*key).to_owned()), title);
        row.summary = summary;
        rows.entry(group).or_default().push(row);
    }
    for reference in experiments {
        experiment_rows(w, reference, &mut rows);
    }
    unwritten(w, project, experiments, &mut rows);
    // The CSV of an experiment has its data set row; its description gets no second one.
    let measured: BTreeSet<String> = experiments
        .iter()
        .map(|reference| format!("{}/{}", reference.repo, reference.dataset))
        .collect();
    let mut bound_series = BTreeSet::new();
    for binding in project
        .bindings
        .iter()
        .filter(|binding| binding.role == Role::Data)
    {
        if let Some(series) = series.get(binding.repo.as_str()) {
            bound_series.extend(
                series
                    .iter()
                    .filter_map(|(path, key)| binding.relative(path).map(|_| *key)),
            );
        }
    }
    for key in bound_series {
        let described = w.view.declared_data.get(key);
        if let Some(schema) = described.filter(|_| !measured.contains(key)) {
            let mut row = Node::new(
                TreeTarget::DeclaredData(project.id.clone(), key.to_owned()),
                &schema.title,
            );
            row.summary = Some(key.into());
            rows.entry("data").or_default().push(row);
        }
        if let Some((series, _)) = w.view.series_with_stats(key) {
            let mut row = Node::new(TreeTarget::Dataset(key.to_owned()), key);
            row.summary = Some(series.unit.clone());
            rows.entry("data").or_default().push(row);
        }
    }
    let mut bindings = super::files::bindings(w, &project.id);
    for row in &mut bindings {
        if let TreeTarget::Binding(_, repo, root) = &row.target {
            row.title = if root == "." {
                repo.clone()
            } else {
                format!("{repo}/{root}")
            };
        }
    }
    rows.insert("sources", bindings);
    let mut runs = rows
        .remove("runs")
        .map(|nodes| group_row(&project.id, "runs", nodes));
    GROUPS
        .into_iter()
        .filter_map(|group| {
            let nodes = rows.remove(group)?;
            if nodes.is_empty() {
                return None;
            }
            let mut row = group_row(&project.id, group, nodes);
            if group == "experiments" {
                row.children.extend(runs.take().map(Arc::new));
            }
            Some(Arc::new(row))
        })
        .collect()
}

/// A hypothesis the history names and no record holds gets a row that says so.
fn unwritten(
    w: &SolutionView,
    project: &ManifestNode,
    experiments: &[&ExperimentRef],
    rows: &mut BTreeMap<&'static str, Vec<Node>>,
) {
    let named: BTreeSet<&str> = experiments
        .iter()
        .filter_map(|reference| w.view.experiments.get(&reference.id))
        .filter_map(|experiment| match &experiment.history {
            Some(HistoryProjection::Available(record)) => Some(record),
            _ => None,
        })
        .flat_map(|record| &record.relations)
        .filter(|relation| relation.role == "tests")
        .map(|relation| relation.target.as_str())
        .filter(|id| !w.view.documents.values().any(|doc| doc.id == *id))
        .collect();
    for id in named {
        let target = TreeTarget::Group(project.id.clone(), format!("missing:{id}"));
        rows.entry("questions")
            .or_default()
            .push(Node::new(target, id));
    }
}

fn group_row(project: &str, group: &'static str, mut children: Vec<Node>) -> Node {
    // A stand-in for a missing record goes after the records.
    let missing = |row: &Node| matches!(&row.target, TreeTarget::Group(..));
    children.sort_by(|a, b| (missing(a), &a.title).cmp(&(missing(b), &b.title)));
    let mut row = Node::new(
        TreeTarget::Group(project.into(), group.into()),
        group_title(Lang(false), group),
    );
    row.children = children.into_iter().map(Arc::new).collect();
    row
}

/// A written short name replaces the id as the title; the id stays beside it and searchable.
fn titled(w: &SolutionView, mut row: Node) -> Node {
    let naming = names::naming(w, &row.target);
    if let Some(name) = naming.name {
        row.code = Some(std::mem::replace(&mut row.title, name.to_owned()));
    }
    if let Some(summary) = naming.summary {
        // The record's own words stay in the summary so that the filter still finds them.
        row.summary = Some(match row.summary.take() {
            Some(words) => format!("{summary}\n{words}"),
            None => summary.to_owned(),
        });
    }
    row
}

fn experiment_rows(
    w: &SolutionView,
    reference: &ExperimentRef,
    rows: &mut BTreeMap<&'static str, Vec<Node>>,
) {
    let id = &reference.id;
    let lineage = reference.lineage.as_ref();
    if let Some(question) = lineage.and_then(|note| note.question.as_ref()) {
        let mut row = Node::new(TreeTarget::Question(id.clone()), &question.id);
        row.summary = snippet(&question.text);
        rows.entry("questions").or_default().push(titled(w, row));
    }

    let mut row = Node::new(TreeTarget::Experiment(id.clone()), id);
    row.summary = w
        .view
        .experiment_problems
        .get(id)
        .cloned()
        .or_else(|| lineage.and_then(|note| snippet(&note.protocol.as_ref()?.description)));
    rows.entry("experiments").or_default().push(titled(w, row));

    let Some(experiment) = w.view.experiments.get(id) else {
        // The data the lab file lists stay in the tree while they cannot be read.
        let target = TreeTarget::Dataset(id.clone());
        let mut row = Node::new(target, &reference.dataset);
        row.summary = Some(format!("{} / {}", reference.repo, reference.dataset));
        rows.entry("data").or_default().push(titled(w, row));
        return;
    };
    let evaluation = &experiment.evaluation;
    let claim = ClaimKey::new(experiment);
    let mut row = Node::new(TreeTarget::Claim(claim.clone()), claim.label());
    let history = match &experiment.history {
        Some(HistoryProjection::Available(record)) => Some(record.as_ref()),
        _ => None,
    };
    let authored_scope = history.and_then(|record| {
        record
            .revision_history
            .iter()
            .find(|entry| entry.revision == evaluation.claim.revision)
            .map(|entry| entry.scope.as_str())
    });
    row.summary = snippet(authored_scope.unwrap_or(&evaluation.claim.text));
    rows.entry("claims").or_default().push(titled(w, row));

    let dataset = &evaluation.dataset;
    let mut row = Node::new(
        TreeTarget::Dataset(id.clone()),
        format!("{}@{}", dataset.alias, dataset.revision),
    );
    row.summary = Some(format!("{} / {}", experiment.repo, experiment.dataset.path));
    row.children = evaluation
        .views
        .keys()
        .map(|name| Arc::new(Node::new(TreeTarget::View(id.clone(), name.clone()), name)))
        .collect();
    rows.entry("data").or_default().push(titled(w, row));

    for (run, target) in lineage::experiment_runs(experiment) {
        let mut row = Node::new(TreeTarget::Run(claim.clone(), target), &run.id);
        row.summary = Some(run.sample.as_ref().map_or_else(
            || run.view.clone(),
            |sample| format!("{} · {sample}", run.view),
        ));
        rows.entry("runs").or_default().push(titled(w, row));

        let mut row = Node::new(
            TreeTarget::Finding(claim.clone(), run.finding.clone()),
            &run.finding,
        );
        row.summary = history.and_then(|record| {
            let mut relations = record
                .relations
                .iter()
                .filter(|rel| rel.source == run.finding);
            let first = relations.next()?;
            relations
                .next()
                .is_none()
                .then(|| snippet(&first.qualification))
                .flatten()
        });
        rows.entry("findings").or_default().push(titled(w, row));
    }
}

pub(super) fn document_text(document: &Document) -> (String, Option<String>) {
    let raw = document.raw.trim_start_matches('\u{feff}');
    let front_matter_end = if raw.lines().next() == Some("---") {
        raw.lines()
            .skip(1)
            .position(|line| line == "---")
            .map_or(0, |index| index + 2)
    } else {
        0
    };
    let body = || raw.lines().skip(front_matter_end).map(str::trim);
    let prose = body().find(|line| !line.is_empty() && !line.starts_with(['#', '`', '~']));
    let title = document
        .fields
        .get("title")
        .map(String::as_str)
        .filter(|title| !title.trim().is_empty())
        .or_else(|| {
            body().find_map(|line| {
                line.strip_prefix("# ")
                    .filter(|title| !title.trim().is_empty())
            })
        })
        .or(prose);
    let summary = prose.filter(|line| Some(*line) != title).and_then(snippet);
    (
        title
            .and_then(snippet)
            .unwrap_or_else(|| document.id.clone()),
        summary,
    )
}

fn snippet(text: &str) -> Option<String> {
    const LIMIT: usize = 160;
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    let line = text.lines().next().unwrap_or(text);
    if let Some((cut, _)) = line.char_indices().nth(LIMIT) {
        return Some(format!("{}…", &line[..cut]));
    }
    Some(line.to_owned())
}
