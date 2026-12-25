use super::experiment::ExperimentRef;
use super::*;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Manifest {
    pub format_version: u32,
    pub framework: String,
    pub lab_id: String,
    pub solution_id: String,
    pub entry: String,
    pub repositories: Vec<Repository>,
    pub nodes: Vec<Node>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub experiments: Vec<ExperimentRef>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub widgets: Vec<Widget>,
    #[serde(default)]
    pub group_by: GroupBy,
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GroupBy {
    #[default]
    Kind,
    Status,
    Author,
    Repository,
}
impl GroupBy {
    pub fn value(self, doc: &Document) -> &str {
        match self {
            Self::Kind => &doc.kind,
            Self::Repository => &doc.repo,
            Self::Author => doc.fields.get("author").map(String::as_str).unwrap_or("—"),
            Self::Status => doc.fields.get("status").map(String::as_str).unwrap_or("—"),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Widget {
    Overview,
    Measurements,
    Dependencies,
    Timeline,
    Queue,
    Changes,
}
impl Widget {
    pub const ALL: [Self; 6] = [
        Self::Overview,
        Self::Measurements,
        Self::Dependencies,
        Self::Timeline,
        Self::Queue,
        Self::Changes,
    ];
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Repository {
    pub id: String,
    pub name: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Node {
    pub id: String,
    pub name: String,
    pub kind: Kind,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bindings: Vec<Binding>,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Group,
    Research,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Binding {
    pub repo: String,
    pub role: Role,
    pub root: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Main,
    Records,
    Code,
    Data,
    Reference,
}
impl Role {
    pub fn records(self) -> bool {
        matches!(self, Self::Main | Self::Records)
    }
}
impl Binding {
    pub fn relative<'a>(&self, path: &'a str) -> Option<&'a str> {
        if self.root == "." {
            Some(path)
        } else {
            path.strip_prefix(&self.root)?.strip_prefix('/')
        }
    }
}
fn id(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_-.".contains(&c))
        && s != "."
        && s != ".."
}
/// A short name is one non-blank line; a summary, when written, is not blank.
fn worded(name: &Option<String>, summary: &Option<String>) -> bool {
    name.as_ref()
        .is_none_or(|name| !name.trim().is_empty() && !name.contains(['\n', '\r']))
        && summary
            .as_ref()
            .is_none_or(|summary| !summary.trim().is_empty())
}

pub(super) fn safe(path: &str) -> bool {
    path.split('/').all(|c| {
        !c.is_empty()
            && !c.ends_with(['.', ' '])
            && !c.eq_ignore_ascii_case(".git")
            && !c.contains([':', '\\', '\0'])
            && !c.chars().any(char::is_control)
    })
}
impl Manifest {
    pub fn parse(raw: &str) -> Result<Self> {
        let obj: serde_json::Value = serde_json::from_str(raw)?;
        if obj["formatVersion"] != 1 {
            return Err(Error("formatVersion: expected 1".into()));
        }
        let m: Self = serde_json::from_str(raw)?;
        m.validate()?;
        Ok(m)
    }
    pub fn validate(&self) -> Result<()> {
        if self.format_version != 1
            || self.framework != "research-boilerplate"
            || !id(&self.lab_id)
            || !id(&self.solution_id)
        {
            return Err(Error(
                "invalid formatVersion, framework, labId or solutionId".into(),
            ));
        }
        if self.widgets.iter().collect::<BTreeSet<_>>().len() != self.widgets.len() {
            return Err(Error("widgets: duplicate".into()));
        }
        let mut repos = BTreeSet::new();
        for r in &self.repositories {
            if !id(&r.id) || !repos.insert(&r.id) || r.name.trim().is_empty() {
                return Err(Error(format!(
                    "repositories: duplicate or invalid id/name {}",
                    r.id
                )));
            }
        }
        let mut nodes = BTreeMap::new();
        for n in &self.nodes {
            let fail = |s: &str| Error(format!("nodes.{}: {s}", n.id));
            if !id(&n.id) || nodes.insert(n.id.as_str(), n).is_some() || n.name.trim().is_empty() {
                return Err(fail("duplicate or invalid id/name"));
            }
            match n.kind {
                Kind::Group if n.children.is_empty() || !n.bindings.is_empty() => {
                    return Err(fail("group requires children and no bindings"))
                }
                Kind::Research
                    if n.bindings.iter().filter(|b| b.role == Role::Main).count() != 1 =>
                {
                    return Err(fail("bindings require exactly one main"))
                }
                _ => {}
            }
            if n.children.iter().collect::<BTreeSet<_>>().len() != n.children.len() {
                return Err(fail("duplicate children"));
            }
            for (i, b) in n.bindings.iter().enumerate() {
                if !repos.contains(&b.repo) {
                    return Err(fail(&format!("bindings[{i}].repo unknown {}", b.repo)));
                }
                if b.root != "." && !safe(&b.root) {
                    return Err(fail(&format!("bindings[{i}].root unsafe {}", b.root)));
                }
                for a in &n.bindings[..i] {
                    if a.repo != b.repo {
                        continue;
                    }
                    let ar = a.root.to_lowercase();
                    let br = b.root.to_lowercase();
                    if (a.role == b.role && ar == br)
                        || (a.role.records()
                            && b.role.records()
                            && (ar == "."
                                || br == "."
                                || Path::new(&ar).starts_with(&br)
                                || Path::new(&br).starts_with(&ar)))
                    {
                        return Err(fail("duplicate or overlapping bindings"));
                    }
                }
            }
        }
        let mut experiments = BTreeSet::new();
        let bundle_paths: BTreeSet<_> = self
            .experiments
            .iter()
            .flat_map(|e| [(&e.repo, &e.manifest), (&e.repo, &e.dataset)])
            .collect();
        for experiment in &self.experiments {
            let fail = |message: &str| Error(format!("experiments.{}: {message}", experiment.id));
            if !id(&experiment.id) || !experiments.insert(&experiment.id) {
                return Err(fail("duplicate or invalid id"));
            }
            let study = nodes
                .get(experiment.node.as_str())
                .filter(|node| node.kind == Kind::Research)
                .ok_or_else(|| fail("node must name a research study"))?;
            if !safe(&experiment.manifest)
                || !experiment.manifest.ends_with(".json")
                || !safe(&experiment.dataset)
                || !experiment.dataset.ends_with(".csv")
            {
                return Err(fail("expected safe JSON manifest and CSV dataset paths"));
            }
            if !study.bindings.iter().any(|binding| {
                binding.repo == experiment.repo
                    && binding.role == Role::Data
                    && binding.relative(&experiment.manifest).is_some()
                    && binding.relative(&experiment.dataset).is_some()
            }) {
                return Err(fail(
                    "both artifacts must belong to one Data binding of the study",
                ));
            }
            if let Some(history) = &experiment.history {
                history.validate().map_err(|error| fail(&error.0))?;
                if bundle_paths.contains(&(&experiment.repo, &history.path)) {
                    return Err(fail("history path must be distinct from bundle artifacts"));
                }
                if !study.bindings.iter().any(|binding| {
                    binding.repo == experiment.repo
                        && binding.role == Role::Data
                        && binding.relative(&experiment.manifest).is_some()
                        && binding.relative(&experiment.dataset).is_some()
                        && binding.relative(&history.path).is_some()
                }) {
                    return Err(fail("history and bundle must belong to one Data binding"));
                }
            }
            if !worded(&experiment.name, &experiment.summary) {
                return Err(fail(
                    "experiment name must be one line and a summary not blank",
                ));
            }
            if experiment.claim.as_ref().is_some_and(|claim| {
                claim.revision < 0
                    || claim.name.is_none() && claim.summary.is_none()
                    || !worded(&claim.name, &claim.summary)
            }) {
                return Err(fail(
                    "claim words need a nonnegative revision and a one-line name or a summary",
                ));
            }
            if experiment
                .runs
                .values()
                .chain(experiment.results.values())
                .chain(&experiment.data)
                .any(|words| {
                    words.name.is_none() && words.summary.is_none()
                        || !worded(&words.name, &words.summary)
                })
            {
                return Err(fail(
                    "run, result and data set words need a one-line name or a summary",
                ));
            }
            if let Some(note) = &experiment.lineage {
                if note.question.is_none() && note.protocol.is_none() {
                    return Err(fail("lineage needs an authored question or protocol"));
                }
                if note
                    .question
                    .as_ref()
                    .is_some_and(|question| !id(&question.id) || question.text.trim().is_empty())
                {
                    return Err(fail("lineage question needs a valid id and text"));
                }
                if note
                    .question
                    .as_ref()
                    .is_some_and(|question| !worded(&question.name, &question.summary))
                {
                    return Err(fail(
                        "question name must be one line and a summary not blank",
                    ));
                }
                if note.protocol.as_ref().is_some_and(|protocol| {
                    !id(&protocol.id)
                        || protocol.revision < 0
                        || protocol.description.trim().is_empty()
                }) {
                    return Err(fail(
                        "lineage protocol needs a valid id, nonnegative revision and description",
                    ));
                }
            }
        }
        let mut done = BTreeSet::new();
        let mut path = Vec::new();
        let mut stack = vec![(self.entry.as_str(), false)];
        while let Some((key, end)) = stack.pop() {
            if end {
                path.pop();
                done.insert(key);
                continue;
            }
            if done.contains(key) {
                continue;
            }
            let n = nodes
                .get(key)
                .ok_or_else(|| Error(format!("entry/children: unknown {key} under {path:?}")))?;
            if path.contains(&key) {
                path.push(key);
                return Err(Error(format!("children cycle: {}", path.join(" -> "))));
            }
            path.push(key);
            stack.push((key, true));
            stack.extend(n.children.iter().map(|k| (k.as_str(), false)));
        }
        if let Some(k) = nodes.keys().find(|k| !done.contains(**k)) {
            return Err(Error(format!("nodes: unreachable {k}")));
        }
        Ok(())
    }
    pub fn scope(&self, entry: &str) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        let mut queue = vec![entry.to_owned()];
        while let Some(k) = queue.pop() {
            if out.insert(k.clone()) {
                if let Some(n) = self.nodes.iter().find(|n| n.id == k) {
                    queue.extend(n.children.iter().cloned())
                }
            }
        }
        out
    }
    pub fn uses<'a>(&'a self, repo: &'a str) -> impl Iterator<Item = (&'a Node, &'a Binding)> + 'a {
        self.nodes
            .iter()
            .flat_map(|n| n.bindings.iter().map(move |b| (n, b)))
            .filter(move |(_, b)| b.repo == repo)
    }
}
