# Braki Rust wobec makiety Workbench v2

Audyt z 2026-12-25 porównuje kod `pulse-ui` po scaleniu nowego wyglądu z makietą w tym samym katalogu roboczym. Zakres obejmuje 40 pozycji roadmapy, 41 stanów widoku, 9 scenariuszy i 34 komendy. Liczby odnoszą się do różnych poziomów opisu. Jeden brak może występować w kilku stanach lub scenariuszach. Porównanie dotyczy funkcji, danych, nawigacji i rozmieszczenia elementów. Odbiór pikselowy całej makiety pozostaje osobną bramką.

Tabele punktów i stanów opisują stan z 2026-12-25.

[Roadmapa](../UI-ROADMAP.MD) · [Katalog stanów i scenariuszy](../design/mockup/workbench/mockup.json) · [Rejestr makiety](../design/mockup/workbench/framework.json)

## 40 pozycji roadmapy

**Pokryte** oznacza odebrany zakres danej pozycji. **Częściowe** oznacza działający element lub mechanizm z konkretnym brakiem wobec makiety. **Brak** oznacza brak dedykowanej ścieżki Workbench opisanej w danej pozycji. Stan na 2026-12-25: **7 pozycji pokrytych, 33 częściowych, 0 brakujących**.

| Nr | Stan | Co pozostało |
|---|---|---|
| 1 | Pokryte | Research i przypięty rekord otwierają się w jednym obszarze kart. |
| 2 | Częściowe | Układ jest zapisywany, a ostatnie rozwiązanie i karta są wznawiane (16). Pełnego odtworzenia kontekstu paneli po zmianie labu nie sprawdzono. |
| 3 | Częściowe | Rejestr części okna z kontekstami zasila stronę „How the window is built” i nakładkę. Nakładka ma wadę z punktu 39. |
| 4 | Pokryte | Pasek ikon, panele, ukrywanie, powiększanie, reset i stopka. Wada: przy przełączniku „Whole lab / This project” nazwy dolnych zakładek są ucięte. |
| 5 | Częściowe | Jest druga strona z własną historią. Brakuje ochrony przypiętej karty i pełnych grup kart po obu stronach. |
| 6 | Częściowe | Są sprawdzone powroty w SEED, Records, grafie i podziale. Brakuje wspólnego kontraktu powrotu przez wszystkie karty i odbioru po ponownym uruchomieniu. |
| 7 | Częściowe | Paleta, Peek, użycia i menu „What you can do” dla problemu działają. W palecie komend wpis porównania wersji występuje dwa razy bez nazwy projektu. |
| 8 | Częściowe | Strony korzystają ze wspólnych części wyglądu z PL/EN. Część formularzy i paneli ma jeszcze zwykłe linie tekstu. |
| 9 | Pokryte | Nagłówek labu, rozwijanie, filtr, wybór i powrót do wystąpienia działają. |
| 10 | Częściowe | By topic ma znaki decyzji i przekroczeń. Oceny, notatki, zadania i publikacja nie mają pełnej reprezentacji. |
| 11 | Częściowe | Files otwiera pliki i metadane. Wada: przy history.json stoi „2 steps of the claim”, a kroków jest 8 (liczone są wersje). |
| 12 | Częściowe | Są role, ścieżka, stan i współużycie. Details folderu nie pokazuje ścieżki na komputerze, liczby plików ani innych użytkowników. |
| 13 | Częściowe | Karta najechania w drzewie pokazuje dokładne słowa i powiązania. Brakuje krótkich nazw i streszczeń O33. Kartę przy odsyłaczu na stronie tezy trzeba sprawdzić. |
| 14 | Częściowe | Details ma „Can I rely on this?”. Bez zaznaczenia pokazuje lab, a na karcie historii pokazał eksperyment zamiast tezy. |
| 15 | Częściowe | Otwórz, Peek, użycia, Source i Setup mają ścieżki. Zakres zależy od typu obiektu. |
| 16 | Częściowe | Strona Start i wznowienie są w kodzie i testach. Obrazu po scaleniu nie ma, więc układu nie odebrano. |
| 17 | Pokryte | Przegląd labu z projektami, pytaniami, licznikami i ostatnimi przebiegami. |
| 18 | Częściowe | Strony obu projektów pokazują łańcuch i decyzje. SYNAPSE nie ma w nagłówku pigułek stanu i danych przykładowych. |
| 19 | Częściowe | Karta tezy pokazuje zakres, „Why it says Challenged”, wyniki, historię i wersje. Brak zdania prostymi słowami, bo zapisy go nie mają. |
| 20 | Częściowe | Jest karta wyniku i przebiegu z pochodzeniem i sposobem powtórzenia. Ikona karty F-057 to ✓, choć wynik podważa tezę. |
| 21 | Pokryte | Karta formuły z poprzedniego wdrożenia; jest na liście palety. W zestawie 41 stanów nie ma jej obrazu. |
| 22 | Częściowe | Karta historii pokazuje kroki i stan na wybranym kroku. Brakuje listy wersji w lewym panelu. |
| 23 | Częściowe | Jest porównanie wersji 1 i 2 oraz strona skutków zawężenia. Komórki porównania nie mają znaczków pochodzenia. |
| 24 | Częściowe | Są wykres, próg, wybór siatki i punkt. Brakuje przełącznika wartości, pobrania tabeli i opisu pliku z makiety. |
| 25 | Pokryte | Opis danych O35 z poprzedniego wdrożenia. Lab demo nie deklaruje typów, więc obrazu brak. |
| 26 | Częściowe | Mapa tezy: dane, przebiegi, wyniki, teza. Brakuje filtrów, eksperymentu, hipotezy, legendy i historii pod mapą. |
| 27 | Częściowe | Panel Find pokazuje wyniki eksperymentów i dokumenty. Lista „Where is this used?” z grupami jest tylko osobną stroną mapy. |
| 28 | Częściowe | Są relacje dokumentów, dane, historia i dziennik ocen. Brakuje spójnego odwzorowania wszystkich typów z rejestru. |
| 29 | Częściowe | Są „Can I rely on this?”, wiersz o wspólnych 9 punktach i karta niezależności. |
| 30 | Częściowe | Jest widok wyników po zmianie wejścia: stara wartość obok nowej. Obraz po scaleniu trzeba odświeżyć. |
| 31 | Częściowe | Needs attention ma dwie rodziny, wiersze z zapisów i menu działań. Rozwiniętego wiersza jak w makiecie nie sfotografowano. |
| 32 | Częściowe | Jest jedna kolejka przeliczeń i zadań. Lewy panel to wysokie bloki z uciętymi stanami zamiast zwartej listy. |
| 33 | Częściowe | Są kolejka To review i karta oceny. Obrazy po scaleniu trzeba odświeżyć. |
| 34 | Częściowe | Są Decisions, To do i Log ze źródłami z zapisów. Układ to głównie linie tekstu. |
| 35 | Częściowe | „Ready to hand over?” pokazuje dla projektu otwarte decyzje i braki. Brakuje paczki dowodów konkretnej rewizji. |
| 36 | Częściowe | Panel zmian i „I have seen these” działają na zapisanej wizycie. Bez wizyty panel mówi, że nie ma czego porównać. |
| 37 | Pokryte | Demonstracja O40: oznaczony przykład, oczekująca zgoda i wynik. |
| 38 | Częściowe | Są A, B, notatka i C. Układ różni się: notatka i C są poniżej ekranu. |
| 39 | Częściowe | Są Help, strona rejestru i nakładka (Alt+F). Wada: karty nakładki nachodzą na siebie, dolna jest ucięta. |
| 40 | Częściowe | Testy obrazów obejmują 39 z 41 stanów (bez datatype i palette-parts). Porównanie stan po stanie wskazuje dalej 18 różnic i 10 stanów bez aktualnego obrazu. |

[Rejestr Rust](../ui/src/solution/workbench_layout.rs) · [Nawigacja kart](../ui/src/solution/board/workbench_navigation.rs) · [Strony i panele](../ui/src/solution/board/pages.rs) · [Decyzje O27, O33, O35 i O40](OWNER-DECISIONS.md)

## 41 stanów widoku

| Stany makiety | Różnica do zamknięcia |
|---|---|
| `start`, `morning` | Start jest w kodzie bez aktualnego obrazu. `morning`: brak zapisanej wizyty w świeżym oknie, brak strony Start w środku i listy wersji po lewej. |
| `lab`, `project`, `project-synapse` | Układ i treść pasują. Brakuje drobnych wierszy w Details i pigułek w nagłówku SYNAPSE. |
| `claim`, `compare`, `impact`, `history` | `compare` pasuje. `claim` ma inne wiersze „Why”. `impact` jest stroną zamiast okna, bez zapisu szkicu w widocznej części. `history` pokazuje w Details eksperyment. |
| `hover`, `tree-card` | `tree-card` pasuje. `hover` nie ma obrazu: karta nie pojawiła się w teście. |
| `folder`, `missing`, `files` | `missing` pasuje. `folder` ma ubogie Details. `files`: nazwa folderu „SEED” zamiast „seed-data” i błędna liczba kroków. |
| `palette`, `palette-parts`, `palette-commands`, `search`, `peek` | Paleta listuje strony zamiast rzeczy i powtarza porównanie. `search` nie pokazuje użyć. `peek` bez Version, Status i przycisku otwarcia. `palette-parts` bez obrazu. |
| `problem`, `quickfix`, `checks`, `stale` | Sprawy i działania są. Układ `checks` i `quickfix` różni się. `stale` czeka na świeży obraz. |
| `review`, `review-reason`, `review-scope`, `review-raw`, `review-audit` | Ścieżki są w kodzie. Obrazy po scaleniu trzeba odświeżyć (przycisk „Checks” przeniesiony do „More”). |
| `trust`, `independence` | Pasują w głównych blokach. Zła ikona karty F-057; brak części narzędzi tabeli. |
| `graph`, `records` | `graph` bez filtrów, legendy i dwóch węzłów. **Panel Records jest pusty.** |
| `decisions`, `tasks`, `output` | `tasks` celowo bez przykładowych wierszy. `decisions` ma układ tekstowy. `output` pasuje częściowo. |
| `datatype` | Brak obrazu: lab demo nie deklaruje typów danych. |
| `work`, `steer` | `work` pasuje. `steer`: notatka i C poniżej ekranu. |
| `help`, `framework`, `frames` | `help` i `framework` pasują treścią. Nakładka `frames` ma nachodzące karty. |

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

- Stan z 2026-12-25 po scaleniu: porównanie obrazów 1440 × 900 z makietą (przebieg z 08:38–08:44) oraz odczyt kodu `ui/src/solution`. Ocena obrazów jest wzrokowa, nie pikselowa.
- Scenariuszy, komend i pozycji planowanych w tym przebiegu nie sprawdzano ponownie; ich opis pochodzi z poprzedniego audytu.
