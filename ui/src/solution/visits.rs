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
