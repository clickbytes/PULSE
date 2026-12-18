//! An editor supplies the role and reason. Only the store resolves the accepted input.
mod challenges;
use super::*;
use pulse::verification::editorial::{EditorialAction, EditorialScope};

pub(super) fn run(action: &str, path: &Path, mut args: BTreeMap<&str, &str>) -> Result<Value> {
    if !path.is_file() {
        return Err(Error("verification database not found".into()));
    }
    let take = |map: &mut BTreeMap<&str, &str>, key: &str| {
        map.remove(key)
            .map(str::to_owned)
            .ok_or_else(|| Error(format!("{key} required")))
    };
    let finish = |args: &BTreeMap<&str, &str>| {
        if let Some(key) = args.keys().next() {
            return Err(Error(format!("unexpected argument {key}")));
        }
        Ok(())
    };
    if action == "candidate" {
        let task = take(&mut args, "--task")?;
        let attempt = take(&mut args, "--attempt")?;
        finish(&args)?;
        let store = VerificationStore::open_read_only(path)?;
        let task = store
            .task(&task)?
            .ok_or_else(|| Error("task unavailable".into()))?;
        let scope = EditorialScope {
            lab: task.target.lab().to_owned(),
            solution: task.target.solution().to_owned(),
        };
        let finding = store.editorial_candidate(&scope, &task.id, &attempt)?;
        if store.editorial_at(&scope, 0)?.candidate(&task, &attempt)? != finding {
            return Err(Error("candidate changed during inspection".into()));
        }
        let accepted = task
            .attempts
            .iter()
            .find(|a| a.id == attempt)
            .ok_or_else(|| Error("attempt unavailable".into()))?;
        return Ok(
            json!({"finding":finding,"accepted":accepted,"target":task.target,"lab":task.target.lab(),"solution":task.target.solution()}),
        );
    }
    let scope = |map: &mut BTreeMap<&str, &str>| -> Result<EditorialScope> {
        Ok(EditorialScope {
            lab: take(map, "--lab")?,
            solution: take(map, "--solution")?,
        })
    };
    if action == "challenges" {
        let scope = scope(&mut args)?;
        let since = args.remove("--since");
        let offset = args.remove("--offset");
        let limit = args.remove("--limit");
        finish(&args)?;
        return challenges::run(path, &scope, since.map(Path::new), offset, limit);
    }
    if action == "history" {
        let scope = scope(&mut args)?;
        let through = args
            .remove("--through")
            .map(str::parse::<u64>)
            .transpose()
            .map_err(|_| Error("invalid --through sequence".into()))?
            .unwrap_or(u64::MAX);
        finish(&args)?;
        return Ok(json!(
            VerificationStore::open_read_only(path)?.editorial_at(&scope, through)?
        ));
    }
    let id = take(&mut args, "--id")?;
    let request: EditorialAction = serde_json::from_str(&take(&mut args, "--action")?)?;
    let (scope, workspace, db) = if matches!(request, EditorialAction::Withdraw { .. }) {
        let scope = scope(&mut args)?;
        finish(&args)?;
        (
            scope,
            None,
            paths::database_path(path, &Mapping::default(), &[])?,
        )
    } else {
        let manifest = PathBuf::from(take(&mut args, "--manifest")?);
        let mapping = PathBuf::from(take(&mut args, "--map")?);
        finish(&args)?;
        let raw = std::fs::read_to_string(&manifest)?;
        let map = serde_json::from_slice(&std::fs::read(&mapping)?)?;
        let db = paths::database_path(path, &map, &[manifest.clone(), mapping])?;
        let w = Workspace::load(raw, &map)?;
        if std::fs::read_to_string(manifest)? != w.receipt.manifest {
            return Err(Error("manifest changed while opening inputs".into()));
        }
        (EditorialScope::from_workspace(&w), Some(w), db)
    };
    Ok(json!(VerificationStore::open(&db)?.execute_editorial(
        &id,
        &scope,
        workspace.as_ref(),
        &request
    )?))
}
