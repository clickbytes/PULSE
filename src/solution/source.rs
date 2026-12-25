use super::*;
use crate::git::Git;
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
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
fn preview(m: &Manifest, repo: &str, path: &str) -> bool {
    path.ends_with(".md")
        || path.ends_with(".samples.json")
        || data_schema::sidecar(m, repo, path)
        || ((path.ends_with(".json") || path.ends_with(".csv"))
            && m.experiments.iter().any(|e| {
                e.repo == repo
                    && (e.manifest == path
                        || e.dataset == path
                        || e.history.as_ref().is_some_and(|h| h.path == path))
            }))
}
fn wanted(m: &Manifest, id: &str, path: &str) -> bool {
    m.uses(id).any(|(_, b)| b.relative(path).is_some())
}
pub(super) const PREVIEW_LIMIT: u64 = 4 * 1024 * 1024;
impl Readout {
    fn preview(
        &mut self,
        path: &str,
        size: u64,
        get: impl FnOnce() -> Result<Vec<u8>>,
    ) -> Result<()> {
        if size > PREVIEW_LIMIT {
            self.problems.push(format!("{path}: preview exceeds 4 MiB"))
        } else if let Ok(s) = String::from_utf8(get()?) {
            self.text.insert(path.into(), s);
        } else {
            self.problems.push(format!("{path}: invalid UTF-8"))
        }
        Ok(())
    }
}
fn git(
    m: &Manifest,
    id: &str,
    local: &Local,
    pin: Option<&Version>,
    preview_text: bool,
) -> Result<(String, Readout)> {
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
    let mut batch = preview_text.then(|| g.batch()).transpose()?;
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
        if let Some(batch) = batch.as_mut().filter(|_| preview(m, id, path)) {
            out.preview(path, bytes, || batch.read_blob(object))?;
        }
    }
    if let Some(batch) = batch.as_mut() {
        for path in data_schema::additional_previews(m, id, &out) {
            let stamp = out.files[&path].clone();
            let (_, object) = stamp.hash.split_once(':').expect("Git stamp has algorithm");
            out.preview(&path, stamp.bytes, || batch.read_blob(object))?;
        }
    }
    Ok((format!("{algo}:{sha}"), out))
}

fn checked_file(
    path: &Path,
    read_text: bool,
    copy: Option<(&mut fs::File, u64)>,
) -> Result<(Stamp, Vec<u8>)> {
    let meta = path.symlink_metadata()?;
    if !meta.is_file() || meta.is_symlink() {
        return Err(Error(format!("not a regular file {}", path.display())));
    }
    let file = fs::File::open(path)?;
    let mut input = (&file).take(meta.len().saturating_add(1));
    let mut copy = copy;
    let mut hasher = Sha256::new();
    let mut text = Vec::new();
    let mut buf = [0; 32768];
    let mut bytes = 0;
    loop {
        let count = input.read(&mut buf)?;
        if count == 0 {
            break;
        }
        hasher.update(&buf[..count]);
        bytes += count as u64;
        if let Some((dest, limit)) = copy.as_mut() {
            if bytes > *limit {
                return Err(Error("file exceeds captured size".into()));
            }
            dest.write_all(&buf[..count])?;
        }
        if read_text && bytes <= PREVIEW_LIMIT {
            text.extend_from_slice(&buf[..count]);
        }
    }
    if bytes != meta.len() || meta.modified()? != file.metadata()?.modified()? {
        return Err(Error("file changed while reading".into()));
    }
    Ok((
        Stamp {
            hash: digest_hex(hasher),
            bytes,
        },
        text,
    ))
}
fn digest_hex(h: Sha256) -> String {
    format!("{:x}", h.finalize())
}

fn scan(m: &Manifest, id: &str, base: &Path, preview_text: bool) -> Result<Readout> {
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
            let read_text = preview_text && preview(m, id, &name);
            let (stamp, data) = checked_file(&p, read_text, None)?;
            if read_text {
                out.preview(&name, stamp.bytes, || Ok(data))?
            }
            out.files.insert(name, stamp);
        }
    }
    Ok(out)
}

fn read_source(
    m: &Manifest,
    id: &str,
    local: &Local,
    pin: Option<&Version>,
    preview_text: bool,
) -> Result<(String, Readout)> {
    if pin.is_some_and(|v| v.provider != local.provider) {
        return Err(Error("provider mismatch".into()));
    }
    if local.provider == Provider::Git {
        return git(m, id, local, pin, preview_text);
    }
    let mut out = scan(m, id, &local.path, preview_text)?;
    if preview_text {
        let base = local.path.canonicalize()?;
        for path in data_schema::additional_previews(m, id, &out) {
            let stamp = out.files[&path].clone();
            let input = base.join(path.replace('/', std::path::MAIN_SEPARATOR_STR));
            out.preview(&path, stamp.bytes, || {
                if input.canonicalize()? != input {
                    return Err(Error(format!("unsafe path or link: {path}")));
                }
                let (actual, data) = checked_file(&input, true, None)?;
                if actual != stamp {
                    return Err(Error(format!("digest mismatch for {path}")));
                }
                Ok(data)
            })?;
        }
    }
    if scan(m, id, &local.path, false)?.files != out.files {
        return Err(Error("folder changed while reading".into()));
    }
    let revision = format!("sha256:{}", digest(&serde_json::to_vec(&out.files)?));
    Ok((revision, out))
}

pub fn read(
    m: &Manifest,
    id: &str,
    local: &Local,
    pin: Option<&Version>,
) -> Result<(Version, Readout)> {
    let (revision, out) = read_source(m, id, local, pin, true)?;
    Ok((
        Version {
            provider: local.provider,
            revision,
            files: out.files.clone(),
        },
        out,
    ))
}

pub(super) fn inventory(
    manifest: &Manifest,
    repository: &str,
    local: &Local,
) -> Result<(Version, Vec<String>)> {
    let (revision, out) = read_source(manifest, repository, local, None, false)?;
    Ok((
        Version {
            provider: local.provider,
            revision,
            files: out.files,
        },
        out.problems,
    ))
}

pub(super) fn stage_folder(local: &Local, version: &Version, dir: &Path) -> Result<()> {
    if local.provider != Provider::Folder {
        return Err(Error("provider mismatch".into()));
    }
    let base = local.path.canonicalize()?;
    for (path, stamp) in &version.files {
        validate_reference(path, stamp)?;
        let input = base.join(path.replace('/', std::path::MAIN_SEPARATOR_STR));
        if input.canonicalize()? != input {
            return Err(Error(format!("unsafe path or link: {path}")));
        }
        let destination = dir.join(&stamp.hash);
        if destination.try_exists()? {
            if checked_file(&input, false, None)?.0 != *stamp {
                return Err(Error(format!("digest mismatch for {path}")));
            }
        } else {
            let mut file = fs::File::create_new(&destination)?;
            if checked_file(&input, false, Some((&mut file, stamp.bytes)))?.0 != *stamp {
                return Err(Error(format!("digest mismatch for {path}")));
            }
            file.sync_all()?;
        }
    }
    Ok(())
}

fn validate_reference(path: &str, stamp: &Stamp) -> Result<()> {
    if !safe(path) || stamp.hash.len() != 64 || !stamp.hash.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(Error("invalid archive reference".into()));
    }
    Ok(())
}

fn archive_directory(dir: &Path) -> Result<()> {
    let meta = dir.symlink_metadata()?;
    if !meta.is_dir() || meta.is_symlink() {
        return Err(Error("invalid archive directory".into()));
    }
    Ok(())
}

fn archived_blob(dir: &Path, path: &str, stamp: &Stamp, read_text: bool) -> Result<Vec<u8>> {
    validate_reference(path, stamp)?;
    let (actual, data) = checked_file(
        &dir.join(&stamp.hash),
        read_text && stamp.bytes <= PREVIEW_LIMIT,
        None,
    )?;
    if actual != *stamp {
        return Err(Error(format!("digest mismatch for {path}")));
    }
    Ok(data)
}

pub(super) fn archived_selected(
    dir: &Path,
    v: &Version,
    wants_text: impl Fn(&str) -> bool,
) -> Result<Readout> {
    archive_directory(dir)?;
    let mut out = Readout::default();
    for (path, stamp) in &v.files {
        let read_text = wants_text(path);
        let data = archived_blob(dir, path, stamp, read_text)?;
        if read_text {
            out.preview(path, stamp.bytes, || Ok(data))?;
        }
    }
    Ok(out)
}

/// Read additional selected content against the stamp already verified by the inventory pass.
pub(super) fn archived_preview(dir: &Path, path: &str, stamp: &Stamp) -> Result<Option<String>> {
    archive_directory(dir)?;
    let data = archived_blob(dir, path, stamp, true)?;
    Ok((stamp.bytes <= PREVIEW_LIMIT)
        .then(|| String::from_utf8(data).ok())
        .flatten())
}

pub fn archived(dir: &Path, v: &Version, m: &Manifest, repo: &str) -> Result<Readout> {
    let mut out = archived_selected(dir, v, |path| preview(m, repo, path))?;
    out.files = v.files.clone();
    for path in data_schema::additional_previews(m, repo, &out) {
        let stamp = out.files[&path].clone();
        out.preview(&path, stamp.bytes, || {
            archived_blob(dir, &path, &stamp, true)
        })?;
    }
    Ok(out)
}
