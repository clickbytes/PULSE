//! An imported assessment cites a revision. It does not inherit a local verdict.
use super::*;
use pulse::verification::editorial::EditorialClaim;

fn endpoint(claim: &EditorialClaim, lab: &str) -> Option<Endpoint> {
    let EditorialClaim::Document { key, source, .. } = claim else {
        return None;
    };
    let mut parts = key.splitn(4, '/');
    if parts.next() != Some(lab)
        || parts.next()?.is_empty()
        || parts.next()? != source.repository
        || parts.next()? != source.path
    {
        return None;
    }
    Some(Endpoint {
        kind: EntityKind::Document,
        key: key.clone(),
        revision: source.revision.clone(),
    })
}

impl Reviews {
    pub(in crate::solution) fn dependents(
        &self,
        ui: &mut Ui,
        l: Lang,
        w: &SolutionView,
        claim: &EditorialClaim,
    ) -> Option<Navigate> {
        if matches!(claim, EditorialClaim::Experiment { .. }) {
            ui.weak(l.t(
                "Experiment claims have no journal endpoint.",
                "Dziennik nie zawiera odnośników do tez eksperymentów.",
            ));
            return None;
        }
        let Some(page) = &self.loaded else {
            ui.weak(l.t(
                "To inspect dependent assessments, load a review journal in Setup.",
                "Aby sprawdzić zależne oceny, wczytaj dziennik ocen w Konfiguracji.",
            ));
            return None;
        };
        let m = &w.manifest;
        let basis = endpoint(claim, &m.lab_id)?;
        let lookup = |offset, limit| {
            page.graph
                .direct_dependents(&m.lab_id, &m.solution_id, &basis, offset, limit)
        };
        let first = match lookup(0, 1) {
            Ok(p) => p,
            Err(error) => {
                ui.colored_label(theme::AMBER(), error.0);
                return None;
            }
        };
        let label = format!(
            "{} #{} · {}",
            l.t(
                "Dependent assessments at journal entry",
                "Zależne oceny w dzienniku do wpisu"
            ),
            first.recorded_through,
            first.total
        );
        let mut next = None;
        ui.push_id((&page.hash,first.recorded_through,&basis.key,&basis.revision),|ui|{
            if !widgets::disclosure(ui,"dependents",&label){return;}
            identifier(ui,l.t("Journal SHA-256","SHA-256 dziennika"),&page.hash);
            identifier(ui,l.t("Cited revision","Cytowana wersja"),&basis.revision);
            ui.weak(l.t("Direct citations in active assessments only. Each conclusion needs its own review.",
                "Tylko bezpośrednie odwołania w aktywnych ocenach. Każdy wniosek wymaga osobnego przeglądu."));
            if first.total==0{
                ui.label(l.t("No citations of this revision at the selected cut.",
                    "Brak odwołań do tej wersji w wybranym stanie dziennika."));
                return;
            }
            let range=widgets::page(ui,l,"direct",first.total);
            let rows=match lookup(range.start,range.len()) {
                Ok(p)=>p.rows,
                Err(error)=>{ui.colored_label(theme::AMBER(),error.0);return;}
            };
            for row in rows{
                let a=&row.entry;
                ui.push_id(&a.id,|ui|{
                    ui.separator();
                    ui.strong(format!("#{} · {} · {}",a.sequence,editorial::caption(l,a.role),a.id));
                    ui.label(format!("{} → {}",a.author,a.reviewer));
                    widgets::excerpt(ui,&a.reason,l.t("Show reason","Pokaż powód"),l.t("Collapse reason","Zwiń powód"));
                    if row.circular{
                        ui.colored_label(theme::AMBER(),l.t("Circular citation","Odwołanie cykliczne"));
                    }
                    if !row.missing.is_empty(){
                        ui.colored_label(theme::AMBER(),format!("{} · {}",l.t("Recorded only, missing revisions","Tylko wpis dziennika, brakujące wersje"),row.missing.len()));
                    }
                    target(ui,l,w,&row.claim,&mut next);
                    let inputs=format!("{} · {}",l.t("All cited inputs","Wszystkie cytowane wejścia"),a.basis.len());
                    if widgets::disclosure(ui,"inputs",&inputs){
                        for i in widgets::page(ui,l,"cited",a.basis.len()){
                            ui.push_id(i,|ui|target(ui,l,w,&a.basis[i],&mut next));
                        }
                    }
                });
            }
        });
        next
    }
}
