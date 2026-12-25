# Braki Rust wobec makiety Workbench v2

Audyt z 2026-12-25 porównuje kod `pulse-ui` po scaleniu nowego wyglądu z makietą w tym samym katalogu roboczym. Zakres obejmuje 40 pozycji roadmapy, 41 stanów widoku, 9 scenariuszy i 34 komendy. Liczby odnoszą się do różnych poziomów opisu. Jeden brak może występować w kilku stanach lub scenariuszach. Porównanie dotyczy funkcji, danych, nawigacji i rozmieszczenia elementów. Odbiór pikselowy całej makiety pozostaje osobną bramką.

Tabele punktów i stanów opisują stan z 2026-12-25.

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
| 40 | Częściowe | Obrazy testowe obejmują 40 z 41 stanów (bez datatype). Pasują 4, celowo inne są 3, różni się 33, w tym 10 w drobnych sprawach. |

[Rejestr Rust](../ui/src/solution/workbench_layout.rs) · [Nawigacja kart](../ui/src/solution/board/workbench_navigation.rs) · [Strony i panele](../ui/src/solution/board/pages.rs) · [Decyzje O27, O33, O35 i O40](OWNER-DECISIONS.md)

## 41 stanów widoku

Wynik porównania obrazów: **pasują 4, celowo inne są 3, różni się 33, bez obrazu 1**.

| Stany makiety | Różnica do zamknięcia |
|---|---|
| `folder`, `help`, `lab`, `tree-card` | Pasują. |
| `records`, `review`, `tasks` | Celowo inne. Lab demo nie ma rekordów ani zadań, a ocenę zapisuje się tylko dla lokalnego sprawdzenia. |
| `datatype` | Bez obrazu: lab demo nie deklaruje typów danych. |
| `start`, `morning` | Start mówi o labie zamiast projektu. `morning` nie ma w środku strony Start. |
| `project`, `project-synapse`, `missing` | Drobne: zasłonięta dalsza część strony, brak pigułek lub sekcji „What is claimed”. |
| `claim`, `compare`, `impact`, `history` | `claim` ma inne wiersze „Why”. W `compare` brak znaczków pochodzenia. `impact` jest kartą zamiast okna. `history` nie ma listy wersji po lewej. |
| `hover`, `peek` | Karta najechania ma ucięty tytuł i sięga poza okno. Podgląd ma techniczny tytuł „C-017@2”. |
| `files` | Drobne: nazwa folderu i brak „not used”. |
| `palette`, `palette-parts`, `palette-commands`, `search` | Paleta pokazuje typy stron, nie rzeczy. Części strony i komendy różnią się nazwami i zestawem. W `search` brak grupy „Checks”. |
| `problem`, `quickfix`, `checks`, `stale` | Sprawy i działania są. `checks` ma inny układ. `quickfix` ma dłuższe menu. `stale` pokazuje pomiary zamiast tezy. |
| `review-reason`, `review-scope`, `review-raw`, `review-audit` | Część formularza, „For and against” lub dalsze wiersze danych i dziennika są poniżej ekranu. |
| `trust`, `independence` | Brak części narzędzi tabeli; pochodzenie wyniku jako przyciski. |
| `graph` | Brak filtrów, legendy, eksperymentu, hipotezy i historii. |
| `decisions`, `output` | Inny układ wierszy; zawartość paczki i wiersze [check] są poniżej ekranu. |
| `work`, `steer` | Dolny panel nie pokazuje „AI at work”; notatka i C są poniżej ekranu. |
| `framework`, `frames` | Konteksty bez ramek. Paski nakładki zakrywają nagłówki. |

## Znane i otwarte

- Panele Log, Decisions i Tasks budują listy od nowa w każdej klatce.
- Program zgaduje, czy zakres tezy jest przedziałem, po słowie „point”.
- Nowy wygląd działa tylko dla labu (plik rozwiązania). Zwykłe repozytorium otwiera się w starym oknie.
- „Where is this used?” nie rozpoznaje H-03 ani identyfikatorów pytań.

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

- Stan z 2026-12-25 po ostatnim scaleniu: obrazy 1440 × 900 zestawione z makietą (przebieg z 10:40). Ocena jest wzrokowa, nie pikselowa, i surowsza niż poprzednia.
- Pełne testy z porównaniem obrazów: 1160 zaliczonych, 22 pominięte, 1 różnica obrazu `stale`, przyjęta: wróciło oznaczenie zmyślonych danych.
- Clippy z `-D warnings` nie zgłasza uwag.
- Scenariuszy, komend i pozycji planowanych nie sprawdzano ponownie; ich opis pochodzi z poprzedniego audytu.
