//! The project list behind the window's start dialog. "Our projects" are folders added from anywhere
//! on disk (pinned) and "projects folders" (roots) whose direct subfolders that are git repositories
//! are listed automatically. Discovery reads the filesystem only: it never runs git and never writes.
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// The user's list: `roots` are projects folders, `pinned` are single projects from anywhere.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ProjectList {
    #[serde(default)]
    pub roots: Vec<PathBuf>,
    #[serde(default)]
    pub pinned: Vec<PathBuf>,
}

/// Where a listed project comes from.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub enum Origin {
    /// Found under this projects folder (the first one in list order that holds it).
    Root(PathBuf),
    /// Pinned, and not found under any projects folder.
    Pinned,
    /// Pinned, and also found under this projects folder.
    Both(PathBuf),
}

/// Whether a listed folder can be used.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub enum Health {
    Repository,
    /// The path does not exist.
    Missing,
    /// The folder exists but has no `.git`.
    NotARepository,
}

/// One project in the start dialog.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Entry {
    pub name: String,
    pub path: PathBuf,
    pub origin: Origin,
    pub health: Health,
}

/// A projects folder that could not be read. Its pinned projects are still listed.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct RootProblem {
    pub root: PathBuf,
    /// "missing", or "cannot be read: <io error>".
    pub message: String,
}

/// The result of a scan: the entries in display order, and the roots that could not be read.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct Scan {
    pub entries: Vec<Entry>,
    pub problems: Vec<RootProblem>,
}

/// A repository found directly under a projects folder.
struct Found {
    name: String,
    path: PathBuf,
    id: PathBuf,
}

impl ProjectList {
    /// Pins a project folder. It must exist and be a directory; it is stored as its absolute,
    /// canonical path. A folder already in either list is refused.
    pub fn add_pinned(&mut self, p: &Path) -> Result<(), String> {
        let stored = self.check_new(p)?;
        self.pinned.push(stored);
        Ok(())
    }

    /// Adds a projects folder. The same rules as `add_pinned` apply.
    pub fn add_root(&mut self, p: &Path) -> Result<(), String> {
        let stored = self.check_new(p)?;
        self.roots.push(stored);
        Ok(())
    }

    /// Removes the folder from the pinned projects and from the roots. True if anything was removed.
    pub fn remove(&mut self, p: &Path) -> bool {
        let id = identity(p);
        let before = self.pinned.len() + self.roots.len();
        self.pinned.retain(|q| identity(q) != id);
        self.roots.retain(|q| identity(q) != id);
        self.pinned.len() + self.roots.len() != before
    }

    /// Lists the projects: pinned ones first, then those found under the roots. Reads the filesystem
    /// only and writes nothing.
    pub fn scan(&self) -> Scan {
        let mut scan = Scan::default();

        // Each projects folder is read once, in list order. A repeated folder adds nothing.
        let mut read_roots: HashSet<PathBuf> = HashSet::new();
        let mut groups: Vec<(PathBuf, Vec<Found>)> = Vec::new();
        for root in &self.roots {
            if !read_roots.insert(identity(root)) {
                continue;
            }
            match repositories_under(root) {
                Ok(found) => groups.push((root.clone(), found)),
                Err(message) => scan.problems.push(RootProblem {
                    root: root.clone(),
                    message,
                }),
            }
        }

        // A repository found under several roots belongs to the first one in list order.
        let mut first_root: HashMap<PathBuf, PathBuf> = HashMap::new();
        for (root, found) in &groups {
            for f in found {
                first_root
                    .entry(f.id.clone())
                    .or_insert_with(|| root.clone());
            }
        }

        let mut listed: HashSet<PathBuf> = HashSet::new();
        for p in &self.pinned {
            let id = identity(p);
            if !listed.insert(id.clone()) {
                continue;
            }
            let origin = match first_root.get(&id) {
                Some(root) => Origin::Both(root.clone()),
                None => Origin::Pinned,
            };
            scan.entries.push(Entry {
                name: display_name(p),
                path: p.clone(),
                origin,
                health: health(p),
            });
        }

        for (root, found) in groups {
            for f in found {
                if listed.insert(f.id) {
                    scan.entries.push(Entry {
                        name: f.name,
                        path: f.path,
                        origin: Origin::Root(root.clone()),
                        health: Health::Repository,
                    });
                }
            }
        }
        scan
    }

    /// Reads a saved list leniently: unknown fields are ignored, a field that is not an array is
    /// treated as empty, and items that are not non-empty strings are skipped.
    pub fn from_value(v: &serde_json::Value) -> ProjectList {
        let paths = |field: &str| -> Vec<PathBuf> {
            v.get(field)
                .and_then(serde_json::Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(serde_json::Value::as_str)
                .filter(|s| !s.is_empty())
                .map(PathBuf::from)
                .collect()
        };
        ProjectList {
            roots: paths("roots"),
            pinned: paths("pinned"),
        }
    }

    /// Checks that `p` can be added and returns the path to store.
    fn check_new(&self, p: &Path) -> Result<PathBuf, String> {
        match fs::metadata(p) {
            Ok(m) if m.is_dir() => {}
            Ok(_) => return Err(format!("{} is not a directory", p.display())),
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                return Err(format!("{} does not exist", p.display()))
            }
            Err(e) => return Err(format!("{} cannot be read: {e}", p.display())),
        }
        let stored = identity(p);
        if self
            .pinned
            .iter()
            .chain(&self.roots)
            .any(|q| identity(q) == stored)
        {
            return Err(format!("{} is already in the list", p.display()));
        }
        Ok(stored)
    }
}

/// True when `dir` holds a `.git` directory or a `.git` file (a gitfile).
pub fn is_repository(dir: &Path) -> bool {
    let git = dir.join(".git");
    git.is_dir() || git.is_file()
}

/// The folder's identity for de-duplication: its canonical path when it can be canonicalized, so that
/// case, `.` and links do not make a second entry. Otherwise the path as given.
fn identity(p: &Path) -> PathBuf {
    fs::canonicalize(p)
        .map(plain)
        .unwrap_or_else(|_| p.to_path_buf())
}

/// Drops the `\\?\` prefix that `canonicalize` adds on Windows, so displayed paths stay plain.
/// `\\?\UNC\server\share` becomes `\\server\share`. Other verbatim forms are left as they are.
fn plain(p: PathBuf) -> PathBuf {
    let stripped = p.to_str().and_then(|text| {
        if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
            return Some(format!(r"\\{rest}"));
        }
        let rest = text.strip_prefix(r"\\?\")?;
        let b = rest.as_bytes();
        (b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':').then(|| rest.to_string())
    });
    stripped.map(PathBuf::from).unwrap_or(p)
}

fn display_name(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| p.display().to_string())
}

fn health(p: &Path) -> Health {
    if !p.exists() {
        Health::Missing
    } else if is_repository(p) {
        Health::Repository
    } else {
        Health::NotARepository
    }
}

/// The repositories that are direct, non-hidden subfolders of `root`, sorted by name without regard
/// to case. Only the root's own entries are read: nothing nested is examined.
fn repositories_under(root: &Path) -> Result<Vec<Found>, String> {
    let dir = match fs::read_dir(root) {
        Ok(dir) => dir,
        Err(e) => {
            let absent = fs::metadata(root).is_err_and(|m| m.kind() == io::ErrorKind::NotFound);
            return Err(if absent {
                "missing".to_string()
            } else {
                format!("cannot be read: {e}")
            });
        }
    };
    let mut found = Vec::new();
    for child in dir {
        let child = child.map_err(|e| format!("cannot be read: {e}"))?;
        let file_name = child.file_name();
        let name = file_name.to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let path = root.join(&file_name);
        if path.is_dir() && is_repository(&path) {
            let id = identity(&path);
            found.push(Found { name, path, id });
        }
    }
    found.sort_by_cached_key(|f| (f.name.to_lowercase(), f.name.clone()));
    Ok(found)
}
