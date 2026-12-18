use super::{
    snapshot::archive, source, BTreeMap, Error, ExperimentSelection, Provider, Receipt, Result,
    Workspace,
};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{self, Read, Write};
use std::path::Path;

fn require_absent(path: &Path) -> Result<()> {
    match path.symlink_metadata() {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.into()),
        Ok(_) => Err(Error(format!(
            "choose a new snapshot file: {} already exists",
            path.display()
        ))),
    }
}

fn publish_blob(staged: &Path, destination: &mut fs::File, hash: &str, bytes: u64) -> Result<()> {
    let meta = staged.symlink_metadata()?;
    if !meta.is_file() || meta.is_symlink() || meta.len() != bytes {
        return Err(Error("invalid staged snapshot file".into()));
    }
    let mut input = fs::File::open(staged)?.take(bytes.saturating_add(1));
    let mut hasher = Sha256::new();
    let mut count = 0;
    let mut buffer = [0; 32768];
    loop {
        let length = input.read(&mut buffer)?;
        if length == 0 {
            break;
        }
        count += length as u64;
        if count > bytes {
            return Err(Error("staged snapshot file grew during publication".into()));
        }
        let chunk = &buffer[..length];
        hasher.update(chunk);
        destination.write_all(chunk)?;
    }
    if count != bytes || format!("{:x}", hasher.finalize()) != hash {
        return Err(Error("staged snapshot digest mismatch".into()));
    }
    destination.sync_all()?;
    Ok(())
}

impl Workspace {
    pub fn save(&self, path: &Path, keep: bool) -> Result<()> {
        if let Some(pin) = &self.receipt.experiment_selection {
            return self.save_experiment_selection(
                path,
                keep,
                &pin.experiment,
                &pin.view,
                &pin.sample,
            );
        }
        self.save_selection(
            path,
            keep,
            self.receipt.selected.clone(),
            self.receipt.sample.clone(),
        )
    }

    pub fn save_selection(
        &self,
        path: &Path,
        keep: bool,
        key: Option<String>,
        sample: Option<String>,
    ) -> Result<()> {
        let mut r = self.receipt.clone();
        if let Some(k) = &key {
            let doc = self
                .view
                .documents
                .get(k)
                .ok_or_else(|| Error("document unavailable".into()))?;
            if let Some(id) = &sample {
                if !doc
                    .measurement
                    .as_ref()
                    .and_then(|m| self.view.series.get(m))
                    .is_some_and(|s| s.samples.contains_key(id))
                {
                    return Err(Error("sample unavailable".into()));
                }
            }
        } else if sample.is_some() {
            return Err(Error("sample requires document".into()));
        }
        r.selected = key;
        r.sample = sample;
        r.experiment_selection = None;
        self.save_receipt(path, keep, r)
    }

    pub fn save_experiment_selection(
        &self,
        path: &Path,
        keep: bool,
        experiment: &str,
        view: &str,
        sample: &str,
    ) -> Result<()> {
        let mut r = self.receipt.clone();
        r.selected = None;
        r.sample = None;
        r.experiment_selection = Some(ExperimentSelection::from_workspace(
            self, experiment, view, sample,
        )?);
        self.save_receipt(path, keep, r)
    }

    fn save_receipt(&self, path: &Path, keep: bool, mut r: Receipt) -> Result<()> {
        r.retained = keep;
        r.validate()?;
        let name = path
            .file_name()
            .ok_or_else(|| Error("snapshot needs a file name".into()))?;
        let parent = std::path::absolute(path)?
            .parent()
            .ok_or_else(|| Error("snapshot needs a file name".into()))?
            .canonicalize()?;
        let path = parent.join(name);
        let dir = archive(&path);
        require_absent(&path)?;
        require_absent(&dir)?;
        for (id, local) in &self.mapping {
            if r.versions.contains_key(id)
                && local
                    .path
                    .canonicalize()
                    .is_ok_and(|base| parent.starts_with(base))
            {
                return Err(Error("save outside source folders".into()));
            }
        }

        let mut receipt = tempfile::NamedTempFile::new_in(&parent)?;
        receipt.write_all(&serde_json::to_vec_pretty(&r)?)?;
        receipt.as_file().sync_all()?;
        if !keep {
            return receipt
                .persist_noclobber(&path)
                .map(|_| ())
                .map_err(|e| e.error.into());
        }

        let stage = tempfile::tempdir_in(&parent)?;
        let mut blobs = BTreeMap::new();
        for (id, v) in &r.versions {
            if v.provider == Provider::Folder {
                let local = self
                    .mapping
                    .get(id)
                    .ok_or_else(|| Error(format!("map {id} before copying")))?;
                source::stage_folder(local, v, stage.path())
                    .map_err(|e| Error(format!("{id}: {}", e.0)))?;
                blobs.extend(
                    v.files
                        .values()
                        .map(|stamp| (stamp.hash.as_str(), stamp.bytes)),
                );
            }
        }

        // The archive directory reserves the name. The receipt is the commit marker.
        fs::create_dir(&dir)?;
        let mut published = Vec::new();
        let result = (|| {
            for (hash, bytes) in blobs {
                let target = dir.join(hash);
                let mut file = fs::File::create_new(&target)?;
                published.push(target);
                publish_blob(&stage.path().join(hash), &mut file, hash, bytes)?;
            }
            #[cfg(test)]
            crash_tests::abort_at("archive complete", &path);
            receipt.persist_noclobber(&path).map_err(|e| e.error)?;
            #[cfg(test)]
            crash_tests::abort_at("receipt published", &path);
            Ok(())
        })();
        if result.is_err() {
            for file in published {
                let _ = fs::remove_file(file);
            }
            let _ = fs::remove_dir(&dir);
        }
        result
    }
}

#[cfg(test)]
mod crash_tests {
    use super::*;
    use crate::solution::{Local, Mapping};
    use std::process::Command;

    const DESTINATION: &str = "PULSE_SNAPSHOT_TEST_DESTINATION";
    const BOUNDARY: &str = "PULSE_SNAPSHOT_TEST_BOUNDARY";
    const MEASUREMENT: &[u8] =
        include_bytes!("../../docs/examples/solution/measurements/series/a/latency.samples.json");
    const RAW: &str = include_str!("../../docs/examples/solution/research.solution.json");
    const SERIES: &str = "series/a/latency.samples.json";

    pub(super) fn abort_at(boundary: &str, path: &Path) {
        if std::env::var(BOUNDARY).as_deref() == Ok(boundary)
            && std::env::var_os(DESTINATION).as_deref() == Some(path.as_os_str())
        {
            let mut output = io::stdout().lock();
            writeln!(output, "aborting snapshot: {boundary}").unwrap();
            output.flush().unwrap();
            std::process::abort();
        }
    }

    fn mapping(root: &Path) -> Mapping {
        Mapping::from([(
            "measurements".into(),
            Local {
                path: root.join("source"),
                provider: Provider::Folder,
            },
        )])
    }

    #[test]
    #[ignore = "spawn only from the isolated publication test"]
    fn snapshot_worker() {
        let destination = std::path::PathBuf::from(std::env::var_os(DESTINATION).unwrap());
        let w = Workspace::load(RAW.into(), &mapping(destination.parent().unwrap())).unwrap();
        w.save(&destination, true).unwrap();
        panic!("snapshot returned without reaching the requested abort boundary");
    }

    #[test]
    fn aborted_publication_reopens_only_after_receipt_marker() {
        let workspace_target = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
        let project_path = if workspace_target.is_dir() {
            workspace_target.as_path()
        } else {
            Path::new(env!("CARGO_MANIFEST_DIR"))
        };
        for parent in [std::env::temp_dir(), project_path.to_owned()] {
            for (boundary, committed) in [("archive complete", false), ("receipt published", true)]
            {
                let temp = tempfile::tempdir_in(&parent).unwrap();
                let root = temp.path().canonicalize().unwrap();
                let source = root.join("source").join(SERIES);
                fs::create_dir_all(source.parent().unwrap()).unwrap();
                fs::write(&source, MEASUREMENT).unwrap();
                let destination = root.join("snapshot");
                let output = Command::new(std::env::current_exe().unwrap())
                    .args([
                        "--exact",
                        "solution::archive::crash_tests::snapshot_worker",
                        "--ignored",
                        "--nocapture",
                    ])
                    .current_dir(&root)
                    .env(DESTINATION, &destination)
                    .env(BOUNDARY, boundary)
                    .output()
                    .unwrap();
                let stdout = String::from_utf8_lossy(&output.stdout);
                let stderr = String::from_utf8_lossy(&output.stderr);
                assert!(
                    stdout.contains(&format!("aborting snapshot: {boundary}")),
                    "{}: {stdout}\n{stderr}",
                    root.display()
                );
                assert!(!output.status.success());
                assert!(!stderr.contains("panicked"));

                let reserved = archive(&destination);
                let blob = reserved.join(source::digest(MEASUREMENT));
                assert_eq!(fs::read(&blob).unwrap(), MEASUREMENT);
                let w = Workspace::load(RAW.into(), &mapping(&root)).unwrap();
                assert!(w.save(&destination, true).is_err());
                assert_eq!(fs::read(&blob).unwrap(), MEASUREMENT);
                let recovered = if committed {
                    destination
                } else {
                    assert!(!destination.exists());
                    assert!(Workspace::reopen(&destination, &Mapping::new()).is_err());
                    let retry = root.join("retry");
                    w.save(&retry, true).unwrap();
                    retry
                };
                fs::write(source, b"newer unpinned contents").unwrap();
                let reopened = Workspace::reopen(&recovered, &Mapping::new()).unwrap();
                let series = reopened.view.series.values().next().unwrap();
                assert_eq!(series.samples["A-02"], Some(18.4));
            }
        }
    }
}
