//! Read-only comparison of one exact document key in two resolved workspaces.
mod retained;

use super::{
    manifest::safe, BTreeMap, BTreeSet, Document, Error, Manifest, Mapping, Projection, Provider,
    Receipt, Result, Role, Workspace,
};
use serde::Serialize;

const MAX_INDEXED_LINES: usize = 32_768;
const MAX_BLOCKS: usize = 12;
const MAX_PREVIEW_LINES: usize = 48;
const MAX_EXCERPT_BYTES: usize = 320;
const MAX_FIELDS: usize = 64;

#[derive(Debug, Serialize)]
pub struct DocumentComparison {
    pub key: String,
    pub sample: Option<String>,
    pub before: DocumentSide,
    pub after: DocumentSide,
    pub markdown: Option<MarkdownDiff>,
    pub fields: Option<FieldDiff>,
    pub sample_comparison: SampleComparison,
}

#[derive(Debug)]
pub struct ReceiptComparison {
    pub session: String,
    pub diff: DocumentComparison,
}

#[derive(Debug, Serialize)]
pub struct DocumentSide {
    pub manifest_hash: String,
    pub location: SourceLocation,
    pub state: DocumentState,
}

#[derive(Debug, Serialize)]
pub struct SourceLocation {
    pub repo: String,
    pub path: String,
    pub provider: Option<Provider>,
    pub revision: Option<String>,
    pub hash: Option<String>,
    pub bytes: Option<u64>,
}

#[derive(Debug, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum DocumentState {
    Present {
        alias: String,
        kind: String,
        measurement: Box<MeasurementState>,
    },
    Absent {
        reason: Absence,
    },
    Unavailable {
        reason: String,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Absence {
    Unbound,
    FileAbsent,
}

#[derive(Debug, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum MeasurementState {
    Unlinked,
    Unavailable {
        key: String,
        source: Option<SourceLocation>,
        reason: String,
    },
    Present {
        key: String,
        source: SourceLocation,
        unit: String,
        threshold: f64,
        sample: Option<ComparedSample>,
    },
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum ComparedSample {
    Absent,
    Null,
    Value { value: f64 },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SampleComparison {
    NotRequested,
    Unavailable,
    DifferentMeasurement,
    DifferentUnit,
    Comparable,
}

#[derive(Debug, Serialize)]
pub struct MarkdownDiff {
    pub changed: bool,
    pub before_bytes: usize,
    pub after_bytes: usize,
    pub before_lines: usize,
    pub after_lines: usize,
    pub common_prefix: usize,
    pub common_suffix: usize,
    pub blocks: Vec<MarkdownBlock>,
    pub omitted_blocks: usize,
    pub truncated: bool,
    pub summary_only: bool,
}

#[derive(Debug, Serialize)]
pub struct MarkdownBlock {
    pub before: LineRange,
    pub after: LineRange,
}

#[derive(Debug, Serialize)]
pub struct LineRange {
    /// One-based line number, including the insertion position for empty spans.
    pub start: usize,
    pub count: usize,
    pub lines: Vec<Excerpt>,
}

#[derive(Debug, Serialize)]
pub struct Excerpt {
    pub text: String,
    pub truncated: bool,
}

#[derive(Debug, Serialize)]
pub struct FieldDiff {
    pub changed: usize,
    pub rows: Vec<FieldChange>,
    pub truncated: bool,
}

#[derive(Debug, Serialize)]
pub struct FieldChange {
    pub name: Excerpt,
    pub before: Option<Excerpt>,
    pub after: Option<Excerpt>,
}

impl Workspace {
    /// Compare a current view to an independently reopened snapshot. Each view
    /// keeps the repository pins and availability of its own receipt.
    pub fn compare_document(
        &self,
        before: &Workspace,
        key: &str,
        sample: Option<&str>,
    ) -> Result<DocumentComparison> {
        compare_document(self.into(), before.into(), key, sample)
    }

    /// Validate one saved receipt and compare the selected document without
    /// mounting its entire retained Folder workspace.
    pub fn compare_document_receipt_with<'a>(
        &self,
        path: &std::path::Path,
        key: &str,
        sample: Option<&str>,
        choose: impl FnOnce(&Receipt) -> Result<&'a Mapping>,
    ) -> Result<ReceiptComparison> {
        let receipt = Receipt::read(path)?;
        let map = choose(&receipt)?;
        let session = receipt.session.clone();
        let diff = if retained::supported(&receipt) {
            let manifest = Manifest::parse(&receipt.manifest)?;
            let view = retained::project(path, &manifest, &receipt, key)?;
            compare_document(
                self.into(),
                ComparisonView {
                    manifest: &manifest,
                    receipt: &receipt,
                    view: &view,
                },
                key,
                sample,
            )?
        } else {
            let prior = Workspace::build(receipt, map, Some(path))?;
            self.compare_document(&prior, key, sample)?
        };
        Ok(ReceiptComparison { session, diff })
    }
}

#[derive(Clone, Copy)]
struct ComparisonView<'a> {
    manifest: &'a Manifest,
    receipt: &'a Receipt,
    view: &'a Projection,
}

impl<'a> From<&'a Workspace> for ComparisonView<'a> {
    fn from(workspace: &'a Workspace) -> Self {
        Self {
            manifest: &workspace.manifest,
            receipt: &workspace.receipt,
            view: &workspace.view,
        }
    }
}

fn compare_document(
    after: ComparisonView<'_>,
    before: ComparisonView<'_>,
    key: &str,
    sample: Option<&str>,
) -> Result<DocumentComparison> {
    if after.manifest.lab_id != before.manifest.lab_id
        || after.manifest.solution_id != before.manifest.solution_id
    {
        return Err(Error("different solution identity".into()));
    }
    let pieces: Vec<_> = key.splitn(4, '/').collect();
    let [lab, node, repo, path] = pieces.as_slice() else {
        return Err(Error(
            "expected an exact scoped Markdown document key".into(),
        ));
    };
    if *lab != after.manifest.lab_id
        || node.is_empty()
        || repo.is_empty()
        || !safe(node)
        || !safe(repo)
        || !safe(path)
        || !path.ends_with(".md")
    {
        return Err(Error(
            "expected an exact scoped Markdown document key".into(),
        ));
    }
    if sample.is_some_and(|id| id.trim().is_empty()) {
        return Err(Error("sample key must not be empty".into()));
    }
    let (before_side, before_doc) = document(before, key, node, repo, path, sample);
    let (after_side, after_doc) = document(after, key, node, repo, path, sample);
    let differences = match (before_doc, after_doc) {
        (Some(before), Some(after)) => (
            Some(markdown(&before.raw, &after.raw)),
            Some(fields(&before.fields, &after.fields)),
        ),
        (Some(before), None) if matches!(after_side.state, DocumentState::Absent { .. }) => (
            Some(markdown(&before.raw, "")),
            Some(fields(&before.fields, &BTreeMap::new())),
        ),
        (None, Some(after)) if matches!(before_side.state, DocumentState::Absent { .. }) => (
            Some(markdown("", &after.raw)),
            Some(fields(&BTreeMap::new(), &after.fields)),
        ),
        _ => (None, None),
    };
    let sample_comparison = compare_sample(sample, &before_side.state, &after_side.state);
    Ok(DocumentComparison {
        key: key.into(),
        sample: sample.map(str::to_owned),
        before: before_side,
        after: after_side,
        markdown: differences.0,
        fields: differences.1,
        sample_comparison,
    })
}

fn location(workspace: ComparisonView<'_>, repo: &str, path: &str) -> SourceLocation {
    let version = workspace.receipt.versions.get(repo);
    let file = version.and_then(|version| version.files.get(path));
    SourceLocation {
        repo: repo.into(),
        path: path.into(),
        provider: version.map(|version| version.provider),
        revision: version.map(|version| version.revision.clone()),
        hash: file.map(|file| file.hash.clone()),
        bytes: file.map(|file| file.bytes),
    }
}

fn document<'a>(
    workspace: ComparisonView<'a>,
    key: &str,
    node: &str,
    repo: &str,
    path: &str,
    sample: Option<&str>,
) -> (DocumentSide, Option<&'a Document>) {
    let location = location(workspace, repo, path);
    let bound = workspace.manifest.uses(repo).any(|(study, binding)| {
        study.id == node && binding.role.records() && binding.relative(path).is_some()
    });
    let mut document = None;
    let state = if !bound {
        DocumentState::Absent {
            reason: Absence::Unbound,
        }
    } else if let Some(reason) = workspace.view.unavailable.get(repo) {
        DocumentState::Unavailable {
            reason: reason.clone(),
        }
    } else if let Some(present) = workspace.view.documents.get(key) {
        document = Some(present);
        DocumentState::Present {
            alias: present.id.clone(),
            kind: present.kind.clone(),
            measurement: Box::new(measurement(workspace, present, sample)),
        }
    } else if location.hash.is_some() {
        DocumentState::Unavailable {
            reason: "document is in the inventory but its text preview is unavailable".into(),
        }
    } else if location.revision.is_some() {
        DocumentState::Absent {
            reason: Absence::FileAbsent,
        }
    } else {
        DocumentState::Unavailable {
            reason: "document source is unavailable".into(),
        }
    };
    (
        DocumentSide {
            manifest_hash: workspace.receipt.manifest_hash.clone(),
            location,
            state,
        },
        document,
    )
}

fn measurement(
    workspace: ComparisonView<'_>,
    document: &Document,
    sample: Option<&str>,
) -> MeasurementState {
    let Some(key) = document.fields.get("measurement") else {
        return MeasurementState::Unlinked;
    };
    let Some((repo, path)) = key
        .split_once('/')
        .filter(|(repo, path)| !repo.is_empty() && safe(path))
    else {
        return MeasurementState::Unavailable {
            key: key.clone(),
            source: None,
            reason: "invalid measurement reference".into(),
        };
    };
    let location = location(workspace, repo, path);
    if let Some(series) = document
        .measurement
        .as_deref()
        .filter(|resolved| *resolved == key)
        .and_then(|resolved| workspace.view.series.get(resolved))
    {
        return MeasurementState::Present {
            key: key.clone(),
            source: location,
            unit: series.unit.clone(),
            threshold: series.threshold,
            sample: sample.map(|id| match series.samples.get(id) {
                Some(Some(value)) => ComparedSample::Value { value: *value },
                Some(None) => ComparedSample::Null,
                None => ComparedSample::Absent,
            }),
        };
    }
    let bound = workspace.manifest.uses(repo).any(|(study, binding)| {
        study.id == document.node && binding.role == Role::Data && binding.relative(path).is_some()
    });
    let reason = if !bound {
        "measurement is outside this study's data bindings"
    } else {
        workspace.view.unavailable.get(repo).map_or_else(
            || {
                if location.hash.is_some() {
                    "measurement data could not be decoded"
                } else {
                    "measurement artifact is unavailable"
                }
            },
            String::as_str,
        )
    };
    MeasurementState::Unavailable {
        key: key.clone(),
        source: Some(location),
        reason: reason.into(),
    }
}

fn compare_sample(
    sample: Option<&str>,
    before: &DocumentState,
    after: &DocumentState,
) -> SampleComparison {
    if sample.is_none() {
        return SampleComparison::NotRequested;
    }
    let (
        DocumentState::Present {
            measurement: before,
            ..
        },
        DocumentState::Present {
            measurement: after, ..
        },
    ) = (before, after)
    else {
        return SampleComparison::Unavailable;
    };
    let (
        MeasurementState::Present {
            key: before_key,
            unit: before_unit,
            sample: before_value,
            ..
        },
        MeasurementState::Present {
            key: after_key,
            unit: after_unit,
            sample: after_value,
            ..
        },
    ) = (before.as_ref(), after.as_ref())
    else {
        return SampleComparison::Unavailable;
    };
    if before_key != after_key {
        SampleComparison::DifferentMeasurement
    } else if before_unit != after_unit {
        SampleComparison::DifferentUnit
    } else if matches!(
        (before_value, after_value),
        (
            Some(ComparedSample::Value { .. }),
            Some(ComparedSample::Value { .. })
        )
    ) {
        SampleComparison::Comparable
    } else {
        SampleComparison::Unavailable
    }
}

fn excerpt(value: &str) -> Excerpt {
    let end = value.floor_char_boundary(value.len().min(MAX_EXCERPT_BYTES));
    Excerpt {
        text: value[..end].into(),
        truncated: end < value.len(),
    }
}

fn fields(before: &BTreeMap<String, String>, after: &BTreeMap<String, String>) -> FieldDiff {
    let names: BTreeSet<_> = before.keys().chain(after.keys()).collect();
    let mut changed = 0;
    let mut rows = Vec::new();
    let mut truncated = false;
    for name in names {
        let old = before.get(name);
        let new = after.get(name);
        if old == new {
            continue;
        }
        changed += 1;
        if rows.len() == MAX_FIELDS {
            truncated = true;
            continue;
        }
        let row = FieldChange {
            name: excerpt(name),
            before: old.map(|text| excerpt(text)),
            after: new.map(|text| excerpt(text)),
        };
        truncated |= row.name.truncated
            || row.before.as_ref().is_some_and(|e| e.truncated)
            || row.after.as_ref().is_some_and(|e| e.truncated);
        rows.push(row);
    }
    FieldDiff {
        changed,
        rows,
        truncated,
    }
}

fn exact_lines(text: &str) -> impl Iterator<Item = &str> {
    text.split_inclusive('\n')
}

fn line_range<'a>(
    start: usize,
    count: usize,
    lines: impl Iterator<Item = &'a str>,
    remaining: &mut usize,
) -> LineRange {
    let lines: Vec<_> = lines.take(*remaining).map(excerpt).collect();
    *remaining -= lines.len();
    LineRange {
        start: start + 1,
        count,
        lines,
    }
}

fn heading(line: &str) -> bool {
    let line = line.trim_start_matches(' ');
    let after = line.trim_start_matches('#');
    let level = line.len() - after.len();
    (1..=6).contains(&level) && after.starts_with([' ', '\t'])
}

fn unique_headings<'a>(lines: &[&'a str]) -> BTreeMap<&'a str, Option<usize>> {
    let mut headings = BTreeMap::new();
    for (index, line) in lines
        .iter()
        .copied()
        .enumerate()
        .filter(|(_, line)| heading(line))
    {
        headings
            .entry(line)
            .and_modify(|index| *index = None)
            .or_insert(Some(index));
    }
    headings
}

fn markdown(before: &str, after: &str) -> MarkdownDiff {
    let before_lines = exact_lines(before).count();
    let after_lines = exact_lines(after).count();
    let mut result = MarkdownDiff {
        changed: before != after,
        before_bytes: before.len(),
        after_bytes: after.len(),
        before_lines,
        after_lines,
        common_prefix: 0,
        common_suffix: 0,
        blocks: Vec::new(),
        omitted_blocks: 0,
        truncated: false,
        summary_only: false,
    };
    if !result.changed {
        result.common_prefix = before_lines;
        return result;
    }
    let (mut before_budget, mut after_budget) = (MAX_PREVIEW_LINES, MAX_PREVIEW_LINES);
    if before_lines.max(after_lines) > MAX_INDEXED_LINES {
        result.summary_only = true;
        result.truncated = true;
        result.blocks.push(MarkdownBlock {
            before: line_range(0, before_lines, exact_lines(before), &mut before_budget),
            after: line_range(0, after_lines, exact_lines(after), &mut after_budget),
        });
        return result;
    }
    let before: Vec<_> = exact_lines(before).collect();
    let after: Vec<_> = exact_lines(after).collect();
    let prefix = before
        .iter()
        .zip(&after)
        .take_while(|(a, b)| a == b)
        .count();
    let suffix = before[prefix..]
        .iter()
        .rev()
        .zip(after[prefix..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    result.common_prefix = prefix;
    result.common_suffix = suffix;
    let before = &before[prefix..before.len() - suffix];
    let after = &after[prefix..after.len() - suffix];
    let old_headings = unique_headings(before);
    let new_headings = unique_headings(after);
    let mut after_pos = 0;
    let mut anchors: Vec<_> = old_headings
        .iter()
        .filter_map(|(line, index)| Some(((*index)?, *new_headings.get(line)?.as_ref()?)))
        .collect();
    anchors.sort_unstable();
    let mut before_pos = 0;
    for (old, new) in anchors.into_iter().chain([(before.len(), after.len())]) {
        if new < after_pos {
            continue;
        }
        let old_lines = &before[before_pos..old];
        let new_lines = &after[after_pos..new];
        if old_lines != new_lines {
            if result.blocks.len() == MAX_BLOCKS {
                result.omitted_blocks += 1;
                result.truncated = true;
            } else {
                let before = line_range(
                    prefix + before_pos,
                    old_lines.len(),
                    old_lines.iter().copied(),
                    &mut before_budget,
                );
                let after = line_range(
                    prefix + after_pos,
                    new_lines.len(),
                    new_lines.iter().copied(),
                    &mut after_budget,
                );
                result.truncated |= [&before, &after].iter().any(|side| {
                    side.count > side.lines.len() || side.lines.iter().any(|line| line.truncated)
                });
                result.blocks.push(MarkdownBlock { before, after });
            }
        }
        before_pos = old + 1;
        after_pos = new + 1;
    }
    result
}
