//! Evidence that waits for a decision: values over a limit, disagreeing results, unassessed checks.
use super::*;
use pulse::{
    command::ExperimentFocus,
    rules::{Method, SampleInput},
    solution::staleness::Staleness,
};

pub(super) fn collect(
    rows: &mut Vec<Row>,
    w: &SolutionView,
    tasks: Option<&[Task]>,
    staleness: Option<&Staleness>,
    l: Lang,
) {
    recomputed(rows, w, tasks, staleness, l);
    measured(rows, w, tasks, staleness, l);
    waiting(rows, w, tasks.unwrap_or_default(), staleness, l);
}

/// Enough decimals to keep the value visibly apart from the limit.
fn pair(value: f64, limit: f64) -> (String, String) {
    let short = |number: f64, digits: usize| {
        let text = format!("{number:.digits$}");
        match text.contains('.') {
            true => text.trim_end_matches('0').trim_end_matches('.').to_owned(),
            false => text,
        }
    };
    (2..=12)
        .map(|digits| (short(value, digits), short(limit, digits)))
        .find(|(v, t)| t.parse::<f64>() == Ok(limit) && v.trim_start_matches('-') != t)
        .unwrap_or_else(|| (value.to_string(), limit.to_string()))
}

fn over_title(l: Lang, sample: &str, value: &str, limit: &str) -> String {
    format!(
        "{} {sample} {}: {value}, {} {limit}",
        l.t("Point", "Punkt"),
        l.t("is over the limit", "ponad granicą"),
        l.t("limit", "przy granicy")
    )
}

pub(in crate::solution) fn sample_title(
    l: Lang,
    id: &str,
    sample: &pulse::rules::Sample,
    rule: (Method, f64),
) -> String {
    let (method, threshold) = rule;
    let (value, limit) = match (method, sample.input) {
        (
            Method::BudgetV1,
            SampleInput::Budget {
                latency_ms,
                limit_ms,
            },
        ) if threshold == 0. => {
            let (value, limit) = pair(latency_ms, limit_ms);
            (format!("{value} ms"), format!("{limit} ms"))
        }
        (Method::BudgetV1, _) => {
            let (value, limit) = pair(sample.value, threshold);
            let over = l.t("over budget", "ponad budżet");
            (format!("{value} ms {over}"), format!("{limit} ms"))
        }
        (Method::ExpV1, _) => {
            let (value, limit) = pair(sample.value, threshold);
            let sign = if sample.value < 0. { "±" } else { "" };
            (format!("{value}%"), format!("{sign}{limit}%"))
        }
    };
    over_title(l, id, &value, &limit)
}

pub(in crate::solution::board) fn sample_page(
    exp: &experiment::Experiment,
    view: &str,
    sample: &str,
) -> Option<(Point, Page)> {
    let rank = exp
        .evaluation
        .views
        .get(view)?
        .ids
        .iter()
        .position(|id| id == sample)?;
    let location = Location {
        node: exp.node.clone(),
        experiment: Some(ExperimentFocus {
            id: exp.id.clone(),
            view: view.into(),
            sample: Some(sample.into()),
            rank: Some(rank),
        }),
        ..Default::default()
    };
    let point = Point::Experiment {
        experiment: exp.id.clone(),
        view: view.into(),
        sample: sample.into(),
    };
    Some((point, Page::Workspace(PageKind::Data, location)))
}

/// The widest view that holds the sample, with its exact page.
fn widest(exp: &experiment::Experiment, sample: &str) -> Option<(Point, Page)> {
    let (name, _) = exp
        .evaluation
        .views
        .iter()
        .filter(|(_, view)| view.ids.iter().any(|id| id == sample))
        .max_by_key(|(_, view)| view.ids.len())?;
    sample_page(exp, name, sample)
}

fn recomputed(
    rows: &mut Vec<Row>,
    w: &SolutionView,
    tasks: Option<&[Task]>,
    staleness: Option<&Staleness>,
    l: Lang,
) {
    for exp in w.view.experiments.values() {
        let key = workbench::ClaimKey::new(exp);
        let claim = &exp.evaluation.claim;
        let context = format!(
            "{} · {} {}, {} {}",
            explorer::title(l, w, &TreeTarget::Study(exp.node.clone())),
            l.t("claim", "teza"),
            claim.alias,
            l.t("version", "wersja"),
            claim.revision
        );
        let runs: Vec<_> = lineage::experiment_runs(exp).collect();
        let challenges: Vec<_> = lineage::claim_findings(exp)
            .filter(|relation| relation.role == "challenges")
            .collect();
        let claim_offer = || {
            offer(
                "claim",
                l.t("Open the claim", "Otwórz tezę"),
                l.t("Changes nothing.", "Niczego nie zmienia."),
                explorer::open_page(w, &TreeTarget::Claim(key.clone())).map(Act::Open),
                l.t("The claim is unavailable", "Teza jest niedostępna"),
            )
        };
        let run_offer = |target: Option<&lineage::HistoryTarget>| {
            offer(
                "source",
                l.t("Show where this came from", "Pokaż, skąd to jest"),
                l.t(
                    "Opens the run described in the history file. PULSE did not run it.",
                    "Otwiera przebieg opisany w pliku historii. PULSE go nie uruchomił.",
                ),
                target.map(|run| Act::Open(Page::Run(key.clone(), run.clone()))),
                l.t(
                    "No run in the history file names this point",
                    "Żaden przebieg w pliku historii nie wskazuje tego punktu",
                ),
            )
        };
        let finding_offer = |finding: &str| {
            offer(
                "finding",
                &format!("{} {finding}", l.t("Open result", "Otwórz wynik")),
                l.t("Changes nothing.", "Niczego nie zmienia."),
                Some(Act::Open(Page::Finding(key.clone(), finding.into()))),
                "",
            )
        };
        let disagrees = |finding: &str, qualification: &str| {
            format!(
                "{} {finding} {}: “{qualification}”",
                l.t("result", "wynik"),
                l.t(
                    "in the history file disagrees",
                    "z pliku historii się nie zgadza"
                )
            )
        };
        let mut covered = BTreeSet::new();
        for (id, sample) in exp.evaluation.samples.iter().filter(|(_, s)| s.exceeds) {
            let place = widest(exp, id);
            let point = place.as_ref().map(|(point, _)| point.clone());
            let mut detail = context.clone();
            if let Some(Point::Experiment { view, .. }) = &point {
                detail.push_str(&format!(" · {} {view}", l.t("view", "widok")));
            }
            detail.push_str(&format!(
                " · {} {}",
                l.t("recalculated by PULSE from", "przeliczone przez PULSE z"),
                exp.dataset.path
            ));
            let named: Vec<_> = runs
                .iter()
                .filter(|(run, _)| run.sample.as_ref() == Some(id))
                .collect();
            let mut actions = vec![claim_offer(), run_offer(named.first().map(|(_, t)| t))];
            for relation in challenges
                .iter()
                .filter(|r| named.iter().any(|(run, _)| run.finding == r.source))
            {
                if covered.insert(relation.source.as_str()) {
                    detail.push_str(" · ");
                    detail.push_str(&disagrees(&relation.source, &relation.qualification));
                    actions.push(finding_offer(&relation.source));
                }
            }
            actions.push(uses(w, l, &TreeTarget::Claim(key.clone())));
            actions.push(narrow(l, exp));
            actions.extend(from_point(w, tasks, staleness, l, point));
            actions.extend(not_yet(l));
            actions.push(review(l, &exp.node));
            rows.push(Row {
                id: format!("over:{}:{id}", exp.id),
                family: Family::Decision,
                title: sample_title(
                    l,
                    id,
                    sample,
                    (exp.evaluation.method, exp.evaluation.threshold),
                ),
                detail,
                page: place.map(|(_, page)| page).ok_or_else(|| {
                    l.t(
                        "No current view contains this point",
                        "Żaden bieżący widok nie zawiera tego punktu",
                    )
                    .into()
                }),
                links: Vec::new(),
                actions,
                projects: [exp.node.clone()].into(),
                declared: false,
            });
        }
        // A challenging result that is not already told by one of the points above.
        for relation in &challenges {
            if !covered.insert(relation.source.as_str()) {
                continue;
            }
            let run = runs.iter().find(|(run, _)| run.finding == relation.source);
            let place = run.and_then(|(run, _)| widest(exp, run.sample.as_ref()?));
            let point = place.as_ref().map(|(point, _)| point.clone());
            let mut actions = vec![
                claim_offer(),
                run_offer(run.map(|(_, target)| target)),
                finding_offer(&relation.source),
                uses(w, l, &TreeTarget::Claim(key.clone())),
                narrow(l, exp),
            ];
            actions.extend(from_point(w, tasks, staleness, l, point));
            actions.extend(not_yet(l));
            actions.push(review(l, &exp.node));
            rows.push(Row {
                id: format!("challenge:{}:{}", exp.id, relation.source),
                family: Family::Decision,
                title: format!(
                    "{} {} {} {}, {} {}",
                    l.t("Result", "Wynik"),
                    relation.source,
                    l.t("disagrees with claim", "nie zgadza się z tezą"),
                    claim.alias,
                    l.t("version", "wersja"),
                    claim.revision
                ),
                detail: format!(
                    "{context} · {}",
                    disagrees(&relation.source, &relation.qualification)
                ),
                page: Ok(place.map_or_else(
                    || Page::Finding(key.clone(), relation.source.clone()),
                    |(_, page)| page,
                )),
                links: Vec::new(),
                actions,
                projects: [exp.node.clone()].into(),
                declared: false,
            });
        }
    }
}

pub(in crate::solution::board) fn document_page(doc: &Document, key: &str, sample: &str) -> Page {
    Page::Workspace(
        PageKind::Data,
        Location {
            node: doc.node.clone(),
            document: Some(key.into()),
            sample: Some(sample.into()),
            ..Default::default()
        },
    )
}

/// Values of a record's measurement file that are over the limit written in that file.
fn measured(
    rows: &mut Vec<Row>,
    w: &SolutionView,
    tasks: Option<&[Task]>,
    staleness: Option<&Staleness>,
    l: Lang,
) {
    for (series_key, consumers) in &w.view.consumers {
        let Some((series, key)) = w.view.series.get(series_key).zip(consumers.first()) else {
            continue;
        };
        let Some(doc) = w.view.documents.get(key) else {
            continue;
        };
        for (sample, value) in &series.samples {
            if CheckResult::signed_upper(*value, series.threshold) != CheckResult::AboveThreshold {
                continue;
            }
            let Some(value) = *value else { continue };
            let (value, limit) = pair(value, series.threshold);
            let target = TreeTarget::Document(key.clone());
            let point = Point::Document {
                document: key.clone(),
                sample: sample.clone(),
            };
            let mut actions = vec![
                offer(
                    "record",
                    &format!("{} {}", l.t("Open record", "Otwórz rekord"), doc.id),
                    l.t("Changes nothing.", "Niczego nie zmienia."),
                    explorer::open_page(w, &target).map(Act::Open),
                    l.t("The record is unavailable", "Rekord jest niedostępny"),
                ),
                uses(w, l, &target),
            ];
            actions.extend(from_point(w, tasks, staleness, l, Some(point)));
            actions.push(review(l, &doc.node));
            rows.push(Row {
                id: format!("over:{series_key}:{sample}"),
                family: Family::Decision,
                title: over_title(
                    l,
                    sample,
                    &format!("{value} {}", series.unit),
                    &format!("{limit} {}", series.unit),
                ),
                detail: format!(
                    "{} · {} · {series_key}",
                    explorer::title(l, w, &TreeTarget::Study(doc.node.clone())),
                    doc.id
                ),
                page: Ok(document_page(doc, key, sample)),
                links: Vec::new(),
                actions,
                projects: [doc.node.clone()].into(),
                declared: false,
            });
        }
    }
}

/// Local checks with a proposed finding that nobody has assessed yet.
fn waiting(
    rows: &mut Vec<Row>,
    w: &SolutionView,
    tasks: &[Task],
    staleness: Option<&Staleness>,
    l: Lang,
) {
    for task in tasks.iter().filter(|task| ours(w, &task.target)) {
        let Some(attempt) = task.attempts.last() else {
            continue;
        };
        let (Some(seen), Some(finding), None) =
            (&attempt.observation, &attempt.finding, &attempt.assessment)
        else {
            continue;
        };
        let sample = task.target.sample();
        let changed = old_results::outdated(staleness, &task.id);
        let (node, page) = match task.target.experiment() {
            Some(frozen) => {
                let pin = &frozen.selection;
                let page = w
                    .view
                    .experiments
                    .get(&pin.experiment)
                    .and_then(|exp| sample_page(exp, &pin.view, &pin.sample))
                    .map(|(_, page)| page);
                (Some(pin.node.clone()), page)
            }
            None => {
                let found = task
                    .target
                    .document_key()
                    .and_then(|key| w.view.documents.get_key_value(key));
                (
                    found.map(|(_, doc)| doc.node.clone()),
                    found.map(|(key, doc)| document_page(doc, key, sample)),
                )
            }
        };
        let result = match seen.result {
            CheckResult::AboveThreshold => l.t("over the limit", "ponad granicą"),
            CheckResult::AtOrBelowThreshold => {
                l.t("within the limit at this point", "w granicy w tym punkcie")
            }
            CheckResult::Unavailable => l.t("cannot be calculated", "nie da się policzyć"),
        };
        let value = seen.value.map_or_else(
            || l.t("no value", "brak wartości").to_owned(),
            |value| format!("{} {}", pair(value, seen.threshold).0, seen.unit),
        );
        let mut detail = format!(
            "{result}: {value}, {} {} {} · {} {}",
            l.t("limit", "granica"),
            seen.threshold,
            seen.unit,
            l.t("proposed by", "zaproponował(a)"),
            finding.author
        );
        let note = match changed {
            Some(cause) => Some(old_results::headline(l, cause)),
            None if staleness.is_none() => Some(l.t(
                "not compared with the current files",
                "nie porównano z bieżącymi plikami",
            )),
            None => None,
        };
        if let Some(note) = note {
            detail.push_str(" · ");
            detail.push_str(note);
        }
        rows.push(Row {
            id: format!("assess:{}:{}", task.id, attempt.id),
            family: Family::Decision,
            title: format!(
                "{} {sample} {}",
                l.t("A local check of point", "Lokalne sprawdzenie punktu"),
                l.t("waits for your judgement", "czeka na twoją ocenę")
            ),
            detail,
            page: page.filter(|_| changed.is_none()).ok_or_else(|| {
                l.t(
                    "The current files no longer match what was checked",
                    "Bieżące pliki nie są już tymi, które sprawdzono",
                )
                .into()
            }),
            links: Vec::new(),
            actions: vec![review(l, node.as_deref().unwrap_or(&w.manifest.entry))],
            projects: node.into_iter().collect(),
            declared: false,
        });
    }
}
