//! What the history of a claim leaves for a person to weigh: results resting on the same points, a
//! range checked at points only, support older than a disagreement, a change after a failure.
use super::super::claim_compare as versions;
use super::*;
use pulse::solution::experiment::history::{AuthoredHistory, AuthoredRun, Milestone, ScopeCover};

pub(super) fn collect(rows: &mut Vec<Row>, w: &SolutionView, l: Lang) {
    for exp in w.view.experiments.values() {
        let Some(record) = versions::declared(exp) else {
            continue;
        };
        same_points(rows, exp, record, l);
        range(rows, w, exp, l);
        older_support(rows, exp, record, l);
        changed_after_failure(rows, w, exp, record, l);
    }
}

fn row(id: String, exp: &experiment::Experiment, title: String, detail: String, page: Page) -> Row {
    Row {
        id,
        family: Family::Decision,
        title,
        detail,
        page: Ok(page),
        links: Vec::new(),
        actions: Vec::new(),
        projects: [exp.node.clone()].into(),
        declared: true,
    }
}

fn claim_name(l: Lang, exp: &experiment::Experiment) -> String {
    let claim = &exp.evaluation.claim;
    format!(
        "{} {}, {} {}",
        l.t("Claim", "Teza"),
        claim.alias,
        l.t("version", "wersja"),
        claim.revision
    )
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

fn result(l: Lang, key: &workbench::ClaimKey, finding: &str) -> Offer {
    let label = format!("{} {finding}", l.t("Open result", "Otwórz wynik"));
    open(
        "finding",
        label,
        l,
        Page::Finding(key.clone(), finding.into()),
    )
}

fn same_points(
    rows: &mut Vec<Row>,
    exp: &experiment::Experiment,
    record: &AuthoredHistory,
    l: Lang,
) {
    let results = versions::results_of(record, exp.evaluation.claim.revision);
    let points = |finding: &str| {
        let run = record.runs.iter().find(|run| run.finding == finding)?;
        let view = exp.evaluation.views.get(&run.view)?;
        Some(view.ids.iter().collect::<BTreeSet<_>>())
    };
    let key = workbench::ClaimKey::new(exp);
    for (index, first) in results.iter().enumerate() {
        for second in &results[index + 1..] {
            let (Some(a), Some(b)) = (points(&first.finding), points(&second.finding)) else {
                continue;
            };
            let shared = a.intersection(&b).count();
            if shared == 0 {
                continue;
            }
            let (a, b) = (&first.finding, &second.finding);
            let mut both = row(
                format!("shared:{}:{a}:{b}", exp.id),
                exp,
                format!(
                    "{} {shared} {}",
                    l.t(
                        "Two results use the same",
                        "Dwa wyniki korzystają z tych samych"
                    ),
                    l.t(
                        "points, so they are not independent",
                        "punktów, więc nie są niezależne"
                    )
                ),
                format!(
                    "{} {a} {} {b} · {}",
                    l.t("Results", "Wyniki"),
                    l.t("and", "i"),
                    claim_name(l, exp)
                ),
                Page::Finding(key.clone(), b.clone()),
            );
            both.actions = vec![result(l, &key, a), result(l, &key, b)];
            rows.push(both);
        }
    }
}

/// A claim recorded as speaking of a range, over a declared grid, is checked at points only.
/// Without the record nothing is said.
fn range(rows: &mut Vec<Row>, w: &SolutionView, exp: &experiment::Experiment, l: Lang) {
    if workbench::authored_cover(exp) != Some(ScopeCover::Range)
        || exp.evaluation.declared_grid.is_none()
    {
        return;
    }
    let Some(scope) = workbench::authored_scope(exp) else {
        return;
    };
    let checked = exp.evaluation.samples.len();
    let target = TreeTarget::Claim(workbench::ClaimKey::new(exp));
    let Some(page) = explorer::open_page(w, &target) else {
        return;
    };
    let mut narrow_cover = row(
        format!("range:{}", exp.id),
        exp,
        format!(
            "{} {checked} {}",
            l.t(
                "A claim about a range is checked only at",
                "Teza o całym zakresie jest sprawdzona tylko w"
            ),
            l.t("points", "punktach")
        ),
        format!(
            "{} · {}: “{scope}”",
            claim_name(l, exp),
            l.t("scope as written", "zakres, jak zapisano")
        ),
        page.clone(),
    );
    let label = l.t("Open the claim", "Otwórz tezę").to_owned();
    narrow_cover.actions.push(open("claim", label, l, page));
    narrow_cover.actions.push(narrow(l, exp));
    rows.push(narrow_cover);
}

/// Each disagreeing run of the current version that is listed after a step saying "Supported",
/// with the last such step before it.
pub(in crate::solution::board) fn older_supports<'a>(
    exp: &'a experiment::Experiment,
    record: &'a AuthoredHistory,
) -> Vec<(&'a Milestone, &'a AuthoredRun)> {
    let position = |step: &str| record.milestones.iter().position(|row| row.id == step);
    let Some(start) =
        versions::since(record, exp.evaluation.claim.revision).and_then(|step| position(&step.id))
    else {
        return Vec::new();
    };
    let disagreeing = lineage::claim_findings(exp)
        .filter(|relation| relation.role == "challenges")
        .filter_map(|relation| {
            let run = record.runs.iter().find(|r| r.finding == relation.source)?;
            Some((run, position(&run.at)?))
        });
    disagreeing
        .filter_map(|(run, at)| {
            let support = record.milestones[start..at.max(start)]
                .iter()
                .rev()
                .find(|step| step.status == "Supported")?;
            Some((support, run))
        })
        .collect()
}

pub(in crate::solution::board) fn older_words(
    l: Lang,
    status: &str,
    step: &str,
    finding: &str,
) -> String {
    format!(
        "“{}” {} {} {} {finding} {}",
        status,
        l.t("at step", "w kroku"),
        step,
        l.t("is older than result", "jest starsze niż wynik"),
        l.t("that disagrees", "który się nie zgadza")
    )
}

fn older_support(
    rows: &mut Vec<Row>,
    exp: &experiment::Experiment,
    record: &AuthoredHistory,
    l: Lang,
) {
    let key = workbench::ClaimKey::new(exp);
    for (support, run) in older_supports(exp, record) {
        let mut older = row(
            format!("older:{}:{}", exp.id, run.finding),
            exp,
            older_words(l, &support.status, &support.id, &run.finding),
            format!(
                "{} · {} {} · {} {}",
                claim_name(l, exp),
                l.t("result", "wynik"),
                run.finding,
                l.t("at step", "w kroku"),
                run.at
            ),
            Page::Finding(key.clone(), run.finding.clone()),
        );
        older.actions = vec![result(l, &key, &run.finding), review(l, &exp.node)];
        rows.push(older);
    }
}

fn changed_after_failure(
    rows: &mut Vec<Row>,
    w: &SolutionView,
    exp: &experiment::Experiment,
    record: &AuthoredHistory,
    l: Lang,
) {
    let current = exp.evaluation.claim.revision;
    let Some(previous) = versions::previous_revision(exp, &[]) else {
        return;
    };
    let (Some(failed), Some(changed)) = (
        versions::contested_between(record, previous, current),
        versions::since(record, current),
    ) else {
        return;
    };
    let key = workbench::ClaimKey::new(exp);
    let Some(page) = explorer::open_page(w, &TreeTarget::Claim(key.clone())) else {
        return;
    };
    let mut after = row(
        format!("changed:{}", exp.id),
        exp,
        format!(
            "{} {} {} {}",
            l.t(
                "The claim was changed after a failed test: contested at step",
                "Tezę zmieniono po nieudanym teście: zakwestionowana w kroku"
            ),
            format_args!("{};", failed.id),
            l.t("changed at step", "zmieniona w kroku"),
            changed.id
        ),
        format!("{} · {}", claim_name(l, exp), failed.text),
        page,
    );
    let label = l.t("Compare the versions", "Porównaj wersje").to_owned();
    after
        .actions
        .push(open("compare", label, l, Page::ClaimCompare(key)));
    rows.push(after);
}
