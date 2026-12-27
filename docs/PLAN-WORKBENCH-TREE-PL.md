# Workbench v2 · iteracja 9–15

**Stan: plan** · zrobione: w oknie labu drzewo labu z widokami „By topic” i „Files”, panel Details i akcje na zaznaczonej rzeczy; zostało: wiersze Details i Files jak w makiecie (#59).

Plan wdrożenia drzewa labu, widoków **By topic** i **Files**, panelu **Details** oraz akcji na wskazanym obiekcie. Dotyczy obecnego okna Rust i istniejących manifestów. Po zakończeniu użytkownik powinien móc przejść od labu do rzeczy badawczej albo pliku, ustalić jego pochodzenie i wrócić do tej samej gałęzi oraz zaznaczenia.

[Pakiet implementacyjny i karty dla agentów](IMPLEMENTATION-WORKBENCH-TREE-PL.md)

## 1. Stan wyjściowy i źródła decyzji

- **O31–O33, D44.** Nagłówek labu, projekty, grupy rzeczy, dwa widoki i Details we wspólnym układzie. „Project” jest nazwą w interfejsie. Krótka nazwa i zrozumiały opis są opcjonalne. Starszy opis stanu Rust w specyfikacji eksploratora jest historyczny. [Decyzje właściciela](OWNER-DECISIONS.md#decisions-that-wait-for-the-owner) · [D44](DECISIONS.md#decisions-taken-in-reviews) · [Specyfikacja eksploratora](EXPLORER-PL.md#3-drzewo)
- **Makieta S-H.** Pięć kroków pokazuje nagłówek i przegląd labu, rozwinięcie projektu z Details, kartę po najechaniu, pliki, w tym plik bez użycia, oraz brak folderu SYNAPSE. Przełącznik `setFolders` steruje przykładem. W Rust stan brakującego źródła musi wynikać z odczytu. [Scenariusz](../design/mockup/workbench/mockup.json) · [Eksplorator](../design/mockup/workbench/components/panels/explorer.json) · [Details](../design/mockup/workbench/components/panels/details.json) · [Wiersz drzewa](../design/mockup/workbench/components/parts/tree_row.json)
- **Rust po iteracji 1–8.** Działają wspólne karty, Records, paleta, historia i fokus, drugi obszar kart oraz przywracanie kontekstu projektu. Drzewo Workbench nadal uruchamia się tylko dla manifestu z deklaracją historii, a `TreeTarget` rozpoznaje projekt albo tezę z kontraktu. Dla innych dokumentów działa płaski Browser; Details wraca wtedy do ogólnego widoku pochodzenia. Utrzymać wynik 7 testów interakcji i przebieg ze snapshotami z iteracji 1–8 jako punkt odniesienia. [Roadmap](../UI-ROADMAP.MD#odbiór-iteracji-18) · [Drzewo](../ui/src/solution/board/workbench.rs) · [Integracja](../ui/src/solution/board.rs) · [Nawigacja](../ui/src/solution/board/workbench_navigation.rs) · [Testy](../ui/tests/workbench_navigation.rs)
- **Tożsamość.** Alias należy do projektu, a rewizja jest odtwarzalna z przypiętych źródeł. Deklaracja, pomiar, wynik i decyzja opisują różne fakty. Wpis w drzewie i karta używają kluczy udostępnionych przez istniejącą projekcję. [Domena](DOMAIN.md#rules-for-the-first-implementation) · [Kryteria PULSE](ACCEPTANCE.md) · [Historia SEED](EXPERIMENT-HISTORY.md)

## 2. Zakres i kontrakt interakcji

| Punkt | Rezultat do odbioru |
|---|---|
| 9 · Drzewo labu | Kliknięcie nagłówka otwiera istniejącą kartę Lab. Projekty i zadeklarowane grupy można zwijać niezależnie. Podwójne umieszczenie projektu w hierarchii zachowuje jedną tożsamość obiektu i osobne wystąpienia wiersza. |
| 10 · By topic | Pod projektem widać dostępne pytania, tezy, eksperymenty, przebiegi, dane, wyniki, decyzje i foldery. Kolejność jest stała, a puste grupy są pomijane. Działa na zwykłym manifeście i na manifeście z historią. |
| 11 · Files | Hierarchia repozytorium i plików jest budowana z przypiętego spisu. Dokument prowadzi do Records, plik danych do dostępnej strony pomiarów, a pozostałe pliki mają przynajmniej stronę metadanych. |
| 12 · Foldery i referencje | Wiersz reprezentuje jedno powiązanie katalogu projektu. Wspólne role widać razem, obok dostępności, ścieżki mapowania i innych projektów korzystających z tego źródła. |
| 13 · Nazwa i podgląd | Wiersz zawiera tytuł i słabszy wizualnie identyfikator. Podgląd pokazuje rodzaj, projekt, jeden dostępny opis i źródłowy tekst albo odsyłacz do niego. Mysz i klawiatura docierają do tej samej informacji. |
| 14 · Details | Dla każdego rodzaju wiersza działają te same bloki. Zmiana zaznaczenia od razu aktualizuje panel, w tym w widoku kompaktowym. |
| 15 · Akcje | Z jednego resolvera korzystają menu wiersza, Details i klawiatura. Otwórz, Podejrzyj, Użycia, Źródło i Konfiguracja są pokazywane, gdy mają konkretny cel. |

**Zaznaczenie i otwieranie.** Pojedynczy klik i nawigacja klawiaturą wskazują wiersz oraz aktualizują Details. Dwuklik, Enter albo Otwórz uruchamiają kartę. Trójkąt oraz ← i → sterują gałęziami, ↑ i ↓ oraz Home i End przechodzą po widocznych wierszach. Nagłówek labu stanowi jawny skrót do przeglądu. Szybki podgląd wykorzystuje obecną komendę Peek. Ta reguła zachowuje sprawdzone działanie Rust mimo makietowego `go` na kliknięciu oraz starszego wariantu podglądu z D13.

**Stan drzewa.** Rozwinięcia są niezależne dla obu trybów i odtwarzane podczas pracy w labie. Z przełączeniem trybu próbujemy odnaleźć ten sam obiekt przez jawne powiązanie pliku z rzeczą. Gdy takiego powiązania brak, Details wciąż może pokazać zaznaczoną rzecz, a drzewo wskazuje projekt bez podstawiania innego wiersza. Tryb, filtr i rozwinięcie gałęzi same nie tworzą pozycji Wstecz. Wstecz po otwarciu strony ma przywrócić tryb, wiersz i fokus. Persystencja rozwinięć po restarcie wymaga osobnego uzasadnienia, gdy testy sesji przejdą.

**Głębokość.** Nagłówek labu nie jest poziomem. Ścieżka badawcza używa projektu, grupy i rzeczy, z dodatkowym poziomem dla jawnej grupy projektów albo konkretnego podobiektu. Głębszy manifest lub ścieżka na dysku pozostają dostępne przez skróconą prezentację i pełną ścieżkę w Details. Przed wyborem sposobu skracania trzeba sprawdzić głęboki manifest i legalne wspólne dziecko. Walidator odrzuca cykle, ale nie wymusza pojedynczego rodzica. [Walidacja manifestu](../src/solution/manifest.rs#L139)

## 3. Z czego powstaną wiersze

| Wiersz | Źródło w Rust | Tożsamość i zachowanie w razie braku danych |
|---|---|---|
| Lab, grupa, projekt | `Manifest.entry`, `nodes`, `children`, `bindings` | Klucz labu, rozwiązania i węzła. Rozwinięcie ścieżki wiersza oddzielne od tożsamości węzła. W manifeście z pojedynczym projektem `entry` jest także projektem i musi pojawić się pod nagłówkiem labu. |
| Pytanie, teza, wynik, decyzja z dokumentu | `Projection.documents`, pola front matter i `RelationshipIndex` | Użyć pełnego klucza dokumentu i przypiętej wersji źródła. Dwa rekordy C-0013 z różnych repozytoriów pozostają odrębne. |
| Pytanie lub protokół z manifestu | `ExperimentRef.lineage.question` i `.protocol` | Projekt, eksperyment, ID pytania lub rewizja protokołu oraz wersja manifestu. Tekst z manifestu pozostaje dostępny po utracie źródła eksperymentu. |
| Teza z kontraktu | `Experiment.evaluation.claim` i obecny `ClaimKey` | Pokazać odczytaną rewizję także przy braku deklarowanej historii. Tezy z Markdown i z kontraktu łączyć wyłącznie na podstawie jawnego powiązania. |
| Eksperyment | `Manifest.experiments`, `Projection.experiments` i `experiment_problems` | Deklaracja pozostaje w drzewie po utracie danych. Reguła wyliczona, próg i pomiary są dostępne dopiero po odczycie właściwych wejść. |
| Przebieg i wynik deklarowany | Dostępne `AuthoredHistory`, `AuthoredRun`, relacje i `HistoryTarget` | Cel obejmuje projekt, eksperyment, rewizję tezy i wejścia historii. Przy braku lub niezgodności historii odsyłacz pokazuje stan niedostępności. |
| Dane i widok | `Experiment.dataset`, `Evaluation.views`, `Projection.series`, `consumers` | Dataset, widok i ewentualna próbka są osobnymi identyfikatorami. By topic pokazuje dataset i dostępne widoki; wybór próbki nadal odbywa się w istniejącym eksploratorze danych. |
| Folder lub referencja | `Binding`, `Manifest::uses`, `Mapping`, stan źródła i receipt | Klucz projektu, repozytorium i względnego root. Wiersz agreguje role tylko dla tego samego katalogu w tym samym projekcie. |
| Plik | `Receipt.versions[repo].files[path]` plus indeks użyć | Repozytorium, ścieżka i przypięty stamp. Podkatalogi są projekcją prefiksów. Karta metadanych działa również dla pliku bez podglądu tekstu. |

[Manifest](../src/solution/manifest.rs) · [Projekcja](../src/solution/projection.rs) · [Wejścia eksperymentów](../src/solution/experiment.rs) · [Przypięte wersje](../src/solution/snapshot.rs) · [Historia i odsyłacze](../ui/src/solution/lineage/history.rs)

### Granice odczytu plików

- **Files używa zamontowanego zakresu.** `source::wanted` przepuszcza tylko ścieżki należące do bindingów. Git reprezentuje przypięty commit, zaś Folder dokładny odczyt zgodny ze spisem. Oba zachowują dotychczasowe warunki bezpieczeństwa ścieżek. Pierwsze otwarcie drzewa nie uruchamia osobnego skanu ani odczytu niedozwolonych ścieżek.
- **Spis plików i indeks użyć mają różne znaczenie.** Plik bez projekcji pokazujemy jako „Brak znanego użycia w projekcji”. Dopisek „Nieużywany” ma sens tylko dla konkretnego, zdefiniowanego zakresu sprawdzenia. Użycia znane PULSE to m.in. wejścia kontraktu, danych i historii, źródła dokumentu oraz jawne powiązania serii. Pliki nieznane albo pominięte nie są dowodem, że nic ich nie czyta.
- **Dostępność folderu i brak plików to dwa stany.** `unavailable` dotyczy repozytorium, a pusty prefiks w `Version.files` może oznaczać pusty folder, brak katalogu, pominięte wpisy albo brak danych o nim. Mapowanie całego repozytorium, którego nie ma, daje wyraźny komunikat. Stan konkretnego podkatalogu oznaczamy jako nieustalony, gdy spis go nie rozstrzyga. Jeżeli P1 będzie wymagało rozróżnienia pustego i brakującego podfolderu, dostawca powinien ustalić to w istniejącym workerze przy tym samym odczycie. Starszy receipt nadal daje stan nieustalony, gdy nie zapisał tej informacji.
- **Archiwum ma pierwszeństwo.** Reopen pokazuje przypięte metadane. Podgląd wykorzystuje już odczytany dokument, zapisaną projekcję albo istniejący mechanizm przypiętego odczytu. Zmiana HEAD, pliku lokalnego lub mapowania nie podmienia danych archiwalnych; brak bajtów daje jawny stan niedostępności.

[Czytnik źródeł](../src/solution/source.rs) · [Kontrakt inwentarza](SOLUTION-INVENTORY.md) · [Działanie bez źródeł na żywo](OFFLINE-WINDOW.md)

## 4. Details, podgląd i działania

1. **Co to jest.** Rodzaj, projekt, tytuł i jedno zdanie zaczerpnięte ze źródła. Identyfikator jest widoczny jako pomoc w rozróżnianiu podobnych rzeczy.
2. **Stan.** Dostępne, brak, nieustalone albo stan wynikający z istniejących danych. W drzewie maksymalnie jeden znak z priorytetem: brak, wymaga decyzji, ponad limit, zmienione. Zwinięta gałąź dziedziczy najwyższy uzasadniony znak. Rozróżnienie decyzji, pomiaru i zmiany opiera się na fakcie znanym odpowiedniej projekcji.
3. **W skrócie.** Najwyżej cztery wiersze dopasowane do rodzaju, np. dla folderu role, ścieżka, dostępność i użytkownicy, a dla widoku liczność, pokrycie, limit i przekroczenia.
4. **Powiązania.** Tylko powiązania znane z modelu. Kliknięcie odsyłacza wskazuje konkretny wiersz i może otworzyć jego kartę przez tę samą nawigację co Enter.
5. **Pochodzenie i akcje.** Rola źródła, ścieżka, rewizja lub stamp oraz dozwolone działania. Dla repozytorium z brakiem akcja prowadzi do obecnej konfiguracji mapowania, z kontekstem źródła. Edycja pytania, metody lub powiązań wykorzystuje istniejący formularz i jego zasady zapisu.

Podgląd z O33 wykorzystuje dziś tytuł z Markdown, nazwę projektu, identyfikator albo krótki fragment istniejącego tekstu. Autor mógł napisać treść techniczną, dlatego panel nazywa cytat cytatem i nie przedstawia go jako autorskiego streszczenia. Projekt opcjonalnych pól `shortName` i `summary` jest oddzielną zmianą kontraktu zapisu. Historycznych treści i istniejących manifestów nie trzeba do tego przenosić. W tej iteracji odbieramy komplet zachowań podglądu na istniejących danych; zapis nowych pól uruchamiamy dopiero po ustaleniu właściciela pola i zgodności parserów.

## 5. Pakiety wdrożenia i zależności

| Pakiet | Co zmienić | Dowód przekazania |
|---|---|---|
| A · Kontrakt projekcji | Wspólny resolver celu i typed identity dla wiersza, wystąpienia i karty. Wyznaczyć granicę między danymi z manifestu, projekcją czytelnika a stanem UI. Doprecyzować stany folderu i pliku przed edycją czytników. Lead. | Testy tożsamości, zwykłego manifestu, powtarzanych aliasów, grup i wspólnego dziecka. |
| B · By topic | Zbudować czystą projekcję drzewiastą z manifestu i Workspace. Podłączyć Lab do obecnych paneli. Dodać rozwinięcia, klawiaturę, Reveal i filtr drzewa przy zachowaniu niezależnego Find. | Wiersze i Details zmieniają się bez otwierania karty; jawne otwarcie trafia do istniejącej karty. |
| C · Files i powiązania | Zbudować hierarchię z przypiętych stempli i bindingów, uzupełnić rozpoznane użycia, dostępność i współużycie. Użyć wspólnego resolvera kart oraz metadanych dla pliku bez podglądu. | Zgodne metadane w trybie żywym i archiwalnym oraz testy braków, granic zakresu i zmiany HEAD. |
| D · Details i akcje | Wsadzić modele podsumowania do pięciu bloków. Użyć tych samych akcji w menu, podglądzie, Details i skrótach. Przy utracie zaznaczenia pokazać jego stan zamiast domyślnie wybierać inną rzecz. | Pokrycie wszystkich klas wierszy, fokusu i błędów; przeskok do pliku, istniejącej karty i konfiguracji z poprawnym kontekstem. |
| E · Integracja i niezależny odbiór | Wspólne przełączanie trybów oraz historia i fokus w szerokim i kompaktowym oknie. Odtworzyć S-H na danych wejściowych i przejrzeć regresje ścieżki SEED oraz Records. Lead i niezależny przegląd. | Powtarzalny przebieg, obrazy bezokienkowe i odnotowane ograniczenia danych. |

Zależności: **A → B i C → D → E**. B i C mogą pracować równolegle po uzgodnieniu kontraktu. Lead ma własność integracji w `board.rs`, `workbench_navigation.rs` i wspólnego resolvera. Źródła i layout nie powinny mieć współbieżnych edytorów. Przy rozdziale prac każda osoba dostaje aktualny diff i bazę **4328656** z zastanymi zmianami Workbench oraz makiety. Istniejące pliki makiety są referencją.

## 6. Macierz odbioru

| Scenariusz | Dane i warunek zaliczenia |
|---|---|
| S-H od labu do pliku | `docs/examples/experiments/history.solution.json` i jego `local.json`. Nagłówek otwiera Lab. Rozwiń SEED i SYNAPSE równocześnie, wybierz projekt, obejrzyj tezę i plik `seed.csv`. Details pokazuje wersję i źródło zgodne z receipt. |
| Odczyt też bez historii | `docs/examples/experiments/annotated.solution.json` oraz zwykłe przykłady `solution` i `peers`. Pytania, tezy z dostępnych kontraktów, dokumenty i powiązania widać w drzewie. Brak opt-in historii nie ukrywa bieżącego eksperymentu. |
| Alias nie przeskakuje do innego projektu | `peers` z dwiema tezami C-0013 oraz SEED/SYNAPSE z własnymi C-017. Potwierdzić właściwy projekt, dokument, ścieżkę i rewizję po zmianie trybu, otwarciu i Wstecz. |
| Źródło częściowo dostępne | Na kopii fixture odmontować SYNAPSE albo wskazać brakujący folder. Pytanie i zadeklarowany protokół nadal pochodzą z manifestu. Teza z kontraktu lub wynik z danych nie są rekonstruowane z SEED. Odróżnić brak mapowania, brak repozytorium i pusty prefiks w receipt. |
| Dwie role, różne katalogi i plik bez projekcji | SEED daje `main + data` dla tego samego root. W kopii testowej dodać drugie powiązanie tej samej bazy do innego root oraz nieprojektowany plik wewnątrz bindingu i plik poza nim. Widoczne mają być właściwe role oraz brak znanego użycia, z zachowaniem granicy zamontowanego zakresu. |
| Przypięty odczyt | Powtórzyć Files dla standardowego Git po zmianie HEAD oraz retained Folder po zmianie lokalnych bajtów. Wczytane metadane odpowiadają receipt. Brak bajtów do podglądu daje jawny komunikat. |
| Mysz, klawiatura i fokus | Sprawdzić rozwinięcie, zwinięcie, ↑/↓, Home/End, Enter, dwuklik, podgląd klawiaturą, Esc, filtr i Reveal. Zwykłe zaznaczenie i przełączenie By topic/Files nie zwiększają historii. Wstecz po Records wraca do wiersza. Sprawdzić dwa otwarte projekty, głęboki manifest, wspólne dziecko i zamknięty prawy panel. |
| Mały ekran i skala | Bezokienkowo przejść scenariusz przy 1440 × 900 oraz 560–780 pikselach szerokości. Generowany zestaw z tysiącami plików ma ograniczoną liczbę renderowanych wierszy, bez ponownego zaczytywania projekcji na klatkę. Raportować liczbę wpisów, klatek, czas i metodę pomiaru zamiast przenosić wyniki benchmarku próbek na drzewo plików. |

Uruchomić testy nowej projekcji, `rtk cargo test -p pulse-ui --test workbench_navigation`, `--test solution_peers`, `--test solution_offline` oraz `rtk cargo test -p pulse-ui --features snapshots`. Jeśli zmieni się czytnik, dodać `rtk cargo test --test solution_inventory` i testy odtwarzania receipt. Obejrzeć bez okna przynajmniej drzewo projektu z Details, Files i stan brakującego folderu. Każda zmiana obrazu bazowego opisuje zamierzoną zmianę UI. Ręczny odbiór na korpusie właściciela pozostaje osobną bramką.

## 7. Decyzje do odnotowania w implementacji

- **Opcjonalne nazwy i opisy.** Ustalić, czy nowe pola O33 mają być przechowywane przy deklaracji w manifeście, rekordzie Markdown, czy kontrakcie eksperymentu. Kryterium to jedno źródło dla danego rodzaju obiektu oraz zgodność starszych parserów i receipt. Istniejące treści pozwalają zacząć wcześniej.
- **Zakres Files.** Domyślnie zamontowane źródła. Pokazywanie pozostałych repozytoriów komputera (D16) lub plików poza bindingiem wymaga osobnego zadania z wyraźnymi granicami odczytu.
- **Puste katalogi i brakujące rooty.** Ustalić, czy użytkownik potrzebuje gwarantowanego rozróżnienia już w tym etapie. Do tego czasu przy braku rozstrzygających danych jest jawny stan nieustalony.
- **Następne pakiety.** Nowe formaty danych, obliczanie wyników z dowolnego CSV, pełne karty badawcze, dziennik i AI at work należą do kolejnych pozycji roadmapy. Akcje drzewa wykorzystują dotychczasowe widoki i stan dostępności.
