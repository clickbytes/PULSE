//! The only module that talks to git. It shells out to the `git` CLI (decision D16) and reads
//! objects at a revision, so no checkout is needed (D13).
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, ChildStdout, Command, Output, Stdio};
use std::sync::{Arc, Mutex};

#[derive(Debug)]
pub struct Error(pub String);
pub type Result<T> = std::result::Result<T, Error>;

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for Error {}
impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error(e.to_string())
    }
}
impl From<std::string::FromUtf8Error> for Error {
    fn from(e: std::string::FromUtf8Error) -> Self {
        Error(format!("not valid UTF-8: {e}"))
    }
}
impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Self {
        Error(e.to_string())
    }
}

#[derive(Clone, Debug)]
pub struct Tag {
    pub name: String,
    pub commit: String,
    pub time: i64,
}

/// A reader shared by the clones of one `Git` value. It is started on first use and dropped, to be
/// started again, after any error, so a damaged conversation never leaks into a later read.
type Shared = Arc<Mutex<Option<Batch>>>;

/// One repository, read through `git`. Clones share one long-running batch reader and its cache
/// (D30): on Windows that process keeps the folder in use, so drop every clone before deleting the
/// repository, and open a new `Git` to see objects changed by `git replace` or pruning
/// (REVIEW-IT3 S8, S9).
#[derive(Clone)]
pub struct Git {
    dir: PathBuf,
    shared: Shared,
    /// Results of `changes_of`, which several analyses ask for the same path. Keyed by the commit
    /// the revision resolved to, so a moved branch never returns stale answers.
    changes: Arc<Mutex<ChangeCache>>,
}

/// A commit that may have changed a path, with all its parents.
pub type Change = (String, Vec<String>);

/// Cache of `changes_of`, keyed by (commit id, path).
type ChangeCache = HashMap<(String, String), Vec<Change>>;

impl std::fmt::Debug for Git {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Git").field("dir", &self.dir).finish()
    }
}

/// A revision argument must not reach git as an option or carry a control byte (it may come from
/// JSON: `pulse replay`, the window, the control channel).
fn check_rev(rev: &str) -> Result<()> {
    if rev.is_empty() || rev.starts_with('-') || rev.chars().any(char::is_control) {
        return Err(Error(format!("{rev:?} is not a revision")));
    }
    Ok(())
}

impl Git {
    /// Opens a repository (working tree, bare repository or clone of a bundle).
    pub fn open(dir: impl Into<PathBuf>) -> Result<Git> {
        let git = Git {
            dir: dir.into(),
            shared: Shared::default(),
            changes: Arc::default(),
        };
        let args = ["rev-parse", "--git-dir"];
        Self::text_output(&args, git.raw(&args)?)
            .map_err(|e| Error(format!("{}: not a git repository ({e})", git.dir.display())))?;
        Ok(git)
    }

    pub(crate) fn recursive_inventory(&self, commit: &str) -> Result<String> {
        check_rev(commit)?;
        let out = self.raw(&["ls-tree", "-r", "-l", "-z", commit])?;
        if !out.status.success() {
            return Err(Error("git ls-tree failed".into()));
        }
        Ok(String::from_utf8(out.stdout)?)
    }

    fn raw(&self, args: &[&str]) -> Result<Output> {
        self.raw_with(args, &[])
    }

    /// `raw` with extra environment variables for the child process.
    fn raw_with(&self, args: &[&str], env: &[(&str, &str)]) -> Result<Output> {
        Command::new("git")
            .args([
                "-c",
                "safe.directory=*",
                "-c",
                "core.quotepath=false",
                "-c",
                "core.autocrlf=false",
                "-C",
            ])
            .arg(&self.dir)
            .args(args)
            .envs(env.iter().copied())
            // A partial clone may need metadata that was never downloaded.
            .env("GIT_NO_LAZY_FETCH", "1")
            .env("GIT_ALLOW_PROTOCOL", "")
            .output()
            .map_err(|e| match e.kind() {
                std::io::ErrorKind::NotFound => Error(format!("Git executable unavailable: {e}")),
                _ => e.into(),
            })
    }

    fn run(&self, args: &[&str]) -> Result<String> {
        Self::text_output(args, self.raw(args)?)
    }

    fn text_output(args: &[&str], out: Output) -> Result<String> {
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            let msg: Vec<&str> = stderr
                .lines()
                .filter(|l| !l.starts_with("warning:"))
                .collect();
            return Err(Error(format!("git {}: {}", args.join(" "), msg.join(" "))));
        }
        Ok(String::from_utf8(out.stdout)?)
    }

    fn lines(&self, args: &[&str]) -> Result<Vec<String>> {
        Ok(self
            .run(args)?
            .lines()
            .map(str::to_string)
            .filter(|l| !l.is_empty())
            .collect())
    }

    /// Non-empty output lines of an arbitrary read-only git command.
    pub fn lines_pub(&self, args: &[&str]) -> Result<Vec<String>> {
        self.lines(args)
    }

    /// Resolves a revision to a full commit id. Fails when it does not exist.
    pub fn commit(&self, rev: &str) -> Result<String> {
        // A revision comes from people and, through `pulse replay` and the window, from JSON: it
        // must never reach git as an option (`--short=…`, `--prefix=…`) or carry a control byte.
        check_rev(rev)?;
        let spec = format!("{rev}^{{commit}}");
        // Without `--quiet` git says why an id is ambiguous; LC_ALL=C keeps that text in English
        // (REVIEW-CLOSE3 CL3-10).
        let out = self.raw_with(&["rev-parse", "--verify", &spec], &[("LC_ALL", "C")])?;
        if !out.status.success() {
            if String::from_utf8_lossy(&out.stderr).contains("is ambiguous") {
                return Err(Error(format!("{rev} is ambiguous")));
            }
            return Err(Error(format!("unknown revision {rev}")));
        }
        Ok(String::from_utf8(out.stdout)?.trim().to_string())
    }

    /// Bytes of a file at a revision, or `None` when the path is absent from that tree. Any other
    /// failure (a bad revision, a corrupt store, a directory in place of a file) is an error.
    pub fn read(&self, rev: &str, path: &str) -> Result<Option<Vec<u8>>> {
        // Fast path: one persistent reader for all reads of this repository.
        if let Ok(mut slot) = self.shared.lock() {
            if slot.is_none() {
                *slot = self.batch().ok();
            }
            if let Some(b) = slot.as_mut() {
                match b.read(rev, path) {
                    Ok(Some(bytes)) => return Ok(Some(bytes)),
                    // "missing" also answers a revision that does not exist; only a revision with a
                    // tree makes it a plain absent file.
                    Ok(None) => match b.has_tree(rev) {
                        Ok(true) => return Ok(None),
                        _ => *slot = None,
                    },
                    // Anything unexpected: forget the reader and take the slow path, which
                    // explains the failure precisely.
                    Err(_) => *slot = None,
                }
            }
        }
        self.read_slow(rev, path)
    }

    fn read_slow(&self, rev: &str, path: &str) -> Result<Option<Vec<u8>>> {
        check_rev(rev)?;
        let spec = format!("{rev}:{path}");
        // The same limit as the batch reader (REVIEW-CLOSE3 CL3-2): this path must not load what
        // the fast path refused.
        let size = self.raw(&["cat-file", "-s", &spec])?;
        if size.status.success() {
            let n: usize = String::from_utf8_lossy(&size.stdout)
                .trim()
                .parse()
                .unwrap_or(0);
            if n > MAX_OBJECT {
                return Err(Error(format!(
                    "{path} at {rev} is {n} bytes, more than the {} MiB this reader loads",
                    MAX_OBJECT >> 20
                )));
            }
        }
        let out = self.raw(&["cat-file", "blob", &spec])?;
        if out.status.success() {
            return Ok(Some(out.stdout));
        }
        let listing = self.raw(&["ls-tree", rev, "--", path])?;
        if !listing.status.success() {
            return Err(Error(format!(
                "cannot read {path} at {rev}: {}",
                String::from_utf8_lossy(&listing.stderr).trim()
            )));
        }
        if listing.stdout.is_empty() {
            return Ok(None);
        }
        // A gitlink has no content here: the batch reader gives the same answer
        // (REVIEW-CLOSE3 CL3-6).
        if listing.stdout.starts_with(b"160000 ") {
            return Err(Error(format!("{rev}:{path} is a submodule, not a file")));
        }
        Err(Error(format!("{path} at {rev} is not a file")))
    }

    pub fn read_text(&self, rev: &str, path: &str) -> Result<Option<String>> {
        match self.read(rev, path)? {
            None => Ok(None),
            Some(b) => String::from_utf8(b)
                .map(Some)
                .map_err(|_| Error(format!("{path} at {rev} is not valid UTF-8"))),
        }
    }

    /// Names (not paths) of the entries directly inside `dir` at a revision. Empty when absent.
    pub fn list(&self, rev: &str, dir: &str) -> Result<Vec<String>> {
        check_rev(rev)?;
        let spec = format!("{dir}/");
        let out = self.raw(&["ls-tree", "-z", "--name-only", rev, &spec])?;
        if !out.status.success() {
            return Ok(vec![]);
        }
        // Names that are not UTF-8 come back with U+FFFD in them; callers report such names.
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        Ok(text
            .split('\0')
            .filter(|l| !l.is_empty())
            .filter_map(|l| l.rsplit('/').next())
            .map(str::to_string)
            .collect())
    }

    /// Entries directly inside `dir` at `rev` as (name, object type, object id). Reading a file by
    /// its object id costs the same however large the directory is; reading it by path walks the
    /// directory every time, which is quadratic over a directory of thousands of records.
    pub fn tree_entries(&self, rev: &str, dir: &str) -> Result<Vec<(String, String, String)>> {
        check_rev(rev)?;
        let spec = format!("{dir}/");
        let out = self.raw(&["ls-tree", "-z", rev, &spec])?;
        // A path that does not exist exits 0 with no output; a failure is a damaged tree or a bad
        // revision and must not read as an empty directory (REVIEW-IT5 R4).
        if !out.status.success() {
            return Err(Error(format!(
                "git ls-tree {rev} {spec} failed: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            )));
        }
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        text.split('\0')
            .filter(|e| !e.is_empty())
            .map(|e| {
                let parsed = e.split_once('\t').and_then(|(meta, path)| {
                    let mut m = meta.split_whitespace();
                    let (mode, kind, sha) = (m.next()?, m.next()?, m.next()?);
                    // A symbolic link is stored as a blob holding the target's name; it is not a
                    // record, so it gets its own kind (REVIEW-CLOSE1 CL1-11). A gitlink is named
                    // as a submodule, the word the batch reader uses (REVIEW-CLOSE3 CL3-6).
                    let kind = match mode {
                        "120000" => "symbolic link",
                        "160000" => "submodule",
                        _ => kind,
                    };
                    Some((
                        path.rsplit('/').next()?.to_string(),
                        kind.to_string(),
                        sha.to_string(),
                    ))
                });
                // Valid git output always parses; anything else is an error, not a lost record (R3).
                parsed.ok_or_else(|| Error(format!("unexpected answer from git ls-tree: {e:?}")))
            })
            .collect()
    }

    /// Paths of the submodules named in `.gitmodules` at HEAD. Read with `-z`, because a submodule
    /// name may contain a space.
    pub fn submodule_paths(&self) -> Vec<String> {
        self.submodule_paths_and_skipped().0
    }

    /// The submodule paths of HEAD's `.gitmodules`, and the ones left out because they would leave
    /// the workspace (`..`, absolute, a drive letter or any `:`), so a report can name them
    /// (REVIEW-IT4 N9).
    pub fn submodule_paths_and_skipped(&self) -> (Vec<String>, Vec<String>) {
        let Ok(out) = self.raw(&[
            "config",
            "-z",
            "--blob",
            "HEAD:.gitmodules",
            "--get-regexp",
            r"^submodule\..*\.path$",
        ]) else {
            return (vec![], vec![]);
        };
        if !out.status.success() {
            return (vec![], vec![]);
        }
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        let mut v: Vec<String> = text
            .split('\0')
            .filter_map(|e| e.split_once('\n').map(|(_, p)| p.to_string()))
            .collect();
        // A path that leaves the workspace (`..`, absolute, drive letter) is never a project folder.
        let (mut v, mut skipped): (Vec<String>, Vec<String>) = v.drain(..).partition(|p| {
            !p.starts_with(['/', '\\'])
                && !p.contains(':')
                && !p.split(['/', '\\']).any(|part| part == "..")
        });
        v.sort();
        skipped.sort();
        (v, skipped)
    }

    /// Tags that resolve to a commit, ordered by the commit date of what they point at and then by
    /// name. Tags on trees or blobs are left out. One git process, however many tags there are.
    pub fn tags(&self) -> Result<Vec<Tag>> {
        let format = "%(refname:lstrip=2)%09%(objecttype)%09%(objectname)%09%(committerdate:unix)%09%(*objecttype)%09%(*objectname)%09%(*committerdate:unix)";
        let mut tags = Vec::new();
        for line in self.lines(&["for-each-ref", &format!("--format={format}"), "refs/tags"])? {
            let f: Vec<&str> = line.split('\t').collect();
            if f.len() != 7 {
                continue;
            }
            let (commit, time) = match (f[1], f[4]) {
                ("commit", _) => (f[2], f[3]),
                ("tag", "commit") => (f[5], f[6]),
                _ => continue,
            };
            tags.push(Tag {
                name: f[0].to_string(),
                commit: commit.to_string(),
                time: time.parse().unwrap_or(0),
            });
        }
        tags.sort_by(|a, b| (a.time, &a.name).cmp(&(b.time, &b.name)));
        Ok(tags)
    }

    /// Commits that touched `path`, oldest first, with default history simplification.
    pub fn log_commits(&self, rev: &str, path: &str) -> Result<Vec<String>> {
        check_rev(rev)?;
        let mut v = self.lines(&["log", "--format=%H", rev, "--", path])?;
        v.reverse();
        Ok(v)
    }

    /// Commits that may have changed `path` anywhere in the history of `rev`, oldest first, with all
    /// their parents. History is not simplified, so a change on a side branch is not hidden by a
    /// merge. `--full-history` drops a merge only when it equals ALL its parents for the path, so a
    /// merge that differs from at least one parent is listed. Callers therefore compare a listed
    /// commit with its parents and count a value only if no parent had it.
    pub fn changes_of(&self, rev: &str, path: &str) -> Result<Vec<Change>> {
        // A full commit id needs no lookup; anything else is resolved first so the key is exact.
        let is_sha = rev.len() == 40 && rev.bytes().all(|b| b.is_ascii_hexdigit());
        let key = (
            if is_sha {
                rev.to_string()
            } else {
                self.commit(rev)?
            },
            path.to_string(),
        );
        if let Some(hit) = self.changes.lock().ok().and_then(|m| m.get(&key).cloned()) {
            return Ok(hit);
        }
        let mut v: Vec<Change> = self
            .lines(&["log", "--full-history", "--format=%H %P", rev, "--", path])?
            .iter()
            .map(|l| {
                let mut it = l.split_whitespace().map(str::to_string);
                (it.next().unwrap_or_default(), it.collect())
            })
            .collect();
        v.reverse();
        if let Ok(mut m) = self.changes.lock() {
            m.insert(key, v.clone());
        }
        Ok(v)
    }

    /// Every path ever added under `dir` in the history of `rev`, including paths deleted later.
    pub fn added_paths(&self, rev: &str, dir: &str) -> Result<Vec<String>> {
        check_rev(rev)?;
        let mut v = self.lines(&[
            "log",
            "--format=",
            "--name-only",
            "--diff-filter=A",
            rev,
            "--",
            dir,
        ])?;
        v.sort();
        v.dedup();
        Ok(v)
    }

    /// True when git, run in this folder, finds the repository at this folder itself: the prefix
    /// that `rev-parse --show-prefix` prints is empty. A worktree root and a bare repository used as
    /// `.git` both qualify (D29). A folder that merely sits inside another repository (an empty or
    /// broken `.git` inside it) prints a non-empty prefix, and a failed git call is false.
    pub fn is_toplevel(&self) -> bool {
        self.raw(&["rev-parse", "--show-prefix"])
            .map(|o| o.status.success() && String::from_utf8_lossy(&o.stdout).trim().is_empty())
            .unwrap_or(false)
    }

    pub fn is_ancestor(&self, ancestor: &str, descendant: &str) -> Result<bool> {
        check_rev(ancestor)?;
        check_rev(descendant)?;
        let out = self.raw(&["merge-base", "--is-ancestor", ancestor, descendant])?;
        match out.status.code() {
            Some(0) => Ok(true),
            Some(1) => Ok(false),
            _ => {
                // An ambiguous id is named as such, as in `commit` (REVIEW-CLOSE3 CL3-10).
                for rev in [ancestor, descendant] {
                    if let Err(e) = self.commit(rev) {
                        if e.to_string().ends_with(" is ambiguous") {
                            return Err(e);
                        }
                    }
                }
                Err(Error(format!("cannot compare {ancestor} and {descendant}")))
            }
        }
    }

    pub fn count(&self, range: &str) -> Result<usize> {
        Ok(self
            .run(&["rev-list", "--count", range])?
            .trim()
            .parse()
            .unwrap_or(0))
    }

    /// Paths added between two revisions under the given directories.
    pub fn added_between(&self, from: &str, to: &str, dirs: &[&str]) -> Result<Vec<String>> {
        let mut args = vec!["diff", "--name-status", "--diff-filter=A", from, to, "--"];
        args.extend_from_slice(dirs);
        let mut v: Vec<String> = self
            .lines(&args)?
            .iter()
            .filter_map(|l| l.split('\t').nth(1))
            .map(str::to_string)
            .collect();
        v.sort();
        Ok(v)
    }

    /// The commit that deleted `path`, if any (newest first).
    pub fn deleted_in(&self, rev: &str, path: &str) -> Result<Option<String>> {
        Ok(self
            .lines(&["log", "--diff-filter=D", "--format=%H", rev, "--", path])?
            .into_iter()
            .next())
    }

    /// Seven-character abbreviation, as used in reports.
    pub fn short(sha: &str) -> String {
        sha.chars().take(7).collect()
    }
}

/// One long-running `git cat-file --batch` process. Reading many files through it costs one process
/// instead of one per file.
pub struct Batch {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
}

impl Git {
    pub fn batch(&self) -> Result<Batch> {
        let mut child = Command::new("git")
            .args(["-c", "safe.directory=*", "-c", "core.autocrlf=false", "-C"])
            .arg(&self.dir)
            .args(["cat-file", "--batch"])
            .env("GIT_NO_LAZY_FETCH", "1")
            .env("GIT_ALLOW_PROTOCOL", "")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| Error("no stdin for git".into()))?;
        let stdout = BufReader::new(
            child
                .stdout
                .take()
                .ok_or_else(|| Error("no stdout for git".into()))?,
        );
        Ok(Batch {
            child,
            stdin,
            stdout,
        })
    }
}

/// One answer line of `git cat-file --batch`.
enum Head<'a> {
    /// `<request> missing` or `<request> ambiguous`. The request echoes the name, which may hold
    /// spaces, so this is recognised by its last word, never by the number of words (REVIEW-IT1
    /// R2: a missing `data/a b.csv` was read as an object of kind `b.csv` and size `missing`,
    /// and the reader then waited for a byte that never came).
    Missing,
    /// `<request> ambiguous`: a short revision that names more than one object.
    Ambiguous,
    /// `<object id> <kind> <size>`: object ids hold no spaces.
    Object { kind: &'a str, size: usize },
    /// `<object id> submodule`: a gitlink, which has no content in this repository
    /// (REVIEW-CLOSE1 CL1-4).
    Submodule,
}

/// The largest object the batch reader loads into memory (REVIEW-CLOSE1 CL1-6). A larger one is
/// skipped in chunks, which keeps the stream in step, and reported as an error.
pub const MAX_OBJECT: usize = 256 << 20;

fn parse_head(head: &str) -> Result<Head<'_>> {
    let line = head.trim_end_matches(['\n', '\r']);
    if line.ends_with(" missing") {
        return Ok(Head::Missing);
    }
    if line.ends_with(" ambiguous") {
        return Ok(Head::Ambiguous);
    }
    let parts: Vec<&str> = line.split(' ').collect();
    match parts.as_slice() {
        [sha, "submodule"] if sha.bytes().all(|b| b.is_ascii_hexdigit()) => Ok(Head::Submodule),
        [sha, kind, size] if sha.bytes().all(|b| b.is_ascii_hexdigit()) => Ok(Head::Object {
            kind,
            size: size
                .parse()
                .map_err(|_| Error(format!("bad size line {head:?}")))?,
        }),
        _ => Err(Error(format!("unexpected answer from git: {head:?}"))),
    }
}

impl Batch {
    /// Reads `size` bytes of content and the newline after them. Above `MAX_OBJECT` the bytes are
    /// skipped and the answer is an error.
    fn take(&mut self, size: usize, what: &str) -> Result<Vec<u8>> {
        if size > MAX_OBJECT {
            self.skip(size)?;
            return Err(Error(format!(
                "{what} is {size} bytes, more than the {} MiB this reader loads",
                MAX_OBJECT >> 20
            )));
        }
        let mut buf = vec![0; size + 1];
        self.stdout.read_exact(&mut buf)?;
        buf.pop();
        Ok(buf)
    }

    /// Discards `size` bytes of content and the newline after them, in chunks.
    fn skip(&mut self, size: usize) -> Result<()> {
        let mut left = size as u64 + 1;
        let mut chunk = [0u8; 64 * 1024];
        while left > 0 {
            let n = left.min(chunk.len() as u64) as usize;
            self.stdout.read_exact(&mut chunk[..n])?;
            left -= n as u64;
        }
        Ok(())
    }

    /// The batch protocol is line based: a newline in a name would split one request into two and
    /// answer for another object. Such names are refused here and the caller takes the slow path.
    fn check_line(rev: &str, path: &str) -> Result<()> {
        if rev.contains(['\n', '\r', '\0']) || path.contains(['\n', '\r', '\0']) {
            return Err(Error(
                "a revision or path with a line break cannot use the batch reader".into(),
            ));
        }
        Ok(())
    }

    /// File names directly inside `dir` at `rev`, read from the tree object with no new process.
    /// `None` when the directory is absent or the tree cannot be parsed as 20-byte object ids, so
    /// the caller can use `Git::list` instead.
    pub fn list(&mut self, rev: &str, dir: &str) -> Result<Option<Vec<String>>> {
        Self::check_line(rev, dir)?;
        writeln!(self.stdin, "{rev}:{dir}")?;
        self.stdin.flush()?;
        let mut head = String::new();
        self.stdout.read_line(&mut head)?;
        let Head::Object { kind, size } = parse_head(&head)? else {
            return Ok(None);
        };
        if kind != "tree" {
            self.skip(size)?;
            return Ok(None);
        }
        let buf = self.take(size, &format!("{rev}:{dir}"))?;
        let (mut names, mut i) = (Vec::new(), 0);
        while i < buf.len() {
            let Some(nul) = buf[i..].iter().position(|b| *b == 0) else {
                return Ok(None);
            };
            let entry = &buf[i..i + nul];
            let Some(sp) = entry.iter().position(|b| *b == b' ') else {
                return Ok(None);
            };
            names.push(String::from_utf8_lossy(&entry[sp + 1..]).into_owned());
            i += nul + 1 + 20;
            if i > buf.len() {
                return Ok(None);
            }
        }
        Ok(Some(names))
    }

    /// Bytes of the blob with this object id.
    pub fn read_blob(&mut self, sha: &str) -> Result<Vec<u8>> {
        Self::check_line(sha, "")?;
        if sha.is_empty() || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(Error(format!("{sha:?} is not an object id")));
        }
        writeln!(self.stdin, "{sha}")?;
        self.stdin.flush()?;
        let mut head = String::new();
        self.stdout.read_line(&mut head)?;
        let (kind, size) = match parse_head(&head)? {
            Head::Object { kind, size } => (kind, size),
            Head::Missing => return Err(Error(format!("object {sha} is missing"))),
            Head::Ambiguous => return Err(Error(format!("object id {sha} is ambiguous"))),
            Head::Submodule => {
                return Err(Error(format!("object {sha} is a submodule, not a file")))
            }
        };
        if kind != "blob" {
            self.skip(size)?;
            return Err(Error(format!("object {sha} is a {kind}, not a file")));
        }
        self.take(size, &format!("object {sha}"))
    }

    /// Whether `rev` names something that has a tree (a commit or a tree).
    fn has_tree(&mut self, rev: &str) -> Result<bool> {
        Self::check_line(rev, "")?;
        writeln!(self.stdin, "{rev}^{{tree}}")?;
        self.stdin.flush()?;
        let mut head = String::new();
        self.stdout.read_line(&mut head)?;
        match parse_head(&head)? {
            Head::Missing | Head::Ambiguous | Head::Submodule => Ok(false),
            Head::Object { kind, size } => {
                self.skip(size)?;
                Ok(kind == "tree")
            }
        }
    }

    /// Whether the entry `name` of the tree at `rev:dir` (`rev^{tree}` for the top level) is a
    /// gitlink. The raw tree object is read through this reader and parsed as `<mode> <name>\0`
    /// followed by a 20-byte id. Any other answer for the tree is "not a gitlink", and a malformed
    /// tree is an error.
    fn gitlink_in_parent(&mut self, rev: &str, dir: &str, name: &str) -> Result<bool> {
        let request = if dir.is_empty() {
            format!("{rev}^{{tree}}")
        } else {
            format!("{rev}:{dir}")
        };
        writeln!(self.stdin, "{request}")?;
        self.stdin.flush()?;
        let mut head = String::new();
        self.stdout.read_line(&mut head)?;
        let Head::Object { kind, size } = parse_head(&head)? else {
            return Ok(false);
        };
        if kind != "tree" {
            self.skip(size)?;
            return Ok(false);
        }
        // The size limit applies here too; a larger tree is skipped in chunks and reported.
        let buf = self.take(size, &request)?;
        let malformed = || Error(format!("{request} is not a tree"));
        let mut i = 0;
        while i < buf.len() {
            let nul = buf[i..]
                .iter()
                .position(|b| *b == 0)
                .ok_or_else(malformed)?;
            let entry = &buf[i..i + nul];
            let sp = entry
                .iter()
                .position(|b| *b == b' ')
                .ok_or_else(malformed)?;
            if &entry[sp + 1..] == name.as_bytes() {
                return Ok(&entry[..sp] == b"160000");
            }
            i += nul + 1 + 20;
        }
        Ok(false)
    }

    /// The answer for a path that git calls missing. Git 2.39 answers "missing" for a gitlink
    /// whose commit is not in the repository, where later git answers "submodule" (REVIEW-CLOSE3
    /// CL3-6). So the parent tree is read: a gitlink entry of that name is the submodule error,
    /// and anything else stays absent. This runs only on a "missing" answer.
    fn missing(&mut self, rev: &str, path: &str) -> Result<Option<Vec<u8>>> {
        let (dir, name) = path.rsplit_once('/').unwrap_or(("", path));
        if self.gitlink_in_parent(rev, dir, name)? {
            return Err(Error(format!("{rev}:{path} is a submodule, not a file")));
        }
        Ok(None)
    }

    /// Bytes of `rev:path`, or `None` when absent. A gitlink is an error, as on every path.
    pub fn read(&mut self, rev: &str, path: &str) -> Result<Option<Vec<u8>>> {
        Self::check_line(rev, path)?;
        writeln!(self.stdin, "{rev}:{path}")?;
        self.stdin.flush()?;
        let mut head = String::new();
        self.stdout.read_line(&mut head)?;
        match parse_head(&head)? {
            Head::Missing => self.missing(rev, path),
            Head::Ambiguous => Err(Error(format!("{rev} is ambiguous"))),
            Head::Submodule => Err(Error(format!("{rev}:{path} is a submodule, not a file"))),
            Head::Object { kind: "blob", size } => {
                self.take(size, &format!("{rev}:{path}")).map(Some)
            }
            Head::Object { kind, size } => {
                self.skip(size)?;
                Err(Error(format!("{rev}:{path} is a {kind}, not a file")))
            }
        }
    }

    pub fn read_text(&mut self, rev: &str, path: &str) -> Result<Option<String>> {
        match self.read(rev, path)? {
            None => Ok(None),
            Some(b) => String::from_utf8(b)
                .map(Some)
                .map_err(|_| Error(format!("{path} at {rev} is not valid UTF-8"))),
        }
    }
}

impl Drop for Batch {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
