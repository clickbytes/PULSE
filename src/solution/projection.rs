use super::*;
use crate::{record, relations};

#[derive(Debug, Default, Serialize)]
pub struct Projection {
    pub unavailable: BTreeMap<String, String>,
    pub problems: Vec<String>,
    pub documents: BTreeMap<String, Document>,
    pub series: BTreeMap<String, Series>,
    pub consumers: BTreeMap<String, Vec<String>>,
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
        let mut values: Vec<_> = self.samples.values().filter_map(|x| *x).collect();
        values.sort_by(f64::total_cmp);
        let n = values.len();
        (n > 0).then(|| values[(n - 1) / 2].midpoint(values[n / 2]))
    }
}
impl Projection {
    pub(super) fn index(&mut self, m: &Manifest, repo: &str, out: source::Readout) {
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
                    match serde_json::from_str::<Series>(text) {
                        Ok(s) if !s.unit.trim().is_empty() && !s.samples.is_empty() => {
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
                let mut doc = Document {
                    node: n.id.clone(),
                    repo: repo.into(),
                    path: path.clone(),
                    id: rel.into(),
                    kind: "markdown".into(),
                    fields: BTreeMap::new(),
                    raw: text.clone(),
                    links: BTreeMap::new(),
                    measurement: None,
                };
                if let Some((kind, filename)) = rel.split_once('/') {
                    let alias = filename.strip_suffix(".md").unwrap_or(filename);
                    if record::KINDS.contains(&kind) && record::is_id(alias) {
                        match record::parse(kind, alias, text) {
                            Ok(r) => {
                                doc.fields = r.fields;
                                doc.id = r.id;
                                doc.kind = r.dir;
                            }
                            Err(e) => self.problems.push(format!("{key}: {e}")),
                        }
                    }
                }
                self.documents.insert(key, doc);
            }
        }
    }
    pub(super) fn resolve(&mut self, m: &Manifest) {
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
                if self.series.contains_key(key)
                    && key.split_once('/').is_some_and(|(repo, path)| {
                        m.uses(repo).any(|(n, b)| {
                            n.id == d.node && b.role == Role::Data && b.relative(path).is_some()
                        })
                    })
                {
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
        let q = query.to_lowercase();
        self.documents
            .iter()
            .filter(|(k, d)| {
                scope.contains(&d.node)
                    && (q.is_empty()
                        || k.to_lowercase().contains(&q)
                        || d.raw.to_lowercase().contains(&q))
            })
            .map(|(k, _)| k.clone())
            .collect()
    }
}
