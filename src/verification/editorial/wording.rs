//! Compare an assessed claim with a user-selected retained snapshot.
use super::{EditorialClaim, EditorialScope, Error, FrozenInput, Result, Workspace};
use crate::{
    record,
    solution::{digest, Manifest, Mapping},
};
use std::path::Path;

#[derive(Debug)]
pub struct ClaimComparison {
    pub session: String,
    pub manifest_hash: String,
    pub selected: ClaimWording,
    pub assessed: ClaimWording,
    pub reused_claim_revision: bool,
}

#[derive(Debug)]
pub struct ClaimWording {
    pub statement: String,
    pub scope: ScopeWording,
    pub source: FrozenInput,
    pub claim_revision: Option<i64>,
}

#[derive(Debug, Eq, PartialEq)]
pub enum ScopeWording {
    Explicit(String),
    Absent,
    Ambiguous,
    Unavailable,
    NotRepresented,
}

/// Read only retained bytes. The selected receipt supplies a comparison
/// counterpart, with no ancestry claim about the assessed revision.
pub fn compare(
    workspace: &Workspace,
    scope: &EditorialScope,
    claim: &EditorialClaim,
    receipt: &Path,
) -> Result<ClaimComparison> {
    scope.validate()?;
    if *scope != EditorialScope::from_workspace(workspace) {
        return Err(Error(
            "assessed claim has a different solution scope".into(),
        ));
    }
    let empty = Mapping::default();
    let prior = Workspace::reopen_with(receipt, |r| {
        if !r.retained {
            return Err(Error("claim comparison requires a retained receipt".into()));
        }
        let manifest = Manifest::parse(&r.manifest)?;
        if manifest.lab_id != scope.lab || manifest.solution_id != scope.solution {
            return Err(Error(
                "comparison receipt has a different solution scope".into(),
            ));
        }
        Ok(&empty)
    })?;
    let (selected, assessed) = match claim {
        EditorialClaim::Document {
            key,
            alias,
            source,
            statement,
        } => {
            let mut parts = key.splitn(4, '/');
            if parts.next() != Some(&scope.lab)
                || parts.next().is_none_or(str::is_empty)
                || parts.next() != Some(&source.repository)
                || parts.next() != Some(&source.path)
                || source
                    .path
                    .rsplit('/')
                    .next()
                    .and_then(|name| name.strip_suffix(".md"))
                    != Some(alias)
            {
                return Err(Error("invalid assessed document identity".into()));
            }
            let selected_source = pin(&prior, &source.repository, &source.path)
                .ok_or_else(|| Error("selected claim source unavailable".into()))?;
            let selected_record = document(&prior, key, &selected_source).ok_or_else(|| {
                Error("selected exact claim document absent or unavailable".into())
            })?;
            let selected_statement = selected_record
                .statement()
                .filter(|text| !text.is_empty())
                .ok_or_else(|| Error("selected claim has no Statement".into()))?;
            let assessed_record =
                document(workspace, key, source).or_else(|| document(&prior, key, source));
            let assessed_scope = match assessed_record {
                Some(record) => {
                    if record.statement().as_ref() != Some(statement) {
                        return Err(Error("assessed Statement differs from exact source".into()));
                    }
                    explicit_scope(&record.body)
                }
                None => ScopeWording::Unavailable,
            };
            (
                ClaimWording {
                    statement: selected_statement,
                    scope: explicit_scope(&selected_record.body),
                    source: selected_source,
                    claim_revision: None,
                },
                ClaimWording {
                    statement: statement.clone(),
                    scope: assessed_scope,
                    source: source.clone(),
                    claim_revision: None,
                },
            )
        }
        EditorialClaim::Experiment {
            experiment,
            node,
            bundle_lab,
            bundle_project,
            claim,
            source,
            statement,
        } => {
            let e = prior
                .view
                .experiments
                .get(experiment)
                .filter(|e| {
                    e.node == *node
                        && e.repo == source.repository
                        && e.manifest.path == source.path
                        && e.evaluation.scope.lab == *bundle_lab
                        && e.evaluation.scope.project == *bundle_project
                        && e.evaluation.claim.alias == claim.alias
                })
                .ok_or_else(|| {
                    Error("selected exact experiment claim absent or unavailable".into())
                })?;
            let selected_source = pin(&prior, &e.repo, &e.manifest.path)
                .filter(|pin| pin.hash == e.manifest.hash)
                .ok_or_else(|| Error("selected experiment claim source unavailable".into()))?;
            let wording = |statement: String, source, revision| ClaimWording {
                statement,
                scope: ScopeWording::NotRepresented,
                source,
                claim_revision: Some(revision),
            };
            (
                wording(
                    e.evaluation.claim.text.clone(),
                    selected_source,
                    e.evaluation.claim.revision,
                ),
                wording(statement.clone(), source.clone(), claim.revision),
            )
        }
    };
    Ok(ClaimComparison {
        session: prior.receipt.session,
        manifest_hash: prior.receipt.manifest_hash,
        reused_claim_revision: selected.claim_revision.is_some()
            && selected.claim_revision == assessed.claim_revision
            && selected.statement != assessed.statement,
        selected,
        assessed,
    })
}

fn pin(workspace: &Workspace, repository: &str, path: &str) -> Option<FrozenInput> {
    if workspace.view.unavailable.contains_key(repository) {
        return None;
    }
    let version = workspace.receipt.versions.get(repository)?;
    let stamp = version.files.get(path)?;
    Some(FrozenInput {
        repository: repository.into(),
        path: path.into(),
        revision: version.revision.clone(),
        hash: stamp.hash.clone(),
        bytes: stamp.bytes,
    })
}

fn document(workspace: &Workspace, key: &str, source: &FrozenInput) -> Option<record::Record> {
    let doc = workspace.view.documents.get(key)?;
    if doc.repo != source.repository
        || doc.path != source.path
        || doc.kind != "claims"
        || pin(workspace, &doc.repo, &doc.path).as_ref() != Some(source)
        || doc.raw.len() as u64 != source.bytes
        || digest(doc.raw.as_bytes()) != source.hash
    {
        return None;
    }
    record::parse("claims", &doc.id, &doc.raw).ok()
}

fn explicit_scope(body: &str) -> ScopeWording {
    let mut fence = None;
    let mut section = None;
    let mut collecting = false;
    for line in body.lines() {
        let content = line.trim_start_matches(' ');
        let indent = line.len() - content.len();
        if let Some((marker, width)) = fence {
            let count = content.bytes().take_while(|&b| b == marker).count();
            if indent <= 3 && count >= width && content[count..].trim().is_empty() {
                fence = None;
            }
        } else if indent <= 3 {
            let marker = content.as_bytes().first().copied();
            if let Some(marker @ (b'`' | b'~')) = marker {
                let count = content.bytes().take_while(|&b| b == marker).count();
                if count >= 3 && (marker == b'~' || !content[count..].contains('`')) {
                    fence = Some((marker, count));
                }
            } else if content.trim_end() == "## Scope" {
                if section.is_some() {
                    return ScopeWording::Ambiguous;
                }
                section = Some(String::new());
                collecting = true;
                continue;
            } else if content.starts_with("# ") || content.starts_with("## ") {
                collecting = false;
            }
        }
        if collecting {
            if let Some(text) = &mut section {
                text.push_str(line);
                text.push('\n');
            }
        }
    }
    section.map_or(ScopeWording::Absent, |text| {
        ScopeWording::Explicit(text.trim().to_owned())
    })
}
