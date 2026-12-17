use super::*;
use crate::git::Git;
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::PathBuf;

pub type Mapping = BTreeMap<String, Local>;
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Local {
    pub provider: Provider,
    pub path: PathBuf,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    Git,
    #[default]
    Folder,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stamp {
    pub hash: String,
    pub bytes: u64,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Version {
    pub provider: Provider,
    pub revision: String,
    pub files: BTreeMap<String, Stamp>,
}
#[derive(Default)]
pub struct Readout {
    pub files: BTreeMap<String, Stamp>,
    pub text: BTreeMap<String, String>,
    pub problems: Vec<String>,
}

pub fn digest(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn preview(path: &str) -> bool {
    path.ends_with(".md") || path.ends_with(".samples.json")
}
fn wanted(m: &Manifest, id: &str, path: &str) -> bool {
    m.uses(id).any(|(_, b)| b.relative(path).is_some())
}
const LIMIT: u64 = 4 * 1024 * 1024;
impl Readout {
    fn preview(
        &mut self,
        path: &str,
        size: u64,
        get: impl FnOnce() -> Result<Vec<u8>>,
    ) -> Result<()> {
        if !preview(path) {
            return Ok(());
        }
        if size > LIMIT {
            self.problems.push(format!("{path}: preview exceeds 4 MiB"))
        } else if let Ok(s) = String::from_utf8(get()?) {
            self.text.insert(path.into(), s);
        } else {
            self.problems.push(format!("{path}: invalid UTF-8"))
        }
        Ok(())
    }
}
fn git(m: &Manifest, id: &str, local: &Local, pin: Option<&Version>) -> Result<(Version, Readout)> {
    let g = Git::open(&local.path)?;
    if !g.is_toplevel() {
        return Err(Error("choose repository root".into()));
    }
    let rev = match pin {
        Some(v) => v
            .revision
            .split_once(':')
            .map(|(_, x)| x)
            .filter(|x| matches!(x.len(), 40 | 64) && x.bytes().all(|c| c.is_ascii_hexdigit()))
            .ok_or_else(|| Error("invalid pinned git id".into()))?,
        None => "HEAD",
    };
    let sha = g.commit(rev)?;
    let algo = if sha.len() == 40 { "sha1" } else { "sha256" };
    let entries = g.recursive_inventory(&sha)?;
    let mut batch = g.batch()?;
    let mut out = Readout::default();
    for row in entries.split_terminator('\0') {
        let (head, path) = row
            .split_once('\t')
            .ok_or_else(|| Error("invalid tree entry".into()))?;
        if !wanted(m, id, path) {
            continue;
        }
        let fields: Vec<_> = head.split_whitespace().collect();
        let [mode, "blob", object, len] = fields.as_slice() else {
            out.problems.push(format!("{path}: gitlink skipped"));
            continue;
        };
        if *mode == "120000" || !safe(path) {
            out.problems
                .push(format!("{path}: unsafe path or link skipped"));
            continue;
        }
        let bytes = len.parse().map_err(|_| Error("invalid blob size".into()))?;
        out.files.insert(
            path.into(),
            Stamp {
                hash: format!("{algo}:{object}"),
                bytes,
            },
        );
        out.preview(path, bytes, || batch.read_blob(object))?;
    }
    Ok((
        Version {
            provider: Provider::Git,
            revision: format!("{algo}:{sha}"),
            files: out.files.clone(),
        },
        out,
    ))
}

fn checked_file(path: &Path, copy: Option<&Path>, read_text: bool) -> Result<(Stamp, Vec<u8>)> {
    let meta = path.symlink_metadata()?;
    if !meta.is_file() || meta.is_symlink() {
        return Err(Error(format!("not a regular file {}", path.display())));
    }
    let mut file = fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut text = Vec::new();
    let mut buf = [0; 32768];
    let mut bytes = 0;
    loop {
        let count = file.read(&mut buf)?;
        if count == 0 {
            break;
        }
        hasher.update(&buf[..count]);
        bytes += count as u64;
        if read_text && bytes <= LIMIT {
            text.extend_from_slice(&buf[..count]);
        }
    }
    if bytes != meta.len() || meta.modified()? != file.metadata()?.modified()? {
        return Err(Error("file changed while reading".into()));
    }
    let hash = digest_hex(hasher);
    if let Some(dir) = copy {
        let dest = dir.join(&hash);
        if !dest.exists() {
            let mut f = fs::File::create_new(&dest)?;
            std::io::copy(&mut fs::File::open(path)?, &mut f)?;
        }
        if checked_file(&dest, None, false)?.0.hash != hash {
            return Err(Error("copy digest mismatch".into()));
        }
    }
    Ok((Stamp { hash, bytes }, text))
}
fn digest_hex(h: Sha256) -> String {
    format!("{:x}", h.finalize())
}

fn scan(
    m: &Manifest,
    id: &str,
    base: &Path,
    copy: Option<&Path>,
    preview_text: bool,
) -> Result<Readout> {
    let base = base.canonicalize()?;
    let mut out = Readout::default();
    let mut dirs = vec![base.clone()];
    while let Some(dir) = dirs.pop() {
        for e in fs::read_dir(dir)? {
            let e = e?;
            let p = e.path();
            let name = p
                .strip_prefix(&base)
                .unwrap()
                .to_str()
                .ok_or_else(|| Error("non UTF-8 path".into()))?
                .replace(std::path::MAIN_SEPARATOR, "/");
            if e.file_name().eq_ignore_ascii_case(".git") {
                continue;
            }
            let include = wanted(m, id, &name);
            if !include
                && !m
                    .uses(id)
                    .any(|(_, b)| Path::new(&b.root).starts_with(&name))
            {
                continue;
            }
            let ty = e.file_type()?;
            if !safe(&name) || ty.is_symlink() || p.canonicalize()? != p {
                return Err(Error(format!("unsafe path or link: {name}")));
            }
            if ty.is_dir() {
                dirs.push(p);
                continue;
            }
            if !include {
                continue;
            }
            let (stamp, data) = checked_file(&p, copy, preview_text && preview(&name))?;
            if preview_text {
                out.preview(&name, stamp.bytes, || Ok(data))?
            }
            out.files.insert(name, stamp);
        }
    }
    Ok(out)
}

pub fn read(
    m: &Manifest,
    id: &str,
    local: &Local,
    pin: Option<&Version>,
    copy: Option<&Path>,
) -> Result<(Version, Readout)> {
    if pin.is_some_and(|v| v.provider != local.provider) {
        return Err(Error("provider mismatch".into()));
    }
    if local.provider == Provider::Git {
        return git(m, id, local, pin);
    }
    let out = scan(m, id, &local.path, copy, true)?;
    if scan(m, id, &local.path, None, false)?.files != out.files {
        return Err(Error("folder changed while reading".into()));
    }
    let revision = format!("sha256:{}", digest(&serde_json::to_vec(&out.files)?));
    Ok((
        Version {
            provider: Provider::Folder,
            revision,
            files: out.files.clone(),
        },
        out,
    ))
}

pub fn archived(dir: &Path, v: &Version) -> Result<Readout> {
    let mut out = Readout::default();
    for (path, stamp) in &v.files {
        if !safe(path)
            || stamp.hash.len() != 64
            || !stamp.hash.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return Err(Error("invalid archive reference".into()));
        }
        let (actual, data) = checked_file(&dir.join(&stamp.hash), None, preview(path))?;
        if actual != *stamp {
            return Err(Error(format!("digest mismatch for {path}")));
        }
        out.preview(path, stamp.bytes, || Ok(data))?;
        out.files.insert(path.clone(), actual);
    }
    Ok(out)
}
