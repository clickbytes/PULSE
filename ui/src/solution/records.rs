use super::*;
use widgets::{reveal_focus, Lang};

pub(crate) struct Target {
    pub path: PathBuf,
    pub revision: String,
    pub id: String,
}

pub(super) enum Return {
    InRecords,
    RestoreFocus,
}

pub(super) fn button(ui: &mut Ui, l: Lang, restore: bool) -> bool {
    let response = reveal_focus(ui.button(l.t("Inspect Git record", "Otwórz rekord Git")))
        .on_hover_text(l.t(
            "Open the captured revision in Records",
            "Otwórz zapisaną wersję w Records",
        ));
    if restore {
        response.request_focus();
        response.scroll_to_me(None);
    }
    response.clicked()
}

impl Target {
    pub(super) fn resolve(w: &SolutionView, doc: &Document) -> Option<Self> {
        // The Records inspector resolves canonical IDs in a single committed tree.
        if doc.kind == "markdown" || doc.path != format!("{}/{}.md", doc.kind, doc.id) {
            return None;
        }
        let version = w.receipt.versions.get(&doc.repo)?;
        if version.provider != Provider::Git || !version.files.contains_key(&doc.path) {
            return None;
        }
        // A canonical path comes from a root binding. Its receipt therefore also
        // covers any other canonical path the legacy inspector could match by ID.
        if pulse::record::KINDS.iter().any(|dir| {
            *dir != doc.kind && version.files.contains_key(&format!("{dir}/{}.md", doc.id))
        }) {
            return None;
        }
        let (_, revision) = version.revision.split_once(':')?;
        Some(Self {
            path: w.mapping.get(&doc.repo)?.path.clone(),
            revision: revision.to_owned(),
            id: doc.id.clone(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_an_alias_the_inspector_could_resolve_to_another_file() {
        let mut workspace = super::super::testkit::workspace();
        let doc = &workspace.view.documents["lab-01/latency/papers/claims/C-0013.md"];
        let version = workspace.receipt.versions.get_mut("papers").unwrap();
        version.provider = Provider::Git;
        version.revision = format!("sha1:{}", "a".repeat(40));
        let stamp = version.files["claims/C-0013.md"].clone();
        assert!(Target::resolve(&workspace, doc).is_some());

        workspace
            .receipt
            .versions
            .get_mut("papers")
            .unwrap()
            .files
            .insert("questions/C-0013.md".into(), stamp);
        assert!(Target::resolve(&workspace, doc).is_none());
    }
}

impl Studio {
    pub(crate) fn records_back_button(&mut self, ui: &mut Ui) {
        let l = Lang(self.prefs.pl);
        if self.can_return_from_records()
            && reveal_focus(ui.button(l.t("Back to Research", "Wróć do badań")))
                .on_hover_text("Alt+←")
                .clicked()
        {
            self.resume_research();
        }
    }

    pub(super) fn take_records_focus(&mut self) -> bool {
        if matches!(self.records_return, Some(Return::RestoreFocus)) {
            self.records_return = None;
            return true;
        }
        false
    }

    pub(crate) fn entered_records(&mut self) {
        self.active = false;
        self.records_return = Some(Return::InRecords);
    }

    pub(crate) fn can_return_from_records(&self) -> bool {
        !self.active && matches!(self.records_return, Some(Return::InRecords))
    }

    pub(crate) fn resume_research(&mut self) {
        if self.can_return_from_records() {
            self.records_return = Some(Return::RestoreFocus);
        }
        self.active = true;
    }
}
