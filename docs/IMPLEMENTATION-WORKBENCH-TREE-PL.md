# Pakiet wdrożeniowy Workbench 9–15

**Stan: zapis** z 2026-12-19 · nieaktualizowany

Plan dla leada, wykonawców i niezależnego QA. Obejmuje drzewo labu, By topic, Files, powiązania katalogów, podgląd wiersza, Details i akcje. Jednostką odbioru jest rzeczywiste przejście w Rust przez scenariusz S-H oraz zachowanie wcześniejszych przebiegów SEED i Records. [Roadmap](../UI-ROADMAP.MD) · [Kontekst produktu](PLAN-WORKBENCH-TREE-PL.md)

## 0. Jak rozpocząć pracę

- Repozytorium i wspólny katalog pracy to `<checkout>`. Stan zebrano przy `HEAD 4328656582907a035521290ed78efc56c7c48eb2` z istotnymi zmianami w working tree. Sam commit nie zawiera iteracji 1–8.
- Lead porównuje przed przydziałem `rtk git status --short` i `rtk git rev-parse HEAD`, wkleja agentowi wspólny kontrakt z §1–§4 i konkretną kartę z §5. Dopisuje bieżące różnice tylko w plikach przydzielonych temu agentowi. Współdzielony katalog jest źródłem prawdy o edycjach. Tworzenie checkoutu z samego HEAD zgubiłoby dotychczasowe wdrożenie.
- Punkty 1–8 są zastanymi zmianami w `board.rs`, `board/pages.rs`, `board/pages/`, `board/workbench.rs`, `board/workbench/`, `board/workbench_navigation.rs`, `workbench_layout.rs`, `workbench_palette.rs`, `workbench_palette/`, `records.rs`, `lineage.rs`, `lineage/history.rs`, `lineage/history/`, `comparison.rs`, `controls.rs`, `mod.rs`, `board/experiments.rs`, `board/relationships.rs` i `board/comparison_actions/tests.rs` pod `ui/src/solution/`, w `ui/src/{lib,model,panels}.rs`, w testach `solution`, `snapshot`, `workbench_navigation` oraz w dwóch obrazach 1440 × 900. Plan zakłada ich zachowanie, w tym zmian nieśledzonych. Zastane edycje makiety i generatora pozostają materiałem referencyjnym.
- Przed edycją obowiązuje [AGENTS.md](../AGENTS.md), [README](../README.md), [ROADMAP](../ROADMAP.md) i ten pakiet. CodeGraph jest już zindeksowany. Każda karta wskazuje zapytanie do pierwszego odczytu kodu. To sprawdzenie bieżącej wersji przypisanych symboli, a nie osobne rozpoznanie repozytorium. Polecenia uruchamiać przez `rtk`. Zasady wyniku: lokalne zmiany, zachowane fixtures, brak commitów i publikacji, brak nowych usług i submodułów, brak okna na pulpicie. Dane do mutacji trafiają do `tempfile::TempDir`.
- Stan testów, od którego startuje iteracja, to 432 zaliczone i 11 pominiętych w przebiegu ze snapshotami z iteracji 1–8 oraz ponowne 7/7 w `workbench_navigation` przy przygotowaniu planu. `dropping_a_window_removes_its_temp_folder` bywa niestabilny na Windows. Zachować pierwszy wynik i powtórzyć test w izolacji przy wystąpieniu znanego błędu. Za odbiór odpowiada lead.

## 1. Kontrakt wspólny dla zespołu

### Obraz docelowy

```text
SEED + SYNAPSE                 [Pokaż otwartą stronę] [Zwiń]
                               [By topic | Files]    [Filtr drzewa]
▾ SEED
  ▾ Pytania                    Q-grid
  ▾ Tezy                       C-017@2
  ▾ Eksperymenty               seed-grid
    ▾ Przebiegi                RUN-031, RUN-041
  ▾ Dane                       D-031@1 → coarse, fine
  ▾ Wyniki                     F-042, F-057
  ▾ Foldery i referencje        seed-data · main, data
▸ SYNAPSE
```

Ilustracja używa danych testowych. Rust bierze etykiety, dzieci i odsyłacze z modelu. Fakty z makiety oznaczone jako symulacja, w tym przełącznik brakującego folderu, służą wyłącznie do odtworzenia scenariusza S-H. Przy braku historii deklarowany eksperyment, odczytana teza i widoki danych pozostają dostępne. Wiersze przebiegów i wyników deklarowanych wymagają dostępnej historii.

### Reguły nawigacji

1. Kliknięcie i przejście klawiszami **wybierają** wiersz oraz aktualizują Details. Wybranie obiektu nie dodaje pozycji Wstecz i nie otwiera karty. Dwuklik, Enter i Otwórz kierują do jednej istniejącej ścieżki otwierania. Podgląd jest osobną akcją Peek. To rozwiązanie zachowuje działanie poprzedniej iteracji przy odmiennych zachowaniach kliknięcia w makiecie i w starszym wariancie D13. Nagłówek labu jest osobnym elementem otwierającym istniejącą stronę Lab.
2. ← zwija otwartą gałąź lub wskazuje rodzica. → rozwija zamkniętą gałąź lub wskazuje pierwsze widoczne dziecko. ↑, ↓, Home i End poruszają się po widocznych wierszach. Wyszukiwanie po literach działa przy fokusie drzewa. Przy fokusie pola tekstowego ruch kursora i wpisywanie działają w tym polu. Strzałka rozwijania i sam wiersz mają odrębne cele myszy oraz nazwy dostępności. Jedno kliknięcie trójkąta zmienia rozwinięcie.
3. Rozwinięcia By topic i Files są niezależne. Podwójne wystąpienie projektu w legalnym grafie manifestu używa odrębnych rozwinięć, ale ten sam obiekt otwiera jedną kartę. Zachowujemy istniejące grupy użytkownika. Przy spłaszczaniu głębokiego drzewa etykieta pełnej ścieżki i akcja Reveal mają prowadzić do właściwego wystąpienia. W razie remisu Reveal najpierw używa bieżącego wystąpienia, następnie pierwszego w porządku manifestu. Katalogi dyskowe mogą być głębsze niż układ tematyczny.
4. By topic i Files tłumaczą zaznaczenie tylko przez jednoznaczne powiązanie z obiektem. Gdy przejście jest niejednoznaczne, zachowujemy obiekt w Details, a w drugim drzewie widać kontekst projektu bez zastępczego zaznaczenia. Gdy filtr ukrywa bieżący obiekt, Details nadal dotyczy tego obiektu. Reveal może zmienić tryb, rozwinąć drogę i odsłonić wiersz; jeżeli filtr był przeszkodą, pokazuje wyraźnie, że go wyczyszczono. Find i Ctrl+K zachowują własne wyniki, zakres oraz oddzielny fokus.
5. Otwarcie strony lub przejście do jawnej relacji zapamiętuje migawkę widoku drzewa używaną przez istniejące Wstecz i Dalej. Przechowujemy klucze wierszy oraz zmiany widoku w sesji labu, a nie kopię całej projekcji dla każdego kroku. Wstecz przywraca tryb, widoczny wiersz, fokus i poprzednią kartę. Przy wymianie Workspace cel nie jest tłumaczony przez alias. Brak przypiętej rewizji ma własny stan. Zmiana przewijania, trybu, rozwinięcia i zaznaczenia bez otwarcia strony pozostaje poza historią nawigacji.
6. Wąski widok korzysta z istniejącego Browse i paneli Workbench. Kontroli drzewa nie dokładać do paska kart, bo poprzednia iteracja wykryła przy kilku kartach błąd położenia kontroli próbek poza obszarem klikania. Użyć ustabilizowanego poziomego paska kart i ograniczonego obszaru przewijania. Details w trybie kompaktowym pokazuje ten sam model co po prawej w szerokim widoku.

### Interfejs między pakietami

Nazwy poniżej są roboczym kontraktem Rust do potwierdzenia przez A. Konkretne typy istniejące w kodzie są wymienione w §4. Jeżeli nazwy zmienią się w trakcie A, lead wpisuje finalne sygnatury w karty B–E przed odblokowaniem pracy.

```text
Workspace/Receipt ──→ TreeModel ──→ widoczne TreeRow
                        │              ├── Select(ObjectKey, RowKey)
                        │              ├── Toggle(RowKey)
                        │              └── Invoke(ObjectKey, ActionKind, origin)
                        └── resolve(ObjectKey) ──→ DetailsModel + dostępne akcje
                                                    │
                          jedna dyspozycja w Board ←─┘
                          Navigate / Page / Peek / istniejący panel konfiguracji
```

| Granica | Minimalny wspólny kształt |
|---|---|
| `ObjectKey` | Typowany klucz labu, węzła, grupy rzeczowej, dokumentu, pytania z manifestu, tezy z kontraktu, eksperymentu, przebiegu/wyniku, danych/widoku, powiązania folderu lub pliku. Tożsamość należy do jednego labu i rozwiązania. Używać `ClaimKey`, `HistoryTarget`, pełnego klucza dokumentu i przypiętego artefaktu. Wizualny napis i indeks wiersza nie identyfikują celu. |
| `RowKey` | Tryb i ścieżka wystąpienia w drzewie. Zawiera nadrzędny projekt i rozróżnia ten sam projekt pod dwoma grupami. Projekt i folder o tym samym tytule nie dzielą stanu. |
| `TreeRow` jako dane | Klucz wiersza, klucz obiektu, rodzaj, tytuł, alias, poziom, dzieci lub informacja o dzieciach, stan i informacja o pochodzeniu. Bez generowania identyfikatorów egui w projekcji. Odróżnić go od istniejącego `crate::widgets::TreeRow<'a>`, który opisuje wyłącznie rysowanie. |
| `TreeState` / `TreeReturn` | Tryb, rozłożone gałęzie i filtr dla widoku, zaznaczenie obiektu, opcjonalne wystąpienie oraz cel przywrócenia fokusu. `TreeReturn` przechowuje tylko parametry potrzebne do powrotu, z użyciem aktualnego odczytu. |
| `DetailsModel` i `ActionKind` | Tożsamość, stan, do czterech pozycji podsumowania, jawne odsyłacze, pochodzenie oraz obsługiwane akcje. Otwórz, Podejrzyj, Użycia, Źródło i Konfiguracja wskazują konkretne polecenie albo stan niedostępności. Rysowanie Details ani drzewa nie uruchamia odczytu repozytorium. |

Model budujemy z tej samej wersji `Arc<SolutionView>` co karty. Indeksy projektów, bindingów, stempli i znanych użyć obliczamy raz na odczyt albo leniwie przy rozwijaniu gałęzi. W klatce renderujemy widoczne/paginowane wiersze. Filtr zachowuje ścieżki nadrzędne, kolejność i zasięg, a jego wyczyszczenie przywraca naturalny widok. Test skali raportuje zasięg i koszty, wykorzystując istniejące pomiary jako metodę, a nie jako próg dla innego typu danych.

## 2. Rozstrzygnięcia danych do użycia w kodzie

| Obiekt i źródło | Konkretna reguła rejestracji i docelowa akcja |
|---|---|
| Lab i projekt z `Manifest` | `lab_id` + `solution_id` + ID węzła. `entry` może być grupą lub projektem. Projekt jako entry nadal jest wierszem pod nagłówkiem labu. Grupę z manifestu zachować jako grupę projektów. Otwarcie projektu wykorzystuje pamięć kontekstu poprzedniej iteracji. |
| Dokument z `Projection.documents` | Pełny klucz, np. `lab-01/latency/papers/claims/C-0013.md`; oddzielnie przypięty stamp z receipt. Od strony badawczej wykorzystać istniejące `Navigate::Document`. Źródłowy tekst korzysta z karty Records. |
| Pytanie i protokół z `ExperimentRef.lineage` | Klucz projektu, eksperymentu, identyfikatora oraz przypiętego manifestu. Pytanie `Q-grid` pozostaje widoczne przy braku repozytorium. Napisana w manifeście metoda to deklaracja; próg i pomiar z kontraktu wymagają odczytu tych artefaktów. |
| Teza z kontraktu | Tworzyć z odczytanego `Experiment.evaluation.claim` przy użyciu `ClaimKey::new`, niezależnie od `history.is_some()`. Zachować identyczną definicję tej tezy dla palety, Details i drzewa. Dokument Markdown i klauzula w kontrakcie są osobnymi obiektami, jeśli model nie dostarcza jawnego połączenia. |
| Eksperyment, przebieg, wynik | Deklaracja eksperymentu pochodzi z manifestu. Przebieg i wynik pochodzą z dostępnej `HistoryProjection` i używają `HistoryTarget`. Brak historii nie tworzy domniemanych przebiegów. H-03 występujące wyłącznie w relacji pozostaje odsyłaczem informacyjnym bez strony źródłowej. `F-057` pokazuje deklarowany wynik, a obserwacja S013 jest przeliczona osobno. |
| Dane i widok | Dane kontraktowe używają `Experiment.dataset` i `Evaluation.views`, serie dokumentów używają `Projection.series`, `consumers` i `series_with_stats`. Widok otwiera istniejące Pomiary ze swoim kluczem. Wybór pojedynczych próbek pozostaje w tabeli/na wykresie; w drzewie nie generować po wierszu na każdy pomiar. |
| Folder lub referencja | W obrębie projektu grupować bindingi wg `(repo, root)` i agregować role. `Manifest::uses(repo)` informuje o korzystających projektach; odróżniać współużycie tego samego katalogu od użycia innego podzakresu tego samego repo. Ścieżka mapowania jest pochodzeniem lokalnym i nie identyfikuje dokumentu. |
| Plik | `Receipt.versions[repo].files[path]` dostarcza przypięty stamp i rozmiar. Dzieci katalogów wyprowadzać z prefiksów. Plik bez projekcji ma kartę metadanych. Dokument, dataset lub historia może dostać odsyłacz do istniejącej treści tylko przez dokładnie rozpoznane użycie. |

**Files i dostępność.** Pierwsza wersja obejmuje pliki zamontowanych zakresów, które weszły do spisu przez `source::wanted`. Status „Brak znanego użycia” opisuje brak relacji w projekcji, a nie brak użycia przez narzędzie badawcze. W statusach rozróżnić repozytorium dostępne, brak mapowania, niedostępność ze źródłowym powodem i nieustaloną dostępność podfolderu. Zero ścieżek z prefiksem nie jest dowodem braku albo pustki katalogu. Brakujący rekord Git z rewizji historycznej pozostaje niedostępny, nawet jeśli dzisiejszy HEAD ma plik o tej samej nazwie. Wszystkie podglądy korzystają z odczytanych danych albo dotychczasowego mechanizmu przypiętego odczytu. `source::PREVIEW_LIMIT` to 4 MiB dla zaimportowanego tekstu. Plik bez bezpiecznego podglądu to metadane z powodem. Na ścieżce rysowania UI nie ma Git, skanu folderu, czytania plików ani otwierania zewnętrznych aplikacji.

**Nazwa, opis i sygnały.** Priorytet tytułu to nazwa zadeklarowana w istniejącym modelu, tytuł Markdown, następnie fragment istniejącej treści i wreszcie identyfikator. Dymek może pokazać krótki cytat z przypiętego źródła, odpowiednio oznaczony. O33 nie wymaga wymyślania opisów poznawczych, a zapis dodatkowych pól czeka na decyzję o miejscu w schemacie. Znaki stanu wydajemy wyłącznie na podstawie znanego odczytu. Kolejność to brak źródła → jawna sprawa wymagająca decyzji → przeliczone przekroczenie → zmiana względem zachowanej wizyty. Jeżeli brak danych dla którejś klasy, pomijamy znak. Przekroczenie z wyniku nie ustanawia decyzji. Data bez zmian lub oceny nie dostaje zielonego znaku. Przy zwinięciu gałęzi pokazać najwyższy uzasadniony znak osiągalny w jej dzieciach.

**Stały układ Details.** Rodzaj, projekt i opis → stan → najwyżej cztery krótkie fakty → jawne powiązania → pochodzenie i akcje. Puste bloki są pomijane. Folder pokazuje role, root, dostępność, innych użytkowników i drogę do Setup. Plik pokazuje repo, ścieżkę, rewizję lub stamp, rozmiar i znane użycia. Eksperyment pokazuje deklarowane pytanie oraz dostępne metodę i wejścia; zakres czy próg są wyraźnie opisane jako odczytane lub niedostępne. Projekt może pokazać wiarygodne liczby tylko z załadowanych projekcji. Panel nie zmienia źródeł, nie uruchamia sprawdzeń i nie zapisuje ocen.

## 3. Materiały testowe gotowe do użycia

| Materiał | Ścieżki i dokładne dane |
|---|---|
| S-H, zwykła historia i powtarzane aliasy | `docs/examples/experiments/history.solution.json` + `docs/examples/experiments/local.json`. Katalogi `fixtures/seed` i `fixtures/synapse`. Lab `demo`, rozwiązanie `rule-comparison`, entry `lab`, dzieci `seed` i `synapse`. W obu projektach root `.` z rolami `main` i `data`. SEED ma `seed-grid`, `Q-grid`, protokół `grid-comparison@1`, wejścia `manifest.json`, `seed.csv`, `history.json`. SYNAPSE ma `synapse-budget`, `Q-budget` i protokół `budget-comparison@1`, bez opt-in historii. Oba projekty mają `C-017@2` i `D-031@1`. |
| Dokładne oczekiwania SEED | `fixtures/seed/history.json`: `F-042 → RUN-031 → coarse`, `F-057 → RUN-041 → fine / S013`; F-057 podważa C-017@2. `fine` ma 17 punktów, `coarse` 9 z 17 i brak S013. Dla fine S013 odchylenie to +0,34% przy progu ±0,2%. H-03 występuje jako deklarowany cel relacji. Dane oczekiwane służą testom, więc nie trafiają jako stałe do produkcyjnego widoku. |
| Zwykłe projekty i ta sama nazwa dokumentu | `docs/examples/solution/research.solution.json` + `docs/examples/solution/local.json`. `lab-01/latency/papers/claims/C-0013.md` oraz `lab-01/replication/model/study/claims/C-0013.md`. `papers`, `model`, `measurements` to odrębne źródła. `docs/examples/peers/research.solution.json` współmontuje oba rekordy w projekcie `latency` i używa tego samego mapowania. Wtedy drugi klucz używa `latency` zamiast `replication`. Opcjonalny przypadek jednego projektu z entry `notes` daje `docs/examples/solution/single.solution.json`. |
| Brak historii | `docs/examples/experiments/annotated.solution.json` i to samo `local.json`. Oba eksperymenty i dostępne tezy mają być widoczne. Brak zadeklarowanych przebiegów to stan normalny. |
| Brak źródła i plik bez użycia | Przygotować temp kopię mapowania, zamienić tylko `synapse-data.path` na nieistniejącą ścieżkę albo usunąć wpis dla testu braku mapowania. Dodać do temp kopii `seed-data` plik np. `notes.bin` wewnątrz bindingu i plik poza ograniczonym root w osobnym przypadku. Użyć źródłowych fixture w trybie odczytu. |
| Odporność i skala | Użyć `tempfile`. Istniejące wzorce to `ui/tests/solution_offline.rs`, `tests/solution_inventory.rs` i `ui/tests/solution_navigation.rs`. Do testu liczby plików dla Files można zbudować syntetyczne metadane z kilkoma tysiącami ścieżek i osobny pomiar 10 tys. plików. Porównać liczbę renderowanych wierszy z wielkością viewportu. Benchmark 50 tys. próbek to inne obciążenie i dokumentuje metodę, nie budżet drzewa. |

Mapowania przykładów zawierają ścieżki względne do repozytorium. Test UI zamienia je na absolutne przez `Path::new(env!("CARGO_MANIFEST_DIR")).join("..")` jak `seed` w `ui/tests/workbench_navigation.rs`. Brak folderu realizować przez temp mapę, bez przenoszenia lub kasowania źródłowego fixture.

## 4. Mapa kodu bez szukania

| Miejsce i symbol | Rola w tej iteracji |
|---|---|
| [board.rs](../ui/src/solution/board.rs), `Studio::board`, `board_contents`, `Board::browser`, `details_or_provenance` | Wejście okna i egui scope labu. Obecna bramka `use_workbench` w `board_contents` sprawdza dowolne `experiment.history.is_some()`. `browser` wywołuje nowe drzewo tylko przy `tree_selection` i ma stary płaski fallback. Zachować wejście Find i osobny worker search. Wyjąć dyspozycję wiersza do jednego miejsca, zamiast dokładać następne odgałęzienia do kombinacji paneli. |
| [workbench.rs](../ui/src/solution/board/workbench.rs), `ClaimKey`, `TreeTarget`, `TreeAction`, `tree`, `details`, `claim` | `TreeTarget` ma dziś `Study(String)` i `Claim(ClaimKey)`; `TreeAction` ma Select i Open. `ClaimKey` przechowuje projekt, eksperyment, dokładną rewizję i stamp kontraktu, a `resolve` je sprawdza. Karta tezy korzysta z `lineage::claim_findings`. Zachować jej odsyłacze. |
| [workbench_navigation.rs](../ui/src/solution/board/workbench_navigation.rs), `Page`, `Visit`, `Segment`, `Workbench::reconcile/open/project_target/restore_project` | Historia stron i łączenie z nawigacją rdzenia. `Page` ma Claim, Finding, Run, Sample i Workspace. `Visit.selection` pamięta obecny `TreeTarget`; `ReturnFocus::Tree` odtwarza cel. Otwórz aktualizuje istniejącą kartę po kluczu. `reconcile` odrzuca wiązania przy zmianie obiektu workspace i istnieje osobna historia prawego obszaru po Split. |
| [navigation.rs](../ui/src/solution/navigation.rs), `BoardState`, `Focus`, `BrowserTarget`; [command.rs](../src/command.rs), `Location`, `Navigate`, `Navigation::apply/reconcile` | Istniejąca ścieżka Wstecz, Dalej, Ctrl+K i fokus Browsera. Rdzeń waliduje otwarcie dokumentu i eksperymentu oraz odkłada nieaktualne cele. Plik metadanych może zostać stroną UI; ta iteracja nie potrzebuje nowego publicznego formatu nawigacji. |
| [pages.rs](../ui/src/solution/board/pages.rs), `workspace_page`, `record`, `record_list`; [palette.rs](../ui/src/solution/board/pages/palette.rs), `context`, `palette_items`, `preview` | Strona Records czyta istniejący dokument i stempel. `palette_items` ma osobny filtr `exp.history.is_some()` dla tezy z kontraktu. Po rozszerzeniu drzewa zsynchronizować obie listy dokładnych celów. `preview` już pokazuje obiekt i pochodzenie; użyć tej samej drogi dla dymka i Peek. |
| [widgets.rs](../ui/src/widgets.rs), `TreeRow`, `tree_row`, `reveal_focus`; [workbench_layout.rs](../ui/src/solution/workbench_layout.rs), `Panel`, `PageKind`, `Layout` | Aktualne komponenty wyglądu i nazwy PL/EN. `reveal_focus` przewija po uzyskaniu fokusu. Rozszerzenie dekoracji wiersza ma testować klawiaturę, dostępność i wąski widok. |
| [manifest.rs](../src/solution/manifest.rs), `Manifest::validate/scope/uses`, `Binding::relative`, `Kind`, `Role`; [projection.rs](../src/solution/projection.rs), `Projection::index`, `Document`, `series_with_stats` | Model jego zakresów i dokumentów. `Kind` to Group lub Research, role to Main, Records, Data, Code, Reference. Walidator odrzuca cykle, ale dopuszcza wspólne dziecko w dwóch gałęziach. `Binding::relative` porównuje komponenty ścieżki, nie sam tekst prefiksu. |
| [source.rs](../src/solution/source.rs), `Version`, `Stamp`, `wanted`, `git`, `scan`; [snapshot.rs](../src/solution/snapshot.rs), `Receipt`, `Workspace::load/reopen`; [inventory.rs](../src/solution/inventory.rs), `Inventory::matches` | Spis przypiętych plików i granica odczytu. `Version.files` przechowuje pliki, nie dowód istnienia pustych podfolderów. `Receipt.missing` i `Projection.unavailable` dostarczają powodów braku. Szybki inwentarz nie importuje podglądów. Ścieżek spoza bindingu i pominiętych symlinków nie dodawać na podstawie drugiego skanu. |
| [lineage.rs](../src/solution/experiment/lineage.rs), `AuthoredQuestion`, `AuthoredProtocol`, `Workspace::experiment_lineage/experiment_view`; [history.rs](../ui/src/solution/lineage/history.rs), `HistoryTarget::declared_run/focus`, `claim_runs` | Publikacja deklaracji z manifestu i dokładność historii. `declared_run/focus` weryfikuje m.in. projekt, eksperyment, źródło, stemple wejść i rewizję tezy. |
| [controls.rs](../ui/src/solution/controls.rs), `Studio::mapping_form`; [mod.rs](../ui/src/solution/mod.rs), `Studio::reload_sources/install_focus`; [authoring/model.rs](../ui/src/solution/authoring/model.rs), `edit_experiment_notes` | Przejście do obecnej konfiguracji. Akcja drzewa wskazuje źródło lub deklarację, a wykorzystywana akcja w Setup pozostaje osobna. Wymiana workspace nie zachowuje celu z innego przypięcia. |

## 5. Karty zleceń i kolejność

```mermaid
flowchart TD
    A["A · Lead · zamyka typy i punkty wejścia"]
    A --> B["B · Projekcja By topic i hierarchia"]
    A --> C["C · Files, bindingi, użycia i stany źródeł"]
    B --> D["D · Lead · integracja drzewa, Details i nawigacji"]
    C --> D
    A --> E0["E · QA · przygotowanie fixture i scenariuszy"]
    E0 --> E["E · QA · próby po integracji"]
    D --> E
    E -->|Defekt| D
    E --> F["F · Lead · regresja, obrazy i raport"]
```

Lead i dwóch wykonawców wystarczają na falę B/C. QA zaczyna od przygotowania scenariuszy, a niezależny przegląd wykonuje po integracji. Jeżeli wykonawca B lub C przechodzi do QA, sprawdza obszar drugiego wykonawcy. Lead zawsze przegląda połączenie stanu drzewa z dyspozycją akcji. Pracę dzielić według własności plików, z zależnościami zapisanymi w przekazaniu.

### A · Kontrakt i przygotowanie · lead

- **Otwórz przez CodeGraph:** `TreeTarget TreeAction ClaimKey Workbench::project_target Workbench::reconcile Board::browser Board::details_or_provenance Navigation::apply`.
- **Własność:** istniejące `board.rs`, `board/workbench.rs`, `board/workbench_navigation.rs`, `navigation.rs` i wspólny moduł `ui/src/solution/board/explorer.rs`. Proponowany podział poniżej zakłada podmoduły `explorer/topic.rs`, `explorer/files.rs` oraz istniejący renderer egui. Lead tworzy granice typów i deklaruje podmoduły po przekazaniu ich wykonawcom.
- **Wykonaj:** zatwierdź dokładne typy z §1, ustal co niesie `TreeReturn`, sprawdź obecny przebieg od kliknięcia do `Navigate`/otwarcia karty i powrotu, rozpisz typowany resolver akcji. Zakończ decyzją o jednym, czystym modelu nad `&SolutionView` i sygnaturami dla B/C. Przydziel, która część buduje klucz artefaktu do bezpiecznego Files. Zapamiętaj stan roboczy repo i testy bazowe, żadnego nowego schematu zapisu.
- **Przekaż:** do B i C gotowe sygnatury, moduł, typy klas stanu i opis wyjątków: wspólny rodzic projektu, namespace aliasu, brak podfolderu, stale workspace. Do D listę przejść i wersję reguły Reveal. A kończy się, gdy B i C mogą pisać testy bez dotykania wspólnej dyspozycji.

### B · By topic i widoczne wiersze · wykonawca 1

- **Otwórz przez CodeGraph:** `src/solution/manifest.rs src/solution/projection.rs ClaimKey::new ExperimentRef AuthoredQuestion AuthoredRun claim_runs tree_row`.
- **Własność:** `ui/src/solution/board/explorer/topic.rs` i testy tego modułu. Inne symbole dostarcza A. W razie potrzeby zmiany konstruktora `ClaimKey` albo eksportu `claim_runs` prześlij konkretny diff leadowi; lead scala modyfikację współdzielonego pliku.
- **Wykonaj:** czysta projekcja labu, projektów i grup z §1–§2. Wykorzystaj kolejność `children` manifestu, stałą kolejność grup i posortowane stabilnie rzeczy w grupie. Jawne grupy użytkownika zachowaj. Przy współdzielonym projekcie utwórz różne wystąpienia i ten sam klucz obiektu. Obsłuż pojedyncze entry jako projekt, zwykłe dokumenty, tezę z kontraktu bez historii, deklarację eksperymentu mimo braku danych, dostępne run/finding oraz dataset i widoki. Uwzględnij tekst źródłowy lub jego jawny brak. Przygotuj operacje spłaszczania do widocznych wierszy oraz wyznaczenia drogi Reveal. Dzieci są porządkowane w projekcji, a nie po etykietach w pętli rysowania.
- **Dowód:** testy SEED z opt-in historii i annotated bez historii, przykład bez eksperymentu, legalny DAG z powtórzonym projektem, puste grupy, stabilność kluczy po złożeniu i filtrowaniu oraz odróżnienie dwóch C-017@2. Zwróć dokładną komendę testów, sposób tworzenia tożsamości i maksymalną liczbę wierszy renderowanych dla użytego zestawu.

### C · Files, powiązania i dostępność · wykonawca 2

- **Otwórz przez CodeGraph:** `Version Stamp Receipt Manifest::uses Binding::relative source::wanted source::scan Projection::index Workspace::reopen_with`.
- **Własność:** `ui/src/solution/board/explorer/files.rs` i jego testy. Istniejące `source.rs`, `snapshot.rs` i testy inwentarza pozostają przy leadzie, jeżeli będzie potrzebne osobne rozszerzenie dostępności.
- **Wykonaj:** projekcja Files z `Receipt.versions` oraz bindingów, z deduplikacją tożsamości pliku i widocznym położeniem w każdym właściwym projekcie. Grupowanie ról tylko dla tego samego `project/repo/root`. Zbuduj katalogi ze ścieżek i indeks dostępnych jawnych użyć: źródło dokumentu, artefakty eksperymentów, historia i powiązane dane. Odróżnij realnie niedostępne źródło od nieustalonego podfolderu. Przekaż akcję Otwórz metadane albo dokładny istniejący dokument/eksperyment. Dla współużycia rozróżnij identyczny root i inny zakres tego samego repozytorium.
- **Dowód:** testy role Main razem z Data, różne root, granice bindingu, plik z projekcją i bez niej, uniknięcie fałszywego „folder zaginął” dla pustego zakresu, brak mapowania, utrata live i odczyt istniejącego spisu receipt. Przy porównaniu Git HEAD potwierdź użycie stempla z właściwej wersji. Napisz w wyniku czy stan wynika z mapowania, receipt, czy projekcji.

### D · Integracja, Details i akcje · lead

- **Otwórz przez CodeGraph:** `Board::board_contents Board::browser Board::details_or_provenance Workbench::open Workbench::moved BrowserTarget ReturnFocus workspace_page palette_items mapping_form`.
- **Własność:** wspólne pliki z A, ewentualnie nowy `explorer/details.rs` i `explorer/view.rs`, oraz jawnie uzgodnione wejścia `board/pages.rs`, `board/pages/palette.rs`, `controls.rs` i `widgets.rs`.
- **Wykonaj:** znieś bramkę historii dla eksploratora, zachowaj Find. Podłącz By topic i Files do jednego komponentu, który rysuje tylko widoczne wiersze, obsługuje podgląd i emituje intencję. Użyj wspólnego modelu Details i pięciu bloków z §2. Przełącz tryb bez dodatkowego wpisu historii. Do powrotu podłącz tryb, ścieżkę i fokus. Otwórz istniejące karty Lab, Project, Claim, Records, Finding, Run i Data przez ich normalne wejścia. Dodaj kartę metadanych, gdy plik nie ma istniejącej strony. Komenda Źródło korzysta z dokładnego bindingu, Konfiguracja prowadzi do mapowania bez wcześniejszego zapisu. Paleta nadal wyszukuje przypięte tezy i wyniki, a dla tezy z kontraktu bez historii przyjmuje taki sam klucz jak drzewo. Zachowaj stare wyniki wyszukiwania i rozdzielenie Find od filtra drzewa.
- **Dowód:** łańcuch SEED, Records i dwa projekty działają myszą i z klawiatury w szerokim oraz zwartym oknie. Wstecz wraca do wiersza i fokusu. Klik wiersza, filtrowanie, Peek i przełączenie trybu nie dodają kart ani kroków historii. Sprawdź również załadowanie zwykłego manifestu bez historii oraz neutralną nawigację przy brakującym źródle.

### E · Niezależny QA · osobna karta

- **Otwórz przez CodeGraph:** `ui/tests/workbench_navigation.rs ui/tests/solution_peers.rs ui/tests/solution_history.rs ui/tests/solution_offline.rs ui/tests/snapshot.rs`.
- **Własność:** nowy `ui/tests/workbench_tree.rs` i propozycje obrazów. Brak współbieżnej edycji renderera. QA zna wejścia A, oczekiwania §3 i kontrakt §1. Może napisać testy jeszcze przed ukończeniem renderera.
- **Wykonaj:** sprawdź rzeczywiste kliki, dostępność i skróty według §6. Preferuj widoczny obszar i przewiń przed testem myszy; zachowaj asercję, że kontrolka znalazła się w viewport. Asynchroniczny odczyt czeka na marker treści przez kolejne `step`, bez zgadywania sleepem, że aplikacja skończyła. Porównaj drzewo, aktywną kartę, Details i fokus po każdej istotnej akcji.
- **Przekaż:** plik i nazwy testów, komendy i status, zrzuty lub lokalizację, rzeczywiste kroki do odtworzenia każdego odchylenia oraz ograniczenia środowiska. Oddziel test, który przeszedł, od nieuruchomionego. Poprawki do wspólnych plików należą do D.

### F · Odbiór i zapis wyniku · lead

Sprawdź zakres zmian i zastane pliki, odtwórz macierz z §6, uruchom standardowe testy i snapshoty, obejrzyj wyniki. Zapisz w [UI-ROADMAP.MD](../UI-ROADMAP.MD) stan 9–15, komendy, wyniki, znane ograniczenia i następny odbiór. Składaj asercje na zachowaniu, nie na przypadkowym położeniu wiersza poza ekranem. Końcowy raport podaje stan implementacji i wyniki, których źródłem jest uruchomienie testu albo obejrzany obraz.

## 6. Macierz odbioru i polecenia

| Test | Kroki i obserwacja |
|---|---|
| T1 · S-H | Lab → rozwiń SEED i SYNAPSE → klik projektu → Details → jawne otwarcie. Pokaż poprawną kartę i niezależne rozwinięcia. Zgodność faktów z byłym przykładem, bez symulacji stanu źródła w Rust. |
| T2 · Zachowanie wierszy | Klik, strzałki, Home/End, dwuklik, Enter, podgląd/fokus/Esc, zwijanie, filtr, Reveal. Sekwencja zwykłego zaznaczania nie zmienia aktywnej karty ani historii. Przykład z dwiema wystąpieniami projektu ma jeden klucz karty i odrębne rozwinięcia. |
| T3 · Powrót z kart | Otwórz tezę z By topic, a rekord z Files. Wstecz i Dalej przywracają poprawny obiekt i fokus. Split i istniejący powrót z grafu lub porównania zachowują się jak poprzednio. Wąski ekran zachowuje widoczne kontrolki. |
| T4 · Projekt i rewizja | C-017@2 w SEED i SYNAPSE oraz dwa C-0013 w folderach przykładów manifestu. Otworzyć po kolei z drzewa, sprawdzić pełny klucz i przypięte źródło, przełączyć projekt i wrócić. Wersja z innego projektu albo nowszego źródła nie zastępuje otwartego celu. |
| T5 · Wynik i próbka | W By topic wejdź w F-057 → RUN-041 → fine / S013. +0,34%, ±0,2%, 17/17; coarse pokazuje 9/17 i brak S013. Powrót do fine przywraca S013. Żadna z tych operacji nie zapisuje nowej próby ani oceny. |
| T6 · Files i role | Widać `seed.csv`, known-use wejścia oraz temp plik bez znanego użycia. Ten sam root SEED ma jeden wiersz z dwiema rolami. Drugi root pozostaje osobno. Plik poza bindingiem nie pojawia się w Files. |
| T7 · Brak i przypięcie | Odmontować w temp mapie SYNAPSE. Szczegóły pokazują powód, brak folderu i nadal czytelne deklaracje manifestu. W drugiej próbie przesunąć HEAD lub zmienić plik w temp kopii przed odtworzeniem receipt. Czytamy przypięte metadane; brak treści ma jawny stan. |
| T8 · Rozmiar | 1440 × 900 oraz 560–780 pikseli szerokości. Standardowy przebieg karty i drzewa w trybie kompaktowym, pliki z dużej gałęzi w osobnym teście. Przewijanie i liczba widocznych wierszy mają dowód. |

```powershell
rtk cargo test -p pulse-ui --test workbench_tree
rtk cargo test -p pulse-ui --test workbench_navigation --test solution_peers --test solution_history
rtk cargo test -p pulse-ui --test solution_offline --test solution_navigation
rtk cargo test --test solution_inventory --test solution_recovery
rtk cargo fmt --all -- --check
rtk git diff --check
rtk cargo test -p pulse-ui
rtk cargo test -p pulse-ui --features snapshots
```

`workbench_tree` powstaje w E. Dla snapshotów dodać nazwany test w `ui/tests/snapshot.rs` i wygenerować tylko jego obrazy po zintegrowaniu zakresu. Proponowane obrazy: By topic z tezą i Details, Files z metadanymi oraz brakujące źródło SYNAPSE. Porównać także zastane `workbench_claim_1440.png` i `workbench_sample_1440.png`. W uzasadnieniu zmiany obrazu wskazać funkcję okna, którą zmiana pokazuje. Otwarcie okna na pulpicie nie jest częścią automatycznej bramki.

## 7. Decyzje otwarte i warunki zatrzymania gałęzi

1. **Nowe pola O33.** Dla tego zakresu wystarczą tytuły i opisy już zapisane. Jeżeli potrzebny jest również zapis nowych autorskich pól, trzeba wskazać miejsce w schemacie i gwarancję zgodności. To osobny pakiet, który może iść równolegle z A–F.
2. **Pusty i brakujący podfolder.** Jeżeli wiarygodne rozróżnienie wymaga nowej informacji w receipt, C opisuje brak i pokazuje dowód z istniejącego odczytu. Pierwsza wersja może jawnie pokazać stan nieustalony. Nowe pole receipt wymaga uzgodnienia z leadem przed zmianą czytnika.
3. **Zasięg Files.** Odbieramy spis zamontowanych, bezpiecznych źródeł. Rozszerzenie na repozytoria spoza labu, pliki poza bindingiem albo aplikację systemową stanowi dodatkową decyzję.
4. **Dane historyczne i oceny.** Przy utracie wejścia wolno pokazać przypięte metadane i powód braku. Nowe reguły wyliczeń, nowe decyzje użytkownika, zmiana schematu badań O35 i AI at work należą do dalszych punktów roadmapy.

Kolejna czynność leada to zamknięcie A na bieżącym working tree i przekazanie B/C podpisanych sygnatur z §1. Pozostałe otwarte kwestie nie blokują projekcji By topic, pracy nad zamontowanym Files ani testów niezależnego QA.
