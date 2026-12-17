use super::*;

impl Board<'_> {
    pub(super) fn provenance(&self, ui: &mut Ui) {
        let l = self.l;
        card(ui, l.t("Provenance", "Pochodzenie"), |ui| {
            let r = &self.w.receipt;
            identifier(ui, l.t("Session", "Sesja"), &r.session);
            identifier(ui, "SHA-256", &r.manifest_hash);
            ui.weak(&r.importer);
            if let Some(doc) = self
                .nav
                .current
                .document
                .as_ref()
                .and_then(|k| self.w.view.documents.get(k))
            {
                if let Some(file) = r
                    .versions
                    .get(&doc.repo)
                    .and_then(|v| v.files.get(&doc.path))
                {
                    identifier(ui, &doc.id, &file.hash)
                }
            }
        });
        for repo in &self.w.manifest.repositories {
            ui.push_id(&repo.id, |ui| {
                card(ui, &repo.name, |ui| {
                    if let Some(reason) = self.w.view.unavailable.get(&repo.id) {
                        ui.colored_label(theme::AMBER(), reason);
                    }
                    if let Some(v) = self.w.receipt.versions.get(&repo.id) {
                        identifier(ui, &format!("{:?}", v.provider), &v.revision);
                        ui.collapsing(
                            format!("{} · {}", l.t("Files", "Pliki"), v.files.len()),
                            |ui| {
                                let range = widgets::page(ui, l, &repo.id, v.files.len());
                                for (path, file) in
                                    v.files.iter().skip(range.start).take(range.len())
                                {
                                    identifier(ui, path, &file.hash);
                                }
                            },
                        );
                    }
                })
            });
        }
        for p in &self.w.view.problems {
            ui.colored_label(theme::AMBER(), p);
        }
    }
}
