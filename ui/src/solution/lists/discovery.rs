use super::*;
use std::sync::Weak;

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

#[derive(Default)]
pub(super) struct Discovery {
    workspace: Weak<SolutionView>,
    rows: Vec<Row>,
    sample_views: Option<BTreeMap<String, Vec<usize>>>,
    last: Option<(String, String, Vec<ExperimentHit>)>,
}

impl Discovery {
    pub(super) fn search(
        &mut self,
        w: &Arc<SolutionView>,
        node: &str,
        query: &str,
    ) -> &[ExperimentHit] {
        if self.workspace.as_ptr() != Arc::as_ptr(w) {
            *self = Self {
                workspace: Arc::downgrade(w),
                rows: rows(w),
                ..Self::default()
            };
        }
        let query = query.trim();
        if self
            .last
            .as_ref()
            .is_none_or(|(n, q, _)| n != node || q != query)
        {
            let scope = w.manifest.scope(node);
            let exact = !query.is_empty()
                && w.view
                    .experiments
                    .values()
                    .any(|e| scope.contains(&e.node) && e.evaluation.samples.contains_key(query));
            let samples = if exact {
                self.sample_views
                    .get_or_insert_with(|| sample_index(w, &self.rows))
                    .get(query)
                    .map_or(&[][..], Vec::as_slice)
            } else {
                &[]
            };
            let folded = query.to_lowercase();
            let hits = self
                .rows
                .iter()
                .enumerate()
                .filter(|(_, row)| scope.contains(&row.hit.node))
                .filter_map(|(index, row)| {
                    let exact_sample = samples.binary_search(&index).is_ok();
                    (exact_sample || row.terms.iter().any(|term| term.contains(&folded))).then(
                        || ExperimentHit {
                            sample: exact_sample.then(|| query.into()),
                            ..row.hit.clone()
                        },
                    )
                })
                .collect();
            self.last = Some((node.into(), query.into(), hits));
        }
        &self.last.as_ref().unwrap().2
    }
}

fn rows(w: &SolutionView) -> Vec<Row> {
    let studies: BTreeMap<_, _> = w
        .manifest
        .nodes
        .iter()
        .map(|node| (node.id.as_str(), node.name.as_str()))
        .collect();
    let mut rows = Vec::new();
    for reference in &w.manifest.experiments {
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
    rows
}

fn sample_index(w: &SolutionView, rows: &[Row]) -> BTreeMap<String, Vec<usize>> {
    let mut samples = BTreeMap::<String, Vec<usize>>::new();
    for (index, row) in rows.iter().enumerate() {
        if let Some(view) = w
            .view
            .experiments
            .get(&row.hit.experiment)
            .and_then(|experiment| experiment.evaluation.views.get(&row.hit.view))
        {
            for sample in &view.ids {
                let views = samples.entry(sample.clone()).or_default();
                if views.last() != Some(&index) {
                    views.push(index);
                }
            }
        }
    }
    samples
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
    fn sample_index_is_lazy_and_replaced_with_its_workspace() {
        let mut discovery = Discovery::default();
        let original = Arc::new(workspace());
        assert_eq!(discovery.search(&original, "lab", "C-017").len(), 3);
        assert!(discovery.sample_views.is_none());
        assert_eq!(discovery.search(&original, "lab", "S013").len(), 2);
        let index = discovery.sample_views.as_ref().unwrap();
        assert_eq!(index["S013"].len(), 2);
        let original_index = index["S013"].as_ptr();
        assert_eq!(discovery.search(&original, "seed", "S013").len(), 1);
        assert_eq!(
            discovery.sample_views.as_ref().unwrap()["S013"].as_ptr(),
            original_index
        );
        assert_eq!(Arc::strong_count(&original), 1);

        let mut replacement = workspace();
        replacement.view.experiments.remove("seed-grid");
        let replacement = Arc::new(replacement);
        assert!(discovery.search(&replacement, "seed", "S013").is_empty());
        assert!(discovery.sample_views.is_none());
        let hits = discovery.search(&replacement, "seed", "seed-grid");
        assert_eq!(hits.len(), 1);
        assert!(hits[0].view.is_empty());
        assert!(hits[0].claim.is_none());
    }
}
