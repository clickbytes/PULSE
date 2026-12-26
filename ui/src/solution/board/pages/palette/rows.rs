//! What a palette row shows beyond its name, and the rows for records that have no page of their
//! own in the list: experiments, data sets and hypotheses the history only names.
use super::*;
use crate::solution::look::Ink;
use experiment::history::HistoryProjection;
use experiment::Experiment;
use std::collections::BTreeSet;

fn history(experiment: &Experiment) -> Option<&experiment::history::AuthoredHistory> {
    match experiment.history.as_ref()? {
        HistoryProjection::Available(record) => Some(record),
        HistoryProjection::Unavailable { .. } => None,
    }
}

fn shown(label: String, detail: String, described: bool) -> Shown {
    Shown {
        label,
        detail,
        described,
        ..Default::default()
    }
}

/// The row of a claim's page, result, run or comparison, in words.
pub(super) fn page(l: Lang, experiment: &Experiment, page: &Page) -> Option<Shown> {
    let claim = &experiment.evaluation.claim;
    let relations = || lineage::claim_findings(experiment);
    match page {
        Page::Claim(_) => {
            let stands = if relations().any(|row| row.role == "challenges") {
                l.t(
                    "Challenged: a result disagrees",
                    "Podważona: wynik się nie zgadza",
                )
            } else if relations().next().is_some() {
                l.t("no result disagrees", "żaden wynik nie przeczy")
            } else {
                l.t("no result yet", "nie ma jeszcze wyniku")
            };
            Some(shown(
                format!(
                    "{} {}, {} {}",
                    l.t("Claim", "Teza"),
                    claim.alias,
                    l.t("version", "wersja"),
                    claim.revision
                ),
                stands.into(),
                false,
            ))
        }
        Page::ClaimCompare(_) if claim.revision > 1 => Some(shown(
            format!(
                "{} {} {} {} {} {}",
                l.t("Compare version", "Porównaj wersję"),
                claim.revision - 1,
                l.t("and", "i"),
                claim.revision,
                l.t("of claim", "tezy"),
                claim.alias
            ),
            l.t("page", "strona").into(),
            false,
        )),
        // Its file path would name the project on a row that no other row reads like.
        Page::Workspace(PageKind::Formula, _) => Some(shown(
            format!("{} · {}", PageKind::Formula.title(l), experiment.id),
            l.t("page", "strona").into(),
            false,
        )),
        Page::ClaimImpact(_) => Some(shown(
            format!(
                "{} {}?",
                l.t(
                    "What changes if I narrow claim",
                    "Co się zmieni, jeśli zawęzić tezę"
                ),
                claim.alias
            ),
            String::new(),
            false,
        )),
        Page::Finding(_, finding) => {
            let relation = relations().find(|row| row.source == *finding)?;
            let verb = if relation.role == "supports" {
                l.t("supports claim", "wspiera tezę")
            } else {
                l.t("disagrees with claim", "nie zgadza się z tezą")
            };
            let row = shown(
                format!("{} {finding}", l.t("Result", "Wynik")),
                format!("{verb} {}", claim.alias),
                true,
            );
            Some(Shown {
                disagrees: lineage::disagrees(experiment, finding),
                ..row
            })
        }
        Page::Run(_, target) => {
            let (_, run) = target.declared_run(experiment)?;
            Some(shown(
                format!("{} {}", l.t("Run", "Przebieg"), run.id),
                format!("{} {}", l.t("view", "widok"), run.view),
                true,
            ))
        }
        _ => None,
    }
}

pub(super) fn project(l: Lang, w: &SolutionView, id: &str, name: &str) -> Shown {
    let experiments: Vec<_> = w
        .view
        .experiments
        .values()
        .filter(|experiment| experiment.node == id)
        .collect();
    let challenged = experiments
        .iter()
        .any(|e| lineage::claim_findings(e).any(|row| row.role == "challenges"));
    let over: usize = experiments
        .iter()
        .map(|e| {
            e.evaluation
                .samples
                .values()
                .filter(|sample| sample.exceeds)
                .count()
        })
        .sum();
    let detail = if challenged {
        l.t(
            "overview · its claim is challenged",
            "przegląd · teza podważona",
        )
        .into()
    } else if over > 0 {
        format!(
            "{} · {} {over}",
            l.t("overview", "przegląd"),
            l.t("points over the limit:", "punkty ponad limitem:")
        )
    } else {
        l.t("overview", "przegląd").into()
    };
    shown(
        format!("{} {name}", l.t("Project", "Projekt")),
        detail,
        false,
    )
}

pub(super) fn records(w: &SolutionView, l: Lang) -> Vec<Item> {
    let mut items = Vec::new();
    // `mark` is shown after the second line and is no part of what the row is called.
    let mut row = |mut words: Shown, page: Option<Page>, mark: Option<&str>| {
        if let Some(page) = page {
            let detail = words.detail.clone();
            if let Some(mark) = mark {
                words.detail = format!("{detail} · {mark}");
            }
            items.push(Item {
                title: words.label.clone(),
                detail,
                aliases: words.name.clone().unwrap_or_default(),
                action: Action::OpenProjected(page),
                shown: Some(words),
            });
        }
    };
    let mut named = BTreeSet::new();
    for experiment in w.view.experiments.values() {
        let id = &experiment.id;
        let dataset = &experiment.evaluation.dataset;
        let project = w
            .manifest
            .nodes
            .iter()
            .find(|node| node.id == experiment.node)
            .map(|node| node.name.clone());
        let naming = |target: &TreeTarget| explorer::naming(w, target).name.map(str::to_owned);
        let target = TreeTarget::Dataset(id.clone());
        let mut data = shown(
            format!("{} {}", l.t("Data set", "Zbiór danych"), dataset.alias),
            format!(
                "{} · {} {}",
                experiment.dataset.path,
                experiment.evaluation.samples.len(),
                l.t("rows", "wierszy")
            ),
            false,
        );
        let made_up = crate::solution::board::start_summary::says_synthetic(experiment)
            .then(|| l.t("made-up test data", "zmyślone dane testowe"));
        data.name = naming(&target);
        data.project = project.clone();
        row(data, explorer::open_page(w, &target), made_up);
        let protocol = w
            .manifest
            .experiments
            .iter()
            .find(|reference| reference.id == *id)
            .and_then(|reference| reference.lineage.as_ref()?.protocol.as_ref());
        let target = TreeTarget::Experiment(id.clone());
        let mut own = shown(
            format!("{} {id}", l.t("Experiment", "Eksperyment")),
            protocol.map_or_else(String::new, |p| p.description.clone()),
            true,
        );
        own.name = naming(&target);
        own.project = project.clone();
        own.icon = Some((
            crate::icons::of(crate::icons::Thing::Experiment),
            Ink::Experiment,
        ));
        row(own, explorer::open_page(w, &target), None);
        let tested = history(experiment)
            .into_iter()
            .flat_map(|record| &record.relations)
            .filter(|relation| relation.role == "tests");
        for relation in tested {
            let held = w
                .view
                .documents
                .values()
                .any(|doc| doc.id == relation.target);
            if !held && named.insert(relation.target.clone()) {
                let mut hypothesis = shown(
                    format!("{} {}", l.t("Hypothesis", "Hipoteza"), relation.target),
                    l.t("not written down anywhere", "nigdzie nie zapisana")
                        .into(),
                    true,
                );
                hypothesis.icon = Some((crate::icons::Icon::Branch, Ink::Question));
                row(
                    hypothesis,
                    Some(Page::Claim(ClaimKey::new(experiment))),
                    None,
                );
            }
        }
    }
    items
}
