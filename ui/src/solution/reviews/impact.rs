//! Compare the recorded cut, the moment an event arrived and the end of the journal.
use super::*;
use std::collections::BTreeSet;

pub(super) struct Later {
    pub event: ReviewEvent,
    pub original: BTreeSet<Endpoint>,
    pub before_sequence: u64,
    pub before: BTreeSet<Endpoint>,
    pub through: Arc<BTreeSet<Endpoint>>,
    pub added: BTreeSet<Endpoint>,
    pub removed: BTreeSet<Endpoint>,
}
impl Later {
    pub fn display(
        &self,
        ui: &mut Ui,
        l: Lang,
        w: &SolutionView,
        page: &ReviewPage,
        out: &mut Option<Navigate>,
    ) {
        row(ui, l, w, &self.event, out);
        if self.before.is_empty() && self.through.is_empty() && self.original.is_empty() {
            return;
        }
        let title = format!(
            "{} · {}",
            l.t("Review dependencies", "Sprawdź zależności"),
            self.event.id
        );
        ui.collapsing(title, |ui| {
            let at = l.t("At selected cut", "Przy wybranym wpisie");
            let before = l.t("Immediately before change", "Tuż przed zmianą");
            let now = l.t("At journal end", "Na końcu dziennika");
            for (name, seq, items) in [
                (at, page.cut, &self.original),
                (before, self.before_sequence, &self.before),
                (now, page.through, self.through.as_ref()),
            ] {
                list(ui, l, w, &format!("{name} #{seq}"), items, out);
            }
            if !self.added.is_empty() || !self.removed.is_empty() {
                ui.weak(l.t(
                    "Compared with the moment before this change",
                    "Względem stanu tuż przed tą zmianą",
                ));
                list(
                    ui,
                    l,
                    w,
                    l.t("Added dependencies", "Dodane zależności"),
                    &self.added,
                    out,
                );
                list(
                    ui,
                    l,
                    w,
                    l.t("Removed dependencies", "Usunięte zależności"),
                    &self.removed,
                    out,
                );
            }
        });
    }
}
fn list(
    ui: &mut Ui,
    l: Lang,
    w: &SolutionView,
    label: &str,
    items: &BTreeSet<Endpoint>,
    out: &mut Option<Navigate>,
) {
    ui.collapsing(format!("{label} · {}", items.len()), |ui| {
        let range = widgets::page(ui, l, label, items.len());
        for e in items.iter().skip(range.start).take(range.len()) {
            target(ui, l, w, e, out)
        }
    });
}

pub(super) fn cycles(
    ui: &mut Ui,
    l: Lang,
    w: &SolutionView,
    g: &evidence::ReviewGraph,
    out: &mut Option<Navigate>,
) {
    if g.cycles.is_empty() {
        return;
    }
    ui.colored_label(
        theme::AMBER(),
        format!(
            "{} · {}",
            l.t("Circular evidence", "Cykliczne uzasadnienia"),
            g.cycles.len()
        ),
    );
    ui.collapsing(l.t("Inspect cycles", "Sprawdź cykle"), |ui| {
        ui.weak(l.t(
            "These assessments depend on their own conclusions.",
            "Te oceny zależą od własnych wniosków.",
        ));
        for i in widgets::page(ui, l, "cycles", g.cycles.len()) {
            let c = &g.cycles[i];
            ui.push_id(i, |ui| {
                ui.strong(format!("{} {}", l.t("Cycle", "Cykl"), i + 1));
                for id in &c.reviews[widgets::page(ui, l, "reviews", c.reviews.len())] {
                    identifier(ui, l.t("Assessment", "Ocena"), id);
                }
                for e in &c.endpoints[widgets::page(ui, l, "endpoints", c.endpoints.len())] {
                    target(ui, l, w, e, out)
                }
            });
        }
    });
}
