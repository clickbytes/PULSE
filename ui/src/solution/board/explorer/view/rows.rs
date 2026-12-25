use super::*;
use std::{collections::HashMap, ops::Range};

#[cfg(test)]
mod tests;

const DEFAULT_DEPTH: u8 = 4;
type NodeId = *const Node;

pub(super) struct Row<'a> {
    pub key: RowKey,
    pub node: &'a Node,
    pub open: bool,
}

struct Branch<'a> {
    children: Vec<(&'a TreeTarget, usize)>,
    open: Option<bool>,
}

impl Branch<'_> {
    fn new() -> Self {
        Self {
            children: Vec::new(),
            open: None,
        }
    }

    fn child(&self, target: &TreeTarget) -> Option<usize> {
        self.children
            .iter()
            .find_map(|(held, id)| (*held == target).then_some(*id))
    }
}

// Subtrees with no occurrence-specific override share an index entry. Only the
// path to an explicit toggle can add an entry for a shared subtree.
fn branches(overrides: &[(RowKey, bool)]) -> Vec<Branch<'_>> {
    let mut branches = vec![Branch::new()];
    for (row, open) in overrides {
        let mut branch = 0;
        for target in &row.0 {
            branch = if let Some(child) = branches[branch].child(target) {
                child
            } else {
                let child = branches.len();
                branches[branch].children.push((target, child));
                branches.push(Branch::new());
                child
            };
        }
        branches[branch].open = Some(*open);
    }
    branches
}

struct Policy<'a> {
    overrides: Vec<Branch<'a>>,
    collapse_all: bool,
    matching: Option<HashMap<NodeId, bool>>,
    /// The projects that start unfolded.
    current: Vec<&'a TreeTarget>,
}

#[derive(Clone, Copy)]
struct Occurrence<'a> {
    node: &'a Arc<Node>,
    branch: Option<usize>,
    depth: u8,
}

impl Occurrence<'_> {
    fn key(self) -> (NodeId, Option<usize>, u8) {
        (Arc::as_ptr(self.node), self.branch, self.depth)
    }
}

impl Policy<'_> {
    fn occurrence<'a>(
        &self,
        node: &'a Arc<Node>,
        parent_depth: u8,
        parent_branch: Option<usize>,
    ) -> Option<Occurrence<'a>> {
        let depth = match &self.matching {
            Some(matching) if !matching[&Arc::as_ptr(node)] => return None,
            Some(_) => 0,
            None => (parent_depth + 1).min(DEFAULT_DEPTH + 1),
        };
        let branch = parent_branch.and_then(|id| self.overrides[id].child(&node.target));
        Some(Occurrence {
            node,
            branch,
            depth,
        })
    }

    fn open(&self, occurrence: Occurrence<'_>) -> bool {
        if let Some(open) = occurrence.branch.and_then(|id| self.overrides[id].open) {
            return open;
        }
        self.matching.is_some()
            || (!self.collapse_all
                && match &occurrence.node.target {
                    // Only the projects of the open page start unfolded, as in the mockup's
                    // first view.
                    target @ TreeTarget::Study(_) => self.current.contains(&target),
                    TreeTarget::Group(..) => occurrence.depth <= DEFAULT_DEPTH,
                    TreeTarget::Binding(..) => true,
                    _ => false,
                })
    }
}

struct Entry {
    node: Arc<Node>,
    children: Vec<Child>,
    count: usize,
}

#[derive(Clone, Copy)]
struct Child {
    index: usize,
    /// Offset from the start of the parent (the parent itself occupies its first row).
    start: usize,
}

pub(super) struct VisibleRows {
    entries: Vec<Entry>,
    roots: Vec<Child>,
    count: usize,
}

impl VisibleRows {
    pub fn new(roots: &[Arc<Node>], l: Lang, view: &View) -> Self {
        let filter = view.filter.to_lowercase();
        let terms: Vec<_> = filter.split_whitespace().collect();
        let is_project = |target: &&TreeTarget| matches!(target, TreeTarget::Study(_));
        let current: Vec<&TreeTarget> = match view.current.as_ref().or(view.home.as_ref()) {
            Some(row) => row.0.iter().filter(is_project).collect(),
            // Before any page is open the first project is the one to read.
            None => roots
                .iter()
                .map(|node| &node.target)
                .filter(is_project)
                .take(1)
                .collect(),
        };
        let policy = Policy {
            overrides: branches(&view.branches),
            collapse_all: view.collapse_all,
            matching: (!terms.is_empty())
                .then(|| matches_subtree(roots, |node| matches_filter(node, l, &terms))),
            current,
        };
        let root_occurrences: Vec<_> = roots
            .iter()
            .filter_map(|node| policy.occurrence(node, 0, Some(0)))
            .collect();
        let mut stack: Vec<_> = root_occurrences
            .iter()
            .rev()
            .map(|&item| (item, false))
            .collect();
        let mut indexed = HashMap::new();
        let mut entries = Vec::new();
        while let Some((item, ready)) = stack.pop() {
            if indexed.contains_key(&item.key()) {
                continue;
            }
            let children = || {
                item.node
                    .children
                    .iter()
                    .filter_map(|child| policy.occurrence(child, item.depth, item.branch))
            };
            let open = policy.open(item) && !item.node.children.is_empty();
            if open && !ready {
                stack.push((item, true));
                stack.extend(children().rev().map(|child| (child, false)));
                continue;
            }
            let (children, count) = if open {
                let indices = children().map(|child| indexed[&child.key()]);
                ranked_children(indices, &entries, 1)
            } else {
                (Vec::new(), 1)
            };
            indexed.insert(item.key(), entries.len());
            entries.push(Entry {
                node: Arc::clone(item.node),
                children,
                count,
            });
        }
        let (roots, count) = ranked_children(
            root_occurrences.iter().map(|item| indexed[&item.key()]),
            &entries,
            0,
        );
        Self {
            entries,
            roots,
            count,
        }
    }

    pub fn len(&self) -> usize {
        self.count
    }

    pub fn get(&self, mut index: usize) -> Option<Row<'_>> {
        if index >= self.count {
            return None;
        }
        let mut siblings = self.roots.as_slice();
        let mut path = Vec::new();
        loop {
            let pos = siblings
                .partition_point(|child| child.start <= index)
                .checked_sub(1)?;
            let child = siblings[pos];
            let entry = &self.entries[child.index];
            path.push(entry.node.target.clone());
            index -= child.start;
            if index == 0 {
                return Some(Row {
                    key: RowKey(path),
                    node: &entry.node,
                    open: !entry.children.is_empty(),
                });
            }
            siblings = &entry.children;
        }
    }

    pub fn rank(&self, row: &RowKey) -> Option<usize> {
        let mut siblings = self.roots.as_slice();
        let mut rank: usize = 0;
        for target in &row.0 {
            let child = siblings
                .iter()
                .find(|child| &self.entries[child.index].node.target == target)?;
            rank = rank.saturating_add(child.start);
            siblings = &self.entries[child.index].children;
        }
        (!row.0.is_empty() && rank < self.count).then_some(rank)
    }

    pub fn find(
        &self,
        start: usize,
        wraps: bool,
        predicate: impl Fn(&Node) -> bool,
    ) -> Option<usize> {
        // Entries are in postorder. Mark searchable subtrees once, even when the
        // same subtree is reachable through a large number of occurrence paths.
        let mut matching: Vec<(bool, bool)> = Vec::with_capacity(self.entries.len());
        for entry in &self.entries {
            let own = predicate(&entry.node);
            let below = own || entry.children.iter().any(|child| matching[child.index].1);
            matching.push((own, below));
        }
        self.find_in(start..self.count, &matching).or_else(|| {
            if wraps {
                self.find_in(0..start, &matching)
            } else {
                None
            }
        })
    }

    fn find_in(&self, range: Range<usize>, matching: &[(bool, bool)]) -> Option<usize> {
        let mut stack = Vec::new();
        self.push_matching(&mut stack, &self.roots, 0, &range, matching);
        while let Some((index, rank)) = stack.pop() {
            if matching[index].0 && range.contains(&rank) {
                return Some(rank);
            }
            self.push_matching(
                &mut stack,
                &self.entries[index].children,
                rank,
                &range,
                matching,
            );
        }
        None
    }

    fn push_matching(
        &self,
        stack: &mut Vec<(usize, usize)>,
        children: &[Child],
        parent: usize,
        range: &Range<usize>,
        matching: &[(bool, bool)],
    ) {
        stack.extend(children.iter().rev().filter_map(|child| {
            let start = parent.saturating_add(child.start);
            let end = start.saturating_add(self.entries[child.index].count);
            (matching[child.index].1 && start < range.end && range.start < end)
                .then_some((child.index, start))
        }));
    }
}

fn ranked_children(
    children: impl Iterator<Item = usize>,
    entries: &[Entry],
    mut start: usize,
) -> (Vec<Child>, usize) {
    let children = children
        .map(|index| {
            let child = Child { index, start };
            start = start.saturating_add(entries[index].count);
            child
        })
        .collect();
    (children, start)
}

fn matches_subtree(
    roots: &[Arc<Node>],
    predicate: impl Fn(&Node) -> bool,
) -> HashMap<NodeId, bool> {
    let mut matched = HashMap::new();
    let mut stack: Vec<_> = roots.iter().rev().map(|node| (node, false)).collect();
    while let Some((node, ready)) = stack.pop() {
        let id = Arc::as_ptr(node);
        if matched.contains_key(&id) {
            continue;
        }
        if !ready && !node.children.is_empty() {
            stack.push((node, true));
            stack.extend(node.children.iter().rev().map(|child| (child, false)));
        } else {
            matched.insert(
                id,
                predicate(node)
                    || node
                        .children
                        .iter()
                        .any(|child| matched[&Arc::as_ptr(child)]),
            );
        }
    }
    matched
}

fn searchable_identity(target: &TreeTarget) -> &str {
    match target {
        TreeTarget::Study(id)
        | TreeTarget::Document(id)
        | TreeTarget::Question(id)
        | TreeTarget::Experiment(id)
        | TreeTarget::Dataset(id)
        | TreeTarget::DeclaredData(_, id) => id,
        TreeTarget::Binding(_, _, path)
        | TreeTarget::Directory(_, _, path)
        | TreeTarget::File(_, _, path) => path,
        _ => "",
    }
}

fn matches_filter(node: &Node, l: Lang, terms: &[&str]) -> bool {
    let label = node.label(l).to_lowercase();
    let summary = node.summary.as_deref().unwrap_or_default().to_lowercase();
    let id = searchable_identity(&node.target).to_lowercase();
    let code = node.code.as_deref().unwrap_or_default().to_lowercase();
    terms.iter().all(|term| {
        label.contains(term) || summary.contains(term) || id.contains(term) || code.contains(term)
    })
}

pub(super) fn starts_with(node: &Node, l: Lang, query: &str) -> bool {
    if node.label(l).to_lowercase().starts_with(query)
        || node
            .code
            .as_ref()
            .is_some_and(|code| code.to_lowercase().starts_with(query))
    {
        return true;
    }
    let id = searchable_identity(&node.target);
    id.rsplit('/')
        .next()
        .is_some_and(|alias| alias.to_lowercase().starts_with(query))
}

fn node_at_path<'a>(roots: &'a [Arc<Node>], path: &RowKey) -> Option<&'a Arc<Node>> {
    let mut siblings = roots;
    let mut at = None;
    for target in &path.0 {
        let child = siblings.iter().find(|node| &node.target == target)?;
        siblings = &child.children;
        at = Some(child);
    }
    at
}

pub(super) fn passes_filter(roots: &[Arc<Node>], row: &RowKey, l: Lang, query: &str) -> bool {
    let query = query.to_lowercase();
    let terms: Vec<_> = query.split_whitespace().collect();
    if terms.is_empty() {
        return true;
    }
    node_at_path(roots, row).is_some_and(|node| {
        matches_filter(node, l, &terms)
            || matches_subtree(std::slice::from_ref(node), |node| {
                matches_filter(node, l, &terms)
            })[&Arc::as_ptr(node)]
    })
}

pub(super) fn locate(
    roots: &[Arc<Node>],
    target: &TreeTarget,
    preferred: Option<&RowKey>,
) -> Option<RowKey> {
    if let Some(path) = preferred {
        if path.0.last() == Some(target) && node_at_path(roots, path).is_some() {
            return Some(path.clone());
        }
    }
    let matching = matches_subtree(roots, |node| &node.target == target);
    let mut path = RowKey::default();
    let mut siblings = roots;
    loop {
        let preferred_child = preferred
            .filter(|key| key.0.starts_with(&path.0))
            .and_then(|key| key.0.get(path.0.len()));
        let node = siblings
            .iter()
            .find(|node| preferred_child == Some(&node.target) && matching[&Arc::as_ptr(node)])
            .or_else(|| siblings.iter().find(|node| matching[&Arc::as_ptr(node)]))?;
        path.0.push(node.target.clone());
        if &node.target == target {
            return Some(path);
        }
        siblings = &node.children;
    }
}
