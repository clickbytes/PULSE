//! The words of the help page, in the vocabulary of docs/PLAIN-LANGUAGE-PL.md section 4.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Term {
    Lab,
    Project,
    Question,
    Hypothesis,
    Claim,
    Version,
    Experiment,
    Rule,
    Limit,
    Method,
    DataSet,
    Point,
    Grid,
    Run,
    Result,
    Described,
    Check,
    WithinPoints,
    OutOfDate,
    Judgement,
    Separate,
    Draft,
    Record,
    Folders,
    Calculated,
    FromFiles,
    Example,
    MadeUp,
}

impl Term {
    pub const ALL: [Self; 28] = [
        Self::Limit,
        Self::Claim,
        Self::Version,
        Self::Result,
        Self::Run,
        Self::Described,
        Self::DataSet,
        Self::Point,
        Self::Grid,
        Self::Rule,
        Self::Method,
        Self::Hypothesis,
        Self::Check,
        Self::WithinPoints,
        Self::OutOfDate,
        Self::Separate,
        Self::Judgement,
        Self::Calculated,
        Self::FromFiles,
        Self::Example,
        Self::MadeUp,
        Self::Lab,
        Self::Project,
        Self::Question,
        Self::Experiment,
        Self::Draft,
        Self::Record,
        Self::Folders,
    ];

    /// The word and what it means.
    pub fn words(self, l: Lang) -> (&'static str, &'static str) {
        let (word, meaning) = match self {
            Self::Lab => (
                ("lab", "laboratorium"),
                (
                    "A set of projects that you open together.",
                    "Zestaw projektów otwieranych razem.",
                ),
            ),
            Self::Project => (
                ("project", "projekt"),
                (
                    "One research project of the lab.",
                    "Jedno badanie w laboratorium.",
                ),
            ),
            Self::Question => (
                ("question", "pytanie"),
                (
                    "What a project wants to find out.",
                    "Czego projekt chce się dowiedzieć.",
                ),
            ),
            Self::Hypothesis => (
                ("hypothesis", "hipoteza"),
                (
                    "An idea that a claim is meant to test.",
                    "Pomysł, który teza ma sprawdzić.",
                ),
            ),
            Self::Claim => (
                ("claim", "teza"),
                (
                    "A sentence about nature that a project wants to support.",
                    "Zdanie o świecie, które projekt chce poprzeć.",
                ),
            ),
            Self::Version => (
                ("version", "wersja"),
                (
                    "A claim can be rewritten. Each rewrite is a new version; the old one is kept.",
                    "Tezę można przepisać. Każde przepisanie to nowa wersja; stara zostaje.",
                ),
            ),
            Self::Experiment => (
                ("experiment", "eksperyment"),
                (
                    "A way to test a claim, with its rule and its data.",
                    "Sposób sprawdzenia tezy, z regułą i danymi.",
                ),
            ),
            Self::Rule => (
                ("rule", "reguła"),
                (
                    "How a point is judged, and the limit it must stay within.",
                    "Jak ocenia się punkt i w jakiej granicy ma się zmieścić.",
                ),
            ),
            Self::Limit => (
                ("limit", "granica"),
                (
                    "The largest difference that is accepted.",
                    "Największa przyjmowana różnica.",
                ),
            ),
            Self::Method => (
                ("method", "metoda"),
                ("The way the test is done.", "Sposób przeprowadzenia testu."),
            ),
            Self::DataSet => (
                ("data set", "zbiór danych"),
                ("A file of measurements.", "Plik z pomiarami."),
            ),
            Self::Point => (
                ("point", "punkt"),
                (
                    "One row of the data: a value and what was measured there.",
                    "Jeden wiersz danych: wartość i to, co tam zmierzono.",
                ),
            ),
            Self::Grid => (
                ("grid", "siatka"),
                ("A chosen set of points.", "Wybrany zestaw punktów."),
            ),
            Self::Run => (
                ("run", "przebieg"),
                (
                    "One go of a calculation or an experiment.",
                    "Jedno wykonanie obliczeń albo eksperymentu.",
                ),
            ),
            Self::Result => (
                ("result", "wynik"),
                (
                    "What a run found. It can support a claim or disagree with it.",
                    "To, co wyszło z przebiegu. Może wspierać tezę albo się z nią nie zgadzać.",
                ),
            ),
            Self::Described => (
                ("only described", "tylko opisane"),
                (
                    "Written in a file of the project; PULSE has not run or checked it.",
                    "Zapisane w pliku projektu; PULSE tego nie uruchomił ani nie sprawdził.",
                ),
            ),
            Self::Check => (
                ("check", "sprawdzenie"),
                (
                    "PULSE compares a measured value with the limit, at a point of the claim.",
                    "PULSE porównuje zmierzoną wartość z granicą w punkcie tezy.",
                ),
            ),
            Self::WithinPoints => (
                (
                    "within the limit at the points checked",
                    "w granicy w sprawdzonych punktach",
                ),
                (
                    "Within the limit at the points checked does not prove it holds everywhere.",
                    "W granicy w sprawdzonych punktach nie znaczy, że wszędzie.",
                ),
            ),
            Self::OutOfDate => (
                ("out of date", "nieaktualne"),
                (
                    "Something the check read has changed since. The old answer is kept but may no longer fit.",
                    "Coś, co sprawdzenie przeczytało, od tego czasu się zmieniło. Stary wynik zostaje, ale może już nie pasować.",
                ),
            ),
            Self::Judgement => (
                ("your judgement", "twoja ocena"),
                (
                    "What you decide about a result, with a reason. PULSE never decides it for you.",
                    "To, co postanawiasz o wyniku, wraz z powodem. PULSE nie decyduje za ciebie.",
                ),
            ),
            Self::Separate => (
                ("separate confirmation", "niezależne potwierdzenie"),
                (
                    "A second result that does not rely on the same data points, people, program or way of judging.",
                    "Drugi wynik, który nie opiera się na tych samych punktach, ludziach, programie ani sposobie oceny.",
                ),
            ),
            Self::Draft => (
                ("draft", "szkic"),
                (
                    "A change that is written down and not yet published.",
                    "Zmiana zapisana, ale jeszcze nieopublikowana.",
                ),
            ),
            Self::Record => (
                ("record", "rekord"),
                (
                    "A question, claim, decision or task as it is written in a file.",
                    "Pytanie, teza, decyzja albo zadanie tak, jak zapisano je w pliku.",
                ),
            ),
            Self::Folders => (
                ("folders and references", "foldery i źródła"),
                (
                    "The folders on this computer that a project reads.",
                    "Foldery na tym komputerze, z których czyta projekt.",
                ),
            ),
            Self::Calculated => (
                ("calculated by PULSE", "policzone przez PULSE"),
                (
                    "PULSE worked it out from the files. It does not hold a saved record of it.",
                    "PULSE wyliczył to z plików. Nie ma zapisanego rekordu.",
                ),
            ),
            Self::FromFiles => (
                ("from the files", "z plików"),
                (
                    "Written in a file of the project; PULSE only reads it.",
                    "Zapisane w pliku projektu; PULSE tylko to czyta.",
                ),
            ),
            Self::Example => (
                ("example only", "tylko przykład"),
                (
                    "Made up to show what a screen could look like.",
                    "Wymyślone, żeby pokazać, jak mógłby wyglądać ekran.",
                ),
            ),
            Self::MadeUp => (
                ("made-up test data", "dane testowe, wymyślone"),
                (
                    "Data invented for trying PULSE; they are not real measurements.",
                    "Dane wymyślone do wypróbowania PULSE; to nie są prawdziwe pomiary.",
                ),
            ),
        };
        (l.t(word.0, word.1), l.t(meaning.0, meaning.1))
    }
}

/// The marks and state words the window shows, each with what it means.
pub(super) fn marks(l: Lang) -> Vec<(String, &'static str)> {
    let mark = |mark: &str, word: &str| format!("{mark} {word}");
    let mut all = vec![
        (
            mark("▲", l.t("Over the limit", "Ponad granicą")),
            l.t(
                "A value is over the limit of its check.",
                "Wartość przekracza granicę sprawdzenia.",
            ),
        ),
        (
            mark("✓", l.t("Within the limit", "W granicy")),
            l.t(
                "At the points checked only. It is not a proof.",
                "Tylko w sprawdzonych punktach. To nie dowód.",
            ),
        ),
        (
            mark("◆", l.t("Waiting for you", "Czeka na ciebie")),
            l.t(
                "In Checks: a proposed finding that nobody judged. In “Can I rely on this?”: worth a look.",
                "W Sprawdzeniach: proponowany wynik, którego nikt nie ocenił. W „Czy można na tym polegać?”: warto sprawdzić.",
            ),
        ),
        (
            mark("○", l.t("Not run yet, not written down", "Nieuruchomione, niezapisane")),
            l.t(
                "In Checks: queued and not run. In “Can I rely on this?”: not written down.",
                "W Sprawdzeniach: zlecone i nieuruchomione. W „Czy można na tym polegać?”: nie zapisano.",
            ),
        ),
        (
            mark("—", l.t("Cannot be calculated, does not apply", "Nie da się policzyć, nie dotyczy")),
            l.t(
                "There is no number to compare, or the question does not fit this thing.",
                "Nie ma liczby do porównania albo pytanie nie dotyczy tej rzeczy.",
            ),
        ),
        (
            l.t("Changed", "Zmiana").into(),
            l.t(
                "In the lab tree: changes affect this project.",
                "W drzewie laboratorium: zmiany dotyczą tego projektu.",
            ),
        ),
        (
            l.t("Limit", "Próg").into(),
            l.t(
                "In the lab tree: PULSE recalculated a value over the limit.",
                "W drzewie laboratorium: PULSE przeliczył wartość ponad granicą.",
            ),
        ),
        (
            "!".into(),
            l.t(
                "In the lab tree: a source cannot be read on this computer.",
                "W drzewie laboratorium: źródła nie można odczytać na tym komputerze.",
            ),
        ),
        (
            l.t("Described, never run", "Opisane, nieuruchomione").into(),
            l.t(
                "A file says it; there is no run PULSE made.",
                "Mówi o tym plik; PULSE tego nie uruchamiał.",
            ),
        ),
        (
            old_results::headline(l, old_results::Cause::Data).into(),
            l.t(
                "The old answer is kept. A change of the rule, the claim or the description is said in its own words.",
                "Stary wynik zostaje. Zmiana reguły, tezy albo opisu jest nazwana osobno.",
            ),
        ),
        (
            old_results::headline(l, old_results::Cause::Unknown).into(),
            l.t(
                "PULSE cannot compare what it reads now with what was used then.",
                "PULSE nie może porównać tego, co czyta teraz, z tym, czego użyto wtedy.",
            ),
        ),
    ];
    let states = [
        (
            "Proposed",
            l.t(
                "The idea is written down. Nothing has been tested yet.",
                "Pomysł jest zapisany. Nic jeszcze nie sprawdzono.",
            ),
        ),
        (
            "Formalized",
            l.t(
                "The claim is stated so that a test could show it wrong.",
                "Teza jest tak zapisana, że test może ją obalić.",
            ),
        ),
        (
            "Preliminary",
            l.t(
                "A limit is set, but no result has been compared with it yet.",
                "Granica jest ustalona, ale żadnego wyniku jeszcze z nią nie porównano.",
            ),
        ),
        (
            "Supported",
            l.t(
                "The results so far agree with the claim.",
                "Dotychczasowe wyniki zgadzają się z tezą.",
            ),
        ),
        (
            "Contested",
            l.t(
                "At least one result disagrees with the claim.",
                "Co najmniej jeden wynik nie zgadza się z tezą.",
            ),
        ),
        (
            "Revised",
            l.t(
                "The claim was changed, for example to a smaller range.",
                "Tezę zmieniono, na przykład zawężono zakres.",
            ),
        ),
    ];
    all.extend(
        states
            .into_iter()
            .map(|(status, meaning)| (status_word(l, status, true).to_owned(), meaning)),
    );
    all
}
