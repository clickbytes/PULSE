use super::*;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

#[derive(Clone, Debug)]
pub(in crate::solution) struct ExperimentHit {
    pub node: String,
    pub experiment: String,
    pub view: String,
    pub sample: Option<String>,
    pub study: String,
    pub claim: Option<String>,
}

struct Row {
    hit: ExperimentHit,
    terms: Vec<String>,
}

pub(super) fn search(
    w: &SolutionView,
    scope: &BTreeSet<String>,
    query: &str,
    stop: &AtomicBool,
) -> Option<Vec<ExperimentHit>> {
    let query = query.trim();
    let folded = query.to_lowercase();
    let mut hits = Vec::new();
    for row in rows(w, scope, stop)? {
        if stop.load(Relaxed) {
            return None;
        }
        let mut exact = false;
        if let Some(view) = w
            .view
            .experiments
            .get(&row.hit.experiment)
            .filter(|experiment| {
                !query.is_empty() && experiment.evaluation.samples.contains_key(query)
            })
            .and_then(|experiment| experiment.evaluation.views.get(&row.hit.view))
        {
            for ids in view.ids.chunks(256) {
                if stop.load(Relaxed) {
                    return None;
                }
                if ids.iter().any(|id| id == query) {
                    exact = true;
                    break;
                }
            }
        }
        if exact || row.terms.iter().any(|term| term.contains(&folded)) {
            hits.push(ExperimentHit {
                sample: exact.then(|| query.into()),
                ..row.hit
            });
        }
    }
    Some(hits)
}

fn rows(w: &SolutionView, scope: &BTreeSet<String>, stop: &AtomicBool) -> Option<Vec<Row>> {
    let studies: BTreeMap<_, _> = w
        .manifest
        .nodes
        .iter()
        .map(|node| (node.id.as_str(), node.name.as_str()))
        .collect();
    let mut rows = Vec::new();
    for reference in &w.manifest.experiments {
        if stop.load(Relaxed) {
            return None;
        }
        if !scope.contains(&reference.node) {
            continue;
        }
        let study = studies
            .get(reference.node.as_str())
            .copied()
            .unwrap_or(&reference.node);
        let mut terms = [&reference.id, &reference.node]
            .into_iter()
            .map(|text| text.to_lowercase())
            .collect::<Vec<_>>();
        terms.push(study.to_lowercase());
        let hit = ExperimentHit {
            node: reference.node.clone(),
            experiment: reference.id.clone(),
            study: study.into(),
            view: String::new(),
            sample: None,
            claim: None,
        };
        let Some(experiment) = w.view.experiments.get(&reference.id) else {
            rows.push(Row { hit, terms });
            continue;
        };
        let e = &experiment.evaluation;
        let claim = format!(
            "{}/{} · {}@{}",
            e.scope.lab, e.scope.project, e.claim.alias, e.claim.revision
        );
        terms.push(claim.to_lowercase());
        for view in e.views.keys() {
            if stop.load(Relaxed) {
                return None;
            }
            let mut terms = terms.clone();
            terms.push(view.to_lowercase());
            rows.push(Row {
                hit: ExperimentHit {
                    view: view.clone(),
                    claim: Some(claim.clone()),
                    ..hit.clone()
                },
                terms,
            });
        }
    }
    Some(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn workspace() -> SolutionView {
        let mut mapping: Mapping = serde_json::from_str(include_str!(
            "../../../../docs/examples/experiments/local.json"
        ))
        .unwrap();
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        for entry in mapping.values_mut() {
            entry.path = root.join(&entry.path);
        }
        Workspace::load(
            include_str!("../../../../docs/examples/experiments/research.solution.json").into(),
            &mapping,
        )
        .unwrap()
    }

    #[test]
    fn exact_sample_search_preserves_scope_case_and_unavailable_experiments() {
        let w = workspace();
        let stop = AtomicBool::new(false);
        let all = w.manifest.scope("lab");
        let seed = w.manifest.scope("seed");
        assert_eq!(search(&w, &all, "C-017", &stop).unwrap().len(), 3);
        assert_eq!(search(&w, &all, " S013 ", &stop).unwrap().len(), 2);
        assert_eq!(search(&w, &seed, "S013", &stop).unwrap().len(), 1);
        assert!(search(&w, &seed, "s013", &stop).unwrap().is_empty());

        let mut replacement = workspace();
        replacement.view.experiments.remove("seed-grid");
        assert!(search(&replacement, &seed, "S013", &stop)
            .unwrap()
            .is_empty());
        let hits = search(&replacement, &seed, "seed-grid", &stop).unwrap();
        assert_eq!(hits.len(), 1);
        assert!(hits[0].view.is_empty());
        assert!(hits[0].claim.is_none());
    }
}
