//! Read-only list of the current projected work at one scope.
use super::*;
use pulse::{solution::relations::EvidenceRole, verification::Decision};
use std::ops::Range;

const SECTIONS: [InboxStatus; 4] = [
    InboxStatus::Decision,
    InboxStatus::Work,
    InboxStatus::Blocked,
    InboxStatus::Recorded,
];

#[derive(Clone, Copy, Default)]
struct Filter {
    all_studies: bool,
    status: Option<InboxStatus>,
}

pub(super) fn show(
    ui: &mut Ui,
    l: Lang,
    w: &SolutionView,
    node: &str,
    inbox: &Inbox,
) -> Option<InboxKey> {
    let id = ui.make_persistent_id("local-inbox-filters");
    let mut filter = ui
        .data(|data| data.get_temp::<Filter>(id))
        .unwrap_or_default();
    widgets::reveal_focus(ui.checkbox(
        &mut filter.all_studies,
        l.t("Whole solution inbox", "Skrzynka całego rozwiązania"),
    ));
    let scope = (!filter.all_studies).then(|| w.manifest.scope(node));
    let root = node == w.manifest.entry;
    let groups: Vec<_> = inbox
        .groups
        .iter()
        .filter(|group| {
            scope.as_ref().is_none_or(|scope| {
                group
                    .study
                    .as_ref()
                    .map_or(root, |study| scope.contains(study))
            })
        })
        .collect();
    let counts = counts(&groups);
    ui.horizontal_wrapped(|ui| {
        widgets::reveal_focus(ui.selectable_value(
            &mut filter.status,
            None,
            l.t("All statuses", "Wszystkie stany"),
        ));
        for (index, status) in SECTIONS.into_iter().enumerate() {
            widgets::reveal_focus(ui.selectable_value(
                &mut filter.status,
                Some(status),
                format!("{} · {}", caption(l, status), counts[index]),
            ));
        }
    });
    ui.data_mut(|data| data.insert_temp(id, filter));

    let mut selected = None;
    let visible_scope = (!filter.all_studies).then_some(node);
    let mut any = false;
    for (index, status) in SECTIONS.into_iter().enumerate() {
        if counts[index] == 0 || filter.status.is_some_and(|filter| filter != status) {
            continue;
        }
        any = true;
        let next = section(ui, l, w, &groups, (visible_scope, index), counts[index]);
        selected = next.or(selected);
    }
    if !any {
        ui.weak(l.t(
            "No matching local records",
            "Brak pasujących wpisów lokalnych",
        ));
    }
    selected
}

fn counts(groups: &[&InboxGroup]) -> [usize; 4] {
    let mut counts = [0; 4];
    for group in groups {
        for (index, count) in section_counts(group).into_iter().enumerate() {
            counts[index] += count;
        }
    }
    counts
}

fn section_counts(group: &InboxGroup) -> [usize; 4] {
    [
        group.counts.decisions,
        group.counts.work,
        group.counts.blocked,
        group.counts.recorded,
    ]
}

fn caption(l: Lang, status: InboxStatus) -> &'static str {
    match status {
        InboxStatus::Decision => l.t("Decisions", "Decyzje"),
        InboxStatus::Work => l.t("Pending work", "Praca oczekująca"),
        InboxStatus::Blocked => l.t("Blocked", "Zablokowane"),
        InboxStatus::Recorded => l.t("Recorded context", "Zapisany kontekst"),
    }
}

fn section(
    ui: &mut Ui,
    l: Lang,
    w: &SolutionView,
    groups: &[&InboxGroup],
    key: (Option<&str>, usize),
    count: usize,
) -> Option<InboxKey> {
    let (_, index) = key;
    let status = SECTIONS[index];
    ui.separator();
    ui.strong(caption(l, status));
    let (previous, next) = page_labels(l, status);
    let page = widgets::page_with_labels(ui, ("inbox-section", key), count, previous, next);
    let mut selected = None;
    for (group, rows) in page_rows(groups, index, page) {
        if let Some(id) = &group.study {
            let name = w
                .manifest
                .nodes
                .iter()
                .find(|node| &node.id == id)
                .map_or(id, |node| &node.name);
            ui.weak(format!("{name} · {id}"));
        } else {
            ui.weak(l.t("Study unavailable", "Badanie niedostępne"));
        }
        for row in rows {
            if display_row(ui, l, row) {
                selected = Some(row.key.clone());
            }
        }
    }
    selected
}

/// Core groups store decisions, work, blocked, then context. Skip entire
/// sections and whole studies by their counts before slicing the visible page.
fn page_rows<'a>(
    groups: &'a [&InboxGroup],
    index: usize,
    page: Range<usize>,
) -> impl Iterator<Item = (&'a InboxGroup, &'a [InboxRow])> + 'a {
    groups
        .iter()
        .scan(0, move |offset, &group| {
            if *offset >= page.end {
                return None;
            }
            let counts = section_counts(group);
            let start = *offset;
            *offset += counts[index];
            let section = counts[..index].iter().sum::<usize>();
            let from = page.start.max(start);
            let through = page.end.min(*offset);
            Some((from < through).then(|| {
                (
                    group,
                    &group.rows[section + from - start..section + through - start],
                )
            }))
        })
        .flatten()
}

fn page_labels(l: Lang, status: InboxStatus) -> (&'static str, &'static str) {
    match status {
        InboxStatus::Decision => (
            l.t("Previous decisions", "Poprzednie decyzje"),
            l.t("Next decisions", "Następne decyzje"),
        ),
        InboxStatus::Work => (
            l.t("Previous work items", "Poprzednie zadania"),
            l.t("Next work items", "Następne zadania"),
        ),
        InboxStatus::Blocked => (
            l.t("Previous blocked items", "Poprzednie blokady"),
            l.t("Next blocked items", "Następne blokady"),
        ),
        InboxStatus::Recorded => (
            l.t("Previous records", "Poprzednie wpisy"),
            l.t("Next records", "Następne wpisy"),
        ),
    }
}

pub(super) fn display_row(ui: &mut Ui, l: Lang, row: &InboxRow) -> bool {
    let (kind, id) = match &row.key {
        InboxKey::Check(id) => ("check", id),
        InboxKey::Handoff(id) => ("handoff", id),
        InboxKey::Editorial(id) => ("editorial", id),
    };
    ui.push_id((kind, id), |ui| {
        let label = row_label(l, &row.item);
        let clicked = widgets::reveal_focus(
            ui.add(egui::Button::new(label).wrap_mode(egui::TextWrapMode::Wrap)),
        )
        .on_hover_text(l.t("Inspect exact record", "Otwórz dokładny wpis"))
        .clicked();
        match row.source {
            SourceAvailability::Exact => {}
            SourceAvailability::Missing => {
                ui.weak(l.t("Original inputs unavailable", "Pierwotne dane niedostępne"));
            }
            SourceAvailability::Changed => {
                ui.weak(l.t(
                    "Inputs differ from the frozen source",
                    "Dane różnią się od zapisanego źródła",
                ));
            }
        }
        if let Some(reason) = &row.reason {
            let reason = match reason {
                InboxReason::ObservationUnavailable => {
                    l.t("No sample value was available", "Brak wartości próbki")
                }
                InboxReason::HandoffBlocked(detail) => detail,
            };
            ui.weak(reason);
        }
        clicked
    })
    .inner
}

fn row_label(l: Lang, item: &InboxItem) -> String {
    match item {
        InboxItem::Check { reference, phase } => {
            let label = match phase {
                CheckPhase::Run => l.t("Queued check", "Sprawdzenie w kolejce"),
                CheckPhase::Propose => l.t("Observation available", "Obserwacja dostępna"),
                CheckPhase::Review => l.t("Review finding", "Oceń ustalenie"),
                CheckPhase::Assessed(Decision::Accept) => {
                    l.t("Accepted finding", "Przyjęte ustalenie")
                }
                CheckPhase::Assessed(Decision::Dismiss) => {
                    l.t("Dismissed finding", "Odrzucone ustalenie")
                }
                CheckPhase::Unavailable => l.t("Observation unavailable", "Obserwacja niedostępna"),
            };
            format!("{label} · {} · {}", reference.task, reference.attempt)
        }
        InboxItem::Handoff { reference, phase } => {
            let label = match phase {
                InboxHandoffPhase::Pending(HandoffPhase::Approve) => {
                    l.t("Review handoff proposal", "Oceń propozycję przekazania")
                }
                InboxHandoffPhase::Pending(HandoffPhase::Deliver) => l.t(
                    "Review handoff delivery",
                    "Sprawdź dostarczenie przekazania",
                ),
                InboxHandoffPhase::Pending(HandoffPhase::Respond) => {
                    l.t("Respond to handoff", "Odpowiedz na przekazanie")
                }
                InboxHandoffPhase::Responded => l.t(
                    "Handoff response recorded",
                    "Zapisano odpowiedź na przekazanie",
                ),
                InboxHandoffPhase::Withdrawn => l.t("Handoff withdrawn", "Przekazanie wycofane"),
            };
            format!("{label} · {} · {}", reference.handoff, reference.attempt)
        }
        InboxItem::Editorial { reference, role } => {
            let label = match role {
                EvidenceRole::Challenges => l.t("Recorded challenge", "Zapisane zakwestionowanie"),
                EvidenceRole::Supports => l.t("Recorded support", "Zapisane wsparcie"),
                EvidenceRole::Inconclusive => l.t(
                    "Recorded inconclusive link",
                    "Zapisane nierozstrzygające powiązanie",
                ),
                EvidenceRole::OutsideScope => {
                    l.t("Recorded outside scope", "Zapisano poza zakresem")
                }
            };
            format!(
                "{label} · #{} · {}",
                reference.sequence, reference.finding.attempt
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(study: &str, decisions: usize, work: usize) -> InboxGroup {
        let rows = (0..decisions + work)
            .map(|index| {
                let id = format!("{study}:{index}");
                let status = if index < decisions {
                    InboxStatus::Decision
                } else {
                    InboxStatus::Work
                };
                InboxRow {
                    key: InboxKey::Check(id.clone()),
                    status,
                    source: SourceAvailability::Exact,
                    reason: None,
                    item: InboxItem::Check {
                        reference: InboxCheckRef {
                            task: id.clone(),
                            attempt: id,
                            finding: None,
                            assessment: None,
                            input_hash: String::new(),
                            record_hash: String::new(),
                        },
                        phase: CheckPhase::Run,
                    },
                }
            })
            .collect();
        InboxGroup {
            study: Some(study.into()),
            counts: InboxCounts {
                decisions,
                work,
                ..Default::default()
            },
            rows,
        }
    }

    #[test]
    fn status_pages_slice_across_only_the_relevant_study_records() {
        let a = group("a", 9, 41);
        let b = group("b", 0, 0);
        let c = group("c", 2, 1);
        let groups = [&a, &b, &c];
        assert_eq!(counts(&groups), [11, 42, 0, 0]);
        let first = page_rows(&groups, 1, 0..40).collect::<Vec<_>>();
        assert_eq!(first.len(), 1);
        assert_eq!(first[0].1.len(), 40);
        assert_eq!(first[0].1[0].key, InboxKey::Check("a:9".into()));
        let end = page_rows(&groups, 1, 40..42).collect::<Vec<_>>();
        assert_eq!(end.len(), 2);
        assert_eq!(end[0].1[0].key, InboxKey::Check("a:49".into()));
        assert_eq!(end[1].1[0].key, InboxKey::Check("c:2".into()));
        let decision = page_rows(&groups, 0, 8..11).collect::<Vec<_>>();
        assert_eq!(decision[0].1[0].key, InboxKey::Check("a:8".into()));
        assert_eq!(decision[1].1.len(), 2);
        assert!(page_rows(&groups, 2, 0..10).next().is_none());
    }
}
