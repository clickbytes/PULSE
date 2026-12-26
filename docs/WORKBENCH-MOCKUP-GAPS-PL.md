# Braki Rust wobec makiety Workbench v2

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

Porównanie z 2026-12-26: **pasuje 0, różni się drobnie 10, różni się 26, celowo inne są 3, bez obrazu 2**. Makietę narysowano od nowa w 1440 × 900 (`tools/mockup.py shots`), obrazy okna pochodzą z zapisanych obrazów jego testów (`ui/tests/snapshots/`), a ocenę wzrokowo wydało dwóch agentów, każdy dla połowy stanów. Ocena jest surowsza niż poprzednio: stan pasuje dopiero, gdy widać te same części w tych samych miejscach.

Cztery stany, które 2026-12-25 pasowały (`folder`, `help`, `lab`, `tree-card`), są teraz „różni się drobnie” z powodu surowszej miary, a nie regresji.

| Stan | Obraz okna | Ocena | Najważniejsze różnice | Przyczyna | Zadanie |
|---|---|---|---|---|---|
| `start` | `workbench_start_1440.png` | różni się | Start mówi o labie zamiast projektu i nie pokazuje otwartych stron. Details pokazuje lab zamiast tezy. | okno | #64 #58 |
| `claim` | `workbench_claim_1440.png` | różni się drobnie | Kod tezy stoi z prawej, a wiersze „Why” mają inne znaki. „On this page” ma 8 pozycji zamiast 6. | okno | #62 |
| `hover` | `workbench_hover_1440.png` | różni się drobnie | Tytuł karty jest ucięty, a karta dwa razy wyższa. W tle test ukrywa dolny panel i przewija stronę. | okno | #62 #58 |
| `problem` | `workbench_needs_attention_1440.png` | różni się | Brakuje tabeli punktów i narzędzi w nagłówku. Details punktu nie ma zdania, wartości ani wersji. | okno | #60 #59 |
| `quickfix` | `workbench_point_actions_1440.png` | różni się | Menu ma 10 działań zamiast 4 i zasłania stronę. Decyzje nie stoją na początku. | okno | #60 |
| `peek` | `workbench_peek_1440.png` | różni się | Tytuł jest techniczny i powtórzony, a karta zasłania stronę. Details pokazuje tezę zamiast punktu. | okno | #60 #58 |
| `checks` | `workbench_checks_1440.png` | różni się | Brakuje SYNAPSE, wersji i opisanych przebiegów. Dolna lista ma inne wiersze i podział liczników. | okno | #61 |
| `history` | `workbench_claim_history_1440.png` | różni się | Żaden obraz nie pokazuje razem strony i panelu „What changed”. Brakuje dwóch bloków wersji i zaznaczonego kroku. | okno | #62 #58 |
| `compare` | `workbench_compare_1440.png` | różni się drobnie | Brakuje znaczków pochodzenia, a nagłówki kolumn i „On this page” są inne. | okno | #62 |
| `impact` | `workbench_narrow_impact_1440.png` | różni się | To cała strona zamiast okna dialogowego. Zamiast wierszy ze znakami są akapity i karty. | okno | #62 |
| `review` | `workbench_review_1440.png` | celowo inny | Ocenę zapisuje się tylko dla lokalnego sprawdzenia, więc kolejka ma jedną sprawę. Poza tym: Details pokazuje projekt, a „For and against” jest poniżej ekranu. | celowo | celowo: treść pochodzi z lokalnego sprawdzenia; reszta #58 #63 |
| `graph` | `workbench_graph_1440.png` | różni się | Brakuje filtrów, a nagłówek spycha legendę i historię pod ekran. Układ mapy jest inny. | okno | #62 |
| `records` | `workbench_records_1440.png` | celowo inny | Lab testowy nie zapisuje rekordów. Panel nazywa się „Records” zamiast „Repository”. | celowo | celowo: brak rekordów (zwykłe repozytorium: #33); nazwa #59 |
| `palette` | `workbench_palette_1440.png` | różni się drobnie | Bliźniacze wiersze nie mają nazwy projektu. Lista urywa się przed stronami. | okno | #65 |
| `palette-parts` | `workbench_palette_parts_1440.png` | różni się drobnie | „@” widać dwa razy i brakuje „part of”. Zestaw części jest inny. | okno | #65 |
| `palette-commands` | `workbench_palette_commands_1440.png` | różni się | Nazwy komend są techniczne, bez objaśnień i własnych znaków. Część wpisów jest podwójna. | okno | #65 |
| `search` | `workbench_search_1440.png` | różni się drobnie | Grupa „Checks” jest poniżej ekranu przez długie wiersze. Dwa wiersze mają inne znaki. | okno | #65 |
| `decisions` | `workbench_decisions_1440.png` | różni się | Brakuje wierszy z wyjaśnieniem i linii z liczbą. Luki i zawartość paczki są poniżej ekranu. | okno | #61 |
| `tasks` | `workbench_tasks_1440.png` | celowo inny | Lab testowy nie ma zadań. Makieta pokazuje trzy wymyślone. | celowo | celowo: zadań z makiety nie kopiujemy, a tworzenie zadań jest tylko planowane |
| `output` | `workbench_log_1440.png` | różni się | Dodatkowa zakładka i noty spychają wiersze [check] pod ekran. Wiersze niosą sumy kontrolne. | okno | #61 |
| `morning` | brak | bez obrazu | Żaden test nie rysuje strony Start razem z panelem „What changed”. | test rysuje inną sytuację | #58 #64 |
| `review-reason` | `workbench_review_reason_1440.png` | różni się | Otwarty dolny panel i przewinięta strona zasłaniają formularz. Details pokazuje projekt. | test rysuje inną sytuację | #58 |
| `trust` | `workbench_point_trust_1440.png` | różni się | Brakuje narzędzi i nagłówka tabeli. „About this item” jest rozwinięte. | okno | #60 #58 |
| `independence` | `workbench_independence_1440.png` | różni się | Nagłówek pokazuje kody i ścieżkę, a pochodzenie to przyciski. Sekcja „Can I rely on this?” jest zwinięta. | okno | #63 #59 #66 #58 |
| `stale` | `workbench_stale_1440.png` | różni się | Drzewo i pasek stanu nie mówią o nieaktualności i nie ma „Check again”. Zmiana danych w teście psuje też plik historii. | okno | #61 #58 |
| `review-scope` | `workbench_review_filled_1440.png` | różni się | Otwarty dolny panel zasłania przyciski oceny. Details pokazuje projekt. | test rysuje inną sytuację | #58 |
| `review-raw` | `workbench_review_raw_1440.png` | różni się | Dodatkowe bloki spychają wiersz S013 pod ekran. Nie ma nagłówka listy z liczbą. | okno | #63 #58 |
| `review-audit` | `workbench_review_audit_1440.png` | różni się | Dziennik zaczyna od najstarszych kroków, więc braku oceny nie widać. Nie ma pigułek ani nagłówka. | okno | #63 #58 |
| `help` | `workbench_help_1440.png` | różni się drobnie | „On this page” ma 6 pozycji zamiast 2, a słowa nie są odnośnikami. Details pokazuje projekt. | okno | #66 #58 |
| `lab` | `workbench_lab_1440.png` | różni się drobnie | Karty projektów mają dwa wiersze więcej. W Details brakuje pliku labu. | okno | #64; celowo: pytanie bez pogrubienia |
| `project` | `workbench_project_seed_1440.png` | różni się | Otwarty dolny panel zasłania dwie sekcje. Pigułki i Details są ułożone inaczej. | okno | #64 #58 |
| `project-synapse` | `workbench_project_synapse_1440.png` | różni się | Brakuje pigułek i sekcji „What the data says”. SEED jest rozwinięty, a dolny panel otwarty. | okno | #64 #58 |
| `folder` | `workbench_folder_1440.png` | różni się drobnie | Details nie ma nazwy ani zdania i ma dodatkowy przycisk „Peek”. „On this page” ma więcej pozycji. | okno | #59 #62 |
| `files` | `workbench_files_1440.png` | różni się | Folder nazywa się „SEED”, nieużywany plik nie ma oznaczenia, a Details pokazuje techniczne linie. SYNAPSE jest zwinięty. | okno | #59 #58 |
| `missing` | `workbench_project_unmapped_1440.png` | różni się | Brakuje „What is claimed” i pomocy w znalezieniu folderu. Test nie wybiera folderu i nie odtwarza jego zniknięcia. | okno | #64 #59 #58 |
| `tree-card` | `workbench_tree_card_1440.png` | różni się drobnie | Karta jest dwa razy wyższa. Wiersz o decyzji to mała pigułka. | okno | #62 |
| `datatype` | brak | bez obrazu | Żaden test nie rysuje tego stanu, a lab demo nie deklaruje typów danych. | test rysuje inną sytuację | #58 |
| `work` | `workbench_followups_1440.png` | różni się | „AI at work” nie jest na wierzchu i EXP-03 nie jest wybrany. Tytuł i układ kolumn są inne. | test rysuje inną sytuację | #58 #66 |
| `steer` | `workbench_steer_1440.png` | różni się | Notatka stoi pod eksperymentami i nie widać C. Dolny panel pokazuje „Needs attention”. | okno | #66 #58 |
| `framework` | `workbench_framework_1440.png` | różni się | Konteksty nie mają ramek i brakuje „On this page”. Otwarty dolny panel zasłania tabelę. | okno | #66 #58 |
| `frames` | `workbench_frames_1440.png` | różni się | Paski zakrywają nagłówki paneli, a okienko na środku zasłania treść. | okno | #66 |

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

- 2026-12-26: stany widoku porównano ponownie (makieta narysowana od nowa w 1440 × 900, zapisane obrazy testów okna, ocena wzrokowa dwóch czytających); scenariuszy, komend i pozycji planowanych nie sprawdzano ponownie.
- Pełne testy z porównaniem obrazów: 1160 zaliczonych, 22 pominięte, 1 różnica obrazu `stale`, przyjęta: wróciło oznaczenie zmyślonych danych.
- Clippy z `-D warnings` nie zgłasza uwag.
- Scenariuszy, komend i pozycji planowanych nie sprawdzano ponownie; ich opis pochodzi z poprzedniego audytu.
