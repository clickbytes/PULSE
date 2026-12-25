use super::experiment::Experiment;
use super::*;
use crate::{record, relations};

#[derive(Debug, Default, Serialize)]
pub struct Projection {
    pub unavailable: BTreeMap<String, String>,
    pub problems: Vec<String>,
    pub documents: BTreeMap<String, Document>,
    pub series: BTreeMap<String, Series>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub declared_data: BTreeMap<String, data_schema::DeclaredData>,
    pub consumers: BTreeMap<String, Vec<String>>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub experiments: BTreeMap<String, Experiment>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub experiment_problems: BTreeMap<String, String>,
    #[serde(skip)]
    series_stats: BTreeMap<String, SeriesStats>,
    #[serde(skip)]
    ambiguous_aliases: BTreeMap<String, BTreeMap<String, Vec<String>>>,
}
#[derive(Debug, Serialize)]
pub struct Document {
    pub node: String,
    pub repo: String,
    pub path: String,
    pub id: String,
    pub kind: String,
    pub fields: BTreeMap<String, String>,
    pub raw: String,
    pub links: BTreeMap<String, Mention>,
    pub measurement: Option<String>,
}
#[derive(Debug, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Mention {
    Missing,
    Resolved { key: String },
    Ambiguous { candidates: usize },
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Series {
    pub unit: String,
    pub threshold: f64,
    pub samples: BTreeMap<String, Option<f64>>,
}
impl Series {
    pub fn median(&self) -> Option<f64> {
        median(self.samples.values().flatten().copied().collect())
    }
}

fn median(mut values: Vec<f64>) -> Option<f64> {
    let len = values.len();
    if len == 0 {
        return None;
    }
    let (lower, upper, _) = values.select_nth_unstable_by(len / 2, f64::total_cmp);
    if len.is_multiple_of(2) {
        let lower_middle = lower.iter().copied().max_by(f64::total_cmp).unwrap();
        Some(lower_middle.midpoint(*upper))
    } else {
        Some(*upper)
    }
}

/// Read-only presentation index of one imported series, ordered by exact sample ID.
#[derive(Debug)]
pub struct SeriesStats {
    ids: Vec<Box<str>>,
    missing: Vec<usize>,
    pub median: Option<f64>,
    pub magnitude_limit: f64,
}

impl SeriesStats {
    fn new(series: &Series) -> Self {
        let mut ids = Vec::with_capacity(series.samples.len());
        let mut missing = Vec::new();
        let mut values = Vec::new();
        let mut magnitude_limit = series.threshold.abs();
        for (id, value) in &series.samples {
            if let Some(value) = value {
                values.push(*value);
                magnitude_limit = magnitude_limit.max(value.abs());
            } else {
                missing.push(ids.len());
            }
            ids.push(id.as_str().into());
        }
        Self {
            ids,
            missing,
            median: median(values),
            magnitude_limit,
        }
    }

    pub fn count(&self, missing_only: bool) -> usize {
        if missing_only {
            self.missing.len()
        } else {
            self.ids.len()
        }
    }

    pub fn rank(&self, id: &str, missing_only: bool) -> Option<usize> {
        let rank = self.ids.binary_search_by(|key| key.as_ref().cmp(id)).ok()?;
        if missing_only {
            self.missing.binary_search(&rank).ok()
        } else {
            Some(rank)
        }
    }

    pub fn ids(
        &self,
        range: std::ops::Range<usize>,
        missing_only: bool,
    ) -> impl Iterator<Item = &str> {
        let count = self.count(missing_only);
        (range.start.min(count)..range.end.min(count)).map(move |rank| {
            let index = if missing_only {
                self.missing[rank]
            } else {
                rank
            };
            self.ids[index].as_ref()
        })
    }
}
impl Projection {
    pub fn series_with_stats(&self, key: &str) -> Option<(&Series, &SeriesStats)> {
        Some((self.series.get(key)?, self.series_stats.get(key)?))
    }

    pub(super) fn index(&mut self, m: &Manifest, repo: &str, out: source::Readout) {
        self.declared_data
            .extend(data_schema::project(m, repo, &out));
        for reference in m.experiments.iter().filter(|e| e.repo == repo) {
            match Experiment::from_readout(reference, &out) {
                Ok(experiment) => {
                    self.experiments.insert(reference.id.clone(), experiment);
                }
                Err(error) => {
                    self.problems
                        .push(format!("experiment {}: {}", reference.id, error.0));
                    self.experiment_problems
                        .insert(reference.id.clone(), error.0);
                }
            }
        }
        self.problems
            .extend(out.problems.into_iter().map(|p| format!("{repo}/{p}")));
        for (n, b) in m.uses(repo) {
            if b.root != "." && !out.files.keys().any(|p| b.relative(p).is_some()) {
                self.problems
                    .push(format!("{}: {repo}/{} empty or unavailable", n.id, b.root));
            }
            for (path, text) in &out.text {
                let Some(rel) = b.relative(path) else {
                    continue;
                };
                if b.role == Role::Data && path.ends_with(".samples.json") {
                    let key = format!("{repo}/{path}");
                    if self.series.contains_key(&key) {
                        continue;
                    }
                    match decode_series(text) {
                        Some(s) => {
                            self.series_stats.insert(key.clone(), SeriesStats::new(&s));
                            self.series.insert(key, s);
                        }
                        _ => self
                            .problems
                            .push(format!("{key}: invalid samples or missing unit")),
                    }
                }
                if !b.role.records() || !path.ends_with(".md") {
                    continue;
                }
                let key = format!("{}/{}/{repo}/{path}", m.lab_id, n.id);
                let (doc, problem) = decode_document(&n.id, repo, path, rel, text.clone());
                if let Some(problem) = problem {
                    self.problems.push(format!("{key}: {problem}"));
                }
                self.documents.insert(key, doc);
            }
        }
    }
    pub(super) fn resolve(&mut self, m: &Manifest) {
        for reference in &m.experiments {
            if let Some(reason) = self.unavailable.get(&reference.repo) {
                self.experiment_problems
                    .insert(reference.id.clone(), reason.clone());
            }
        }
        let mut aliases: BTreeMap<String, BTreeMap<String, Vec<String>>> = BTreeMap::new();
        for (k, d) in &self.documents {
            aliases
                .entry(d.node.clone())
                .or_default()
                .entry(d.id.clone())
                .or_default()
                .push(k.clone());
        }
        for (k, d) in &mut self.documents {
            let scoped = &aliases[&d.node];
            let targets = &scoped[&d.id];
            if targets.len() > 1 {
                self.problems.push(format!("{k}: ambiguous {}", d.id))
            }
            for alias in relations::bounded_ids(&d.raw) {
                if alias != d.id {
                    let mention = match scoped.get(&alias).map(Vec::as_slice) {
                        None | Some([]) => Mention::Missing,
                        Some([key]) => Mention::Resolved { key: key.clone() },
                        Some(candidates) => Mention::Ambiguous {
                            candidates: candidates.len(),
                        },
                    };
                    d.links.insert(alias, mention);
                }
            }
            if let Some(key) = d.fields.get("measurement") {
                if self.series.contains_key(key) && measurement_bound(m, &d.node, key) {
                    d.measurement = Some(key.clone());
                    self.consumers
                        .entry(key.clone())
                        .or_default()
                        .push(k.clone());
                } else {
                    self.problems
                        .push(format!("{k}: measurement unavailable {key}"))
                }
            }
        }
        for scoped in aliases.values_mut() {
            scoped.retain(|_, targets| targets.len() > 1);
        }
        aliases.retain(|_, scoped| !scoped.is_empty());
        self.ambiguous_aliases = aliases;
    }

    pub fn mention_candidates(&self, study: &str, alias: &str) -> &[String] {
        self.ambiguous_aliases
            .get(study)
            .and_then(|scoped| scoped.get(alias))
            .map_or(&[], Vec::as_slice)
    }
    pub fn search(&self, scope: &BTreeSet<String>, query: &str) -> Vec<String> {
        self.search_while(scope, query, || true).unwrap()
    }

    /// Cancel between documents and discard any partial results.
    pub fn search_while(
        &self,
        scope: &BTreeSet<String>,
        query: &str,
        mut keep_going: impl FnMut() -> bool,
    ) -> Option<Vec<String>> {
        let folded = query.to_lowercase();
        let mut results = Vec::new();
        for (key, doc) in &self.documents {
            if !keep_going() {
                return None;
            }
            if scope.contains(&doc.node)
                && (folded.is_empty()
                    || key.to_lowercase().contains(&folded)
                    || doc.raw.to_lowercase().contains(&folded))
            {
                results.push(key.clone());
            }
        }
        Some(results)
    }
}

pub(super) fn decode_document(
    node: &str,
    repo: &str,
    path: &str,
    relative: &str,
    text: String,
) -> (Document, Option<String>) {
    let parsed = relative.split_once('/').and_then(|(kind, filename)| {
        let alias = filename.strip_suffix(".md").unwrap_or(filename);
        (record::KINDS.contains(&kind) && record::is_id(alias))
            .then(|| record::parse(kind, alias, &text))
    });
    let mut doc = Document {
        node: node.into(),
        repo: repo.into(),
        path: path.into(),
        id: relative.into(),
        kind: "markdown".into(),
        fields: BTreeMap::new(),
        raw: text,
        links: BTreeMap::new(),
        measurement: None,
    };
    let mut problem = None;
    match parsed {
        Some(Ok(record)) => {
            doc.fields = record.fields;
            doc.id = record.id;
            doc.kind = record.dir;
        }
        Some(Err(error)) => problem = Some(error),
        None => {}
    }
    (doc, problem)
}

pub(super) fn decode_series(text: &str) -> Option<Series> {
    serde_json::from_str::<Series>(text)
        .ok()
        .filter(|s| !s.unit.trim().is_empty() && !s.samples.is_empty())
}

pub(super) fn measurement_bound(m: &Manifest, node: &str, key: &str) -> bool {
    key.split_once('/').is_some_and(|(repo, path)| {
        m.uses(repo)
            .any(|(n, b)| n.id == node && b.role == Role::Data && b.relative(path).is_some())
    })
}

#[cfg(test)]
mod search_tests {
    use super::*;

    #[test]
    fn search_keeps_raw_query_whitespace_and_unicode_and_can_discard_partial_results() {
        let mut projection = Projection::default();
        for (key, node, text) in [
            ("a.md", "main", "Pomiary Średniej wartości"),
            ("b.md", "main", "Średniej wartości"),
            ("c.md", "other", "Pomiary Średniej wartości"),
        ] {
            projection.documents.insert(
                key.into(),
                Document {
                    node: node.into(),
                    repo: "claims".into(),
                    path: key.into(),
                    id: key.into(),
                    kind: "claim".into(),
                    fields: Default::default(),
                    raw: text.into(),
                    links: Default::default(),
                    measurement: None,
                },
            );
        }
        let scope = BTreeSet::from(["main".to_string()]);
        let q = " ŚREDNIEJ";
        assert_eq!(projection.search(&scope, q), ["a.md"]);
        assert_eq!(projection.search(&scope, q.trim()), ["a.md", "b.md"]);
        assert_eq!(
            projection.search_while(&scope, q, || true),
            Some(vec!["a.md".into()])
        );
        let mut checks = 0;
        assert_eq!(
            projection.search_while(&scope, q, || {
                checks += 1;
                checks == 1
            }),
            None
        );
        assert_eq!(checks, 2);
    }
}

#[cfg(test)]
mod series_tests {
    use super::*;

    #[test]
    fn median_with_extreme_values_and_missing_samples() {
        let mut series = Series {
            unit: "ms".into(),
            threshold: -20.,
            samples: BTreeMap::from([
                ("low".into(), Some(-f64::MAX)),
                ("high".into(), Some(f64::MAX)),
                ("missing".into(), None),
            ]),
        };
        let stats = SeriesStats::new(&series);
        assert_eq!(series.median(), Some(0.));
        assert_eq!(stats.median, Some(0.));
        assert_eq!(stats.magnitude_limit, f64::MAX);
        series.samples.insert("low".into(), None);
        series.samples.insert("high".into(), None);
        let stats = SeriesStats::new(&series);
        assert_eq!(stats.median, None);
        assert_eq!(stats.count(true), 3);
        assert_eq!(stats.magnitude_limit, 20.);
    }
}
