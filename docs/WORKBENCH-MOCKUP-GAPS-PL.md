# Braki Rust wobec makiety Workbench v2

Audyt porównuje kod `pulse-ui` po iteracji 9–15 z makietą w tym samym katalogu roboczym. Zakres obejmuje 40 pozycji roadmapy, 41 stanów widoku, 9 scenariuszy i 34 komendy. Liczby odnoszą się do różnych poziomów opisu. Jeden brak może występować w kilku stanach lub scenariuszach. Porównanie dotyczy funkcji, danych, nawigacji i rozmieszczenia elementów. Odbiór pikselowy całej makiety pozostaje osobną bramką.

Macierz dokumentuje stan sprzed wdrożenia pięciu brakujących ścieżek. Bieżące pokrycie punktów 16, 21, 25, 37 i 38 oraz granice wdrożenia podaje roadmapa.

[Roadmapa](../UI-ROADMAP.MD) · [Katalog stanów i scenariuszy](../design/mockup/workbench/mockup.json) · [Rejestr makiety](../design/mockup/workbench/framework.json)

## 40 pozycji roadmapy

**Pokryte** oznacza odebrany zakres danej pozycji. **Częściowe** oznacza działający element lub mechanizm z konkretnym brakiem wobec makiety. **Brak** oznacza brak dedykowanej ścieżki Workbench opisanej w danej pozycji. Przy tej granulacji są **4 pozycje pokryte, 31 częściowych i 5 brakujących**.

| Nr | Stan | Co pozostało |
|---|---|---|
| 1 | Pokryte | Research i przypięty rekord otwierają się w jednym obszarze kart. |
| 2 | Częściowe | Układ jest zapisywany dla labu, kontekst projektu działa w sesji. Brakuje trwałego odtworzenia miejsca pracy po ponownym uruchomieniu, odczycie i zmianie labu. |
| 3 | Częściowe | Rust ma typowany rejestr części okna. Brakuje pełnych wpisów dla stron opisanych poniżej oraz deklaracji, za którym kontekstem podąża dana część. |
| 4 | Pokryte | Pasek ikon, panele, ukrywanie, powiększanie, reset i stopka działają w odebranym zakresie. Szersze podsumowania w stopce należą do 31, 32, 36 i 37. |
| 5 | Częściowe | Jest obszar główny i druga strona z własną historią. Brakuje ochrony przypiętej karty przed zamknięciem, pełnych grup kart po obu stronach i zarządzania nimi. Na wąskim ekranie obowiązuje ograniczenie podziału. |
| 6 | Częściowe | Są sprawdzone powroty w SEED, Records, grafie i podziale. Brakuje wspólnego kontraktu powrotu przez Setup, lokalne sprawdzenia, oceny i przekazania oraz odbioru odtworzenia po ponownym uruchomieniu. |
| 7 | Częściowe | Paleta, Peek i wybrane użycia działają. `FixSelected` otwiera ogólny panel problemów. Brakuje działań dla konkretnego problemu oraz komend i celów z brakujących stron. |
| 8 | Częściowe | Są wspólne wiersze i PL/EN. Pozostaje ujednolicenie nazw, stanów, dymków i wyglądu w dotychczasowych formularzach oraz pełny odbiór obu języków. |
| 9 | Pokryte | Nagłówek labu, rozwijanie, filtr, wybór i powrót do wystąpienia działają. |
| 10 | Częściowe | Zasadnicza projekcja By topic działa. Oceny, notatki, zadania, publikacja i model z rejestru makiety nie mają pełnej reprezentacji. Sygnały oczekującej decyzji i zmian od wizyty nie są podłączone do drzewa. |
| 11 | Pokryte | Files pokazuje przypięte pliki w granicach zamontowanych zakresów i otwiera dokładny rekord albo metadane. |
| 12 | Częściowe | Są role, ścieżka w repozytorium, stan i współużycie. Brakuje pełnego wykazu wpływu utraty folderu. Dla podfolderu bez wpisów w spisie dostępność pozostaje nieustalona. |
| 13 | Częściowe | Są tytuły, dymki i klawiaturowy Peek. Brakuje odrębnych, opcjonalnych krótkich nazw i opisów poznawczych O33 dla pytania, tezy i eksperymentu oraz pełnej karty hover z kontekstem i odsyłaczami. |
| 14 | Częściowe | Details obsługuje obiekty dostępne w drzewie. Brakuje pełnego podsumowania zaufania, pokrycia, niezależności, decyzji i typów pominiętych w punkcie 10. |
| 15 | Częściowe | Otwórz, Peek, wybrane użycia, Source i Setup mają konkretne ścieżki. Zakres Użyć wciąż zależy od typu obiektu, a działania na problemie pozostają osobnym brakiem. |
| 16 | Brak | Strona Start łącząca wznowienie dokładnej karty i zaznaczenia, informacje od ostatniej wizyty i sprawy do podjęcia. Rejestracje, przypięcia i zapis wizyty już istnieją. |
| 17 | Częściowe | Jest karta labu z Details i pochodzeniem. Brakuje przeglądu wszystkich projektów z pytaniami, statusem i konkretnymi brakującymi źródłami jako odsyłaczami. |
| 18 | Częściowe | Są dashboard oraz podstawowa strona projektu. Brakuje jednego przeglądu łączącego pytanie, tezę, metodę, dane, przebiegi, wyniki i otwarte decyzje. Dotyczy SEED i innych projektów, w tym SYNAPSE. |
| 19 | Częściowe | Jest przypięta teza SEED, rewizja, zakres i zadeklarowane poparcie albo podważenie. Brakuje pełnego statusu dowodowego, aktualności oceny, niezależności oraz połączonych ścieżek do porównania, zakresu oceny i zmiany brzmienia. |
| 20 | Częściowe | Są Records dla dokumentu, karty Finding i Run oraz metadane pytania i eksperymentu. Brakuje uogólnionych stron badawczych dla tych typów i hipotezy, z połączeniami do całego łańcucha. |
| 21 | Brak | Dedykowana karta formuły lub modelu z parametrami, założeniami, jednostkami, źródłem i użyciami. Wzór i próg są pokazywane przy wynikach. |
| 22 | Częściowe | Jest karta deklarowanej historii i oddzielny odczyt zapisów oraz dziennika. Brakuje wspólnej osi z kamieniami milowymi i odtwarzania projektu dokładnie przy wybranym kroku. |
| 23 | Częściowe | Są porównanie przypiętych odczytów, porównanie brzmienia i zakresu w sprawach badawczych oraz analizy zależności dziennika. Brakuje jednej ścieżki z karty tezy do porównania jej rewizji, dowodów i skutków zmiany. |
| 24 | Częściowe | Są wykresy, tabele, wybór próbki, próg, pokrycie i przypięte źródło. Pozostaje pełne współdziałanie warstw i wyboru punktu zgodnie z makietą, także dla różnych form danych. |
| 25 | Brak | Format opisu danych według O35, odczyt kolumn, typów, jednostek i kształtu z zadeklarowanego schematu oraz diagnostyka dopasowania w karcie. Obecne odczyty obsługują znane kształty. |
| 26 | Częściowe | Są karta grafu, tabela, filtry i przejścia dla rekordów. Graf otwarty dla tezy z kontraktu ma uproszczoną listę wyników. Brakuje wspólnego zakresu dla wszystkich obiektów makiety i ich połączeń. |
| 27 | Częściowe | Find, paleta, graf i lokalne użycia działają. Brakuje jednej listy użyć dowolnego zaznaczonego obiektu także między projektami, z rozróżnieniem potwierdzonych i niejednoznacznych odsyłaczy. |
| 28 | Częściowe | Są relacje dokumentów, dane, powiązania historii i dziennik ocen. Brakuje spójnego odwzorowania 16 typów z rejestru w całym łańcuchu, wraz z przypiętym pochodzeniem i typem deklaracji. |
| 29 | Częściowe | Pochodzenie, pokrycie i dokładna obserwacja są dostępne. Brakuje wspólnego przeglądu podstaw wiarygodności, surowych danych przy ocenie i analizy niezależności wyników opartych na wspólnych punktach lub wejściach. |
| 30 | Częściowe | Jest informacja o utracie przypiętej wersji oraz wybrane stany nieaktualności istniejących zapisów. Brakuje jednej projekcji wyników, sprawdzeń i ocen po zmianie wejścia, z zachowaniem i porównaniem starej wartości. |
| 31 | Częściowe | Needs attention zbiera problemy odczytu. Brakuje rozdzielenia usterek i spraw wymagających decyzji, liczników, przejścia do dokładnej przyczyny oraz menu działań dopasowanego do sprawy. |
| 32 | Częściowe | Checks obsługuje lokalne zadania i przypięte próbki. Panel Workbench używa istniejącego widoku eksperymentów. Brakuje połączonej kolejki i podsumowania stanów, pokrycia, dokładnego wyniku oraz odsyłacza do przebiegu. |
| 33 | Częściowe | Są dziennik ocen, lokalna weryfikacja i sprawy badawcze. Brakuje kolejki oraz formularza Workbench dla dokładnego rezultatu i rewizji, z zakresem przeczytanego materiału, znaczeniem podpisu, wnioskiem i powodem w kształcie O27. |
| 34 | Częściowe | Są panele dokumentów Decisions/Tasks, lokalne decyzje i ślad przekazania. Log pokazuje pochodzenie. Brakuje wspólnego modelu pracy z notatką, zadaniem i uzasadnioną decyzją oraz chronologii odczytów, obliczeń i działań jako Output/Log. |
| 35 | Częściowe | Lokalne przekazanie z akceptacją i śladem działa. Brakuje bramki gotowości konkretnej rewizji oraz paczki dowodów pokazującej rozstrzygnięte kwestie i zachowane braki. |
| 36 | Częściowe | Istnieją różnice od odczytu i zapisana, potwierdzona wizyta. Brakuje ścieżki What changed → I have seen these z wynikiem w Start, drzewie i stopce. Kontrakt makiety wskazuje istniejącą wizytę jako podstawę. |
| 37 | Brak | Panel i stopka AI at work z oznaczonym przykładem, oczekującą zgodą, kolejnym krokiem i wynikiem z rewizją. O40 obejmuje interfejs demonstracyjny. |
| 38 | Brak | Strona porównania eksperymentów A/B ze wspólną podstawą, formularz Steer, pokaz propozycji C i odroczenia oceny. Makieta traktuje to jako scenariusz przykładowy O40. |
| 39 | Częściowe | Jest karta pomocy ze skrótami i okno listy części. Brakuje słownika z kontekstem, strony How the window is built z rejestru Rust i nakładki opisującej części bezpośrednio na układzie. |
| 40 | Częściowe | Są testy Workbench, SEED, Records i grafu. Brakuje pełnych odpowiedników wszystkich 9 scenariuszy oraz odbioru wszystkich stanów wizualnych makiety w Rust. |

[Rejestr Rust](../ui/src/solution/workbench_layout.rs) · [Nawigacja kart](../ui/src/solution/board/workbench_navigation.rs) · [Strony i panele](../ui/src/solution/board/pages.rs) · [Decyzje O27, O33, O35 i O40](OWNER-DECISIONS.md)

## 41 stanów widoku

| Stany makiety | Różnica do zamknięcia |
|---|---|
| `start`, `morning` | Start i wznowienie pracy połączone ze zmianami od wizyty. |
| `lab`, `project`, `project-synapse` | Przeglądy z pytaniami, statusem, źródłami i łańcuchem badań. |
| `claim`, `compare`, `impact`, `history` | Pełna teza, porównanie dwóch rewizji, odsyłacz do skutków i wcześniejszy widok projektu. |
| `hover`, `tree-card` | Jest dymek i Details. Brakuje pełnej karty najechania i pól O33. |
| `folder`, `missing`, `files` | Zasadniczy odczyt i stan braku mapowania sprawdzone. Pozostaje wpływ utraty źródła i wiarygodne rozróżnienie stanu podfolderu, gdy sam spis ścieżek go nie rozstrzyga. |
| `palette`, `palette-parts`, `palette-commands`, `search`, `peek` | Są działające odpowiedniki w Rust. Pozostaje pełne pokrycie rejestru stron, użyć i akcji dla typów obiektów oraz odbiór prezentacji tych stanów. |
| `problem`, `quickfix`, `checks`, `stale` | Klasy spraw, działania na dokładnym problemie, wspólne stany sprawdzeń i wpływ zmiany źródła. |
| `review`, `review-reason`, `review-scope`, `review-raw`, `review-audit` | Jedna kolejka i karta oceny z zakresem, surowym materiałem, wnioskiem, uzasadnieniem i historią audytu. |
| `trust`, `independence` | Zestawienie podstaw wiarygodności i wspólnych wejść wyników. |
| `graph`, `records` | Rdzeń nawigacji działa. Pozostaje pełna różnorodność obiektów badawczych oraz ich relacji. |
| `decisions`, `tasks`, `output` | Wspólny przepływ decyzji i zadań oraz dziennik pracy przypięty do obiektu. |
| `datatype` | Odczyt i prezentacja opisu danych według O35. |
| `work`, `steer` | Przykładowy panel AI at work, Follow-ups i formularz Steer. |
| `help`, `framework`, `frames` | Słownik, strona rejestru i nakładka części okna na rzeczywistym układzie. |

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

- `rtk cargo test -p pulse-ui --test workbench_navigation --test workbench_tree -- --test-threads=2` zaliczyło 25 prób obu aktualnych ścieżek Workbench.
- `rtk proxy python -m unittest discover -s tools -p test_mockup_structure.py` zaliczyło 43 próby spójności makiety. Te próby sprawdzają makietę i jej kontrakty.
- Stany oceniono na podstawie katalogu makiety, wejść kodu Rust i dostępnych testów. Poszczególne scenariusze z brakującymi funkcjami mają opisane kryteria przyszłego odbioru.
