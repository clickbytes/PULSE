use pulse::{
    solution::{ExperimentRevision, Local, Mapping, Provider, Workspace},
    verification::{
        editorial::{
            wording::{compare, ScopeWording},
            EditorialClaim, EditorialScope,
        },
        FrozenInput,
    },
};
use serde_json::{json, Value};
use std::{fs, path::Path};

const SOLUTION: &str = include_str!("../docs/examples/solution/research.solution.json");
const EXPERIMENTS: &str = include_str!("../docs/examples/experiments/research.solution.json");
const KEY: &str = "lab-01/latency/papers/claims/C-0013.md";
const FILE: &str = "claims/C-0013.md";

fn mapping(root: &Path, id: &str) -> Mapping {
    let path = root.join(id);
    fs::create_dir_all(&path).unwrap();
    Mapping::from([(
        id.into(),
        Local {
            provider: Provider::Folder,
            path,
        },
    )])
}

fn stamp(workspace: &Workspace, repository: &str, path: &str) -> FrozenInput {
    let repo = &workspace.receipt.versions[repository];
    let file = &repo.files[path];
    FrozenInput {
        repository: repository.into(),
        path: path.into(),
        revision: repo.revision.clone(),
        hash: file.hash.clone(),
        bytes: file.bytes,
    }
}

fn document(path: &Path, statement: &str, body: &str) {
    fs::write(
        path,
        format!("---\nid: C-0013\n---\n## Statement\n{statement}\n{body}"),
    )
    .unwrap();
}

#[test]
fn document_reports_exact_peer_scope_without_substituting_a_mounted_or_archived_revision() {
    let temp = tempfile::tempdir().unwrap();
    let map = mapping(temp.path(), "papers");
    let path = map["papers"].path.join(FILE);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    document(
        &path,
        "Prior wording",
        "## Notes\n~~~md\n## Scope\nExample only\n~~~\n## Scope\nSampled points.\n## Notes\nEnd\n",
    );
    let prior = Workspace::load(SOLUTION.into(), &map).unwrap();
    let receipt = temp.path().join("peer.json");
    prior.save(&receipt, true).unwrap();
    let unretained = temp.path().join("unretained.json");
    prior.save(&unretained, false).unwrap();

    document(&path, "Assessed wording", "## Scope\nEntire interval.");
    let live = Workspace::load(format!("{SOLUTION}\n"), &map).unwrap();
    let scope = EditorialScope::from_workspace(&live);
    let assessed = EditorialClaim::Document {
        key: KEY.into(),
        alias: "C-0013".into(),
        source: stamp(&live, "papers", FILE),
        statement: "Assessed wording".into(),
    };
    let result = compare(&live, &scope, &assessed, &receipt).unwrap();
    assert_eq!(result.selected.statement, "Prior wording");
    assert_eq!(result.assessed.statement, "Assessed wording");
    assert_eq!(
        result.selected.scope,
        ScopeWording::Explicit("Sampled points.".into())
    );
    assert_eq!(
        result.assessed.scope,
        ScopeWording::Explicit("Entire interval.".into())
    );
    assert_ne!(result.manifest_hash, live.receipt.manifest_hash);
    assert_ne!(
        result.selected.source.revision,
        result.assessed.source.revision
    );
    assert!(compare(&live, &scope, &assessed, &unretained).is_err());
    let different_scope = EditorialScope {
        solution: "other".into(),
        ..scope.clone()
    };
    assert!(compare(&live, &different_scope, &assessed, &receipt).is_err());

    document(
        &path,
        "Newer wording",
        "## Scope\nNewer scope.\n## Scope\nDuplicate.",
    );
    let live = Workspace::load(SOLUTION.into(), &map).unwrap();
    let result = compare(&live, &scope, &assessed, &receipt).unwrap();
    assert_eq!(result.assessed.scope, ScopeWording::Unavailable);
    assert_eq!(result.assessed.statement, "Assessed wording");
    let duplicate_scope = temp.path().join("duplicate.json");
    live.save(&duplicate_scope, true).unwrap();
    let result = compare(&live, &scope, &assessed, &duplicate_scope).unwrap();
    assert_eq!(result.selected.scope, ScopeWording::Ambiguous);
    let only_alias = mapping(temp.path(), "model");
    let alias = only_alias["model"].path.join("study").join(FILE);
    fs::create_dir_all(alias.parent().unwrap()).unwrap();
    document(&alias, "Another claim with the same alias", "");
    let only_alias_receipt = temp.path().join("only-alias.json");
    Workspace::load(SOLUTION.into(), &only_alias)
        .unwrap()
        .save(&only_alias_receipt, true)
        .unwrap();
    assert!(compare(&live, &scope, &assessed, &only_alias_receipt).is_err());
    fs::write(
        &path,
        "---\nid: C-0999\n---\n## Statement\nWrong ID at the exact path.",
    )
    .unwrap();
    let replaced_id = temp.path().join("wrong-id.json");
    Workspace::load(SOLUTION.into(), &map)
        .unwrap()
        .save(&replaced_id, true)
        .unwrap();
    assert!(compare(&live, &scope, &assessed, &replaced_id).is_err());
    fs::remove_file(
        temp.path()
            .join("peer.json.files")
            .join(stamp(&prior, "papers", FILE).hash),
    )
    .unwrap();
    assert!(compare(&live, &scope, &assessed, &receipt).is_err());
}

#[test]
fn experiment_compares_claim_text_with_exact_bundle_identity_and_independent_revisions() {
    let temp = tempfile::tempdir().unwrap();
    let map = mapping(temp.path(), "seed-data");
    let root = &map["seed-data"].path;
    let path = root.join("manifest.json");
    fs::write(
        root.join("seed.csv"),
        include_str!("../fixtures/seed/seed.csv"),
    )
    .unwrap();
    let mut contract: Value =
        serde_json::from_str(include_str!("../fixtures/seed/manifest.json")).unwrap();
    contract["claim"]["revision"] = json!(1);
    contract["claim"]["text"] = json!("Claim restricted to tested points.");
    fs::write(&path, contract.to_string()).unwrap();
    let old = Workspace::load(EXPERIMENTS.into(), &map).unwrap();
    let receipt = temp.path().join("experiment.json");
    old.save(&receipt, true).unwrap();

    contract["claim"]["revision"] = json!(2);
    contract["claim"]["text"] = json!("Claim for the full interval.");
    fs::write(&path, contract.to_string()).unwrap();
    let live = Workspace::load(EXPERIMENTS.into(), &map).unwrap();
    let scope = EditorialScope::from_workspace(&live);
    let evaluated = &live.view.experiments["seed-grid"].evaluation;
    let assessed = EditorialClaim::Experiment {
        experiment: "seed-grid".into(),
        node: "seed".into(),
        bundle_lab: evaluated.scope.lab.clone(),
        bundle_project: evaluated.scope.project.clone(),
        claim: ExperimentRevision {
            alias: evaluated.claim.alias.clone(),
            revision: evaluated.claim.revision,
        },
        source: stamp(&live, "seed-data", "manifest.json"),
        statement: evaluated.claim.text.clone(),
    };
    let result = compare(&live, &scope, &assessed, &receipt).unwrap();
    assert_eq!(result.selected.claim_revision, Some(1));
    assert_eq!(result.assessed.claim_revision, Some(2));
    assert_eq!(
        result.selected.statement,
        "Claim restricted to tested points."
    );
    assert_eq!(result.assessed.statement, "Claim for the full interval.");
    assert_eq!(result.selected.scope, ScopeWording::NotRepresented);
    assert!(!result.reused_claim_revision);

    contract["claim"]["text"] = json!("Different text at revision two.");
    fs::write(&path, contract.to_string()).unwrap();
    let newer = Workspace::load(EXPERIMENTS.into(), &map).unwrap();
    let same_revision = temp.path().join("same-revision.json");
    newer.save(&same_revision, true).unwrap();
    assert!(
        compare(&live, &scope, &assessed, &same_revision)
            .unwrap()
            .reused_claim_revision
    );
    contract["scope"]["project"] = json!("different");
    fs::write(&path, contract.to_string()).unwrap();
    let other = Workspace::load(EXPERIMENTS.into(), &map).unwrap();
    let wrong = temp.path().join("different-bundle.json");
    other.save(&wrong, true).unwrap();
    assert!(compare(&live, &scope, &assessed, &wrong).is_err());
}
