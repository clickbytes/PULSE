# PULSE · Recenzja 05
## Czy badacz może zaufać temu, co widzi?

15 grudnia 2026 · Clickbytes · iteracja przed projektem repozytorium

**Decyzja.** Przyjąć zachowanie powrotu do źródła, ręcznej propozycji LINKZ i widoku częściowego grafu jako kandydatów do specyfikacji. Pozostawić otwarte kwestie pracy z rzeczywistym agentem, ergonomii i odtwarzania całej historii. Aktualny HTML pozostaje wzorcem wizualnym. Kod w archiwum sprawdza pomysły poza nim.

## 1. Co zmieniło się od recenzji 04

Ponownie uruchomiłem 15 prób na PULSE_SEED.html. Zachowanie poprzedniej makiety pozostało takie samo. Następnie przygotowałem osobny model w Pythonie i SQLite. Python posłużył do szybkiego wykonania prób bez instalowania pakietów. Docelowy Rust pozostaje kandydatem. Nie utworzyłem szkieletu aplikacji.

Najważniejszy wniosek z poprzedniej recenzji wymaga doprecyzowania. **Pokazanie jednego poziomu sąsiedztwa nie wystarcza do ograniczenia grafu.** Jeden obiekt może mieć 50 tysięcy powiązań. Prosty limit może usunąć z ekranu jedyny wynik podważający twierdzenie. Szybki, czytelny wykres potrafi wówczas skłonić użytkownika do błędnego wniosku.

Drugie odkrycie dotyczy obliczeń. Brak wykrytego przekroczenia progu może oznaczać nieprawidłową liczbę, pusty zbiór lub brak ocenionych punktów. Dopiero po sprawdzeniu kompletności i poprawności danych wolno prezentować ocenę.

## 2. Ponowna ocena wszystkich obszarów

Skala dotyczy jakości koncepcji przyszłego produktu. To osąd projektowy. Wyniki testów dotyczą wyłącznie określonych funkcji modelu. Poziom 8 oznacza spójny mechanizm z próbą kluczowego przypadku, 9 wymaga dowodów z rzeczywistego użycia, 10 dodatkowo powtarzalnej walidacji na obu systemach. W recenzji 04 oceniałem również potencjał. Dwie pierwsze oceny koryguję ze względu na zmianę kryterium. Nie ma sensu wyliczać średniej z tych liczb.

| Obszar | 04 → 05 | Uzasadnienie i warunek dalszej poprawy |
|---|---|---|
| Koncepcja produktu | 9,5 → 8,5 | Druga dziedzina działa na tych samych identyfikatorach lokalnych. Do 9 potrzebna obserwacja rzeczywistej pracy na dwóch projektach. |
| Research Debugger | 10 → 8,5 | Potencjał oceniałem zbyt optymistycznie. Odtworzyłem starą próbkę po zmianie danych. Brakuje rekonstrukcji wiedzy dostępnej w konkretnym dniu oraz faktycznej replikacji. |
| Spójność funkcjonalna | 8 → 8,5 | Zadanie, propozycja i finding mają różne znaczenie. Trzeba podłączyć kartę, graf i kolejkę do tego samego zapisu i sprawdzić powrót w GUI. |
| Organizacja interfejsu | 8 → 8 | Jest konkretna reguła dla niewidocznej próbki. Brak pomiaru liczby błędów i czasu nawigacji użytkownika. |
| Wizualizacja relacji | 9 → 8 | Wykazałem pomijanie kontrdowodu. Model zachowuje obecność kategorii. Kolejny test musi sprawdzić, czy użytkownik poprawnie rozumie proporcje. |
| Integracja agentów | 7 → 7 | Jedno lokalne zlecenie po ponowieniu. Wciąż nie wiadomo, czy agent zewnętrzny rozpoczął operację po utracie potwierdzenia. |
| Model wiedzy | 6 → 8 | Stabilne rewizje, skrót danych, kilka typów relacji dla tej samej pary, izolacja nazw. Brak wycofania, pełnej historii ocen i scalania zmian. |
| Skalowalność | 7 → 8 | Zmierzone dwa skrajnie różne kształty grafu. Brak pomiaru renderowania, indeksowania rzeczywistych dokumentów i pracy na słabszej maszynie. |
| Minimalizm architektury | 7 → 8 | Do prób wystarczyła jedna baza i zwykłe zapytania. Decyzję o liczbie procesów i zależności należy oprzeć na pomiarze programu Rust. |
| Gotowość do rozpoczęcia prac | 8 → 8,5 | Dostępne są dane, powtarzalne próby i kryteria. Przed zamknięciem specyfikacji pozostają trzy eksperymenty z sekcji 8. |

Żadna z tych zmian nie podnosi automatycznie oceny niezmienionego HTML. Sam wzrost oceny nie jest warunkiem przejścia dalej. Jedna możliwość cichego wskazania złej próbki blokuje wydanie niezależnie od innych wyników.

## 3. Powrót do tego samego materiału

Wykonałem 22 sprawdzenia w check.py, dwukrotnie, przed i po poprawce walidacji. Obie serie zakończyły się 22/22. Obejmuje to próby poprawnego odrzucenia danych i poleceń.

| Próby | Sprawdzone zachowanie | Granica wniosku |
|---|---|---|
| 01–03 | Dziewięć punktów ma maksimum 0,16%. Spośród 17 próbek tylko S013 przekracza 0,2%. Zapytanie o S013 w rzadszej serii kończy się odmową. | Dane syntetyczne. Sprawdzono arytmetykę. |
| 04–08 | SEED i SYNAPSE mogą mieć C-017 i S013 o różnych znaczeniach. Duplikat ID w jednym CSV, zmieniona zawartość i próba aktualizacji rewizji zostały odrzucone. Dwie relacje dla jednej pary przetrwały zapis. | Dwie wbudowane procedury analizy. Brak uniwersalnego importera i pełnej kontroli uprawnień. |
| 09–12 | Zdarzenie o zakończeniu zadania, inny temat, inne laboratorium oraz odbiorca występujący już w przekazanej trasie nie utworzyły nowej propozycji. Powtórne doręczenie tej samej obserwacji dało jedną propozycję. | Trasa jest argumentem testu. Brak trwałego odtworzenia drogi przez kilka procesów. |
| 13–16 | Przerwanie procesu w środku transakcji pozostawiło decyzję oczekującą bez zadania. Przerwanie po zapisie i ponowienie pozostawiły jedno zadanie i jedno zdarzenie. Sprzeczna decyzja została odrzucona. | Wymuszone zakończenie procesu lokalnego. Brak symulacji utraty zasilania i oddzielnego wykonawcy. |
| 17–19 | Sto przetasowań zachowało identyfikację anomalii. Następna wersja przeniosła ją z S013 do S003. Osobny proces otworzył stare zadanie i odzyskał S013 z wynikiem +0,34%. | Zapisano kontekst próbki. Brak odtworzenia pełnego widoku, zoomu i wersji algorytmu wykonywalnego. |
| 20–22 | Odrzucenie nie utworzyło zadania. 32 próby przyjęcia jednej propozycji na 8 wątkach i osobnych połączeniach dały jedno zadanie. Liczba wyników pozostała bez zmian. | Zapis bazy potwierdzony. Nie sprawdzono automatycznej aktualizacji okien klientów. |

**Wniosek z SYNAPSE.** S013 w drugim zbiorze oznacza 4 ms wobec budżetu 5 ms, czyli odchylenie −1 ms. W SEED ten sam lokalny identyfikator oznacza +0,34%. Wspólne mogą być adresowanie, przechowywanie i droga do źródła. Jednostki, próg i interpretacja pozostają częścią konkretnego modelu. Nie wolno globalnie stosować wartości bezwzględnej odchylenia. Krótszy czas wykonania nie jest przekroczeniem budżetu.

**Nowy problem.** W pierwszym modelu wiersz z NaN przeszedł przez filtr przekroczeń bez alarmu. W after.json jest już odrzucony. Pakiet zawiera obie wersje. Dalsza luka to brak całego oczekiwanego wiersza w poza tym poprawnym pliku. Projekt eksperymentu musi opisywać oczekiwane pokrycie. Zalecam oddzielne wskazania „poprawność danych”, „pokrycie protokołu” oraz „wynik testu”. Przy brakach można raportować zaobserwowany kontrprzykład, ale nie wolno ogłaszać pełnej zgodności.

## 4. Ile grafu naprawdę pokazywać

Środowisko Linux, Python 3.12.16, SQLite 3.55.0, baza plikowa, dane syntetyczne. Poniżej drugi przebieg z repeat.json. Graf cykliczny łączy każdy węzeł z trzema innymi. Jedno zapytanie zlicza bezpośrednich sąsiadów, drugie wszystkie osiągalne węzły z deduplikacją. Czasy w ms obejmują wykonanie zapytania. Dla sąsiedztwa było 500 prób, dla pełnego przejścia 20. Nie obejmują rysowania.

| Węzły | Krawędzie | Sąsiedzi, mediana | Wszystkie osiągalne, mediana | Wszystkie osiągalne, p95 |
|---:|---:|---:|---:|---:|
| 1 000 | 3 000 | 0,004 | 1,628 | 1,915 |
| 10 000 | 30 000 | 0,005 | 26,564 | 28,204 |
| 50 000 | 150 000 | 0,006 | 191,077 | 207,288 |

W pierwszej serii pełne przejście dla największego grafu miało medianę 210,893 ms. Rozbieżność pokazuje, dlaczego wyniku nie należy traktować jako gwarancji. Pełną analizę wpływu zlecać w tle, z możliwością przerwania i wskazaniem wersji grafu, na której została wykonana.

**Próba dużego węzła.** Dla 50 000 sąsiadów odczyt ID i tytułów z kodowaniem do JSON dał 4 438 891 bajtów i medianę 154,158 ms. Strona 40 wpisów dała 3 550 bajtów i 0,092 ms. To dwa różne zakresy pracy. Pełna lista nadal musi być dostępna. Limit 40 jest parametrem eksperymentu.

**Próba przeciwna.** W edges.py celowo ustawiłem jedyny kontrdowód na końcu kolejności identyfikatorów. Pierwsze 40 wyników pominęło go całkowicie. Pierwszeństwo kontrdowodów rozwiązuje tylko jeden przypadek. W balance.py sprawdziłem podział miejsc pomiędzy obecne kategorie.

| Dostępne podważające / wspierające / nierozstrzygające | Wyświetlone przy limicie 40 |
|---|---|
| 1 / 49 999 / 0 | 1 / 39 / 0 |
| 49 999 / 1 / 0 | 39 / 1 / 0 |
| 40 000 / 9 999 / 1 | 20 / 19 / 1 |
| 0 / 0 / 50 000 | 0 / 0 / 40 |
| 0 / 0 / 0 | 0 / 0 / 0 |

**Druga pułapka.** 20 do 19 wygląda jak równowaga, choć w zbiorze jest około cztery razy więcej relacji podważających. Zalecam trzy osobne grupy z liczbami „pokazano / dostępne”, możliwością rozwinięcia oraz wyraźnym oznaczeniem selekcji. Jeżeli pełne liczby nie są gotowe, pokazać „więcej” i stan obliczania. Liczebność grup nie jest miarą siły dowodów. Wspólne źródło danych powinno być widoczne od razu. Próba równoważenia zachowuje obecność kategorii. Nie dowodzi, że wybrano merytorycznie najważniejsze pozycje.

## 5. Zmiany w docelowym interfejsie

**Domyślny dokument po powrocie do SEED** powinien pokazać zmianę i jej przyczynę. Przykład docelowej treści dla danych demonstracyjnych:

> C-017 · Ocena zmieniona po dokładniejszym skanie
>
> Dodatkowa próbka S013 przekroczyła próg o 0,14 punktu procentowego. Poprzedni wynik dla dziewięciu punktów pozostaje ważny w swoim zakresie. Obie serie korzystają z tych samych wejść.
>
> Otwórz próbkę · Porównaj rewizje · Zleć niezależne sprawdzenie

| Sytuacja | Zachowanie UI | Test odbioru |
|---|---|---|
| Wybrano rzadszą serię | Zaznaczenie S013 pozostaje w Inspectorze jako nieobecne w tej serii. Jedna akcja przywraca serię źródłową. | Zmiana filtra nie ustawia S012 ani nie zleca jej weryfikacji. |
| Od czasu zlecenia powstał nowy zbiór | Dwie jawne opcje „Otwórz wersję zadania” i „Porównaj z bieżącą”. | W pierwszej pojawia się S013, w drugiej użytkownik dostrzega zmianę na S003. |
| Zaznaczono relację | Pokaż uzasadnienie, autora, wersję, zakres oraz wspólne źródła. | Z krawędzi można otworzyć konkretną ocenę lub materiał. |
| Sonda proponuje przekazanie | Pokaż odbiorcę, przyczynę, zakres, wersję i pola, które dostanie odbiorca. | Odrzucenie pozostaje widoczne u źródła po ponownym otwarciu. |
| Wynik dotyczy kilku twierdzeń | Obserwacja pozostaje jedna. Każda ocena ma osobne odwołanie do wersji. | Przeliczenie licznika nie dodaje wyników przy tworzeniu nowych relacji. |
| Agent przestaje odpowiadać | Pokazuj ostatni potwierdzony stan, czas i możliwość ponownego odczytu. | Zniknięcie procesu nie zatwierdza twierdzenia ani nie uruchamia automatycznej kopii zadania. |

Dla codziennej nawigacji utrzymać jedną linię dokumentów, wstecz/dalej i przypinanie Inspektora. Rozdzielić kontekst globalny laboratorium, zakres otwartego dokumentu i cel zadania. Zmiana aktywnej karty podczas pisania polecenia nie powinna bez ostrzeżenia przepinać celu. Dev otwiera powiązaną kopię roboczą z informacją, czy odpowiada rewizji eksperymentu.

## 6. Co wynika z testów LINKZ i czego wciąż nie wiemy

Jedna decyzja, wpis historii i zadanie powstają w jednej transakcji. Model upraszcza identyfikację dostawy do pary wersja findingu i odbiorca. W produkcie dwie sondy mogą uzasadniać to samo przekazanie. Warto grupować je w jedną propozycję do oceny z dwiema przyczynami. Dwa różne cele weryfikacji muszą jednak móc wygenerować dwa świadomie odrębne zadania.

Rozważyć cztery oddzielne identyfikatory:

- dopasowanie konkretnej wersji reguły do zdarzenia,
- propozycja określonego materiału dla odbiorcy i celu,
- polecenie użytkownika, zachowywane przy ponowieniu,
- próba wykonania przypisana do konkretnego adaptera.

**Okno niepewności pozostaje po wysłaniu pracy do dostawcy.** Agent mógł rozpocząć pracę przed utratą połączenia. Lokalna transakcja tego nie rozstrzyga. Jeżeli adapter potrafi odszukać rozpoczętą próbę, należy uzgodnić jej stan. Jeżeli nie potrafi, pokazać brak potwierdzenia i ryzyko powtórzenia. Najpierw przetestować to na jednym rzeczywistym CLI.

Model zna tylko prefiks laboratorium i przekazaną trasę. Nie sprawdza uprawnień użytkowników, tożsamości nadawcy, prawa wglądu odbiorcy w źródło ani cyklu po utworzeniu nowego findingu. Nie zezwala to na włączenie autonomicznej propagacji. Do czasu weryfikacji pozostawić ręczne przekazanie z podglądem danych.

## 7. Minimalizm i granice decyzji

- Zachować wspólną semantykę dla GUI, TUI, CLI i MCP. Na początek wystarczy odczyt rewizji, odtworzenie kontekstu, przegląd sąsiedztwa i jawne zlecenie sprawdzenia.
- Pomiary uzasadniają dalsze próby z SQLite bez dodawania oddzielnej bazy grafowej. W tym modelu małe CSV są wewnątrz bazy. Przejście na duże artefakty poza bazą wymaga osobnego testu przerwanego zapisu i przywracania kopii.
- Nie tworzyć uniwersalnego języka reguł na podstawie dwóch obliczeń. Najpierw sprawdzić trzeci przypadek, w którym dowodem jest dokument, dowód matematyczny lub jakościowa obserwacja.
- LAMB może później zastąpić konkretną funkcję analityczną, pod warunkiem zgodności danych, jednostek i wyniku. Nie uzależniać identyfikatorów ani formatu historii od języka wykonawcy.
- Publiczne API wtyczek, własny runtime GUI i wieloprocesowy daemon pozostają otwarte. O potrzebie procesu w tle decyduje wymóg przeżycia zamknięcia klientów. Rozpocząć od granic odpowiedzialności, które da się sprawdzić niezależnie.

## 8. Następna iteracja przed zamknięciem koncepcji

| Kolejność | Próba | Warunek odbioru |
|---|---|---|
| 1 | Rekonstrukcja historii. Nowa rewizja, spóźniony wynik, wycofane źródło i wcześniejsza data obserwacji. | Da się osobno odpowiedzieć, co badacz wiedział wtedy i co dziś wiadomo o tamtym przebiegu. Wycofanie oznacza zależności do przeglądu, nie kasuje przeszłości. |
| 2 | Jedno CLI. Utrata połączenia przed wysyłką, po przyjęciu, przed końcem i po końcu. Dwa klienty. | Żadnego fałszywego sukcesu, powtórzonej zgody ani niejawnego ponowienia przy niepewności. Udokumentowane ograniczenia adaptera. |
| 3 | Test nawigacji na dwóch układach. Porównać obecną makietę i wariant ze zmianą oceny na pierwszym ekranie. | Użytkownik odnajduje kontrdowód, wskazuje rzeczywisty zakres, wybiera poprawną wersję i odbiorcę. Zmierzyć błędy, czas oraz liczbę zbędnych przejść. |

Dla każdego przypadku zapisać ustawienia początkowe, zadanie użytkownika, zdarzenia, oczekiwany stan i obserwację. Dopiero po tych próbach rozstrzygać o ostatecznych stanach i układzie paneli. Dodatkowy ekran analityczny ma niższy priorytet niż możliwość wykazania, dlaczego zmieniła się ocena C-017.

### Materiał do powtórzenia

Archiwum PULSE_LAB_05_TESTS.zip zawiera skrypty, dwie wersje modelu, dane syntetyczne, instrukcję i zapis pomiarów. Próby wykonano lokalnie na Linuksie. Nie obejmują testów UI w przeglądarce ani egui, Windows, integracji z GitHubem, prawdziwych agentów ani pomiarów energii. W tej iteracji nie zmieniono PULSE_SEED.html ani żadnego repozytorium.
