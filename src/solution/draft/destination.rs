use crate::{
    git::{Error, Result},
    solution::Mapping,
};
use std::{
    io,
    path::{Path, PathBuf},
};

pub(super) fn check(
    path: &Path,
    id: &str,
    mapping: &Mapping,
    protected: &[PathBuf],
) -> Result<PathBuf> {
    let filename = format!("{id}.md");
    if path.file_name().and_then(|name| name.to_str()) != Some(&filename) {
        return Err(Error(format!("draft export file must be named {filename}")));
    }
    let path = std::path::absolute(path)?;
    let parent = path
        .parent()
        .ok_or_else(|| Error("choose an external draft export directory".into()))?
        .canonicalize()?;
    if !parent.is_dir() {
        return Err(Error("draft export parent is not a directory".into()));
    }
    let destination = parent.join(filename);
    let roots = mapping
        .values()
        .map(|local| &local.path)
        .filter(|path| !path.as_os_str().is_empty());
    for boundary in roots.chain(protected) {
        let boundary = resolve_boundary(boundary)?;
        if at_or_below(&destination, &boundary) || at_or_below(&boundary, &destination) {
            return Err(Error(
                "draft export must be outside mapped and protected paths".into(),
            ));
        }
    }
    Ok(destination)
}

#[cfg(windows)]
fn at_or_below(path: &Path, root: &Path) -> bool {
    let mut path = path.components();
    root.components().all(|expected| {
        path.next().is_some_and(|actual| {
            actual
                .as_os_str()
                .eq_ignore_ascii_case(expected.as_os_str())
        })
    })
}

#[cfg(not(windows))]
fn at_or_below(path: &Path, root: &Path) -> bool {
    path.starts_with(root)
}

/// A caller may protect a future path. Resolve existing ancestors and
/// reject any dangling alias encountered while retaining its nonexistent tail.
fn resolve_boundary(raw: &Path) -> Result<PathBuf> {
    let absolute = std::path::absolute(raw)?;
    let mut path = absolute.as_path();
    let mut tail = Vec::new();
    loop {
        match path.canonicalize() {
            Ok(base) => {
                return Ok(tail
                    .into_iter()
                    .rev()
                    .fold(base, |base, name| base.join(name)))
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                match path.symlink_metadata() {
                    Ok(_) => return Err(error.into()),
                    Err(meta) if meta.kind() == io::ErrorKind::NotFound => {}
                    Err(meta) => return Err(meta.into()),
                }
                tail.push(
                    path.file_name()
                        .ok_or_else(|| Error("cannot resolve protected draft path".into()))?,
                );
                path = path
                    .parent()
                    .ok_or_else(|| Error("cannot resolve protected draft path".into()))?;
            }
            Err(error) => return Err(error.into()),
        }
    }
}
