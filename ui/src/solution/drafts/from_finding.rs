//! An accepted occurrence can identify a sample, but supplies no new claim wording.
use super::*;

impl Studio {
    pub(in crate::solution) fn draft_from_finding(
        &mut self,
        w: &SolutionView,
        sample: &FrozenSample,
    ) -> Result<()> {
        let l = Lang(self.prefs.pl);
        let invalid = || {
            Error(
                l.t(
                    "The finding no longer matches the loaded study.",
                    "Ustalenie nie odpowiada wczytanej wersji badania.",
                )
                .into(),
            )
        };
        let key = draft_key(&self.opened_from, w).ok_or_else(invalid)?;
        let study = sample
            .experiment()
            .map(|e| e.selection.node.as_str())
            .or_else(|| {
                w.view
                    .documents
                    .get(sample.document_key()?)
                    .map(|d| d.node.as_str())
            })
            .ok_or_else(invalid)?;
        self.draft_buffer(&key, w);
        let existing = self.drafts.buffers.entry(key.clone()).or_default();
        existing.attach(study, sample, l)?;
        self.save_draft(&key, w);
        self.settings = false;
        self.inbox.close();
        self.checks.shown = false;
        self.drafts.shown = true;
        Ok(())
    }
}

impl Buffer {
    fn attach(&mut self, study: &str, sample: &FrozenSample, l: Lang) -> Result<()> {
        if self.sample.as_ref().is_some_and(|pin| pin != sample) {
            return Err(Error(l.t(
                "Your draft already has another sample. Open Draft claim to review or detach it.",
                "W szkicu jest już inna próbka. Otwórz Szkic tezy, aby ją sprawdzić lub odłączyć."
            ).into()));
        }
        let empty = ClaimDraft {
            study: self.claim.study.clone(),
            ..Default::default()
        };
        if self.claim.study != study
            && (self.claim != empty || !self.output.is_empty() || self.sample.is_some())
        {
            return Err(Error(l.t(
                "Your draft belongs to another study. Resolve it in Draft claim before attaching this sample.",
                "Szkic dotyczy innego badania. Sprawdź go w widoku Szkic tezy przed dołączeniem próbki."
            ).into()));
        }
        self.claim.study = study.into();
        self.sample = Some(sample.clone());
        self.lost_pin = None;
        self.exported = false;
        self.invalidate();
        Ok(())
    }
}
