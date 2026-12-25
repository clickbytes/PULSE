//! What the records of an experiment leave unsaid: runs that are only described, a hypothesis with no
//! record, one value per point, a disagreeing result nobody else is recorded for.
use super::super::claim_compare as versions;
use super::*;

pub(super) fn collect(rows: &mut Vec<Row>, w: &SolutionView, tasks: Option<&[Task]>, l: Lang) {
    for exp in w.view.experiments.values() {
        described(rows, w, exp, l);
        hypotheses(rows, w, exp, l);
        one_value(rows, w, exp, l);
        second_person(rows, w, exp, tasks, l);
    }
}

fn row(id: String, exp: &experiment::Experiment, title: String, detail: String, page: Page) -> Row {
    Row {
        id,
        family: Family::Record,
        title,
        detail,
        page: Ok(page),
        links: Vec::new(),
        actions: Vec::new(),
        projects: [exp.node.clone()].into(),
        declared: true,
    }
}

fn open(id: &'static str, label: String, l: Lang, page: Page) -> Offer {
    offer(
        id,
        &label,
        l.t("Changes nothing.", "Niczego nie zmienia."),
        Some(Act::Open(page)),
        "",
    )
}

/// "A, B and C".
fn listed(l: Lang, names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [rest @ .., last] => format!("{} {} {last}", rest.join(", "), l.t("and", "i")),
    }
}

fn described(rows: &mut Vec<Row>, w: &SolutionView, exp: &experiment::Experiment, l: Lang) {
    let runs: Vec<_> = lineage::experiment_runs(exp).collect();
    let Some((_, first)) = runs.first() else {
        return;
    };
    let key = workbench::ClaimKey::new(exp);
    let names: Vec<&str> = runs.iter().map(|(run, _)| run.id.as_str()).collect();
    let title = match names.as_slice() {
        [one] => format!(
            "{} {one} {}",
            l.t("Run", "Przebieg"),
            l.t(
                "is only described; PULSE did not run it",
                "jest tylko opisany; PULSE go nie uruchomił"
            )
        ),
        _ => format!(
            "{} {} {}",
            l.t("Runs", "Przebiegi"),
            listed(l, &names),
            l.t(
                "are only described; PULSE did not run them",
                "są tylko opisane; PULSE ich nie uruchomił"
            )
        ),
    };
    let mut described = row(
        format!("described:{}", exp.id),
        exp,
        title,
        format!(
            "{} · {} {}",
            explorer::title(l, w, &TreeTarget::Study(exp.node.clone())),
            l.t("history file of experiment", "plik historii eksperymentu"),
            exp.id
        ),
        Page::Run(key.clone(), first.clone()),
    );
    for (run, target) in &runs {
        let label = format!("{} {}", l.t("Open run", "Otwórz przebieg"), run.id);
        described.actions.push(open(
            "run",
            label,
            l,
            Page::Run(key.clone(), target.clone()),
        ));
    }
    rows.push(described);
}

fn hypotheses(rows: &mut Vec<Row>, w: &SolutionView, exp: &experiment::Experiment, l: Lang) {
    let Some(record) = versions::declared(exp) else {
        return;
    };
    let claim = &exp.evaluation.claim;
    let target = format!("{}@{}", record.claim, claim.revision);
    let key = workbench::ClaimKey::new(exp);
    let unwritten = record.relations.iter().filter(|relation| {
        relation.role == "tests"
            && relation.source == target
            && !w
                .view
                .documents
                .values()
                .any(|doc| doc.node == exp.node && doc.id == relation.target)
    });
    for relation in unwritten {
        let Some(page) = explorer::open_page(w, &TreeTarget::Claim(key.clone())) else {
            continue;
        };
        let mut missing = row(
            format!("hypothesis:{}:{}", exp.id, relation.target),
            exp,
            format!(
                "{} {} {}",
                l.t("Hypothesis", "Hipoteza"),
                relation.target,
                l.t(
                    "is mentioned but not written down",
                    "jest wspomniana, ale nie zapisana"
                )
            ),
            format!(
                "{} {} {}, {} {} · {}",
                relation.target,
                l.t("· tested by claim", "· sprawdza ją teza"),
                claim.alias,
                l.t("version", "wersja"),
                claim.revision,
                relation.qualification
            ),
            page.clone(),
        );
        let label = l.t("Open the claim", "Otwórz tezę").to_owned();
        missing.actions.push(open("claim", label, l, page));
        rows.push(missing);
    }
}

/// The data contract holds one value for a point and has no place for a repeat.
fn one_value(rows: &mut Vec<Row>, w: &SolutionView, exp: &experiment::Experiment, l: Lang) {
    let target = TreeTarget::Experiment(exp.id.clone());
    let Some(page) = explorer::open_page(w, &target) else {
        return;
    };
    let data = &exp.evaluation.dataset.alias;
    let mut once = row(
        format!("repeats:{}", exp.id),
        exp,
        format!(
            "{} {data} {}",
            l.t("Each point of data set", "Każdy punkt zbioru danych"),
            l.t(
                "has one value; repeats are not written down",
                "ma jedną wartość; powtórzeń nie zapisano"
            )
        ),
        format!(
            "{} {data} · {} · {}: {}",
            l.t("Data set", "Zbiór danych"),
            exp.dataset.path,
            l.t("rows", "wiersze"),
            exp.evaluation.samples.len()
        ),
        page.clone(),
    );
    once.declared = false;
    let label = l.t("Open the experiment", "Otwórz eksperyment").to_owned();
    once.actions.push(open("experiment", label, l, page));
    rows.push(once);
}

fn second_person(
    rows: &mut Vec<Row>,
    w: &SolutionView,
    exp: &experiment::Experiment,
    tasks: Option<&[Task]>,
    l: Lang,
) {
    let Some(record) = versions::declared(exp) else {
        return;
    };
    let key = workbench::ClaimKey::new(exp);
    for relation in lineage::claim_findings(exp).filter(|r| r.role == "challenges") {
        let sample = record
            .runs
            .iter()
            .find(|run| run.finding == relation.source)
            .and_then(|run| run.sample.as_deref());
        let assessed = tasks.into_iter().flatten().any(|task| {
            ours(w, &task.target)
                && task.target.experiment().is_some_and(|frozen| {
                    frozen.selection.experiment == exp.id
                        && Some(frozen.selection.sample.as_str()) == sample
                })
                && task.attempts.iter().any(|a| a.assessment.is_some())
        });
        if assessed {
            continue;
        }
        let page = Page::Finding(key.clone(), relation.source.clone());
        let point = sample.map_or_else(String::new, |sample| {
            format!(" · {} {sample}", l.t("point", "punkt"))
        });
        let mut alone = row(
            format!("second:{}:{}", exp.id, relation.source),
            exp,
            format!(
                "{} {}, {}",
                l.t(
                    "No second person is recorded for result",
                    "Nie zapisano drugiej osoby przy wyniku"
                ),
                relation.source,
                l.t("which disagrees", "który się nie zgadza")
            ),
            format!("{} {}{point}", l.t("Result", "Wynik"), relation.source),
            page.clone(),
        );
        let label = format!("{} {}", l.t("Open result", "Otwórz wynik"), relation.source);
        alone.actions.push(open("finding", label, l, page));
        alone.actions.push(review(l, &exp.node));
        rows.push(alone);
    }
}
