//! Keep only the selected dashboard and the last query for this immutable workspace.
use super::*;
use std::collections::{BTreeMap, BTreeSet};

mod discovery;
pub(super) use discovery::ExperimentHit;

#[derive(Default)]
pub(super) struct Lists {
    dashboard: Option<(String, Rows)>,
    search: Option<(String, String, Vec<String>)>,
    experiments: discovery::Discovery,
}
#[derive(Default)]
pub(super) struct Rows {
    pub unique: usize,
    pub uses: usize,
    pub groups: Vec<(String, Vec<String>)>,
    pub measurements: Vec<(String, Vec<String>)>,
    pub queue: Vec<String>,
    pub timeline: Vec<String>,
}

impl Lists {
    pub fn dashboard(&mut self, w: &SolutionView, node: &str, scope: &BTreeSet<String>) -> &Rows {
        if self.dashboard.as_ref().is_none_or(|(id, _)| id != node) {
            self.dashboard = Some((node.into(), Rows::build(w, scope)));
        }
        &self.dashboard.as_ref().unwrap().1
    }
    pub fn search(&mut self, w: &SolutionView, node: &str, query: &str) -> &[String] {
        if self
            .search
            .as_ref()
            .is_none_or(|(id, q, _)| id != node || q != query)
        {
            let hits = w.view.search(&w.manifest.scope(node), query);
            self.search = Some((node.into(), query.into(), hits));
        }
        &self.search.as_ref().unwrap().2
    }

    pub fn experiments(
        &mut self,
        w: &Arc<SolutionView>,
        node: &str,
        query: &str,
    ) -> &[ExperimentHit] {
        self.experiments.search(w, node, query)
    }
}
impl Rows {
    fn build(w: &SolutionView, scope: &BTreeSet<String>) -> Self {
        let mut rows = Self::default();
        let mut unique = BTreeSet::new();
        let mut groups = BTreeMap::<&str, Vec<String>>::new();
        let mut measurements = BTreeMap::<&str, Vec<String>>::new();
        for (key, d) in &w.view.documents {
            if !scope.contains(&d.node) {
                continue;
            }
            rows.uses += 1;
            unique.insert((&d.repo, &d.path));
            groups
                .entry(w.manifest.group_by.value(d))
                .or_default()
                .push(key.clone());
            if let Some(id) = &d.measurement {
                measurements.entry(id).or_default().push(key.clone());
            }
            match d.kind.as_str() {
                "tasks" => rows.queue.push(key.clone()),
                "iterations" | "decisions" => rows.timeline.push(key.clone()),
                _ => {}
            }
        }
        for keys in [&mut rows.queue, &mut rows.timeline] {
            keys.sort_by_key(|key| w.view.documents[key].fields.get("date"));
        }
        rows.unique = unique.len();
        rows.groups = groups.into_iter().map(|(k, v)| (k.to_owned(), v)).collect();
        rows.measurements = measurements
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v))
            .collect();
        rows
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn demo() -> Box<SolutionView> {
        let mut local: Mapping =
            serde_json::from_str(include_str!("../../../docs/examples/solution/local.json"))
                .unwrap();
        for m in local.values_mut() {
            m.path = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("..")
                .join(&m.path);
        }
        Box::new(
            Workspace::load(
                include_str!("../../../docs/examples/solution/research.solution.json").into(),
                &local,
            )
            .unwrap(),
        )
    }
    #[test]
    fn lists_follow_scope_query_and_replaced_workspace() {
        let mut studio = Studio::default();
        studio.install(demo(), false);
        let w = studio.workspace.clone().unwrap();
        let lists = &mut studio.lists;
        for node in ["program", "latency", "replication", "program"] {
            let scope = w.manifest.scope(node);
            for query in ["", "opÓź", "C-0013", ""] {
                let hits = lists.search(&w, node, query);
                assert_eq!(hits, w.view.search(&scope, query));
                let ptr = hits.as_ptr();
                assert_eq!(ptr, lists.search(&w, node, query).as_ptr());
            }
            let rows = lists.dashboard(&w, node, &scope);
            assert_eq!(rows.uses, w.view.search(&scope, "").len());
            assert_eq!(
                rows.uses,
                rows.groups
                    .iter()
                    .map(|(_, keys)| keys.len())
                    .sum::<usize>()
            );
            for (id, keys) in &rows.measurements {
                assert_eq!(
                    *keys,
                    w.view.consumers[id]
                        .iter()
                        .filter(|k| scope.contains(&w.view.documents[*k].node))
                        .cloned()
                        .collect::<Vec<_>>()
                );
            }
        }
        studio.install(demo(), false);
        assert!(studio.lists.dashboard.is_none() && studio.lists.search.is_none());
    }
}
