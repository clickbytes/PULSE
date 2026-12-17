use super::{snapshot::archive, source, Error, Provider, Result, Workspace};
use std::fs;
use std::io::{self, Write};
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

impl Workspace {
    pub fn save(&self, path: &Path, keep: bool) -> Result<()> {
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
        r.retained = keep;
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
        for (id, v) in &r.versions {
            if v.provider == Provider::Folder {
                let local = self
                    .mapping
                    .get(id)
                    .ok_or_else(|| Error(format!("map {id} before copying")))?;
                source::stage_folder(local, v, stage.path())
                    .map_err(|e| Error(format!("{id}: {}", e.0)))?;
            }
        }

        // The archive directory reserves the name. The receipt is the commit marker.
        fs::create_dir(&dir)?;
        let mut published = Vec::new();
        let result = (|| {
            for entry in fs::read_dir(stage.path())? {
                let entry = entry?;
                let target = dir.join(entry.file_name());
                fs::hard_link(entry.path(), &target)?;
                published.push(target);
            }
            receipt.persist_noclobber(&path).map_err(|e| e.error)?;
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
