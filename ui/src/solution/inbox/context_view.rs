//! Read-only context controls for one explicitly loaded Inbox.
use super::*;
use widgets::{identifier, page_with_labels, reveal_focus};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(in crate::solution) enum Selection {
    Claim,
    Sample,
}

pub(in crate::solution) fn actions(
    ui: &mut Ui,
    l: Lang,
    claim: bool,
    visible_sample: bool,
) -> Option<Selection> {
    if !claim && !visible_sample {
        return None;
    }
    ui.horizontal_wrapped(|ui| {
        let mut selected = None;
        if claim
            && reveal_focus(ui.button(l.t("Inbox links for claim", "Powiązania tezy w sprawach")))
                .clicked()
        {
            selected = Some(Selection::Claim);
        }
        if visible_sample
            && reveal_focus(
                ui.button(l.t("Inbox links for sample", "Powiązania próbki w sprawach")),
            )
            .clicked()
        {
            selected = Some(Selection::Sample);
        }
        selected
    })
    .inner
}

pub(super) struct Results<'a> {
    pub(super) source: &'a str,
    pub(super) selection: Selection,
    pub(super) store_id: &'a str,
    pub(super) recorded_through: u64,
    pub(super) keys: &'a [InboxKey],
}

#[derive(Debug, Eq, PartialEq)]
pub(super) enum ResultAction {
    Back,
    Inspect(InboxKey),
}

pub(super) fn show(
    ui: &mut Ui,
    l: Lang,
    results: Results<'_>,
    inbox: &Inbox,
) -> Option<ResultAction> {
    rows(ui, l, results, |key| inbox.row(key))
}

fn rows<'a>(
    ui: &mut Ui,
    l: Lang,
    results: Results<'_>,
    mut lookup: impl FnMut(&InboxKey) -> Option<&'a InboxRow>,
) -> Option<ResultAction> {
    ui.push_id(
        (
            "inbox-editorial-context",
            results.selection,
            results.store_id,
            results.recorded_through,
            results.source,
        ),
        |ui| {
            if reveal_focus(ui.button(l.t("Back to inbox", "Wróć do spraw"))).clicked() {
                return Some(ResultAction::Back);
            }
            let title = match results.selection {
                Selection::Claim => l.t("Editorial links for claim", "Powiązania redakcyjne tezy"),
                Selection::Sample => {
                    l.t("Editorial links for sample", "Powiązania redakcyjne próbki")
                }
            };
            ui.strong(format!("{title} · {}", results.keys.len()));
            ui.label(results.source);
            ui.weak(l.t(
                "From the loaded Inbox snapshot",
                "Z wczytanego zapisu spraw",
            ));
            identifier(ui, l.t("Local store", "Lokalna baza"), results.store_id);
            ui.weak(format!(
                "{} · #{}",
                l.t("Recorded through", "Zapisano do"),
                results.recorded_through
            ));

            if results.keys.is_empty() {
                ui.weak(l.t(
                    "No matching editorial links in the loaded Inbox.",
                    "Brak pasujących powiązań redakcyjnych we wczytanych sprawach.",
                ));
            }
            let range = page_with_labels(
                ui,
                "records",
                results.keys.len(),
                l.t("Previous editorial links", "Poprzednie powiązania"),
                l.t("Next editorial links", "Następne powiązania"),
            );
            let mut selected = None;
            for key in &results.keys[range] {
                if let Some(row) = lookup(key) {
                    if list::display_row(ui, l, row) {
                        selected = Some(ResultAction::Inspect(key.clone()));
                    }
                } else {
                    ui.weak(l.t(
                        "A link in this loaded result is unavailable.",
                        "Powiązanie z tej listy jest niedostępne.",
                    ));
                }
            }
            selected
        },
    )
    .inner
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{kittest::Queryable, Harness};
    use pulse::{solution::relations::EvidenceRole, verification::editorial::AcceptedFindingRef};
    use std::collections::BTreeMap;

    fn press<S>(h: &mut Harness<'_, S>, label: &str) {
        h.get_by_label(label).focus();
        h.run();
        assert!(h.get_by_label(label).is_focused());
        h.key_press(egui::Key::Enter);
        h.run();
    }

    #[test]
    fn narrow_polish_actions_return_the_exact_visible_intent() {
        let mut h = Harness::builder()
            .with_size(egui::vec2(295., 620.))
            .with_context_setup(theme::apply)
            .with_accessibility_check(true)
            .build_ui_state(
                |ui, (visible_sample, result): &mut (bool, Option<Selection>)| {
                    if let Some(selected) = actions(ui, Lang(true), true, *visible_sample) {
                        *result = Some(selected);
                    }
                },
                (true, None),
            );
        press(&mut h, "Powiązania próbki w sprawach");
        assert_eq!(h.state().1, Some(Selection::Sample));
        assert!(h.get_by_label("Powiązania próbki w sprawach").rect().max.x <= 295.);
        h.state_mut().0 = false;
        h.run();
        assert!(h.query_by_label("Powiązania próbki w sprawach").is_none());
        press(&mut h, "Powiązania tezy w sprawach");
        assert_eq!(h.state().1, Some(Selection::Claim));
    }

    struct Fixture {
        keys: Vec<InboxKey>,
        rows: BTreeMap<InboxKey, InboxRow>,
        selection: Selection,
        picked: Option<ResultAction>,
    }

    impl Fixture {
        fn new() -> Self {
            let rows: BTreeMap<_, _> = (1..=42)
                .map(|sequence| {
                    let id = format!("link-{sequence:02}");
                    let key = InboxKey::Editorial(id.clone());
                    let row = InboxRow {
                        key: key.clone(),
                        status: InboxStatus::Recorded,
                        source: SourceAvailability::Exact,
                        reason: None,
                        item: InboxItem::Editorial {
                            reference: InboxEditorialRef {
                                link: id,
                                head: format!("head-{sequence:02}"),
                                sequence,
                                finding: AcceptedFindingRef {
                                    store_id: "explicit-store".into(),
                                    task: format!("task-{sequence:02}"),
                                    attempt: format!("attempt-{sequence:02}"),
                                    finding: format!("finding-{sequence:02}"),
                                    assessment: format!("assessment-{sequence:02}"),
                                    input_hash: String::new(),
                                    record_hash: String::new(),
                                },
                                record_hash: String::new(),
                            },
                            role: EvidenceRole::Challenges,
                        },
                    };
                    (key, row)
                })
                .collect();
            Self {
                keys: rows.keys().cloned().collect(),
                rows,
                selection: Selection::Sample,
                picked: None,
            }
        }
    }

    fn assert_action(actual: &Option<ResultAction>, expected: ResultAction) {
        assert_eq!(actual.as_ref(), Some(&expected));
    }

    #[test]
    fn results_page_handles_exact_row_selection_scope_change_and_back() {
        let mut h = Harness::builder()
            .with_size(egui::vec2(390., 880.))
            .with_context_setup(theme::apply)
            .with_accessibility_check(true)
            .build_ui_state(
                |ui, state: &mut Fixture| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        let source = match state.selection {
                            Selection::Claim => "lab/study/papers/claims/C-0013.md",
                            Selection::Sample => "physics/seed/D-031@1#S013",
                        };
                        let result = rows(
                            ui,
                            Lang(false),
                            Results {
                                source,
                                selection: state.selection,
                                store_id: "explicit-store",
                                recorded_through: 42,
                                keys: &state.keys,
                            },
                            |key| state.rows.get(key),
                        );
                        if let Some(result) = result {
                            state.picked = Some(result);
                        }
                    });
                },
                Fixture::new(),
            );

        h.get_by_label("Editorial links for sample · 42");
        h.get_by_label("physics/seed/D-031@1#S013");
        h.get_by_label("Recorded through · #42");
        let entry = "Recorded challenge · #42 · attempt-42";
        assert!(h.query_by_label(entry).is_none());
        press(&mut h, "Next editorial links");
        press(&mut h, entry);
        assert_action(
            &h.state().picked,
            ResultAction::Inspect(InboxKey::Editorial("link-42".into())),
        );

        h.state_mut().selection = Selection::Claim;
        h.run();
        h.get_by_label("Editorial links for claim · 42");
        h.get_by_label("lab/study/papers/claims/C-0013.md");
        assert!(h.query_by_label(entry).is_none());
        press(&mut h, "Back to inbox");
        assert_action(&h.state().picked, ResultAction::Back);
    }
}
