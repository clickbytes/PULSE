//! Shared filesystem boundary checks for local verification front ends.
use crate::{
    git::{Error, Result},
    solution::{digest, Mapping},
};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

/// Resolves existing path components, including aliases, while retaining a missing tail.
fn resolve(path: &Path) -> Result<PathBuf> {
    let absolute = std::path::absolute(path)?;
    let mut existing = absolute.as_path();
    let mut tail = Vec::new();
    loop {
        match existing.canonicalize() {
            Ok(base) => {
                return Ok(tail
                    .into_iter()
                    .rev()
                    .fold(base, |path, component| path.join(component)))
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                match existing.symlink_metadata() {
                    // A dangling alias is existing metadata with an unresolved destination.
                    Ok(_) => return Err(error.into()),
                    Err(meta) if meta.kind() == io::ErrorKind::NotFound => {}
                    Err(meta) => return Err(meta.into()),
                }
                let name = existing
                    .file_name()
                    .ok_or_else(|| Error("cannot resolve local path".into()))?;
                tail.push(name);
                existing = existing
                    .parent()
                    .ok_or_else(|| Error("cannot resolve local path".into()))?;
            }
            Err(error) => return Err(error.into()),
        }
    }
}

/// Checks a local database and SQLite sidecars against the mapped source roots
/// and any manifest, map, receipt, or archive paths the operation knows about.
/// The returned database path has any existing aliases resolved.
pub fn database_path(path: &Path, mapping: &Mapping, protected: &[PathBuf]) -> Result<PathBuf> {
    if path.file_name().is_none() {
        return Err(Error("choose a local database file".into()));
    }
    let database = resolve(path)?;
    let roots = mapping
        .values()
        .map(|local| local.path.as_path())
        .filter(|root| !root.as_os_str().is_empty())
        .map(resolve)
        .collect::<Result<Vec<_>>>()?;
    let protected = protected
        .iter()
        .map(|path| resolve(path))
        .collect::<Result<Vec<_>>>()?;
    let check = |file: &Path| {
        if roots.iter().any(|root| file.starts_with(root)) {
            return Err(Error("save the database outside source folders".into()));
        }
        if protected.iter().any(|root| file.starts_with(root)) {
            return Err(Error(
                "choose a database outside manifest, mapping and snapshot paths".into(),
            ));
        }
        Ok(())
    };
    check(&database)?;
    for suffix in ["-journal", "-wal", "-shm"] {
        let mut name = database.as_os_str().to_owned();
        name.push(suffix);
        check(&resolve(Path::new(&name))?)?;
    }
    let parent = database
        .parent()
        .ok_or_else(|| Error("choose a local database file".into()))?;
    if !parent.is_dir() {
        return Err(Error("database parent directory does not exist".into()));
    }
    if database.exists() && !database.is_file() {
        return Err(Error("choose a local database file".into()));
    }
    Ok(database)
}

pub fn protected_snapshot(receipt: &Path) -> [PathBuf; 2] {
    let mut archive = receipt.as_os_str().to_owned();
    archive.push(".files");
    [receipt.to_owned(), archive.into()]
}

/// File-backed window actions compare against the manifest they displayed.
/// Explicit in-memory previews have no backing path to check.
pub fn current_manifest(path: Option<&Path>, expected_hash: &str, cached: &str) -> Result<String> {
    let Some(path) = path else {
        return Ok(cached.to_owned());
    };
    let raw = fs::read_to_string(path)?;
    if digest(raw.as_bytes()) != expected_hash {
        return Err(Error(
            "solution manifest changed on disk; reopen it before mutating local state".into(),
        ));
    }
    Ok(raw)
}
