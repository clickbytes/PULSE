//! Fictional follow-up workflow from the Workbench mockup (O40).
use super::page_sections::section;
use super::*;
use crate::icons::Icon;
use crate::solution::look::{self, columns::Width, Ink};
use pulse::command::Location;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Concern {
    #[default]
    Measurement,
    Claim,
    Other,
}

impl Concern {
    fn label(self, l: Lang) -> &'static str {
        match self {
            Self::Measurement => l.t("The measurement may be wrong", "Pomiar może być błędny"),
            Self::Claim => l.t("The claim may need review", "Teza może wymagać oceny"),
            Self::Other => l.t("Try something else", "Spróbuj czegoś innego"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Form {
    Note,
    Defer,
}

#[derive(Clone)]
struct Editor {
    form: Form,
    origin: egui::Id,
    owner: egui::Id,
    text: String,
    concern: Concern,
    focus_input: bool,
}

#[derive(Clone, Default)]
struct Demo {
    note: Option<(Concern, String)>,
    measured: bool,
    deferred: Option<String>,
    editor: Option<Editor>,
    focus_next: Option<egui::Id>,
}

impl Demo {
    fn waiting(&self) -> bool {
        self.note.is_none() || (self.measured && self.deferred.is_none())
    }

    fn save(&mut self, form: Form, concern: Concern, text: &str) -> bool {
        let text = text.trim();
        if text.is_empty() {
            return false;
        }
        match form {
            Form::Note if self.note.is_none() => self.note = Some((concern, text.to_owned())),
            Form::Defer if self.measured => self.deferred = Some(text.to_owned()),
            _ => return false,
        }
        true
    }

    fn next_step(&self, l: Lang) -> &'static str {
        if self.deferred.is_some() {
            l.t("Review deferred", "Ocenę odroczono")
        } else if self.measured {
            l.t("A and B await your review", "A i B czekają na Twoją ocenę")
        } else if self.note.is_some() {
            l.t(
                "Next in the example: measure C",
                "Następny krok przykładu: pomiar C",
            )
        } else {
            l.t(
                "Waiting for your note about A and B",
                "Oczekiwanie na Twoją notatkę o A i B",
            )
        }
    }
}

fn state_id(w: &SolutionView, project: &str) -> egui::Id {
    egui::Id::unique((
        "work-example",
        &w.manifest.lab_id,
        &w.manifest.solution_id,
        &w.receipt.manifest_hash,
        project,
    ))
}

pub(super) fn waiting(ui: &Ui, w: &SolutionView, project: &str) -> bool {
    ui.data(|data| data.get_temp::<Demo>(state_id(w, project)))
        .unwrap_or_default()
        .waiting()
}

fn example(ui: &mut Ui, l: Lang) {
    ui.weak(l.t(
        "Example · simulated activity",
        "Przykład · działanie symulowane",
    ));
}

pub(super) fn panel(
    ui: &mut Ui,
    l: Lang,
    w: &SolutionView,
    loc: &Location,
    restore_focus: bool,
) -> Option<(Page, egui::Id)> {
    let demo = ui
        .data(|data| data.get_temp::<Demo>(state_id(w, &loc.node)))
        .unwrap_or_default();
    // The stack reaches the edges of the panel; what stands in it brings its own inset.
    ui.spacing_mut().item_spacing.y = 0.0;
    ui.add_space(6.0);
    look::stack::words(ui, |ui| example(ui, l));
    let open = look::stack::words(ui, |ui| {
        widgets::reveal_focus(ui.button(l.t("Compare the experiments", "Porównaj eksperymenty")))
    });
    let ai = l.t("AI", "AI");
    let needs = waiting(ui, w, &loc.node).then(|| {
        (
            l.t("1 needs your decision", "1 wymaga Twojej decyzji"),
            Ink::Amber,
        )
    });
    entry(ui, l, Icon::History, demo.next_step(l), ai, needs);
    entry(
        ui,
        l,
        Icon::Check,
        l.t(
            "A and B · finished above the 0.2% limit",
            "A i B · zakończone powyżej progu 0,2%",
        ),
        ai,
        Some((l.t("Over the limit", "Powyżej progu"), Ink::Rose)),
    );
    if demo.note.is_some() {
        entry(
            ui,
            l,
            Icon::Enter,
            l.t(
                "Your note about A and B · saved",
                "Twoja notatka o A i B · zapisana",
            ),
            l.t("You", "Ty"),
            None,
        );
        if !demo.measured {
            entry(
                ui,
                l,
                Icon::Play,
                l.t(
                    "C · planned, starts next",
                    "C · zaplanowany, ruszy następny",
                ),
                ai,
                Some((l.t("Planned", "Zaplanowany"), Ink::Amber)),
            );
        }
    }
    if demo.measured {
        entry(
            ui,
            l,
            Icon::Check,
            l.t("C · example result 0.08%", "C · przykładowy wynik 0,08%"),
            ai,
            Some((l.t("Within the limit", "W granicy"), Ink::Green)),
        );
    }
    if restore_focus {
        open.request_focus();
        open.scroll_to_me(None);
    }
    open.clicked().then(|| {
        (
            Page::Workspace(
                PageKind::Followups,
                Location {
                    node: loc.node.clone(),
                    ..Default::default()
                },
            ),
            open.id,
        )
    })
}

/// One row of the panel, as the other bottom lists draw theirs: a sign and the words, then who,
/// the state and the mark of an example at the right.
fn entry(ui: &mut Ui, l: Lang, icon: Icon, words: &str, who: &str, state: Option<(&str, Ink)>) {
    look::stack::words(ui, |ui| {
        // A strip in a row's margins, so that sign, words, name and pills share one middle.
        let margin = egui::Margin::symmetric(0, 10);
        egui::Frame::new().inner_margin(margin).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            look::row::strip_with_end(
                ui,
                |ui| {
                    let size = egui::vec2(14.0, 14.0);
                    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                    crate::icons::paint(ui, icon, rect, crate::theme::TEXT_3());
                    ui.label(words);
                },
                |ui| {
                    look::pill(ui, l.t("example only", "tylko przykład"), Ink::Amber);
                    if let Some((state, ink)) = state {
                        look::pill(ui, state, ink);
                    }
                    ui.weak(who);
                },
            );
        });
        look::hairline(ui);
    });
}

pub(super) fn page(ui: &mut Ui, l: Lang, w: &SolutionView, loc: &Location) {
    let id = state_id(w, &loc.node);
    let mut demo = ui
        .data_mut(|data| data.remove_temp::<Demo>(id))
        .unwrap_or_default();
    followups(ui, l, &mut demo);
    ui.data_mut(|data| data.insert_temp(id, demo));
}

fn followups(ui: &mut Ui, l: Lang, demo: &mut Demo) {
    let owner = ui.make_persistent_id("followups");
    let caption = l.t(
        "Follow-ups to an experiment",
        "Dalsze kroki po eksperymencie",
    );
    let title = l.t(
        "Is point S013 really over the limit?",
        "Czy punkt S013 rzeczywiście przekracza próg?",
    );
    look::page_title(ui, caption, title, |ui| {
        let mark = l.t(
            "Example · simulated activity",
            "Przykład · działanie symulowane",
        );
        look::pill(ui, mark, Ink::Amber);
    });
    ui.label(l.t(
        "A and B used the same reference baseline.",
        "A i B użyły tej samej linii odniesienia.",
    ));
    let asks = demo.note.is_none();
    if asks {
        let caption = l.t("Waits for you", "Czeka na Ciebie");
        section(ui, caption, Icon::Alert);
        let question = l.t(
            "What should the AI change before it measures again?",
            "Co AI ma zmienić przed kolejnym pomiarem?",
        );
        look::notice_with(ui, Ink::Amber, caption, question, |ui| {
            ui.label(l.t(
                "A and B gave the same answer. You may know something the AI does not.",
                "A i B dały tę samą odpowiedź. Możesz wiedzieć coś, czego AI nie wie.",
            ));
            decision(ui, l, demo, owner);
        });
    }
    if let Some(reason) = &demo.deferred {
        let heading = l.t("Review deferred", "Ocenę odroczono");
        section(ui, heading, Icon::History);
        look::card(ui, Some(Icon::History), heading, None, |ui| {
            ui.label(reason);
        });
    }
    if let Some((concern, note)) = &demo.note {
        let caption = l.t("Your note", "Twoja notatka");
        section(ui, caption, Icon::Enter);
        look::notice_with(ui, Ink::Blue, caption, concern.label(l), |ui| {
            ui.label(note);
        });
    }
    section(ui, l.t("Experiments", "Eksperymenty"), Icon::Flask);
    let mut widths = vec![Width::Share(1.0); 2];
    if !asks {
        widths.push(Width::Share(1.0));
    }
    let measured = demo.measured;
    let room = (ui.available_width() - 18.0 * (widths.len() - 1) as f32) / widths.len() as f32;
    let level = level(ui, l, room, widths.len());
    // Not `ui.columns`: it justifies, and the words get stretched apart.
    look::columns::columns(ui, &widths, 18.0, |ui, column| match column {
        2 => experiment_c(ui, l, measured, level),
        _ => measured_pair(ui, l, column == 0, level),
    });
    if !asks {
        decision(ui, l, demo, owner);
    }
}

/// The one button that moves the example on, with the form it opens.
fn decision(ui: &mut Ui, l: Lang, demo: &mut Demo, owner: egui::Id) {
    let (form, label) = if demo.note.is_none() {
        (Some(Form::Note), l.t("Write to the AI", "Napisz do AI"))
    } else if demo.measured && demo.deferred.is_none() {
        (Some(Form::Defer), l.t("Defer review", "Odłóż ocenę"))
    } else if !demo.measured {
        (
            None,
            l.t("Show example result for C", "Pokaż przykładowy wynik C"),
        )
    } else {
        (None, l.t("Reopen review", "Wznów ocenę"))
    };
    let trigger = look::button(ui, label, look::ButtonStyle::Primary);
    if demo.focus_next == Some(owner) {
        trigger.request_focus();
        demo.focus_next = None;
    }
    if trigger.clicked() {
        if let Some(form) = form {
            demo.editor = Some(Editor {
                form,
                origin: trigger.id,
                owner,
                text: String::new(),
                concern: Concern::default(),
                focus_input: true,
            });
        } else if !demo.measured {
            demo.measured = true;
            demo.focus_next = Some(owner);
        } else {
            demo.deferred = None;
            demo.focus_next = Some(owner);
        }
    }
    if demo
        .editor
        .as_ref()
        .is_some_and(|editor| editor.owner == owner)
    {
        edit(ui, l, demo, owner);
    }
}

const HEAD_PAD_X: f32 = 15.0;
const HEAD_ICON: f32 = 17.0;
const HEAD_GAP: f32 = 8.0;
const HEAD_SIZE: f32 = 13.0;

fn headings(l: Lang) -> [&'static str; 3] {
    [
        l.t("A · Measure S013 again", "A · Zmierz ponownie S013"),
        l.t(
            "B · Measure the neighbouring points",
            "B · Zmierz sąsiednie punkty",
        ),
        l.t(
            "C · Measure the baseline first",
            "C · Najpierw zmierz linię odniesienia",
        ),
    ]
}

/// What the columns share, so that their rows stand level.
#[derive(Clone, Copy)]
struct Level {
    head: f32,
    words: f32,
    /// A name and its value fit on one line in every column.
    beside: bool,
}

fn level(ui: &Ui, l: Lang, column: f32, columns: usize) -> Level {
    // Columns this narrow stand under each other, so none has a neighbour to line up with.
    if column < 160.0 {
        return Level {
            head: 30.0,
            words: 0.0,
            beside: false,
        };
    }
    let size = |words: &str, font: egui::FontId, room: f32| {
        let galley = ui
            .painter()
            .layout(words.to_owned(), font, crate::theme::TEXT(), room);
        galley.size()
    };
    let room = (column - 2.0 * HEAD_PAD_X - HEAD_ICON - HEAD_GAP).max(0.0);
    let head = headings(l)[..columns]
        .iter()
        .fold(30.0, |most: f32, words| {
            most.max(size(words, look::font(HEAD_SIZE, true), room).y)
        });
    let body = egui::TextStyle::Body.resolve(ui.style());
    let words = descriptions(l)[..columns]
        .iter()
        .fold(0.0, |most: f32, words| {
            most.max(size(words, body.clone(), column).y)
        });
    let one_line = |words: &str| size(words, look::font(13.0, false), f32::INFINITY).x;
    let longest = [
        (
            l.t("Points", "Punkty"),
            l.t("S013, three times", "S013, trzy razy"),
        ),
        (l.t("Baseline", "Linia odniesienia"), unwritten(l)),
        (
            l.t("Largest difference", "Największa różnica"),
            unwritten(l),
        ),
    ]
    .into_iter()
    .fold(0.0, |most: f32, (name, value)| {
        most.max(one_line(name) + one_line(value))
    });
    // As `key_value` decides it: two gaps and the room it keeps after the value.
    Level {
        head,
        words,
        beside: longest + 2.0 * 8.0 + 110.0 <= column,
    }
}

fn unwritten(l: Lang) -> &'static str {
    l.t("not written down", "nie zapisano")
}

fn descriptions(l: Lang) -> [&'static str; 3] {
    [
        l.t(
            "One high reading may be chance, so the same point is measured three more times.",
            "Jeden wysoki odczyt może być przypadkiem, więc ten sam punkt jest mierzony jeszcze trzy razy.",
        ),
        l.t(
            "If only S013 is high, its neighbours should fit.",
            "Jeśli tylko S013 jest wysoki, sąsiednie punkty powinny się mieścić w progu.",
        ),
        l.t(
            "The example replaces the old baseline. The points and limit stay the same as in B.",
            "Przykład używa nowej linii odniesienia. Punkty i próg są takie same jak w B.",
        ),
    ]
}

fn description(ui: &mut Ui, words: &str, height: f32) {
    let taken = ui.label(words).rect.height();
    ui.add_space((height - taken).max(0.0));
}

/// An experiment as a card whose head is `height` tall whatever its words take.
fn experiment(ui: &mut Ui, heading: &str, height: f32, add: impl FnOnce(&mut Ui)) {
    let margin = egui::Margin::symmetric(HEAD_PAD_X as i8, 5);
    egui::Frame::new().inner_margin(margin).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.set_min_height(height);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = HEAD_GAP;
            let size = egui::vec2(HEAD_ICON, HEAD_ICON);
            let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
            crate::icons::paint(ui, Icon::Flask, rect, crate::theme::ACCENT_TEXT());
            let words = look::text(heading, HEAD_SIZE, true).color(crate::theme::TEXT());
            ui.add(egui::Label::new(words).wrap());
        });
    });
    look::hairline(ui);
    ui.vertical(add);
}

fn measured_pair(ui: &mut Ui, l: Lang, first: bool, level: Level) {
    let [a, b, _] = headings(l);
    let [about_a, about_b, _] = descriptions(l);
    let (heading, about, points, largest) = if first {
        (
            a,
            about_a,
            l.t("S013, three times", "S013, trzy razy"),
            l.t("0.35%", "0,35%"),
        )
    } else {
        (b, about_b, "S012, S013, S014", l.t("0.34%", "0,34%"))
    };
    experiment(ui, heading, level.head, |ui| {
        verdict(ui, l, l.t("Over the limit", "Powyżej progu"), Ink::Rose);
        description(ui, about, level.words);
        let previous = l.t("Previous", "Poprzednia");
        facts(ui, l, level, points, previous);
        fact(
            ui,
            level,
            l.t("Largest difference", "Największa różnica"),
            largest,
        );
    });
}

/// The rows every follow-up has before its outcome, in one order.
fn facts(ui: &mut Ui, l: Lang, level: Level, points: &str, baseline: &str) {
    fact(ui, level, l.t("Points", "Punkty"), points);
    fact(ui, level, l.t("Baseline", "Linia odniesienia"), baseline);
    fact(ui, level, l.t("Limit", "Próg"), l.t("0.2%", "0,2%"));
}

/// The pill on top of an experiment and who planned it.
fn verdict(ui: &mut Ui, l: Lang, words: &str, ink: Ink) {
    ui.horizontal_wrapped(|ui| {
        look::pill(ui, words, ink);
        ui.weak(l.t("planned by the AI", "zaplanowany przez AI"));
    });
}

fn fact(ui: &mut Ui, level: Level, name: &str, value: &str) {
    if level.beside {
        look::key_value(ui, name, value, |_| {});
        return;
    }
    // Under its name in every column, or the rows of the columns drift apart.
    look::row::line(
        ui,
        |ui| {
            ui.label(name);
            ui.end_row();
            ui.label(value);
        },
        |_| {},
    );
}

fn experiment_c(ui: &mut Ui, l: Lang, measured: bool, level: Level) {
    experiment(ui, headings(l)[2], level.head, |ui| {
        if measured {
            verdict(ui, l, l.t("Within the limit", "W granicy"), Ink::Green);
        } else {
            verdict(ui, l, l.t("Planned", "Zaplanowany"), Ink::Amber);
        }
        description(ui, descriptions(l)[2], level.words);
        facts(ui, l, level, "S012, S013, S014", unwritten(l));
        if measured {
            fact(
                ui,
                level,
                l.t("Example result", "Przykładowy wynik"),
                l.t("0.08%", "0,08%"),
            );
            ui.label(l.t(
                "Within the limit. A and B still await an assessment.",
                "W granicach progu. A i B nadal czekają na ocenę.",
            ));
        } else {
            fact(
                ui,
                level,
                l.t("Largest difference", "Największa różnica"),
                unwritten(l),
            );
            ui.strong(l.t(
                "Proposal for the next measurement",
                "Propozycja kolejnego pomiaru",
            ));
        }
    });
}

fn edit(ui: &mut Ui, l: Lang, demo: &mut Demo, owner: egui::Id) {
    let Some(mut editor) = demo.editor.take() else {
        return;
    };
    let response = egui::Modal::new(owner.with("edit")).show(ui.ctx(), |ui| {
        let label = match editor.form {
            Form::Note => l.t(
                "Steer the next experiment",
                "Wskaż kierunek kolejnego eksperymentu",
            ),
            Form::Defer => l.t("Why defer the review?", "Dlaczego odłożyć ocenę?"),
        };
        ui.heading(label);
        example(ui, l);
        ui.set_width((ui.ctx().content_rect().width() - 48.0).clamp(120.0, 460.0));
        if editor.form == Form::Note {
            for concern in [Concern::Measurement, Concern::Claim, Concern::Other] {
                ui.radio_value(&mut editor.concern, concern, concern.label(l));
            }
        }
        let input = widgets::reveal_focus(
            ui.add(
                egui::TextEdit::multiline(&mut editor.text)
                    .desired_rows(3)
                    .desired_width(f32::INFINITY),
            ),
        )
        .accessible_name(match editor.form {
            Form::Note => l.t("Steering note", "Notatka o kierunku"),
            Form::Defer => l.t("Reason for deferring the review", "Powód odroczenia oceny"),
        });
        if editor.focus_input {
            input.request_focus();
            editor.focus_input = false;
        }
        let mut save = false;
        let mut cancel = false;
        ui.horizontal_wrapped(|ui| {
            save = widgets::reveal_focus(ui.add_enabled(
                !editor.text.trim().is_empty(),
                egui::Button::new(match editor.form {
                    Form::Note => l.t(
                        "Save note and show proposal",
                        "Zapisz notatkę i pokaż propozycję",
                    ),
                    Form::Defer => l.t("Save reason and defer", "Zapisz powód i odłóż ocenę"),
                }),
            ))
            .clicked();
            cancel = widgets::reveal_focus(ui.button(l.t("Cancel", "Anuluj"))).clicked();
        });
        (save, cancel)
    });
    let (save, cancel) = response.inner;
    if save && demo.save(editor.form, editor.concern, &editor.text) {
        demo.focus_next = Some(owner);
        ui.ctx().request_repaint();
    } else if cancel || response.should_close() {
        ui.memory_mut(|memory| memory.request_focus(editor.origin));
    } else {
        demo.editor = Some(editor);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{kittest::Queryable, Harness};

    #[test]
    fn empty_notes_and_deferrals_before_measurement_leave_the_demo_unchanged() {
        let mut demo = Demo::default();
        assert!(demo.waiting());
        assert!(!demo.save(Form::Note, Concern::Measurement, "  "));
        assert!(!demo.save(Form::Defer, Concern::Other, "Need more data"));
        assert!(demo.note.is_none());
        assert!(demo.deferred.is_none());
    }

    #[test]
    fn followups_retains_all_example_experiments_when_the_review_is_deferred() {
        let mut demo = Demo::default();
        assert!(demo.save(Form::Note, Concern::Measurement, "Check the baseline first"));
        let mut h = Harness::builder()
            .with_context_setup(theme::apply)
            .with_size(egui::vec2(740., 1100.))
            .build_ui_state(|ui, demo| followups(ui, Lang(false), demo), demo);
        h.get_by_label("A · Measure S013 again");
        h.get_by_label("B · Measure the neighbouring points");
        h.get_by_label("C · Measure the baseline first");
        h.get_by_label("Proposal for the next measurement");
        h.get_by_label("Show example result for C").click();
        h.run();
        assert!(h.state().measured);
        h.get_by_label("Defer review").click();
        h.run();
        h.get_by_label("Reason for deferring the review").focus();
        h.run();
        h.event(egui::Event::Text("Compare another baseline".into()));
        h.run();
        h.get_by_label("Save reason and defer").click();
        h.run();
        assert_eq!(
            h.state().deferred.as_deref(),
            Some("Compare another baseline")
        );
        h.get_by_label("A · Measure S013 again");
        h.get_by_label("B · Measure the neighbouring points");
        h.get_by_label("C · Measure the baseline first");
        assert!(h.get_by_label("Reopen review").is_focused());
        h.get_by_label("Reopen review").click();
        h.run();
        assert!(h.state().waiting());
        assert!(h.get_by_label("Defer review").is_focused());
    }

    #[test]
    fn steering_note_opens_a_proposal_without_measuring_it() {
        let mut h = Harness::builder()
            .with_context_setup(theme::apply)
            .with_size(egui::vec2(740., 800.))
            .build_ui_state(|ui, demo| followups(ui, Lang(false), demo), Demo::default());
        h.get_by_label("Write to the AI").click();
        h.run();
        assert!(h.get_by_label("Steering note").is_focused());
        h.event(egui::Event::Text("Check the baseline first".into()));
        h.run();
        h.get_by_label("Save note and show proposal").click();
        h.run();
        assert_eq!(
            h.state().note.as_ref().map(|(_, text)| text.as_str()),
            Some("Check the baseline first")
        );
        assert!(!h.state().measured);
        assert!(!h.state().waiting());
        assert!(h.get_by_label("Show example result for C").is_focused());
    }

    #[test]
    fn the_question_waits_until_the_note_is_saved() {
        let mut h = Harness::builder()
            .with_context_setup(theme::apply)
            .with_size(egui::vec2(740., 900.))
            .build_ui_state(|ui, demo| followups(ui, Lang(false), demo), Demo::default());
        h.get_by_label("What should the AI change before it measures again?");
        let button = h.get_by_label("Write to the AI").rect();
        assert!(button.bottom() < h.get_by_label("A · Measure S013 again").rect().top());
        assert!(h
            .state_mut()
            .save(Form::Note, Concern::Claim, "Check the claim"));
        h.run();
        assert!(h.query_by_label("Write to the AI").is_none());
        h.get_by_label("Show example result for C");
    }
}
