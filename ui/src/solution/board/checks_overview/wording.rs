//! How a check row reads and what it offers: state, coverage, result, limit, source, actions.
use super::super::review_queue;
use super::*;
use crate::solution::look::{
    check_item::{check_item, CheckItem},
    sign::Sign,
    stack, Ink,
};
use crate::solution::widgets::residuals::signed;
use pulse::verification::Action;

impl Status {
    pub(in crate::solution::board) fn word(self, l: Lang) -> &'static str {
        match self {
            Self::Over => l.t("Over the limit", "Ponad granicą"),
            Self::Unavailable => l.t("Cannot be calculated", "Nie da się policzyć"),
            Self::NotRun => l.t("Not run yet", "Jeszcze nieuruchomione"),
            Self::Within => l.t("Within the limit", "W granicy"),
        }
    }

    pub(in crate::solution::board) fn sign(self) -> (Sign, Ink) {
        match self {
            Self::Over => (Sign::Above, Ink::Rose),
            Self::Unavailable => (Sign::NotApplicable, Ink::Muted),
            Self::NotRun => (Sign::NotRun, Ink::Muted),
            Self::Within => (Sign::Within, Ink::Green),
        }
    }
}

impl Row {
    /// An out-of-date answer belongs to other inputs, so its old result is not shown as the state.
    pub(super) fn mark(&self, l: Lang) -> ((Sign, Ink), &'static str) {
        if self.outdated {
            ((Sign::Stale, Ink::Amber), l.t("Out of date", "Nieaktualne"))
        } else {
            (self.status.sign(), self.status.word(l))
        }
    }

    pub(in crate::solution::board) fn subject(&self, l: Lang) -> String {
        let sample = self.sample.as_deref().unwrap_or_default();
        match (&self.local, &self.view, &self.record) {
            (None, Some(view), _) => format!(
                "{} {view} · {}",
                l.t("View", "Widok"),
                l.t("each point against the limit", "każdy punkt wobec granicy")
            ),
            (None, ..) => self.group.clone(),
            (Some(_), Some(view), _) => format!(
                "{} {sample} · {} {view}",
                l.t("Point", "Punkt"),
                l.t("view", "widok")
            ),
            (Some(_), None, record) => format!(
                "{} {sample} · {} {}",
                l.t("Sample", "Próbka"),
                l.t("record", "rekord"),
                record.as_deref().unwrap_or(&self.group)
            ),
        }
    }

    pub(super) fn coverage(&self, l: Lang) -> String {
        let checked = self.checked;
        // Rows of a file are not all the points there could be; only a declared grid says that.
        let file = self.file_points.map(|rows| {
            if l.0 {
                format!("punktów w pliku: {rows}")
            } else if rows == 1 {
                "1 point in the file".into()
            } else {
                format!("{rows} points in the file")
            }
        });
        if self.status == Status::NotRun {
            let queued = l.t("queued: 1 point", "w kolejce: 1 punkt");
            let unchecked = l.t("not checked yet", "jeszcze nie sprawdzono");
            return match (self.total, file) {
                (Some(total), _) => {
                    format!("{queued} {} {total} · {unchecked}", l.t("of", "z"))
                }
                (None, Some(file)) => format!("{queued} · {file} · {unchecked}"),
                (None, None) => format!("{queued} · {unchecked}"),
            };
        }
        let counted = l.t("points checked:", "sprawdzone punkty:");
        match (self.total, file) {
            (Some(total), _) => format!(
                "{} {checked} {} {total} {}",
                l.t("checked at", "sprawdzono"),
                l.t("of", "z"),
                l.t("points", "punktów")
            ),
            (None, Some(file)) => format!("{counted} {checked} · {file}"),
            (None, None) => format!(
                "{counted} {checked} · {}",
                l.t(
                    "total number of points not known",
                    "łączna liczba punktów nieznana"
                )
            ),
        }
    }

    pub(in crate::solution::board) fn result(&self, l: Lang) -> String {
        if let Some(problem) = &self.problem {
            let text = l.t(
                "The experiment could not be loaded",
                "Nie udało się wczytać eksperymentu",
            );
            return if problem.is_empty() {
                text.into()
            } else {
                format!("{text}: {problem}")
            };
        }
        if self.status == Status::NotRun {
            return l.t("No result yet", "Nie ma jeszcze wyniku").into();
        }
        let sample = self.sample.as_deref().unwrap_or_default();
        let (Some(value), Some(limit)) = (self.value, &self.limit) else {
            return format!(
                "{sample} · {}",
                l.t("no value to compare", "brak wartości do porównania")
            );
        };
        let value = signed(value, &limit.unit);
        if self.local.is_some() {
            let side = if self.over > 0 {
                l.t("over the limit", "ponad granicą")
            } else {
                l.t("within the limit", "w granicy")
            };
            format!("{sample}: {value}, {side}")
        } else if self.over > 0 {
            format!(
                "{} {} {} {} · {} {sample}: {value}",
                self.over,
                l.t("of", "z"),
                self.checked,
                l.t("points over the limit", "punktów ponad granicą"),
                l.t("worst", "najgorszy")
            )
        } else {
            let worst = if limit.method == Some(Method::BudgetV1) {
                l.t("highest value", "najwyższa wartość")
            } else {
                l.t("largest difference", "największa różnica")
            };
            format!(
                "{} · {worst} {sample}: {value}",
                l.t(
                    "no checked point over the limit",
                    "żaden sprawdzony punkt nie przekracza granicy"
                )
            )
        }
    }

    /// Sets apart the links of rows that lead to the same place.
    fn link_suffix(&self, l: Lang) -> String {
        match &self.local {
            Some(local) => {
                let id = local.task.trim_start_matches("task:");
                let short: String = id.trim_start_matches("ui-").chars().take(8).collect();
                format!("{} {short}", l.t("check", "sprawdzenie"))
            }
            None => format!(
                "{} {}",
                l.t("view", "widok"),
                self.view.as_deref().unwrap_or_default()
            ),
        }
    }

    pub(super) fn run_label(&self, l: Lang, run: &str) -> String {
        format!(
            "{} {run} · {}",
            l.t("Show described run", "Pokaż opisany przebieg"),
            self.link_suffix(l)
        )
    }

    pub(super) fn limit_text(&self, l: Lang) -> Option<String> {
        let Limit {
            value,
            unit,
            method,
        } = self.limit.as_ref()?;
        Some(match method {
            Some(Method::ExpV1) => format!(
                "{} {value} {unit} {}",
                l.t(
                    "compare with exp(s) · limit: difference at most",
                    "porównaj z exp(s) · granica: różnica najwyżej"
                ),
                l.t("either way", "w obie strony")
            ),
            Some(Method::BudgetV1) => format!(
                "{} {value} {unit} {}",
                l.t(
                    "stay within the time budget · limit: at most",
                    "zmieść się w budżecie czasu · granica: najwyżej"
                ),
                l.t("over the budget", "ponad budżet")
            ),
            None => format!(
                "{} {value} {unit}",
                l.t("limit: at most", "granica: najwyżej")
            ),
        })
    }

    pub(super) fn source(&self, l: Lang) -> String {
        let Some(local) = &self.local else {
            return format!(
                "{} {} · {}",
                l.t("Recomputed by PULSE from", "Przeliczone przez PULSE z"),
                self.origin,
                l.t(
                    "no check run is saved",
                    "przebieg sprawdzenia nie jest zapisany"
                )
            );
        };
        let stage: String = match &local.stage {
            Stage::Queued => l.t("queued", "w kolejce").into(),
            Stage::Ran => l
                .t(
                    "run, no finding proposed",
                    "wykonane, bez propozycji ustalenia",
                )
                .into(),
            Stage::Proposed => l
                .t(
                    "finding proposed, waiting for an assessment",
                    "ustalenie zaproponowane, czeka na ocenę",
                )
                .into(),
            Stage::Assessed { decision, reviewer } => format!(
                "{} {reviewer}",
                match decision {
                    Decision::Accept => l.t("finding accepted by", "ustalenie przyjął(-ęła)"),
                    Decision::Dismiss => l.t("finding rejected by", "ustalenie odrzucił(a)"),
                }
            ),
        };
        format!(
            "{} · {stage}",
            l.t("Local check database", "Lokalna baza sprawdzeń")
        )
    }
}

pub(super) fn tally<'a>(l: Lang, rows: impl Iterator<Item = &'a Row> + Clone) -> String {
    // An out-of-date check answers for other inputs, so it is counted only as that.
    let current = rows.clone().filter(|row| !row.outdated);
    let mut parts: Vec<_> = [
        Status::Within,
        Status::Over,
        Status::Unavailable,
        Status::NotRun,
    ]
    .into_iter()
    .filter_map(|status| {
        let count = current.clone().filter(|row| row.status == status).count();
        (count > 0).then(|| format!("{count} × {}", status.word(l)))
    })
    .collect();
    let waiting = current.filter(|row| row.waiting()).count();
    if waiting > 0 {
        parts.push(format!(
            "{}: {waiting}",
            l.t(
                "of these waiting for your decision",
                "w tym czeka na twoją decyzję"
            )
        ));
    }
    let outdated = rows.filter(|row| row.outdated).count();
    if outdated > 0 {
        parts.push(format!(
            "{outdated} × {}",
            l.t("Out of date", "Nieaktualne")
        ));
    }
    if parts.is_empty() {
        l.t("none", "brak").into()
    } else {
        parts.join(" · ")
    }
}

/// What a group of checks is about, without the name of its project.
pub(super) fn subject_title(l: Lang, row: &Row) -> String {
    match (&row.claim, &row.record) {
        (Some((alias, revision)), _) => format!(
            "{} {alias}, {} {revision} · {}",
            l.t("claim", "teza"),
            l.t("version", "wersja"),
            row.group
        ),
        (None, Some(record)) => format!("{} {record}", l.t("record", "rekord")),
        (None, None) => row.group.clone(),
    }
}

pub(super) fn group_title(b: &Board<'_>, row: &Row) -> String {
    let subject = subject_title(b.l, row);
    if row.node.is_empty() {
        subject
    } else {
        format!("{} · {subject}", b.title(&row.node))
    }
}

/// The name of a line for a reader who cannot see it. Two local checks of one point are told apart
/// by their ids.
pub(super) fn line_label(l: Lang, row: &Row, words: String) -> String {
    if row.local.is_some() {
        format!("{words} · {}", row.link_suffix(l))
    } else {
        words
    }
}

/// The sign of a line that holds these checks: a current failure first, then what is out of date.
pub(super) fn worst(rows: &[&Row]) -> Option<(Sign, Ink)> {
    let current = rows
        .iter()
        .filter(|row| !row.outdated)
        .map(|row| row.status)
        .min();
    match current {
        Some(Status::Over) => Some(Status::Over.sign()),
        _ if rows.iter().any(|row| row.outdated) => Some((Sign::Stale, Ink::Amber)),
        status => status.map(Status::sign),
    }
}

/// A line of the tree that folds what stands under it; returns whether it is open.
pub(super) fn branch(
    ui: &mut Ui,
    key: impl std::hash::Hash + std::fmt::Debug + Copy,
    level: usize,
    sign: Option<(Sign, Ink)>,
    name: &str,
    label: &str,
) -> bool {
    let fold = egui::Id::unique(("checks-fold", key));
    let mut open = !ui.data(|data| data.get_temp::<bool>(fold).unwrap_or_default());
    let item = CheckItem {
        level,
        open: Some(open),
        sign,
        name,
        kind: "",
        detail: "",
        label,
        selected: false,
        acts: true,
        wrap: false,
    };
    let scope = egui::UiBuilder::new().scope_id(egui::Id::unique(("checks-branch", key)));
    if ui
        .scope_builder(scope, |ui| check_item(ui, &item))
        .inner
        .clicked()
    {
        open = !open;
        ui.data_mut(|data| data.insert_temp(fold, !open));
    }
    open
}

/// One check of the tree: its line, and under it what is written about it while it is chosen. A
/// check of the local database has things to do, so that part of it never hides.
pub(super) fn draw(
    b: &mut Board<'_>,
    ui: &mut Ui,
    row: &Row,
    panel: Panel,
    level: usize,
    slot: egui::Id,
) {
    let l = b.l;
    let own = row.id(panel);
    let mut chosen = ui.data(|data| data.get_temp::<egui::Id>(slot)) == Some(own);
    let subject = row.subject(l);
    let (sign, word) = row.mark(l);
    let label = line_label(l, row, format!("{subject} · {word} · {}", row.group));
    // The tree is narrow: a view is named by what tells it from the others.
    let short = row
        .view
        .as_ref()
        .filter(|_| row.local.is_none())
        .map(|view| format!("{} {view}", l.t("View", "Widok")));
    let head = check_item(
        ui,
        &CheckItem {
            level,
            open: None,
            sign: Some(sign),
            name: short.as_deref().unwrap_or(&subject),
            kind: "",
            detail: word,
            label: &label,
            selected: chosen,
            acts: true,
            wrap: chosen || row.local.is_some(),
        },
    );
    let head = if short.is_some() && row.problem.is_none() {
        head.on_hover_text(format!(
            "{subject}\n{}",
            l.t(
                "compares values with the limit",
                "porównuje wartości z granicą",
            )
        ))
    } else {
        head
    };
    if head.clicked() {
        chosen = !chosen;
        if chosen {
            ui.data_mut(|data| data.insert_temp(slot, own));
            if let Some(page) = &row.open {
                b.page_out = Some((page.clone(), head.id));
                b.page_panel = Some(panel);
            }
        } else {
            ui.data_mut(|data| data.remove::<egui::Id>(slot));
        }
        ui.ctx().request_repaint();
    }
    if chosen || row.local.is_some() {
        stack::fold(ui, |ui| body(b, ui, row, panel));
    }
}

/// Everything under the line of a check.
pub(super) fn body(b: &mut Board<'_>, ui: &mut Ui, row: &Row, panel: Panel) {
    let l = b.l;
    if row.waiting() {
        let words = l.t("Waiting for your decision", "Czeka na twoją decyzję");
        ui.colored_label(theme::AMBER(), format!("◆ {words}"));
    }
    ui.label(row.result(l));
    if row.problem.is_none() {
        ui.weak(row.coverage(l));
        if let Some(limit) = row.limit_text(l) {
            ui.weak(limit);
        }
        ui.weak(row.source(l));
    }
    if row.outdated {
        ui.colored_label(
            theme::AMBER(),
            l.t(
                "Out of date: the pinned inputs differ from what is open now. The old record is kept.",
                "Nieaktualne: przypięte wejścia różnią się od otwartych. Dawny zapis zostaje.",
            ),
        );
    }
    ui.horizontal_wrapped(|ui| {
        if let Some(page) = &row.open {
            let what = if row.local.is_some() {
                l.t("Open sample", "Otwórz próbkę")
            } else {
                l.t("Open point", "Otwórz punkt")
            };
            let label = format!(
                "{what} {} · {}",
                row.sample.as_deref().unwrap_or_default(),
                row.view
                    .as_deref()
                    .or(row.record.as_deref())
                    .unwrap_or_default()
            );
            b.utility_link(ui, panel, &label, page.clone());
        }
        for (run, page) in &row.runs {
            b.utility_link(ui, panel, &row.run_label(l, run), page.clone());
        }
    });
    if let Some(local) = &row.local {
        actions(b, ui, local);
    }
    ui.add_space(6.);
}

fn actions(b: &mut Board<'_>, ui: &mut Ui, local: &LocalTask) {
    let l = b.l;
    match local.stage {
        Stage::Queued => {
            let run = free(ui, l, b.busy, l.t("Run check", "Wykonaj sprawdzenie"));
            if run.clicked() {
                b.store_action = Some(Action::Run {
                    task: local.task.clone(),
                    attempt: local.attempt.clone(),
                });
            }
        }
        Stage::Proposed => {
            let decide = ui.button(l.t("Decide in local checks", "Oceń w sprawdzeniach"));
            if widgets::reveal_focus(decide).clicked() {
                b.open_checks = true;
            }
        }
        Stage::Ran | Stage::Assessed { .. } => {
            let requester = b.requester.trim();
            let again = ui
                .add_enabled(
                    !requester.is_empty() && !b.busy,
                    egui::Button::new(l.t("Run again", "Uruchom ponownie")),
                )
                .on_hover_text(l.t(
                    "Queues a new attempt on the same pinned inputs. The earlier result is kept.",
                    "Zleca nową próbę na tych samych przypiętych wejściach. Dawny wynik zostaje.",
                ));
            if widgets::reveal_focus(again).clicked() {
                b.store_action = Some(Action::Retry {
                    task: local.task.clone(),
                    attempt: local.attempt.clone(),
                    requested_by: requester.into(),
                });
            }
            if b.busy {
                ui.weak(review_queue::busy_note(l));
            }
            if requester.is_empty() {
                ui.weak(l.t(
                    "To run again, type your name in local checks.",
                    "Aby uruchomić ponownie, wpisz swoje imię w lokalnych sprawdzeniach.",
                ));
            }
        }
    }
}

/// A button of the check store. While another action runs a click would be dropped, so it waits.
fn free(ui: &mut Ui, l: Lang, busy: bool, words: &str) -> egui::Response {
    let response = ui
        .add_enabled(!busy, egui::Button::new(words))
        .on_disabled_hover_text(review_queue::busy_note(l));
    if busy {
        ui.weak(review_queue::busy_note(l));
    }
    widgets::reveal_focus(response)
}
