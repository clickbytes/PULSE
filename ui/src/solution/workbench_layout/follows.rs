use super::{Lang, PageKind, Panel};

/// What a part of the window changes with; each lives inside the one before it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::solution) enum Follows {
    App,
    Lab,
    Project,
    Page,
    Selection,
}

impl Follows {
    pub const ALL: [Self; 5] = [
        Self::App,
        Self::Lab,
        Self::Project,
        Self::Page,
        Self::Selection,
    ];

    pub fn name(self, l: Lang) -> &'static str {
        match self {
            Self::App => l.t("App", "Program"),
            Self::Lab => l.t("Lab", "Laboratorium"),
            Self::Project => l.t("Project", "Projekt"),
            Self::Page => l.t("Page", "Strona"),
            Self::Selection => l.t("Selection", "Zaznaczenie"),
        }
    }

    pub fn what(self, l: Lang) -> &'static str {
        match self {
            Self::App => l.t("The PULSE window itself.", "Samo okno PULSE."),
            Self::Lab => l.t(
                "The projects you opened together.",
                "Projekty otwarte razem.",
            ),
            Self::Project => l.t("One research project.", "Jedno badanie."),
            Self::Page => l.t("One open tab.", "Jedna otwarta karta."),
            Self::Selection => l.t("The one thing you picked.", "Jedna wskazana rzecz."),
        }
    }

    pub fn holds(self, l: Lang) -> &'static str {
        match self {
            Self::App => l.t(
                "Which panels are open, the search box, dialogs and messages.",
                "Otwarte panele, wyszukiwarka, okienka i komunikaty.",
            ),
            Self::Lab => l.t(
                "The folders, the tree, the open pages, what needs attention and what changed since you last looked.",
                "Foldery, drzewo, otwarte strony, lista spraw i zmiany od ostatniej wizyty.",
            ),
            Self::Project => l.t(
                "Its chain from question to decision, its runs and data, and the step of its history you are looking at.",
                "Łańcuch od pytania do decyzji, przebiegi, dane i oglądany krok historii.",
            ),
            Self::Page => l.t(
                "How you look at it: the grid, the zoom, the chosen step, a form you have not finished.",
                "Sposób patrzenia: siatka, zbliżenie, wybrany krok, niedokończony formularz.",
            ),
            Self::Selection => l.t(
                "Its address: project, kind, code, version, and a part of it such as a point.",
                "Adres: projekt, rodzaj, kod, wersja i część, na przykład punkt.",
            ),
        }
    }

    pub fn lives(self, l: Lang) -> &'static str {
        match self {
            Self::App => l.t("One · until you close PULSE", "Jeden · do zamknięcia PULSE"),
            Self::Lab => l.t(
                "One at a time · until you open another lab",
                "Jeden naraz · do otwarcia innego laboratorium",
            ),
            Self::Project => l.t(
                "One for each project of the lab · as long as the lab is open",
                "Jeden na projekt · tak długo jak laboratorium",
            ),
            Self::Page => l.t(
                "One for each tab · until you close the tab",
                "Jeden na kartę · do zamknięcia karty",
            ),
            Self::Selection => l.t(
                "One · until you pick something else",
                "Jedno · do wskazania innej rzeczy",
            ),
        }
    }
}

impl Panel {
    pub fn follows(self) -> &'static [Follows] {
        use Follows::{Lab, Project, Selection};
        match self {
            Self::Lab => &[Lab, Selection],
            Self::Find
            | Self::Checks
            | Self::Problems
            | Self::Results
            | Self::Decisions
            | Self::Log => &[Lab, Project],
            Self::Queue | Self::History => &[Project],
            Self::Changes | Self::Review => &[Lab],
            Self::Records | Self::Tasks | Self::Work => &[Project],
            Self::Details => &[Lab, Project, Selection],
        }
    }

    pub fn about(self, l: Lang) -> &'static str {
        match self {
            Self::Lab => l.t(
                "The tree of the lab and its projects.",
                "Drzewo laboratorium i jego projektów.",
            ),
            Self::Find => l.t("Search the research.", "Przeszukiwanie badań."),
            Self::Changes => l.t(
                "Changes since you last looked.",
                "Zmiany od ostatniej wizyty.",
            ),
            Self::Checks => l.t(
                "Checks against the limits.",
                "Sprawdzenia względem limitów.",
            ),
            Self::Review => l.t(
                "Items waiting for your judgement.",
                "Sprawy, które czekają na Twoją ocenę.",
            ),
            Self::Records => l.t(
                "The research records in the files.",
                "Rekordy badawcze z plików.",
            ),
            Self::Problems => l.t(
                "Missing information, and things that need your decision.",
                "Braki i sprawy do Twojej decyzji.",
            ),
            Self::Results => l.t(
                "Every check with its result.",
                "Każde sprawdzenie z wynikiem.",
            ),
            Self::Decisions => l.t("What was decided and why.", "Co postanowiono i dlaczego."),
            Self::Tasks => l.t("Things still to do.", "Rzeczy do zrobienia."),
            Self::Log => l.t(
                "What PULSE read and calculated.",
                "Co PULSE przeczytał i policzył.",
            ),
            Self::Work => l.t(
                "An example of an AI at work. PULSE runs no AI.",
                "Przykład pracy AI. PULSE nie uruchamia żadnej AI.",
            ),
            Self::Queue => l.t("Records that wait for work.", "Rekordy czekające na pracę."),
            Self::History => l.t("How statuses changed.", "Jak zmieniały się statusy."),
            Self::Details => l.t(
                "Everything about the selected thing. It never changes the page.",
                "Wszystko o zaznaczonej rzeczy. Nigdy nie zmienia strony.",
            ),
        }
    }

    /// Shows made-up content, which the window must say (O40).
    pub fn is_example(self) -> bool {
        self == Self::Work
    }
}

impl PageKind {
    pub fn follows(self) -> &'static [Follows] {
        use Follows::{App, Lab, Page, Project, Selection};
        match self {
            Self::Help => &[App],
            Self::Start | Self::Lab | Self::Framework => &[Lab],
            Self::Project | Self::Graph => &[Lab, Project],
            Self::Review => &[Lab, Project, Page],
            Self::Data => &[Project, Page, Selection],
            Self::Formula => &[Project],
            Self::Claim
            | Self::Record
            | Self::Object
            | Self::Finding
            | Self::Run
            | Self::History
            | Self::Compare
            | Self::Impact
            | Self::Followups => &[Project, Page],
        }
    }

    pub fn about(self, l: Lang) -> &'static str {
        match self {
            Self::Start => l.t(
                "Where you left off and what is new.",
                "Gdzie praca stanęła i co nowego.",
            ),
            Self::Lab => l.t(
                "The projects of the lab and their state.",
                "Projekty laboratorium i ich stan.",
            ),
            Self::Project => l.t(
                "One project from its question to its open decisions.",
                "Jeden projekt od pytania do otwartych decyzji.",
            ),
            Self::Claim => l.t(
                "What is claimed, where it applies, and what speaks for and against it.",
                "Co twierdzi teza, gdzie obowiązuje i co przemawia za nią i przeciw niej.",
            ),
            Self::Record => l.t(
                "One record as it is written in the files.",
                "Jeden rekord tak, jak jest zapisany w plikach.",
            ),
            Self::Object => l.t(
                "Everything about one thing from the tree.",
                "Wszystko o jednej rzeczy z drzewa.",
            ),
            Self::Finding => l.t(
                "One result and what it rests on.",
                "Jeden wynik i to, na czym się opiera.",
            ),
            Self::Run => l.t("One run from the history.", "Jeden przebieg z historii."),
            Self::Data => l.t(
                "The chart and the table of a data set.",
                "Wykres i tabela zbioru danych.",
            ),
            Self::Formula => l.t(
                "The formula the data are compared with.",
                "Wzór, z którym porównuje się dane.",
            ),
            Self::History => l.t(
                "The steps of a claim, one after another.",
                "Kroki tezy, jeden po drugim.",
            ),
            Self::Compare => l.t(
                "Two versions next to each other.",
                "Dwie wersje obok siebie.",
            ),
            Self::Impact => l.t(
                "What narrowing a claim changed.",
                "Co zmieniło zawężenie tezy.",
            ),
            Self::Followups => l.t(
                "Follow-up experiments side by side. An example: PULSE runs no AI.",
                "Kolejne eksperymenty obok siebie. Przykład: PULSE nie uruchamia żadnej AI.",
            ),
            Self::Graph => l.t("What is connected with what.", "Co z czym się łączy."),
            Self::Review => l.t(
                "One item and the form for your judgement.",
                "Jedna sprawa i formularz Twojej oceny.",
            ),
            Self::Help => l.t(
                "What the words and keys mean.",
                "Co znaczą słowa i klawisze.",
            ),
            Self::Framework => l.t(
                "The contexts, places, panels, pages and commands of this window.",
                "Konteksty, miejsca, panele, strony i polecenia tego okna.",
            ),
        }
    }
}
