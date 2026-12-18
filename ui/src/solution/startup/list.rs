use super::*;

enum Action {
    Open,
    Baseline,
    Remove,
    Inbox,
}

impl Studio {
    pub(in crate::solution) fn review_button(&mut self, ui: &mut Ui, l: Lang) {
        if self.prefs.startup.is_empty() || self.startup.shown {
            return;
        }
        if reveal_focus(ui.button(l.t("Startup review", "Przegląd przy starcie"))).clicked() {
            self.startup.shown = true;
            if self.startup.scan.results.is_empty() && !self.startup.scan.running() {
                self.startup.scan.refresh(&self.prefs.startup);
            }
        }
    }

    pub(in crate::solution) fn review_list(&mut self, ui: &mut Ui, l: Lang) {
        self.startup.scan.poll(ui.ctx());
        let mut choice = None;
        ui.horizontal_wrapped(|ui| {
            ui.heading(l.t("Startup review", "Przegląd przy starcie"));
            if reveal_focus(ui.button(l.t("Return", "Wróć"))).clicked() {
                self.startup.shown = false;
            }
            if self.startup.scan.running() {
                ui.spinner();
                ui.label(l.t("Checking sources…", "Sprawdzanie źródeł…"));
            } else if reveal_focus(ui.button(l.t("Recheck sources", "Sprawdź ponownie"))).clicked()
            {
                self.startup.scan.refresh(&self.prefs.startup);
            }
        });
        ui.weak(l.t(
            "File inventories since each confirmed visit. Open the solution to inspect content.",
            "Spisy plików od ostatniej potwierdzonej wizyty. Otwórz rozwiązanie, aby zbadać treść.",
        ));
        let mut entries: Vec<_> = self.prefs.startup.iter().filter_map(Entry::get).collect();
        if entries.len() != self.prefs.startup.len() {
            ui.colored_label(
                theme::AMBER(),
                l.t(
                    "Unrecognized entry kept in preferences",
                    "Zachowano nierozpoznany wpis w ustawieniach",
                ),
            );
        }
        entries.sort_by_key(|r| (r.lab(), r.solution(), r.path()));
        let mut lab = None;
        for i in widgets::page(ui, l, "startup-entries", entries.len()) {
            let reg = entries[i];
            if lab != Some(reg.lab()) {
                lab = Some(reg.lab());
                ui.heading(reg.lab());
            }
            let counts = self
                .startup
                .active
                .as_deref()
                .filter(|active| *active == reg)
                .and_then(|_| self.inbox.review_counts());
            ui.push_id(reg.path(), |ui| {
                if let Some(action) = self.startup.row(ui, l, reg, i + 1, counts) {
                    choice = Some((action, reg.clone()));
                }
            });
        }
        if let Some((action, reg)) = choice {
            match action {
                Action::Open => self.open_registered(reg, false),
                Action::Baseline => self.open_registered(reg, true),
                Action::Remove => {
                    self.prefs.startup.retain(|entry| entry.get() != Some(&reg));
                    if self.startup.active.as_deref() == Some(&reg) {
                        self.startup.active = None;
                    }
                    self.startup.removing = None;
                    self.startup.scan.refresh(&self.prefs.startup);
                    if self.prefs.startup.is_empty() {
                        self.startup.shown = false;
                    }
                }
                Action::Inbox => {
                    self.startup.shown = false;
                    self.settings = false;
                    self.drafts.shown = false;
                    self.checks.shown = false;
                    self.inbox.open();
                }
            }
        }
    }
}

impl Panel {
    fn row(
        &mut self,
        ui: &mut Ui,
        l: Lang,
        reg: &Registration,
        number: usize,
        counts: Option<[usize; 3]>,
    ) -> Option<Action> {
        let mut out = None;
        card(ui, reg.solution(), |ui| {
            ui.label(reg.locator().display().to_string());
            if let Some(hash) = reg.baseline_hash() {
                identifier(ui, l.t("Confirmed snapshot", "Potwierdzony zapis"), hash);
            }
            match self.scan.results.get(reg.path()) {
                Some(Ok(summary)) => summary_view(ui, l, summary),
                Some(Err(error)) => {
                    ui.colored_label(
                        theme::AMBER(),
                        format!("{} · {}", l.t("Unavailable", "Brak dostępu"), error),
                    );
                }
                None => {
                    ui.weak(l.t("Not checked", "Nie sprawdzono"));
                }
            }
            if let Some([decisions, work, blocked]) = counts {
                ui.label(format!(
                    "{} · {} {decisions} · {} {work} · {} {blocked}",
                    l.t("Loaded inbox", "Wczytane sprawy"),
                    l.t("Decisions", "Decyzje"),
                    l.t("Work", "Praca"),
                    l.t("Blocked", "Zablokowane")
                ));
            } else {
                ui.weak(l.t("Local work not loaded", "Nie wczytano spraw lokalnych"));
            }
            ui.horizontal_wrapped(|ui| {
                let mut button =
                    |text: &str| reveal_focus(ui.button(format!("{text} · #{number}"))).clicked();
                if button(l.t("Open solution", "Otwórz rozwiązanie")) {
                    out = Some(Action::Open);
                }
                if reg.baseline_path().is_some()
                    && button(l.t("Open confirmed snapshot", "Otwórz potwierdzony zapis"))
                {
                    out = Some(Action::Baseline);
                }
                if counts.is_some() && button(l.t("Show inbox", "Pokaż sprawy")) {
                    out = Some(Action::Inbox);
                }
                if self.removing.as_deref() == Some(reg.path()) {
                    if button(l.t("Confirm removal", "Potwierdź usunięcie")) {
                        out = Some(Action::Remove);
                    }
                    if button(l.t("Cancel", "Anuluj")) {
                        self.removing = None;
                    }
                } else if button(l.t("Stop checking", "Przestań sprawdzać")) {
                    self.removing = Some(reg.path().to_owned());
                }
            });
        });
        out
    }
}

fn summary_view(ui: &mut Ui, l: Lang, s: &Summary) {
    let title = match s.status {
        StartupStatus::First => l.t("First visit", "Pierwsza wizyta"),
        StartupStatus::Unchanged => l.t("Inventory unchanged", "Spis plików bez zmian"),
        StartupStatus::Changed => l.t("Inventory changed", "Zmiany w spisie plików"),
        StartupStatus::Partial => l.t("Some inputs unavailable", "Brak części danych"),
        StartupStatus::Unavailable => l.t("Sources unavailable", "Źródła niedostępne"),
    };
    ui.strong(title);
    if let Some(changes) = &s.changes {
        ui.label(format!(
            "{} · {}   {} · {}",
            l.t("Studies to inspect", "Badania do sprawdzenia"),
            changes.affected.len(),
            l.t("Changed files", "Zmienione pliki"),
            changes.files.values().map(Vec::len).sum::<usize>()
        ));
        for index in widgets::page(ui, l, "affected", changes.affected.len()) {
            ui.monospace(&changes.affected[index]);
        }
    }
    for (repo, reason) in &s.unavailable {
        ui.colored_label(theme::AMBER(), format!("{repo} · {reason}"));
    }
    if !s.problems.is_empty() {
        ui.collapsing(l.t("Inventory warnings", "Ostrzeżenia"), |ui| {
            for i in widgets::page(ui, l, "problems", s.problems.len()) {
                ui.label(&s.problems[i]);
            }
        });
    }
    ui.collapsing(l.t("Source revisions", "Wersje źródeł"), |ui| {
        for (repo, revision) in &s.revisions {
            ui.strong(repo);
            if let Some(old) = &revision.prior {
                identifier(ui, l.t("At visit", "Podczas wizyty"), old);
            }
            if let Some(now) = &revision.current {
                identifier(ui, l.t("At check", "Podczas sprawdzenia"), now);
            }
        }
    });
}
