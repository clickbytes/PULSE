//! A range typed on a page fills the scope of a draft; it never replaces written text.
use super::*;

#[cfg(test)]
mod tests;

impl Studio {
    pub(in crate::solution) fn draft_with_scope(
        &mut self,
        w: &SolutionView,
        study: &str,
        scope: &str,
    ) -> Result<()> {
        let l = Lang(self.prefs.pl);
        let key = draft_key(&self.opened_from, w).ok_or_else(|| {
            Error(
                l.t(
                    "A claim draft cannot be kept for this opened file.",
                    "Dla tego otwartego pliku nie można przechować szkicu tezy.",
                )
                .into(),
            )
        })?;
        self.draft_buffer(&key, w);
        let buffer = self.drafts.buffers.entry(key.clone()).or_default();
        buffer.narrow(study, scope, l)?;
        self.save_draft(&key, w);
        self.settings = false;
        self.inbox.close();
        self.checks.shown = false;
        self.drafts.shown = true;
        Ok(())
    }
}

impl Buffer {
    fn narrow(&mut self, study: &str, scope: &str, l: Lang) -> Result<()> {
        if !self.claim.scope.is_empty() && self.claim.scope != scope {
            return Err(Error(
                l.t(
                    "Your draft already has a scope. Open Draft claim to change or clear it.",
                    "Szkic ma już zakres. Otwórz Szkic tezy, aby go zmienić lub wyczyścić.",
                )
                .into(),
            ));
        }
        let empty = ClaimDraft {
            study: self.claim.study.clone(),
            ..Default::default()
        };
        if self.claim.study != study
            && (self.claim != empty || !self.output.is_empty() || self.sample.is_some())
        {
            return Err(Error(
                l.t(
                    "Your draft belongs to another study. Resolve it in Draft claim first.",
                    "Szkic dotyczy innego badania. Najpierw sprawdź go w widoku Szkic tezy.",
                )
                .into(),
            ));
        }
        self.claim.study = study.into();
        self.claim.scope = scope.into();
        self.exported = false;
        self.invalidate();
        Ok(())
    }
}
