# Workbench v2 w Rust

**Otwarte prace** są w [issues](https://github.com/clickbytes/PULSE/issues), nie w tym pliku: m.in. epik #67 (różnice między oknem a stanami makiety), epik #33 (zwykłe repozytorium w nowym oknie) i #76 (czytelny motyw i wzór strony). Numerowane listy niżej to plan prac w zapisanym brzmieniu.

Makieta zawiera 41 stanów widoku i 9 scenariuszy. Poniżej jest 40 prac wdrożeniowych i 9 pozycji planowanych.

[Audyt pokrycia makiety w Rust](docs/WORKBENCH-MOCKUP-GAPS-PL.md) zawiera status każdej pozycji, różnice w poszczególnych stanach, przebiegi odbiorowe i luki w komendach.

### Wygląd i układ według makiety (2026-12-25)

- **Zrobione.** Wspólne części wyglądu (`ui/src/solution/look`) i nowa rama okna; strony, panele i menu „More” korzystają z nich.
- **Naprawione.** Tekst w pustym panelu Records, 8 kroków w Files, paski nakładki bez nakładania, całe nazwy zakładek, podwójny wpis w palecie, znak F-057, Details historii, „Where is this used?” w Find, wiersze podglądu, wąskie okno, liczenie nieaktualnych sprawdzeń, oznaczenie zmyślonych danych także po zmianie pliku danych.
- **Porównanie obrazów.** Z 41 stanów: 4 pasują, 3 są celowo inne, 33 się różnią (10 w drobnych sprawach), 1 bez obrazu. Pełna lista: [audyt](docs/WORKBENCH-MOCKUP-GAPS-PL.md).
- **Testy.** Pełny przebieg z porównaniem obrazów: 1160 zaliczonych, 22 pominięte, 1 różnica obrazu `stale` (wróciło oznaczenie „Made-up test data”), przyjęta jako nowy wzorzec. Clippy z `-D warnings` bez uwag.
- **Dalszy plan.** Przyczyny różnic w układzie, pomiary i etapy: [analiza układu](docs/PLAN-LAYOUT-WORKBENCH-PL.md).
- **Układ, etapy 0 i 1 (2026-12-25).** Obrazy testowe są bez ramki 8 px i zgadzają się co do piksela z prawdziwym oknem. `tools/layout_compare.py` mierzy położenie paneli i wierszy w makiecie i w programie. Panele Lab, Details i Needs attention mają wcięcia z CSS makiety, boki mają stałe 300 i 320 px, dolny panel 230 px. Z 234 mierzonych miejsc o więcej niż 2 px różnią się 2 (celowo: dwa rzędy kart przy 1200 px); przed zmianą 115.
- **Układ, etapy 2–4 w części (2026-12-25).** Znaki rodzajów z makiety (15 rysunków, `icons::of`). Drzewo rozwija tylko projekt otwartej strony, zaznacza jej wiersz i buduje tylko wiersze w widoku, bez stron po 32. Strona tezy idzie w kolejności makiety, z kodem na końcu paska. Mapa ma słowa na strzałkach i legendę. Paleta zaczyna od rzeczy, a polecenia idą w kolejności makiety. Nagłówek Details ma narzędzia „otwórz”, „podgląd” i „użycia”. „Can I rely on this?” jest zwinięte w Details. Checks to drzewo po jednym wierszu, a Check results to wiersze zamiast tabeli. Pozostałe panele mają wcięcia z CSS makiety. Testy okna z rysowaniem obrazów: 844 zaliczone, 0 niezaliczonych, 11 pominiętych. Karty Start i teza zaraz po starcie, strona pomiarów i mapa doszły w epiku #25 (niżej). Stan punkt po punkcie: [analiza układu](docs/PLAN-LAYOUT-WORKBENCH-PL.md) §4.
- **Epik #25, okno badań (2026-12-25).** Dziesięć zadań (#26–#32, #34–#36) w jednej gałęzi. Lab bez zapisanego stanu otwiera karty Start i pierwszej tezy, z tezą na wierzchu. Start ma kartę „Recent” z ostatnio otwartymi stronami tego labu. Pomiary są kartą z tytułem, jednym rzędem narzędzi, wykresem i tabelą widoczną od razu; zbiór danych ma jedną kartę, a kliknięcie punktu na niej zostaje. Zbiór danych otwarty z palety albo z drzewa od razu pokazuje wartości. Oś wykresu bierze wielkość i jednostkę z opisu danych (lab radiowęglowy: lata), D49. Mapa pokazuje eksperyment i hipotezę i ma przełącznik „Direct neighbours only”. „Where is this used?” znajduje hipotezy i pytania. Przebiegi, wyniki i zbiory danych mogą mieć nazwy w pliku labu, D47. To, czy teza mówi o przedziale, czy o punktach, czyta się z pola `covers`, a nie ze słów, D48; lab SEED nie ma tego pola, więc stracił jeden wiersz w Needs attention. Listy Log, Decisions i To do są trzymane między klatkami.
- **Sprawdzenie po epiku #25.** Pełny przebieg obu pakietów bez przerysowania obrazów: 1285 zaliczonych, 0 niezaliczonych, 22 pominięte. Wszystkie 50 obrazów okna przerysowane i obejrzane. Clippy z `-D warnings` i `cargo fmt --check` bez uwag, `tools/verify.py` PASS. `tools/layout_compare.py`: 2 z 234 miejsc różnią się o więcej niż 2 px (dwa rzędy kart dolnego panelu przy 1200 px, celowo), a miejsc, których nie da się porównać, jest 0 (przedtem 21). Dwa obrazy zależą od checkoutu (#41): obraz folderu pasuje w checkoucie w zwykłym miejscu repozytorium, obraz dziennika w checkoucie z plikami w LF.
- **Poprawki po epiku #25 (2026-12-26).** Po „Check again” karty, których rzecz nadal jest w plikach, zostają w swojej kolejności z tą samą kartą na wierzchu; kartę, której rzecz zniknęła, okno zamyka i wymienia w jednym wierszu (#38). Karta porównania zamyka się zawsze, bo jej wynik pochodzi z poprzedniego odczytu. Węzeł mapy bez strony i linia do niego są szare, nie przyjmują kliknięcia ani fokusu i mówią dlaczego po najechaniu; węzły ze stroną mają kursor dłoni (#39). Po „Show later corrections” okno otwiera stronę z dziennikiem, także gdy na wierzchu jest karta, a Wstecz wraca do niej (#40). Dwa obrazy okna nie zależą już od checkoutu (#41), a sprawdzenia uruchamia jedno polecenie, `python tools/ci.py` (#43).
- **Stany makiety ponownie (2026-12-26, #45).** Makieta narysowana od nowa i zestawiona z obrazami testów okna, oceniona surowiej niż dzień wcześniej: z 41 stanów pasuje 0, drobnie różni się 10, różni się 26, celowo inne są 3, bez obrazu 2. Ze 157 różnic 110 jest w oknie, 34 w teście rysującym obraz (pokazuje inną sytuację niż makieta), 10 w danych labu testowego, 3 są celowe. Stan po stanie: [audyt](docs/WORKBENCH-MOCKUP-GAPS-PL.md).
- Inwentarz starego okna: [analiza](docs/ONE-WINDOW-SIZING.md), 92 funkcje, z tego 68 do przeniesienia, 19 już jest, 5 do porzucenia.

### Batch 1 · Przegląd laboratorium i projektu

- **17 · Laboratorium.** Start prowadzi do listy projektów z pytaniami, licznikami, ostatnimi przebiegami w zadeklarowanej kolejności, przekroczeniami progów oraz odsyłaczami do niedostępnych źródeł.
- **18 · Projekt.** Przegląd łączy zadeklarowane pytania, tezy, formuły, eksperymenty, przebiegi, dane i wyniki. Decyzje są pokazywane jako przypięte rekordy projektu.
- **30–31 · Aktualność źródeł.** Przeglądy i Szczegóły pokazują dostępność źródeł oraz zarejestrowane zmiany. Panel problemów prowadzi do konkretnego powiązania katalogu. Zmiana źródła wskazuje materiał do sprawdzenia. Ocena aktualności konkretnego wniosku wymaga osobnego dowodu.
- **36 · Zmiany od wizyty.** Panel grupuje udokumentowane zmiany według projektu i prowadzi do dostępnych źródeł. „Widziałem te zmiany” zapisuje podstawę porównania po pełnym odczycie z aktywnym zapisem stanu. Start, drzewo, pasek ikon i stopka korzystają z tej samej podstawy.
- **Odbiór headless na Windows.** Przejście od Start przez przeglądy labu i projektu do wyniku F-057, przebiegu RUN-041 i próbki S013. Odczyt zmienionego pliku, powrót z fokusem, potwierdzenie wizyty i ponowne otwarcie sprawdzono przy szerokościach 1440 i 560.

### Wdrożenie punktów 16, 21, 25, 37 i 38

- **16 · Start i wznowienie.** Po uruchomieniu bez jawnego celu Workbench otwiera ponownie ostatnie aktywne rozwiązanie i odtwarza kartę, projekt oraz zaznaczenie po sprawdzeniu przypięć. Start pokazuje zmiany i podstawę porównania. Wznowienie porównania odczytuje to samo przypięte archiwum w tle. Brak pliku lub zmiana jego tożsamości kieruje do Start z powodem.
- **21 · Formuła.** Karta dla każdej dostępnej reguły eksperymentu pokazuje parametry, jednostki, założenia, przypięty kontrakt i zbiór danych oraz odsyłacze do tezy i pomiarów.
- **25 · Opis danych O35.** Jawny plik `.data.json` powiązany z przypiętym CSV udostępnia kolumny, typy, jednostki, kształt i diagnostykę w By topic, Files i ostrzeżeniach przy pomiarach. Inne zadeklarowane formaty pokazują stan dostępności.
- **37–38 · O40.** Panel AI at work, Follow-ups i Steer pokazują przykładową pracę, porównanie A/B, notatkę, następny krok C i odroczenie z powodem. Stan demonstracji należy do sesji okna.
- **Weryfikacja na Windows.** Przeszło 489 testów UI z funkcją `snapshots`, 15 testów schematu i źródeł oraz 43 testy struktury makiety. Przebieg UI pozostawił 11 testów oznaczonych jako ignorowane. Zaktualizowano pięć obrazów Workbench po dodaniu Start i panelu pracy.
- **Następny odbiór.** Na reprezentatywnym rozwiązaniu sprawdzić wznowienie niezmienionej karty oraz powrót do Start po zmianie przypięcia. W projekcie z opisanym CSV otworzyć schemat z Files i By topic, a wynik porównać z deklaracją, także po wskazaniu tego samego źródła w dwóch projektach.

Punkt wyjścia to odczyt ścieżki SEED → C-017@2 → F-057 → RUN-041 → fine / S013 oraz Research → Records → Wstecz dla przypiętego rekordu Git. Istnieją też wyszukiwanie, graf, porównanie dokumentów, lokalne sprawdzenia, oceny i przekazania.

## 1–8. Wspólne okno i nawigacja

1. **Jedno okno dla Research i Records.** Otworzyć rekord w tym samym obszarze kart co teza, wynik i dane.
2. **Wspólny stan okna.** Uporządkować stan programu, labu, projektu, strony i zaznaczenia. Przełączenie projektu przywraca jego kontekst.
3. **Rejestr paneli i stron.** Z jednego miejsca określać dostępność, położenie i komendę otwarcia.
4. **Układ paneli.** Podpiąć pasek ikon, panele po lewej, prawej i na dole, powiększanie, ukrywanie, przywracanie układu i pasek stanu labu.
5. **Karty i dwie strony obok siebie.** Uogólnić otwieranie, aktywowanie, zamykanie i dzielenie obszaru roboczego.
6. **Wstecz, Dalej i fokus.** Rozszerzyć powrót ze ścieżek SEED i Records na graf, porównania, przeglądy i pozostałe karty.
7. **Paleta i skróty.** Połączyć szukanie stron, uruchamianie komend, szybki podgląd, wyszukiwanie użyć i akcje na problemie.
8. **Wspólny wygląd i język.** Stosować wspólne wiersze, etykiety, dymki, komunikaty, ustawienia wyglądu i terminologię PL/EN.

[Szkielet okna](docs/UI-FRAMEWORK-PL.md) · [Komendy](design/mockup/workbench/commands.json)

### Odbiór iteracji 1–8

- **Integracja.** Research i Records korzystają ze wspólnego obszaru kart. Rekord otwiera tekst ze wskazanego źródła i rewizji, a klasyczny inspektor Git pozostaje osobną akcją. Karta próbki zachowuje powiązanie z deklarowanym przebiegiem.
- **Stan i układ.** Kontekst otwartych projektów jest odtwarzany w sesji labu. Preferencje paneli są zapisywane dla pary lab i rozwiązanie. Druga strona ma własne przejścia Wstecz i Dalej. W wąskim widoku akcja podziału wskazuje ograniczenie szerokości.
- **Przegląd niezależny.** Testy obejmują powrót z Records z fokusem, odtworzenie tezy po przełączeniu projektu, wyszukanie dokładnej tezy, wyniku i przebiegu, kartę próbki podczas zmiany widoku, niezależną nawigację drugiej strony, dokładne użycia tezy i sterowanie panelami.
- **Wynik testów na Windows.** `rtk cargo test -p pulse-ui --features snapshots --no-fail-fast` zaliczył 432 testy, 11 pozostało oznaczonych jako ignorowane. Zestaw `--test workbench_navigation` zaliczył 7 testów. Dwa obrazy Research w rozdzielczości 1440 × 900 zaktualizowano ze względu na nowy pasek paneli, karty i stopkę labu.
- **Bramka następnego odbioru.** Sprawdzić tę samą nawigację na danych właściciela, a następnie rozszerzyć drzewo i Details zgodnie z punktami 9–15. Kontrolki sprawdzeń i dziennik zdarzeń rozwijają punkty 31–36. Pełny widok opisu konstrukcji okna należy do punktu 39.

[Testy interakcji](ui/tests/workbench_navigation.rs)

## 9–15. Drzewo, pliki i Details

9. **Drzewo labu.** Nagłówek labu, niezależnie rozwijane projekty i zwijanie gałęzi.
10. **By topic.** Pytania, tezy, eksperymenty, przebiegi, dane, wyniki i decyzje w jednym drzewie projektu.
11. **Files.** Pliki, foldery i źródła repozytoriów z przejściem do właściwego dokumentu.
12. **Foldery i referencje.** Rola, ścieżka, dostępność oraz lista korzystających projektów.
13. **Krótkie nazwy i podgląd wiersza.** Tytuł, identyfikator i opis dostępny myszą i z klawiatury.
14. **Details dla wszystkich rodzajów obiektów.** Stan, podsumowanie, relacje i pochodzenie.
15. **Akcje z drzewa i Details.** Otwórz, podejrzyj, pokaż użycia, przejdź do źródła lub do edycji konfiguracji.

[Specyfikacja drzewa](docs/EXPLORER-PL.md) · [Kontekst iteracji 9–15](docs/PLAN-WORKBENCH-TREE-PL.md) · [Pakiet implementacyjny dla agentów](docs/IMPLEMENTATION-WORKBENCH-TREE-PL.md) · [Przebieg i odbiór](docs/WORKBENCH-TREE-ITERATION-PL.md)

### Odbiór iteracji 9–15

- **Drzewo i nawigacja.** Lab, By topic i Files działają także dla rozwiązań bez deklarowanej historii. Oba tryby mają własny filtr i rozwinięcia. Zaznaczenie aktualizuje Details, a Enter, dwuklik lub Otwórz uruchamiają tę samą nawigację. Historia zachowuje tryb i ścieżkę wystąpienia. Reveal rozwija drogę do otwartej strony, a Ctrl+K prowadzi do Find i pozwala wrócić do fokusu drzewa.
- **Źródła i wnioski.** Files pokazuje przypięte ścieżki z receipt w obrębie zamontowanych zakresów. Details rozróżnia status odczytu, role, współużycie folderu, znane relacje i pochodzenie. Karty Records, wyniku, przebiegu, historii i danych otwierają dokładny cel. Ponowny odczyt informuje o braku dotychczasowego przypięcia.
- **Granice danych.** Dostępność podfolderu bez wpisów w receipt ma stan nieustalony. Znaki stanu pokazują potwierdzoną niedostępność źródła lub przeliczone przekroczenie. Status decyzji i zmiany od wizyty wymagają własnego powiązania z istniejącymi danymi. Tytuły i opisy pochodzą z treści już dostępnych w manifeście, kontrakcie i dokumentach.
- **Weryfikacja na Windows.** Zaliczone 456 testów UI w zwykłym przebiegu, 477 z funkcją `snapshots` i 11 testów odczytu oraz odtwarzania źródeł. Odbiór drzewa obejmuje 18 scenariuszy interakcji. Trzy nowe obrazy dokumentują By topic, Files i brak mapowania źródła. Dwa wcześniejsze obrazy SEED pokazują nowy układ drzewa i Details.
- **Następny odbiór.** Przejść ścieżkę 9–15 na reprezentatywnym rozwiązaniu właściciela, a następnie rozpocząć strony badawcze od wznowienia pracy i przeglądu labu w punktach 16–17.

## 16–24. Strony badawcze

16. **Start i wznowienie pracy.** Ostatnie miejsce pracy i zmiany od wizyty.
17. **Przegląd labu.** Projekty, pytania, stan i brakujące źródła.
18. **Przegląd projektu.** Łańcuch od pytania przez dane i wyniki do otwartych decyzji.
19. **Pełna karta tezy.** Zakres, rewizja, argumenty za i przeciw, status oraz odsyłacze do historii, przeglądu i zmiany brzmienia.
20. **Strony rekordów badawczych.** Uogólnione karty wyniku i przebiegu, pytanie, eksperyment i hipoteza.
21. **Formuła lub model.** Reguła, parametry, jednostki, źródło i użycia.
22. **Historia jako karta.** Rewizje, kamienie milowe i przejście do wcześniejszego stanu.
23. **Porównanie jako karta.** Zmiany zakresu, brzmienia i dowodów wraz z przejściem do skutków.
24. **Strona pomiarów.** Wykres, tabela, wspólny wybór punktu, warstwy widoków, pokrycie, próg i źródło.

[Widoki SEED](docs/PLAN-SEED-UI-PL.md)

## 25–30. Dane, powiązania i pochodzenie

25. **Dane opisane przez projekt.** Opis kolumn, typów i jednostek według O35.
26. **Graf jako karta.** Graf i tabela relacji z filtrowaniem i przejściem do węzła.
27. **Szukanie i użycia.** Powiązanie wyszukiwania z listą użyć zaznaczonej rzeczy, także między projektami.
28. **Typy powiązań w całym łańcuchu.** Pokazać relacje wraz z pochodzeniem.
29. **Wiarygodność i niezależność.** Źródła, surowe dane, pokrycie i współdzielone pomiary.
30. **Nieaktualność po zmianie wejścia.** Wskazać wyniki, oceny i sprawdzenia dotyczące wcześniejszej wersji.

[Typy danych](docs/DATA-TYPES-PL.md)

## 31–36. Sprawdzenia, oceny i decyzje

31. **Needs attention i akcje.** Oddzielić braki i uszkodzenia od spraw wymagających decyzji. Prowadzić do przyczyny i dostępnego działania.
32. **Checks w panelach.** Lista sprawdzeń, wyniki, pokrycie i dokładna obserwacja.
33. **To review i karta oceny.** Kolejka ocen, wersja, zakres, znaczenie podpisu, wniosek i uzasadnienie.
34. **Decisions, To do i Log.** Decyzje z powodem, notatki, zadania i dziennik odczytów oraz obliczeń.
35. **Przekazanie z dowodami.** Gotowość do przekazania, rozstrzygnięte kwestie i zachowane braki.
36. **What changed i I have seen these.** Punkt odniesienia i status labu. Przeczytanie i ocena to osobne akcje.

[Istniejące mechanizmy i testy](docs/TRACEABILITY.md)

## 37–40. AI at work, pomoc i odbiór

37. **AI at work.** Trwająca praca, następny krok, rzeczy czekające na zgodę i wynik z przypiętą rewizją. O40 przewiduje interfejs z oznaczonym przykładem.
38. **Eksperymenty obok siebie i korekta kierunku.** Porównanie A/B, notatka, propozycja C i uzasadnienie oraz formularz Steer.
39. **Pomoc i How the window is built.** Pomoc kontekstowa, słownik, strona rejestru i nakładka części okna.
40. **Odbiór scenariuszy w Rust.** Poranek, problem, rewizja tezy, ocena, przekazanie, zmiana danych, lab, korekta kierunku i szkielet okna. Sprawdzić klawiaturę, fokus, brak danych i wąski układ.

[Scenariusze](design/mockup/workbench/mockup.json) · [Decyzje właściciela](docs/OWNER-DECISIONS.md)

## Pozycje nazwane jako planowane w makiecie

1. Strona publikacji powiązana z rekordami źródłowymi.
2. Zadanie pytania badawczego.
3. Dodanie tezy.
4. Zaplanowanie eksperymentu.
5. Uruchomienie eksperymentu.
6. Oznaczenie pomiaru jako uszkodzony.
7. Zmiana progu po zobaczeniu wyniku.
8. Zapis decyzji jako standardowa akcja z karty.
9. Zatrzymanie danego kierunku badań.
