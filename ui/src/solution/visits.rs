//! An explicit visit references an immutable snapshot. Opening or refreshing never advances it.
use super::*;
#[cfg(test)]
mod tests;

#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Visit {
    pub file: String,
    hash: String,
}
pub(super) fn identity(m: &Manifest) -> String {
    format!("{}/{}", m.lab_id, m.solution_id)
}
impl Visit {
    pub fn from_snapshot(file: String, w: &SolutionView) -> Result<Self> {
        let file = std::path::absolute(file)?
            .into_os_string()
            .into_string()
            .map_err(|_| Error("snapshot path must be UTF-8".into()))?;
        let r = Receipt::read(Path::new(&file))?;
        if r.session != w.receipt.session
            || r.manifest_hash != w.receipt.manifest_hash
            || r.versions != w.receipt.versions
            || !r.missing.is_empty()
        {
            return Err(Error("snapshot does not match the reviewed session".into()));
        }
        Ok(Self {
            file,
            hash: digest(&serde_json::to_vec(&r)?),
        })
    }
    pub fn compare(&self, w: &SolutionView) -> Result<Changes> {
        let prior = Receipt::read(Path::new(&self.file))?;
        if self.hash != digest(&serde_json::to_vec(&prior)?) {
            return Err(Error("reviewed snapshot has been modified".into()));
        }
        w.changes(&prior)
    }
}

pub(super) struct WorkbenchVisit {
    workspace: Arc<SolutionView>,
    key: String,
    directory: tempfile::TempDir,
    visit: Visit,
    registration: Option<Box<pulse::solution::startup::Registration>>,
}

impl Studio {
    pub(crate) fn set_workbench_visit_location(&mut self, state: Option<&Path>) {
        self.workbench_visit_dir = state
            .and_then(|path| std::path::absolute(path).ok())
            .map(|path| path.with_extension("visits"));
    }

    pub(super) fn can_acknowledge_workbench_visit(&self, w: &SolutionView) -> bool {
        self.pending.is_none()
            && self.workbench_visit_dir.is_some()
            && self.opened_from.manifest_path().is_some()
            && w.receipt.missing.is_empty()
            && w.view.unavailable.is_empty()
            && w.view.problems.is_empty()
            && (self.basis != Basis::Confirmed
                || self.changes.as_ref().is_some_and(|change| {
                    change.manifest_changed || !change.repositories.is_empty()
                }))
    }

    pub(super) fn acknowledge_workbench_visit(&mut self, w: &Arc<SolutionView>) {
        if !self.can_acknowledge_workbench_visit(w) {
            return;
        }
        let Some(root) = self.workbench_visit_dir.clone() else {
            return;
        };
        let workspace = w.clone();
        let origin = self.opened_from.clone();
        let registration = self.startup.active.clone();
        self.run(move || {
            if let Some(reg) = &registration {
                if !origin
                    .manifest_path()
                    .is_some_and(|path| reg.matches(path, &workspace))
                {
                    return Err(Error(
                        "startup location changed, reopen before confirming".into(),
                    ));
                }
            }
            std::fs::create_dir_all(&root)?;
            let directory = tempfile::Builder::new()
                .prefix("visit-")
                .tempdir_in(&root)?;
            let path = directory.path().join("snapshot.json");
            let file = path
                .to_str()
                .ok_or_else(|| Error("snapshot path must be UTF-8".into()))?;
            workspace.save_selection(&path, false, None, None)?;
            let visit = Visit::from_snapshot(file.to_owned(), &workspace)?;
            let registration = registration
                .map(|reg| reg.with_baseline(&workspace, &path).map(Box::new))
                .transpose()?;
            Ok(Outcome::WorkbenchVisit(Box::new(WorkbenchVisit {
                key: origin.visit_key(&workspace.manifest),
                workspace,
                directory,
                visit,
                registration,
            })))
        });
    }

    pub(super) fn install_workbench_visit(&mut self, saved: WorkbenchVisit) {
        if !self.workspace.as_ref().is_some_and(|current| {
            Arc::ptr_eq(current, &saved.workspace)
                && self.opened_from.visit_key(&current.manifest) == saved.key
        }) {
            return;
        }
        let _ = saved.directory.keep();
        if let Some(reg) = saved.registration {
            self.registered(reg);
        } else {
            self.prefs.visits.insert(saved.key, saved.visit);
        }
        self.basis = Basis::Confirmed;
        self.changes = Some(Changes::default());
        self.message = widgets::Lang(self.prefs.pl)
            .t("Visit confirmed", "Potwierdzono wizytę")
            .into();
        self.failed = false;
    }
}

#[derive(Default, PartialEq)]
pub(super) enum Basis {
    #[default]
    Previous,
    Confirmed,
    Manual,
    Unavailable,
}
impl Basis {
    pub fn title(&self, l: widgets::Lang) -> &'static str {
        match self {
            Self::Previous => l.title(Widget::Changes),
            Self::Confirmed => l.t("Since confirmed visit", "Od potwierdzonej wizyty"),
            Self::Manual => l.t("Snapshot comparison", "Porównanie z zapisem"),
            Self::Unavailable => l.t(
                "Confirmed snapshot unavailable",
                "Potwierdzony zapis niedostępny",
            ),
        }
    }
}
