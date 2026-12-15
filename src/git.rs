//! The only module that talks to git. It shells out to the `git` CLI (decision D16) and reads
//! objects at a revision, so no checkout is needed (D13).
use std::io::{BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, ChildStdout, Command, Output, Stdio};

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

#[derive(Clone, Debug)]
pub struct Git {
    dir: PathBuf,
}

impl Git {
    /// Opens a repository (working tree, bare repository or clone of a bundle).
    pub fn open(dir: impl Into<PathBuf>) -> Result<Git> {
        let git = Git { dir: dir.into() };
        git.run(&["rev-parse", "--git-dir"])
            .map_err(|e| Error(format!("{}: not a git repository ({e})", git.dir.display())))?;
        Ok(git)
    }

    fn raw(&self, args: &[&str]) -> Result<Output> {
        Ok(Command::new("git")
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
            .output()?)
    }

    fn run(&self, args: &[&str]) -> Result<String> {
        let out = self.raw(args)?;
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
        let spec = format!("{rev}^{{commit}}");
        Ok(self
            .run(&["rev-parse", "--verify", "--quiet", &spec])
            .map_err(|_| Error(format!("unknown revision {rev}")))?
            .trim()
            .to_string())
    }

    /// Bytes of a file at a revision, or `None` when the path is absent from that tree.
    pub fn read(&self, rev: &str, path: &str) -> Result<Option<Vec<u8>>> {
        let spec = format!("{rev}:{path}");
        let out = self.raw(&["cat-file", "blob", &spec])?;
        Ok(if out.status.success() {
            Some(out.stdout)
        } else {
            None
        })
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
        let spec = format!("{dir}/");
        let out = self.raw(&["ls-tree", "--name-only", rev, &spec])?;
        if !out.status.success() {
            return Ok(vec![]);
        }
        let text = String::from_utf8(out.stdout)?;
        Ok(text
            .lines()
            .filter_map(|l| l.rsplit('/').next())
            .map(str::to_string)
            .collect())
    }

    /// Tags ordered by the commit time of what they point at, then by name.
    pub fn tags(&self) -> Result<Vec<Tag>> {
        let mut tags = Vec::new();
        for name in self.lines(&["for-each-ref", "--format=%(refname:short)", "refs/tags"])? {
            let spec = format!("{name}^{{commit}}");
            let line = self.run(&["log", "-1", "--format=%H %ct", &spec])?;
            let mut parts = line.split_whitespace();
            let commit = parts.next().unwrap_or_default().to_string();
            let time = parts.next().unwrap_or("0").parse().unwrap_or(0);
            tags.push(Tag { name, commit, time });
        }
        tags.sort_by(|a, b| (a.time, &a.name).cmp(&(b.time, &b.name)));
        Ok(tags)
    }

    /// Commits that touched `path`, oldest first, with default history simplification.
    pub fn log_commits(&self, rev: &str, path: &str) -> Result<Vec<String>> {
        let mut v = self.lines(&["log", "--format=%H", rev, "--", path])?;
        v.reverse();
        Ok(v)
    }

    /// Every path ever added under `dir` in the history of `rev`, including paths deleted later.
    pub fn added_paths(&self, rev: &str, dir: &str) -> Result<Vec<String>> {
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

    pub fn is_ancestor(&self, ancestor: &str, descendant: &str) -> Result<bool> {
        let out = self.raw(&["merge-base", "--is-ancestor", ancestor, descendant])?;
        match out.status.code() {
            Some(0) => Ok(true),
            Some(1) => Ok(false),
            _ => Err(Error(format!("cannot compare {ancestor} and {descendant}"))),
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

impl Batch {
    /// Bytes of `rev:path`, or `None` when absent.
    pub fn read(&mut self, rev: &str, path: &str) -> Result<Option<Vec<u8>>> {
        writeln!(self.stdin, "{rev}:{path}")?;
        self.stdin.flush()?;
        let mut head = String::new();
        self.stdout.read_line(&mut head)?;
        let parts: Vec<&str> = head.split_whitespace().collect();
        match parts.as_slice() {
            [_, "missing"] => Ok(None),
            [_, "blob", size] => {
                let mut buf = vec![
                    0;
                    size.parse::<usize>()
                        .map_err(|_| Error(format!("bad size line {head:?}")))?
                ];
                self.stdout.read_exact(&mut buf)?;
                let mut nl = [0u8; 1];
                self.stdout.read_exact(&mut nl)?;
                Ok(Some(buf))
            }
            [_, other, size] => {
                let mut skip = vec![0; size.parse::<usize>().unwrap_or(0) + 1];
                self.stdout.read_exact(&mut skip)?;
                Err(Error(format!("{rev}:{path} is a {other}, not a file")))
            }
            _ => Err(Error(format!("unexpected answer from git: {head:?}"))),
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
