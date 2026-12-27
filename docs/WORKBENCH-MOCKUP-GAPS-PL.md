# Braki Rust wobec makiety Workbench v2

**Stan: zapis** z 2026-12-26 · nieaktualizowany

Audyt z 2026-12-25, stany widoku ponownie 2026-12-26, porównuje kod `pulse-ui` po scaleniu nowego wyglądu z makietą w tym samym katalogu roboczym. Zakres obejmuje 40 pozycji roadmapy, 41 stanów widoku, 9 scenariuszy i 34 komendy. Liczby odnoszą się do różnych poziomów opisu. Jeden brak może występować w kilku stanach lub scenariuszach. Porównanie dotyczy funkcji, danych, nawigacji i rozmieszczenia elementów. Odbiór pikselowy całej makiety pozostaje osobną bramką.

Tabela punktów opisuje stan z 2026-12-25, a tabela stanów z 2026-12-26.

[Roadmapa](../UI-ROADMAP.MD) · [Katalog stanów i scenariuszy](../design/mockup/workbench/mockup.json) · [Rejestr makiety](../design/mockup/workbench/framework.json)

## 40 pozycji roadmapy

**Pokryte** oznacza odebrany zakres danej pozycji. **Częściowe** oznacza działający element lub mechanizm z konkretnym brakiem wobec makiety. **Brak** oznacza brak dedykowanej ścieżki Workbench opisanej w danej pozycji. Stan na 2026-12-25: **8 pozycji pokrytych, 32 częściowe, 0 brakujących**.

| Nr | Stan | Co pozostało |
|---|---|---|
| 1 | Pokryte | Research i przypięty rekord otwierają się w jednym obszarze kart. |
| 2 | Częściowe | Układ jest zapisywany, a ostatnie rozwiązanie i karta są wznawiane (16). Pełnego odtworzenia kontekstu paneli po zmianie labu nie sprawdzono. |
| 3 | Częściowe | Rejestr części okna z kontekstami zasila stronę „How the window is built” i nakładkę. Wygląd obu różni się od makiety (punkt 39). |
| 4 | Pokryte | Pasek ikon, panele, ukrywanie, powiększanie, reset i stopka. Nazwy dolnych zakładek są już całe. |
| 5 | Częściowe | Jest druga strona z własną historią. Brakuje ochrony przypiętej karty i pełnych grup kart po obu stronach. |
| 6 | Częściowe | Są sprawdzone powroty w SEED, Records, grafie i podziale. Brakuje wspólnego kontraktu powrotu przez wszystkie karty i odbioru po ponownym uruchomieniu. |
| 7 | Częściowe | Paleta, Peek, użycia i menu „What you can do” działają. Paleta pokazuje typy stron zamiast rzeczy, a zestaw komend różni się od makiety. |
| 8 | Częściowe | Strony korzystają ze wspólnych części wyglądu z PL/EN. Część formularzy i paneli ma jeszcze zwykłe linie tekstu. |
| 9 | Pokryte | Nagłówek labu, rozwijanie, filtr, wybór i powrót do wystąpienia działają. |
| 10 | Częściowe | By topic ma znaki decyzji i przekroczeń. Oceny, notatki, zadania i publikacja nie mają pełnej reprezentacji. |
| 11 | Częściowe | Files otwiera pliki i metadane, a history.json ma 8 kroków. Folder nazywa się „SEED” zamiast „seed-data”, nieużywany plik nie ma oznaczenia. |
| 12 | Pokryte | Details folderu pokazuje rolę, ścieżkę, stan, liczbę plików i korzystające projekty, z dwoma przyciskami. |
| 13 | Częściowe | Karty najechania działają w drzewie i przy wyniku na stronie tezy. Brakuje krótkich nazw i streszczeń O33; tytuł karty wyniku jest ucięty. |
| 14 | Częściowe | Details ma „Can I rely on this?” i na karcie historii pokazuje tezę. Bez zaznaczenia pokazuje lab, a „Links” tezy są poza ekranem. |
| 15 | Częściowe | Otwórz, Peek, użycia, Source i Setup mają ścieżki. Zakres zależy od typu obiektu. |
| 16 | Częściowe | Strona Start działa. Mówi o całym labie zamiast projektu i nie pokazuje otwartych stron ani „Recent”. |
| 17 | Pokryte | Przegląd labu z projektami, pytaniami, licznikami i ostatnimi przebiegami. |
| 18 | Częściowe | Strony obu projektów pokazują łańcuch i decyzje. SYNAPSE nie ma w nagłówku pigułek stanu i danych przykładowych. |
| 19 | Częściowe | Karta tezy pokazuje zakres, „Why it says Challenged”, wyniki, historię i wersje. Brak zdania prostymi słowami, bo zapisy go nie mają. |
| 20 | Częściowe | Jest karta wyniku i przebiegu z pochodzeniem i sposobem powtórzenia; znak F-057 jest dobry. Tytułem wyniku jest sam kod. |
| 21 | Pokryte | Karta formuły z poprzedniego wdrożenia; jest na liście palety. W zestawie 41 stanów nie ma jej obrazu. |
| 22 | Częściowe | Karta historii pokazuje kroki i stan na wybranym kroku. Brakuje listy wersji w lewym panelu. |
| 23 | Częściowe | Jest porównanie wersji 1 i 2 oraz strona skutków zawężenia. Komórki porównania nie mają znaczków pochodzenia. |
| 24 | Częściowe | Są wykres, próg, wybór siatki i punkt. Brakuje przełącznika wartości, pobrania tabeli i opisu pliku z makiety. |
| 25 | Pokryte | Opis danych O35 z poprzedniego wdrożenia. Lab demo nie deklaruje typów, więc obrazu brak. |
| 26 | Częściowe | Mapa tezy: dane, przebiegi, wyniki, teza. Brakuje filtrów, eksperymentu, hipotezy, legendy i historii pod mapą. |
| 27 | Częściowe | Find pokazuje „Where is this used?” z grupami. Brakuje grupy „Checks”; identyfikatory H-03 i pytań nie są rozpoznawane. |
| 28 | Częściowe | Są relacje dokumentów, dane, historia i dziennik ocen. Brakuje spójnego odwzorowania wszystkich typów z rejestru. |
| 29 | Częściowe | Są „Can I rely on this?”, wiersz o wspólnych 9 punktach i karta niezależności. |
| 30 | Częściowe | Po zmianie danych sprawdzenie jest liczone jako „Out of date”, a stary wynik zostaje. Oznaczenie „Made-up test data” zostaje w górnym pasku. Środek pokazuje pomiary zamiast tezy i nie ma przycisku „Check again”. |
| 31 | Częściowe | Needs attention ma dwie rodziny, rozwinięty wiersz i menu działań. Po wyborze wiersza wyjaśnienie jest pod krawędzią panelu. |
| 32 | Częściowe | Jest jedna kolejka przeliczeń i zadań. Lewy panel to wysokie bloki z uciętymi stanami zamiast zwartej listy. |
| 33 | Częściowe | Kolejka To review i karta oceny działają dla lokalnych sprawdzeń. Część formularza i „For and against” jest poniżej ekranu. |
| 34 | Częściowe | Są Decisions, To do i Log ze źródłami z zapisów. Panele budują listy od nowa w każdej klatce. |
| 35 | Częściowe | „Ready to hand over?” pokazuje dla projektu otwarte decyzje i braki. Brakuje paczki dowodów konkretnej rewizji. |
| 36 | Częściowe | Panel zmian i „I have seen these” działają na zapisanej wizycie. Bez wizyty panel mówi, że nie ma czego porównać. |
| 37 | Pokryte | Demonstracja O40: oznaczony przykład, oczekująca zgoda i wynik. |
| 38 | Częściowe | Są A, B, notatka i C. Notatka i C są poniżej ekranu, a dolny panel nie przechodzi na „AI at work”. |
| 39 | Częściowe | Są Help, strona rejestru i nakładka (Alt+F). Karty już się nie nakładają, ale paski zakrywają nagłówki paneli, a okienko na środku zasłania treść. |
| 40 | Częściowe | Obrazy testowe obejmują 39 z 41 stanów (bez `datatype` i `morning`). Stan z 2026-12-26: pasuje 0, różni się drobnie 10, różni się 26, celowo inne są 3; zadania w epiku #67. |

[Rejestr Rust](../ui/src/solution/workbench_layout.rs) · [Nawigacja kart](../ui/src/solution/board/workbench_navigation.rs) · [Strony i panele](../ui/src/solution/board/pages.rs) · [Decyzje O27, O33, O35 i O40](OWNER-DECISIONS.md)

## 41 stanów widoku

Porównanie z 2026-12-26, po pracach nad #58–#66: **pasuje 1, różni się drobnie 17, różni się 19, celowo inne są 4, bez obrazu 0**. Obrazy makiety mają 1440 × 900 (`tools/mockup.py shots`), a obrazy okna to zapisane obrazy jego testów (`ui/tests/snapshots/`), przerysowane po ostatnich zmianach. Ocenę wydało wzrokowo trzech agentów, każdy dla trzeciej części stanów. Miara jest surowsza niż wcześniej: brak albo nadmiar jednego przycisku, bloku lub grupy wierszy daje „różni się”.

Poprzednie porównanie z tego samego dnia, sprzed tych prac: pasuje 0, różni się drobnie 10, różni się 26, celowo inne 3, bez obrazu 2. Stany `morning` i `datatype` mają teraz własne obrazy, a testy rysują sytuacje makiety (#58).

| Stan | Obraz okna | Ocena | Najważniejsze różnice | Przyczyna | Zadanie |
|---|---|---|---|---|---|
| `start` | `workbench_start_1440.png` | różni się | „Since you last looked” nie ma listy zmian ani licznika, tylko „No visit or previous read to compare yet”. Details ma dodatkowy blok „Can I rely on this?” i przyciski „Source”, „Setup” zamiast „Show all 5 steps”. | test rysuje inną sytuację | #64 #58 |
| `claim` | `workbench_claim_1440.png` | różni się drobnie | Brakuje wiersza „In plain words” i informacji o ostatnio oglądanym kroku. Pigułka o zmianie tezy przechodzi do drugiego wiersza i nie podaje zakresu kroków. | okno | #62 |
| `hover` | `workbench_hover_1440.png` | różni się drobnie | Karta ma dodatkowy blok „Exact words” i pojawia się przy wierszu drzewa, a nie na stronie pod nagłówkiem. | test rysuje inną sytuację | #62 #58 |
| `problem` | `workbench_needs_attention_1440.png` | różni się | Brakuje przycisków „Download the table” i „What is in this file?”, a przełączniki i kolumny tabeli są inne. „Can I rely on this?” jest zwinięte. | okno | #60 #59 |
| `quickfix` | `workbench_point_actions_1440.png` | różni się | Menu ma 6 działań zamiast 4, w tym dwa wyszarzone, i jest wyższe, więc zasłania wykres. | okno | #60 |
| `peek` | `workbench_peek_1440.png` | różni się | Strona pod kartą ma „Open formula” zamiast „Download the table” i „What is in this file?”, a zamiast listy „Both grids” są dwa przełączniki siatek. W Details „Can I rely on this?” jest zwinięte. | okno | #60 #58 |
| `checks` | `workbench_checks_1440.png` | różni się | W lewym i dolnym panelu nie widać sprawdzeń SYNAPSE ani grupy „Runs (only described)”. Lewy panel ma za to „Full experiment view”, notę o braku bazy i przycisk „Open local checks”, a w jego nagłówku brakuje przycisku uruchomienia. | okno | #61 |
| `history` | `workbench_claim_history_1440.png` | różni się | „Since you last looked” w lewym panelu nie ma listy zmian. Pod wybranym krokiem jest dodatkowy wiersz „State changed”. | test rysuje inną sytuację | #62 #58 |
| `compare` | `workbench_compare_1440.png` | różni się drobnie | Wersja 1 nie ma akapitu o pochodzeniu zakresu, a wiersze „Step” mają dodatkowe znaczki „only described”. | okno | #62 |
| `impact` | `workbench_narrow_impact_1440.png` | celowo inny | To strona z zakładką zamiast okna dialogowego. Strona ma też dwa pola zakresu, których makieta nie ma. | celowo | celowo: zawężanie tezy to strona z zakładką (decyzja D44); reszta #62 |
| `review` | `workbench_review_1440.png` | celowo inny | Ocenę zapisuje się tylko dla lokalnego sprawdzenia, więc kolejka ma jedną sprawę. Poza tym w kolumnie oceny jest dodatkowe pole na imię i akapit o punkcie, a brakuje śródtytułu „Judge this result”. | celowo | celowo: treść pochodzi z lokalnego sprawdzenia; reszta #58 #63 |
| `graph` | `workbench_graph_1440.png` | różni się | Dodatkowy tytuł i przycisk „History of this claim”, a blok historii pod legendą jest poza ekranem. Węzły mapy są ułożone inaczej. | okno | #62 |
| `records` | `workbench_records_1440.png` | celowo inny | Lab testowy nie zapisuje rekordów, więc panel „Records” jest pusty (makieta: „Repository” z listą). Poza tym pigułki nagłówka tezy zajmują dwa wiersze i brakuje „Show all 5 steps”. | celowo | celowo: brak rekordów (zwykłe repozytorium: #33); nazwa #59 |
| `palette` | `workbench_palette_1440.png` | różni się drobnie | Lista kończy się na „Lab overview”, więc nie widać wierszy projektów. Wiersze „Start”, mapy, historii i porównania nie mają znaczków z prawej. | okno | #65 |
| `palette-parts` | `workbench_palette_parts_1440.png` | pasuje | Bez istotnych różnic. | dane labu testowego | #65 |
| `palette-commands` | `workbench_palette_commands_1440.png` | różni się drobnie | Brakuje wiersza „I have seen these changes”. Są za to dodatkowe wiersze pomocy i „Show the log”. | okno | #65 |
| `search` | `workbench_search_1440.png` | różni się drobnie | Pole wyszukiwania stoi nad nagłówkiem „Where is this used?”, a nie pod nim. Jest dodatkowe pole wyboru „Whole solution”. | okno | #65 |
| `decisions` | `workbench_decisions_1440.png` | różni się drobnie | Wiersz o decyzjach podaje tylko liczbę, bez wyliczenia spraw. Pod czterema wierszami makiety zaczyna się dodatkowy blok „Waiting for your decision”. | okno | #61 |
| `tasks` | `workbench_tasks_1440.png` | celowo inny | Lab testowy nie ma zadań, więc panel mówi, że nic nie zapisano. Makieta pokazuje trzy wymyślone. | celowo | celowo: zadań z makiety nie kopiujemy, a tworzenie zadań jest tylko planowane |
| `output` | `workbench_log_1440.png` | różni się drobnie | Jest dodatkowa zakładka „Log”. Wiersze mają kolor odnośników, a pod wierszami „[check]” stoi dodatkowy wiersz o pliku labu. | okno | #61 |
| `morning` | `workbench_morning_1440.png` | różni się | Panel „What changed” nie ma listy zmian, tylko „No previous visit to compare” i wyszarzony przycisk. Tej samej listy brakuje na stronie Start. | test rysuje inną sytuację | #58 #64 |
| `review-reason` | `workbench_review_reason_1440.png` | różni się drobnie | „For and against” nie ma wierszy „came from” i „value” ani odnośnika „Open the page”. W kolumnie oceny jest dodatkowe pole na imię i akapit o punkcie. | okno | #58 |
| `trust` | `workbench_point_trust_1440.png` | różni się | Strona ma „Open formula” zamiast „Download the table” i „What is in this file?” oraz dwa przełączniki siatek zamiast listy „Both grids”. W Details pod pierwszą odpowiedzią stoi dodatkowy przycisk „Show the points”. | okno | #60 #58 |
| `independence` | `workbench_independence_1440.png` | różni się | „What it cannot show” i oba przyciski są poniżej ekranu, bo wyżej stoją dodatkowe linie, w tym „Open run · RUN-041” i ścieżka pliku historii. W Details brakuje znaczka „only described”. | okno | #63 #59 #66 #58 |
| `stale` | `workbench_stale_1440.png` | różni się | Zamiast ostrzeżenia i wypełnionego przycisku jest pole na imię, zapisany rekord i przycisk z obwódką, a wiersze siatek w drzewie nie mają znaku nieaktualności. Strona tezy mówi „No status written down”, bo zmiana danych w teście psuje też plik historii. | okno | #61 #58 |
| `review-scope` | `workbench_review_filled_1440.png` | różni się drobnie | „For and against” nie ma wierszy „came from” i „value” ani odnośnika „Open the page”. W kolumnie oceny jest dodatkowe pole na imię i akapit o punkcie. | okno | #58 |
| `review-raw` | `workbench_review_raw_1440.png` | różni się drobnie | Blok pliku zamiast „Open” ma odcisk pliku i dwie linie. Test przewija stronę, więc linia „waiting for your judgement” jest ucięta u góry. | okno | #63 #58 |
| `review-audit` | `workbench_review_audit_1440.png` | różni się drobnie | Pod dziennikiem jest dodatkowa zwijana linia „Earlier steps and checks (9)”. W kolumnie oceny jest dodatkowe pole na imię i akapit o punkcie. | okno | #63 #58 |
| `help` | `workbench_help_1440.png` | różni się | „On this page” i strona mają 6 części zamiast 2. Słowa nie mają podkreśleń odnośników. | okno | #66 #58 |
| `lab` | `workbench_lab_1440.png` | różni się drobnie | Karty projektów mają dodatkowy wiersz „Over the limit in”, a pod nimi brakuje przycisku o brakującym folderze. „2 projects · 2 folders found” stoi w środku strony, nie z prawej. | okno | #64; celowo: liczby i ostatnie przebiegi na kartach, pytanie bez pogrubienia |
| `project` | `workbench_project_seed_1440.png` | różni się | Pod „How it is tested” są dodatkowe wiersze o eksperymencie i przebiegach. Brakuje „Edit the question and method...”, a źródła nie mają znaków ani opisów. | okno | #64 #58 |
| `project-synapse` | `workbench_project_synapse_1440.png` | różni się | Brakuje pigułki „Made-up test data” i przycisku „Edit the question and method...”. Są dodatkowe wiersze (odnośnik o brakach, „Experiment”), a Details ma inne liczby w „At a glance”. | okno | #64 #58 |
| `folder` | `workbench_folder_1440.png` | różni się drobnie | Pigułki nagłówka tezy zajmują dwa wiersze i nie ma zakresu kroków. W Details „On this computer” i „Also used by” mają wartość pod nazwą. | okno | #59 #62 |
| `files` | `workbench_files_1440.png` | różni się drobnie | Details nie ma wiersza „Columns”. Pigułki nagłówka tezy zajmują dwa wiersze. | okno | #59 #58 |
| `missing` | `workbench_project_unmapped_1440.png` | różni się | Pod stroną stoi dodatkowy wiersz „Experiment” z ramką „Experiment unavailable”. Brakuje „Edit the question and method...”, pigułki „Made-up test data” i miejsca szukania przy folderze w „What it is built from”. | okno | #64 #59 #58 |
| `tree-card` | `workbench_tree_card_1440.png` | różni się drobnie | Karta nie ma zdania prostymi słowami, ma za to dodatkowy wiersz odnośników i jest szersza. | okno | #62 |
| `datatype` | `workbench_datatype_1440.png` | różni się | Zamiast wykresu jest tabela „Data rows” i „Pinned sources”. Brakuje nagłówka „What is in this file” z objaśnieniem i przycisku „Download the table”. | okno | #58 |
| `work` | `workbench_followups_1440.png` | różni się | „On this page” ma 2 pozycje zamiast 4, a A i B to jeden wiersz w „AI at work” zamiast dwóch. Details pokazuje „seed-grid” zamiast nazwy eksperymentu i nie ma przycisku edycji. | okno | #58 #66 |
| `steer` | `workbench_steer_1440.png` | różni się | „On this page” ma 2 pozycje zamiast 4. W „AI at work” A i B to jeden wiersz, a wiersz o C nie ma stanu „planned”. | okno | #66 #58 |
| `framework` | `workbench_framework_1440.png` | różni się | Zamiast jednej tabeli paneli z kolumnami „Follows” i „State” są osobne części „Places” i „Panels”. „On this page” ma inne pozycje, a przycisk „Show it on the window” stoi pod tytułem. | okno | #66 #58 |
| `frames` | `workbench_frames_1440.png` | różni się drobnie | Paski stron i dolnego panelu wymieniają inne konteksty. Doszło okienko „Parts of the window” z przyciskiem „Close”. | okno | #66 |

### Usterki widoczne na obrazach, które nie są różnicą od makiety

- `workbench_point_trust_1440.png`: w tabeli punktów napis „over the limit” jest ucięty z prawej („over the lim”).
- `workbench_narrow_impact_1440.png`, `workbench_datatype_1440.png`: wewnętrzne zapisy „C-017@2” (zakładka i ścieżka) oraz „D-031@1” (drzewo i pasek stanu) są widoczne na ekranie.
- `workbench_log_1440.png`: w ostatnim wierszu dziennika stoi wewnętrzna nazwa „demo / rule-comparison”.
- `workbench_palette_1440.png`, `workbench_checks_1440.png`: na ekranie są wewnętrzne nazwy „seed-grid”, „synapse-budget” i „exp-v1”.
- `workbench_search_1440.png`: drugie linie wierszy w lewym panelu są ucięte wielokropkiem obok znaczków.
- `workbench_checks_1440.png`: pasek stanu liczy dwa przekroczenia, a panel „Checks” pokazuje jedno.
- `workbench_independence_1440.png`, `workbench_review_raw_1440.png`: tekst i nota u dołu strony są przecięte krawędzią dolnego panelu.
- `workbench_state_missing_1440.png`: projekt SYNAPSE bez wskazanego folderu; wewnętrzne słowa „unmapped” (dolna lista) i „Source is not mapped” (Details).
- `workbench_state_stale_1440.png`: podsumowanie w panelu „Checks” to gęsty akapit, powtórzony w dolnej zakładce.
- `workbench_tree_unmapped_1440.png`: drzewo z nieznalezionym folderem; słowo „unmapped” na dole i podwójna linia w Details pod „What stops working”.
- `repo_frame_1440.png`: zwykłe repozytorium rekordów; układ cały, ale Details mówi o „Explorer”, a panel nazywa się „Records”.
- Stany: `workbench_frames_1440.png` ma nagłówek „Needs your decision” przecięty dolną krawędzią; `workbench_project_unmapped_1440.png` ma podwójną linię w Details.

### Różnice zostawione celowo

- Okno pokazuje prawdziwy lab testowy (dwa projekty, kilka tez, jeden punkt czekający na decyzję), a makieta wymyślony: inne nazwy, liczby i zdania, mniej wierszy. Zdań makiety nie kopiujemy.
- Ocenę zapisuje się tylko dla lokalnego sprawdzenia, więc kolejka „To review” ma jedną sprawę.
- Zawężanie tezy to strona z zakładką, a nie okno dialogowe nad stroną (decyzja D44).
- Mapa nie ma zakładek „Other projects” i „Ideas and model”, a historia bloku „Decided before the results were seen”: plik labu nie ma na nie pól.
- Lewy panel nazywa się „Records”, a w makiecie „Repository”; zmiana nazwy czeka na decyzję właściciela.
- Znaczek „only described” zostaje przy statusie i w wierszach, także gdy wiersz przez to się zawija.
- Legenda pod drzewem wymienia „folder missing” tylko wtedy, gdy folderu brakuje; makieta pokazuje ją zawsze.
- Pomoc nie podkreśla słów jako odnośników, bo słowo nie ma strony, którą mogłoby otworzyć.
- Karta „Ready to hand over?” nie ma wiersza o paczce: rdzeń nie tworzy jeszcze paczek.
- Zakładka „AI at work” i strona „Follow-ups” to przykład, tak oznaczony; modelu AI okno nie uruchamia.

## Znane i otwarte

Otwarte prace są od 2026-12-25 w issues repozytorium, nie tutaj:

- Różnice stanów widoku względem makiety: epik #67 i jego dziewięć zadań (#58–#66).
- Nowy wygląd działa tylko dla labu (plik rozwiązania), a zwykłe repozytorium otwiera się w starym oknie: epik #33 i jego dwanaście zadań (#46–#57), analiza w [docs/ONE-WINDOW-SIZING.md](ONE-WINDOW-SIZING.md).
- Trzy pozycje, które stały tu wcześniej, zamknął epik #25: listy Log, Decisions i To do (#34), zakres tezy czytany z pola `covers` (#35), „Where is this used?” dla hipotez i pytań (#36).

## 9 scenariuszy odbiorowych

| Scenariusz | Warunek, który jeszcze trzeba wykazać |
|---|---|
| S-A · Poranek | Wznów stan po ponownym uruchomieniu, otwórz zmiany od wizyty i zapisz ich obejrzenie. |
| S-B · Problem | Wybierz sprawę z jednej z dwóch rodzin, odtwórz przyczynę i pokaż działania możliwe dla niej. |
| S-C · Rewizja | Przejdź z tezy do porównania zakresu, brzmienia, dowodów i skutków zmiany. |
| S-D · Ocena | Przejdź z kolejki przez dane i porównanie do zapisanej oceny o jawnym zakresie, znaczeniu i wyniku. |
| S-E · Przekazanie | Rozpoznaj gotowość konkretnej rewizji i zbuduj paczkę z decyzjami oraz zachowanymi brakami. |
| S-G · Zmiana danych | Na rzeczywistej zmianie pliku w kopii testowej wskaż dotknięte wyniki, sprawdzenia i oceny oraz pokaż ich stare wartości. |
| S-H · Lab | Dokończ przeglądy labu i projektu na danych z potwierdzonymi brakami. Drzewo, Files, Details i Setup mają testy w Rust. |
| S-I · Szkielet | Otwórz stronę rejestru i nałóż opis części okna oraz ich kontekstów na aktualny układ. |
| S-J · Sterowanie | Pokaż oznaczone przykłady A/B i C, notatkę, uzasadnienie i odroczenie bez uruchamiania modelu. |

## 34 komendy

- **Odpowiedniki w odbieranym zakresie** `openSelected`, `peek`, `peekSelected`, `togglePlace`, `enlarge`, `resetLayout`, `fold`, `reveal`. Zasięg otwierania i podglądu wynika z obsługiwanych typów.
- **Częściowe albo rozproszone** `open`, `go`, `close`, `activate`, `split`, `select`, `hover`, `fixSelected`, `findSelected`, `show`, `showParts`, `dialog`, `hide`, `uncover`, `dismiss`, `markSeen`, `viewAsOf`, `toast`, `clearToast`. Przykłady to zamknięcie przypiętej karty, wybór konkretnej sprawy, zamykanie warstw w jednym porządku, komunikaty w stopce i odtworzenie kontekstu wszystkich paneli.
- **Brak docelowej obsługi Workbench** `offerFixes` z menu dla konkretnej sprawy oraz `steer` w scenariuszu przykładowym.
- **Sterowanie przykładem makiety** `setFolders`, `useData`, `deferReview`, `showStage`, `simulate`. Utrata folderu i zmiana danych mają w Rust korzystać z rzeczywistego odczytu. Przełączanie etapów pracy AI i przykładowe odroczenie należą do demonstracji O40.

## 9 pozycji oznaczonych jako planowane

1. **Publikacja z przypisami do rekordów.** Brakuje karty i połączeń ze źródłami.
2. **Zadanie pytania.** Setup umie zmienić deklarację pytania eksperymentu w manifeście. Pozostaje samodzielna akcja z projektu i ślad.
3. **Dodanie tezy.** Jest Draft claim. Pozostaje standardowa akcja z projektu i domknięcie ścieżki od szkicu do przypiętej tezy.
4. **Zaplanowanie eksperymentu.** Setup umie dodać deklarację. Pozostaje formularz w kontekście projektu albo tezy.
5. **Uruchomienie eksperymentu.** Pozostaje polecenie wykonania eksperymentu i powiązanie przebiegu, wejść oraz wyniku. Lokalne sprawdzenie próbki ma odrębną ścieżkę.
6. **Oznaczenie uszkodzonego pomiaru.** Pozostaje zapis stanu z powodem i wpływem na późniejszy odczyt lub ocenę.
7. **Zmiana progu po wyniku.** Pozostaje jawne utworzenie nowej rewizji z powodem i porównaniem do wyniku przeliczonego na poprzednim progu.
8. **Zapis decyzji z karty.** Są lokalne decyzje związane ze sprawdzeniami. Pozostaje wspólna akcja przypięta do dowolnej obsługiwanej sprawy lub rewizji.
9. **Zatrzymanie kierunku.** Pozostaje decyzja o stanie kierunku wraz z powodem i widocznym śladem.

## Kolejność wdrażania

1. **16–18 i 36.** Wznowienie, przeglądy labu i projektu oraz wspólna podstawa zmian od wizyty. Zaczynać od istniejących zapisów wizyt, rejestracji, przypięć i nawigacji.
2. **19–24 i 26–30.** Połączyć dokładne obiekty badawcze, historię, porównania, dowody i nieaktualność w tych samych kartach. O35 podjąć jako osobną zmianę kontraktu danych.
3. **31–35.** Spiąć sprawy, wyniki, oceny i przekazania w jeden przebieg oparty na istniejących lokalnych rejestrach.
4. **37–40.** Dokończyć demonstrację O40, pomoc i stronę rejestru. Odbierać scenariusze przy każdej iteracji.

## Weryfikacja audytu

- 2026-12-26: stany widoku porównano dwa razy, przed pracami nad #58–#66 (dwóch czytających) i po nich (trzech czytających, każdy obraz obejrzany od nowa); scenariuszy, komend i pozycji planowanych nie sprawdzano ponownie.
- Pełne testy z porównaniem obrazów: 1160 zaliczonych, 22 pominięte, 1 różnica obrazu `stale`, przyjęta: wróciło oznaczenie zmyślonych danych.
- Clippy z `-D warnings` nie zgłasza uwag.
- Scenariuszy, komend i pozycji planowanych nie sprawdzano ponownie; ich opis pochodzi z poprzedniego audytu.
