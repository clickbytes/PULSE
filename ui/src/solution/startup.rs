//! An opt-in overview. Source checks never open an inbox or advance a visit.
mod list;
mod scan;
#[cfg(test)]
mod tests;
use super::*;
use pulse::solution::startup::{Registration, StartupStatus, Summary};
use widgets::{card, identifier, reveal_focus, Lang};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub(super) enum Entry {
    Registered(Box<Registration>),
    Unknown(serde_json::Value),
}

impl Entry {
    fn get(&self) -> Option<&Registration> {
        match self {
            Self::Registered(r) => Some(r),
            Self::Unknown(_) => None,
        }
    }
}

#[derive(Default)]
pub(super) struct Panel {
    pub shown: bool,
    pub active: Option<Box<Registration>>,
    scan: scan::Scan,
    removing: Option<PathBuf>,
    registering: bool,
}

pub(super) fn open_known(entries: &[Entry], path: &Path) -> Option<Result<Workspace>> {
    entries
        .iter()
        .filter_map(Entry::get)
        .find(|r| r.locator() == path)
        .map(Registration::open)
}

pub(super) fn comparison(
    entries: &[Entry],
    origin: &OpenedFrom,
    w: &Workspace,
) -> Option<Comparison> {
    let path = origin.manifest_path()?;
    let reg = entries
        .iter()
        .filter_map(Entry::get)
        .find(|r| r.locator() == path)?;
    if !reg.matches(path, w) {
        return Some(Comparison::Previous(None));
    }
    Some(Comparison::Registered(
        Box::new(reg.clone()),
        reg.compare(w),
    ))
}

impl Studio {
    pub(crate) fn start_if_registered(&mut self) {
        if !self.prefs.startup.is_empty() {
            self.active = true;
            self.startup.shown = true;
            self.startup.scan.refresh(&self.prefs.startup);
        }
    }

    pub(super) fn registered(&mut self, reg: Box<Registration>) {
        self.prefs.startup.retain(|entry| {
            entry
                .get()
                .is_none_or(|old| old.path() != reg.path() && old.locator() != reg.locator())
        });
        self.startup.active = Some(reg.clone());
        self.prefs.startup.push(Entry::Registered(reg));
        self.startup.registering = false;
        self.startup.scan.refresh(&self.prefs.startup);
    }

    pub(super) fn registration_form(&mut self, ui: &mut Ui, l: Lang, w: &SolutionView) {
        let Some(path) = self.opened_from.manifest_path() else {
            return;
        };
        let path = path.to_owned();
        card(ui, l.t("Startup review", "Przegląd przy starcie"), |ui| {
            ui.label(path.display().to_string());
            if let Some(reg) = &self.startup.active {
                ui.label(l.t(
                    "This location is included.",
                    "Ta lokalizacja jest na liście.",
                ));
                if let Some(file) = reg.baseline_path() {
                    ui.weak(file.display().to_string());
                } else {
                    ui.weak(l.t(
                        "Confirm a visit when saving a snapshot to establish a baseline.",
                        "Aby ustalić punkt odniesienia, potwierdź wizytę przy zapisie sesji.",
                    ));
                }
                return;
            }
            if self
                .prefs
                .startup
                .iter()
                .filter_map(Entry::get)
                .any(|reg| reg.locator() == path)
            {
                ui.colored_label(theme::AMBER(), l.t("Another mapping or manifest is registered here. Remove its startup entry to replace it.","Ta lokalizacja ma inne źródła lub opis. Usuń poprzedni wpis przed dodaniem nowego."));
                return;
            }
            if !w.view.unavailable.is_empty() || !w.view.problems.is_empty() {
                ui.weak(l.t(
                    "Requires complete live sources",
                    "Wymagane kompletne bieżące źródła",
                ));
                return;
            }
            if !self.startup.registering {
                self.startup.registering = reveal_focus(ui.button(l.t(
                    "Check this solution at startup",
                    "Sprawdzaj to rozwiązanie przy starcie",
                )))
                .clicked();
                return;
            }
            ui.label(l.t("At startup PULSE will check these local sources for file changes. Confirm a visit separately in History.","Przy starcie PULSE sprawdzi zmiany plików w tych źródłach lokalnych. Wizytę potwierdź osobno w historii."));
            identifier(ui, "Manifest", &w.receipt.manifest_hash);
            for (id, source) in &w.mapping {
                ui.label(format!(
                    "{id} · {:?} · {}",
                    source.provider,
                    source.path.display()
                ));
            }
            ui.horizontal_wrapped(|ui| {
                if reveal_focus(ui.button(l.t("Include in startup review", "Dodaj do przeglądu")))
                    .clicked()
                {
                    let Some(w) = self.workspace.clone() else {
                        return;
                    };
                    self.run(move || {
                        Ok(Outcome::Registered(Box::new(Registration::approve(
                            &path, &w, None,
                        )?)))
                    });
                }
                if reveal_focus(ui.button(l.t("Cancel registration", "Anuluj dodawanie"))).clicked()
                {
                    self.startup.registering = false;
                }
            });
        });
    }

    pub(super) fn open_registered(&mut self, reg: Registration, baseline: bool) {
        if baseline {
            self.read_workspace(move || {
                let file = reg
                    .baseline_path()
                    .ok_or_else(|| Error("no confirmed visit".into()))?
                    .to_owned();
                Ok(Read::Loaded(
                    Box::new(reg.open_baseline()?),
                    OpenedFrom::Receipt(file),
                ))
            });
        } else {
            self.read_workspace(move || {
                let path = reg.locator().to_owned();
                Ok(Read::Loaded(
                    Box::new(reg.open()?),
                    OpenedFrom::Manifest {
                        path,
                        mapping: None,
                    },
                ))
            });
        }
    }
}

impl Panel {
    #[cfg(test)]
    pub fn checking(&self) -> bool {
        self.shown && self.scan.running()
    }
    pub fn installed(&mut self) {
        self.active = None;
        self.shown = false;
        self.registering = false;
        self.removing = None;
    }
}
