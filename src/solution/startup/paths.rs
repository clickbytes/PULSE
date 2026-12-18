use crate::{
    git::{Error, Result},
    solution::{Local, Mapping, Provider},
};
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};

pub(super) fn approve_roots(mapping: &Mapping) -> Result<BTreeMap<String, PathBuf>> {
    mapping
        .iter()
        .map(|(repo, local)| {
            let root = local
                .path
                .canonicalize()
                .map_err(|error| Error(format!("startup source {repo} unavailable: {error}")))?;
            Ok((repo.clone(), root))
        })
        .collect()
}

pub(super) fn checked_roots(
    mapping: &Mapping,
    roots: &BTreeMap<String, PathBuf>,
) -> (Mapping, BTreeMap<String, String>) {
    let mut verified = Mapping::new();
    let mut unavailable = BTreeMap::new();
    for (repo, local) in mapping {
        let Some(root) = roots.get(repo) else {
            unavailable.insert(repo.clone(), "approved root missing".into());
            continue;
        };
        match check_root(local, root) {
            Ok(()) => {
                verified.insert(
                    repo.clone(),
                    Local {
                        provider: local.provider,
                        path: root.clone(),
                    },
                );
            }
            Err(error) => {
                unavailable.insert(repo.clone(), error.0);
            }
        }
    }
    (verified, unavailable)
}

fn check_root(local: &Local, approved: &Path) -> Result<()> {
    if local.path.canonicalize()? != approved || approved.canonicalize()? != approved {
        return Err(Error("approved source folder was redirected".into()));
    }
    if !approved.is_dir() {
        return Err(Error("approved source folder is unavailable".into()));
    }
    if local.provider == Provider::Git {
        check_git(approved)?;
    }
    Ok(())
}

/// Startup uses only a self-contained .git directory at the approved root.
/// Other worktree layouts remain available through an explicit normal open.
fn check_git(root: &Path) -> Result<()> {
    const OVERRIDES: &[&str] = &[
        "GIT_DIR",
        "GIT_COMMON_DIR",
        "GIT_WORK_TREE",
        "GIT_OBJECT_DIRECTORY",
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        "GIT_CONFIG",
        "GIT_CONFIG_GLOBAL",
        "GIT_CONFIG_SYSTEM",
        "GIT_CONFIG_COUNT",
        "GIT_CONFIG_PARAMETERS",
        "GIT_NAMESPACE",
    ];
    if OVERRIDES
        .iter()
        .any(|key| std::env::var_os(key).is_some_and(|value| !value.is_empty()))
    {
        return Err(Error(
            "Git storage or configuration override requires a manual open".into(),
        ));
    }
    let git = root.join(".git");
    if !git.is_dir() || git.canonicalize()? != git {
        return Err(Error(
            "Git administrative directory is outside the approved local layout".into(),
        ));
    }
    for external in ["commondir", "config.worktree"] {
        if exists_or_link(&git.join(external))? {
            return Err(Error(
                "Git worktree or alternate storage requires a manual open".into(),
            ));
        }
    }
    for dir in ["objects", "refs", "info"] {
        let path = git.join(dir);
        if exists_or_link(&path)? {
            check_git_tree(&path)?;
        }
    }
    for external in ["objects/info/alternates", "objects/info/http-alternates"] {
        if exists_or_link(&git.join(external))? {
            return Err(Error("Git alternate storage requires a manual open".into()));
        }
    }
    for file in ["HEAD", "packed-refs", "shallow", "info/grafts"] {
        let path = git.join(file);
        if exists_or_link(&path)? && path.canonicalize()? != path {
            return Err(Error("Git administrative file is redirected".into()));
        }
    }
    let config = git.join("config");
    let config_text = String::from_utf8(super::read_exact_path(&config, super::MAX_MANIFEST)?)?;
    for line in config_text.lines() {
        let line = line.trim_start();
        if line.strip_prefix('[').is_some_and(|section| {
            section
                .trim_start()
                .to_ascii_lowercase()
                .starts_with("include")
        }) || line
            .split_once('=')
            .is_some_and(|(key, _)| key.trim().eq_ignore_ascii_case("worktree"))
        {
            return Err(Error(
                "Git configuration points away from the approved local layout".into(),
            ));
        }
    }
    Ok(())
}

fn exists_or_link(path: &Path) -> Result<bool> {
    match path.symlink_metadata() {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error.into()),
    }
}

fn check_git_tree(root: &Path) -> Result<()> {
    let mut pending = vec![root.to_owned()];
    while let Some(dir) = pending.pop() {
        if dir.canonicalize()? != dir {
            return Err(Error(
                "Git object or reference storage is redirected".into(),
            ));
        }
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.canonicalize()? != path {
                return Err(Error(
                    "Git object or reference storage contains a redirected path".into(),
                ));
            }
            if entry.file_type()?.is_dir() {
                pending.push(path);
            }
        }
    }
    Ok(())
}
