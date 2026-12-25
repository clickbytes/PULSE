//! Record issues: what is missing or broken in what was read.
use super::*;

pub(super) fn collect(rows: &mut Vec<Row>, w: &SolutionView, l: Lang) {
    sources(rows, w, l);
    experiment_problems(rows, w, l);
    read_problems(rows, w, l);
    schemas(rows, w, l);
}

fn sources(rows: &mut Vec<Row>, w: &SolutionView, l: Lang) {
    let affected: Vec<_> = w
        .manifest
        .nodes
        .iter()
        .flat_map(|node| node.bindings.iter().map(move |binding| (node, binding)))
        .filter(|(_, binding)| {
            explorer::binding_availability(w, &binding.repo, &binding.root) == Some(false)
        })
        .collect();
    let mut broken: std::collections::BTreeMap<&str, Option<&str>> = w
        .view
        .unavailable
        .iter()
        .map(|(repo, reason)| (repo.as_str(), Some(reason.as_str())))
        .collect();
    for (_, binding) in &affected {
        broken
            .entry(&binding.repo)
            .or_insert_with(|| w.receipt.missing.get(&binding.repo).map(String::as_str));
    }
    for (repo, reason) in broken {
        let name = w
            .manifest
            .repositories
            .iter()
            .find(|entry| entry.id == repo)
            .map_or(repo, |entry| entry.name.as_str());
        let mut links: Vec<(String, Page)> = Vec::new();
        let mut first = None;
        for (node, binding) in affected.iter().filter(|(_, b)| b.repo == repo) {
            let target =
                TreeTarget::Binding(node.id.clone(), binding.repo.clone(), binding.root.clone());
            let label = format!("{} · {}/{}", node.name, binding.repo, binding.root);
            if links.iter().all(|(known, _)| known != &label) {
                if let Some(page) = explorer::open_page(w, &target) {
                    links.push((label, page));
                    first.get_or_insert(target);
                }
            }
        }
        let title = if reason == Some("unmapped") {
            format!(
                "{} {name}",
                l.t("No folder is set for", "Nie wskazano folderu dla")
            )
        } else {
            format!(
                "{} {name}",
                l.t("Cannot read the folder for", "Nie można odczytać folderu")
            )
        };
        let mut actions = vec![setup(
            w,
            l,
            first.clone(),
            l.t(
                "No project folder entry names this source",
                "Żaden folder projektu nie wskazuje tego źródła",
            ),
        )];
        if let Some(target) = &first {
            actions.push(uses(w, l, target));
        }
        rows.push(Row {
            id: format!("source:{repo}"),
            family: Family::Record,
            title,
            detail: format!(
                "{repo} · {}",
                reason.unwrap_or(l.t("reason not written down", "przyczyny nie zapisano"))
            ),
            page: links.first().map(|(_, page)| page.clone()).ok_or_else(|| {
                l.t("No project folder uses it", "Żaden projekt go nie używa")
                    .into()
            }),
            links,
            actions,
            projects: w.manifest.uses(repo).map(|(n, _)| n.id.clone()).collect(),
            declared: false,
        });
    }
}

fn experiment_problems(rows: &mut Vec<Row>, w: &SolutionView, l: Lang) {
    for (id, reason) in &w.view.experiment_problems {
        let reference = w.manifest.experiments.iter().find(|e| &e.id == id);
        let target = TreeTarget::Experiment(id.clone());
        let missing = reference.is_some_and(|e| w.view.unavailable.contains_key(&e.repo));
        let file = match explorer::dispatch(w, &target, explorer::Action::Source) {
            Some(explorer::Dispatch::Source(_, page)) => Some(Act::Open(page)),
            _ => None,
        };
        rows.push(Row {
            id: format!("experiment:{id}"),
            family: Family::Record,
            title: format!(
                "{} {id}",
                l.t(
                    "PULSE cannot recalculate experiment",
                    "PULSE nie może przeliczyć eksperymentu"
                )
            ),
            detail: format!("{id} · {reason}"),
            page: explorer::open_page(w, &target).ok_or_else(|| {
                l.t("The lab file does not list it", "Plik labu go nie wymienia")
                    .into()
            }),
            links: Vec::new(),
            actions: vec![
                offer(
                    "file",
                    l.t("Show its rule file", "Pokaż plik reguły"),
                    l.t("Changes nothing.", "Niczego nie zmienia."),
                    file,
                    l.t(
                        "No copy of the file was read",
                        "Nie odczytano kopii tego pliku",
                    ),
                ),
                setup(
                    w,
                    l,
                    missing.then_some(target),
                    l.t(
                        "The folder was read. The problem is inside its files.",
                        "Folder odczytano. Problem jest w jego plikach.",
                    ),
                ),
            ],
            projects: reference.map(|e| e.node.clone()).into_iter().collect(),
            declared: false,
        });
    }
}

/// The record or folder a read message starts with, when it names one.
fn named(w: &SolutionView, problem: &str) -> Option<(String, TreeTarget)> {
    let (head, rest) = problem.split_once(": ")?;
    if let Some(doc) = w.view.documents.get(head) {
        return Some((doc.node.clone(), TreeTarget::Document(head.into())));
    }
    if let Some(node) = w.manifest.nodes.iter().find(|node| node.id == head) {
        let (repo, root) = rest
            .strip_suffix(" empty or unavailable")?
            .split_once('/')?;
        let target = TreeTarget::Binding(node.id.clone(), repo.into(), root.into());
        return Some((node.id.clone(), target));
    }
    let (repo, path) = head.split_once('/')?;
    w.manifest.nodes.iter().find_map(|node| {
        let target = TreeTarget::File(node.id.clone(), repo.into(), path.into());
        explorer::open_page(w, &target).map(|_| (node.id.clone(), target))
    })
}

fn read_problems(rows: &mut Vec<Row>, w: &SolutionView, l: Lang) {
    // Experiment failures are also copied into the read messages; they have their own rows.
    let mut seen: BTreeSet<String> = w
        .view
        .experiment_problems
        .iter()
        .map(|(id, reason)| format!("experiment {id}: {reason}"))
        .collect();
    for problem in &w.view.problems {
        if !seen.insert(problem.clone()) {
            continue;
        }
        let title = if problem.ends_with(" empty or unavailable") {
            l.t(
                "A project folder is empty or missing",
                "Folder projektu jest pusty albo go brak",
            )
        } else if problem.ends_with(": invalid samples or missing unit") {
            l.t(
                "A measurement file has invalid values or no unit",
                "Plik pomiarów ma błędne wartości albo brak jednostki",
            )
        } else if problem.contains(": ambiguous ") {
            l.t(
                "Two records carry the same identifier",
                "Dwa rekordy mają ten sam identyfikator",
            )
        } else if problem.contains(": measurement unavailable ") {
            l.t(
                "A record points to measurements that are not there",
                "Rekord wskazuje pomiary, których nie ma",
            )
        } else {
            l.t(
                "Something could not be read as written",
                "Czegoś nie udało się odczytać",
            )
        };
        let target = named(w, problem);
        let actions = target.iter().map(|(_, t)| uses(w, l, t)).collect();
        rows.push(Row {
            id: format!("read:{problem}"),
            family: Family::Record,
            title: title.into(),
            detail: problem.clone(),
            page: target
                .as_ref()
                .and_then(|(_, target)| explorer::open_page(w, target))
                .ok_or_else(|| {
                    l.t(
                        "The message names no page that can be opened",
                        "Komunikat nie wskazuje strony do otwarcia",
                    )
                    .into()
                }),
            links: Vec::new(),
            actions,
            projects: target.into_iter().map(|(node, _)| node).collect(),
            declared: false,
        });
    }
}

fn schemas(rows: &mut Vec<Row>, w: &SolutionView, l: Lang) {
    for (key, data) in w.view.declared_data.iter().filter(|(_, d)| !d.usable) {
        let found = w.manifest.nodes.iter().find_map(|node| {
            let target = TreeTarget::DeclaredData(node.id.clone(), key.clone());
            explorer::open_page(w, &target).map(|page| (node.id.clone(), page))
        });
        let mut detail = key.clone();
        if let Some(first) = data.diagnostics.first() {
            detail.push_str(&format!(" · {}", first.message));
            if let Some(row) = first.row {
                detail.push_str(&format!(" · {} {row}", l.t("row", "wiersz")));
            }
            if let Some(column) = &first.column {
                detail.push_str(&format!(" · {} {column}", l.t("column", "kolumna")));
            }
            if data.diagnostics.len() > 1 {
                detail.push_str(&format!(" · +{}", data.diagnostics.len() - 1));
            }
        }
        let mut actions = Vec::new();
        if let Some(((node, _), (repo, path))) = found.as_ref().zip(key.split_once('/')) {
            let file = TreeTarget::File(node.clone(), repo.into(), path.into());
            actions.push(offer(
                "file",
                l.t("Show the data file", "Pokaż plik danych"),
                l.t("Changes nothing.", "Niczego nie zmienia."),
                explorer::open_page(w, &file).map(Act::Open),
                l.t(
                    "No copy of the file was read",
                    "Nie odczytano kopii tego pliku",
                ),
            ));
            actions.push(uses(w, l, &file));
        }
        rows.push(Row {
            id: format!("schema:{key}"),
            family: Family::Record,
            title: format!(
                "{}: {}",
                l.t(
                    "The data do not match their description",
                    "Dane nie zgadzają się z opisem"
                ),
                data.title
            ),
            detail,
            page: found.as_ref().map(|(_, page)| page.clone()).ok_or_else(|| {
                l.t(
                    "No project binds these data",
                    "Żaden projekt nie wiąże tych danych",
                )
                .into()
            }),
            links: Vec::new(),
            actions,
            projects: found.into_iter().map(|(node, _)| node).collect(),
            declared: false,
        });
    }
}
