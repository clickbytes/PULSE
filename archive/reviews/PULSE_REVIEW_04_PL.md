# PULSE · Recenzja 04
## Research Studio jako docelowy produkt

15 grudnia 2026 · Clickbytes · przegląd przed przygotowaniem repozytorium

**Decyzja rekomendowana — zatwierdzić kierunek produktu i rozpocząć pracę nad jednym kompletnym scenariuszem.** Zachować PULSE_SEED.html jako demonstrację interakcji. Model danych, zachowanie po restarcie i reguły przekazywania wyników wymagają własnej specyfikacji przed wdrożeniem.

**Obietnica produktu.** Badacz wchodzący do laboratorium po kilku dniach ustali, które twierdzenie wymaga uwagi, obejrzy dokładny materiał źródłowy, zleci niezależne sprawdzenie i zobaczy, co ta weryfikacja zmieniła w powiązanych projektach. Musi móc to zrobić również po zmianie agenta.

### Podstawa oceny

- Badany artefakt to PULSE_SEED.html, 84 129 bajtów. Suma SHA-256 znajduje się w załączonym skrypcie kontrolnym.
- Przejrzałem HTML, CSS i JavaScript oraz wcześniejsze ustalenia z PULSE_REVIEW_03_PL.md. Wykonałem 15 prób na logice oryginalnego pliku w Node.js 24.24.0, z uproszczonym modelem dokumentu i zatrzymanym zegarem. Wyniki i skrypt pozwalający je powtórzyć znajdują się na końcu.
- Nie udało się uruchomić przeglądarki do oceny wizualnej. Nie zmierzyłem czytelności, czasu pracy użytkownika, wydajności, dostępności ani zachowania natywnego GUI. Nie testowałem prawdziwych agentów ani środowisk Windows i Linux. Wnioski o układzie opierają się na strukturze i stylach. To ocena tego prototypu, bez porównania rynku.
- Wszystkie wartości SEED w demonstracji są syntetyczne. ID z makiety nie potwierdzają istnienia odpowiadających im badań w repozytoriach Clickbytes.

## 1. Co zatwierdzić, co zmienić

| Obszar | Ocena | Decyzja |
|---|---|---|
| Research jako domyślny widok | Zatwierdzić | Główny obiekt pracy to pytanie, wynik albo decyzja. Dev otwiera warsztat projektu na żądanie. |
| Droga od twierdzenia do próbki | Najmocniejsza część | Przyjąć za główny test odbioru, rozszerzyć o powrót po restarcie i nowy wynik. |
| Graf i Inspector | Zachować | Wspólny model relacji, jasny kierunek, typ i uzasadnienie, równoważny widok listy. |
| Historia i porównanie | Zachować warunkowo | Wersjonować też dowody, zakres, kryterium i decyzje. |
| Queue i Findings | Przeprojektować | Lista wyników badawczych musi mieć własne źródło. |
| LINKZ | Przeprojektować przed automatyzacją | Oddzielić dopasowanie, przekazanie, sprawdzenie i przyjęcie. |
| Dev, terminal, głos | Zachować jako opcje | Wspólne identyfikatory zadania i projektu. Pokazywać źródło statusu. |
| Wtyczki, skille i widgety | Zachować miejsce w UI | Rozpocząć od komponentów wbudowanych. Publiczne API odłożyć do drugiego rzeczywistego zastosowania. |
| Rust, egui, TUI | Kandydaci | Sprawdzić najtrudniejsze interakcje przed ostatecznym wyborem renderera. |
| LAMB | Osobny eksperyment | Jedna opcjonalna analiza na wersjonowanym wejściu. Otwieranie badań działa bez LAMB. |

W porównaniu z recenzją 03 zmieniam rekomendację dotyczącą ekranu startowego. Centralny terminal sprawdzi się w Dev. Codzienną pracę badacza lepiej zaczynać od zmian, nierozstrzygniętych sprzeczności i oczekujących decyzji. Zachowuję wcześniejszy wniosek o jednym właścicielu stanu zadań oraz konieczności rozpoznawania powtórek i utraty połączenia.

## 2. Najważniejszy scenariusz i jego granice

C-017 zakłada odchylenie względne do 0,2% dla |s| ≤ 0,02. Obliczyłem ponownie 100 × (obserwacja / exp(s) − 1) z kolumn liczbowych. Na dziewięciu punktach maksimum wartości bezwzględnej wynosi 0,16%. Spośród siedemnastu punktów dokładniejszej siatki jeden przekracza próg. Przy s = 0,0125 otrzymujemy +0,34%, czyli przekroczenie o 0,14 punktu procentowego.

**Ważna korekta interpretacji.** F-042 pozostaje prawdziwym opisem dziewięciu próbek. F-057 podważa uogólnienie na cały przedział. Nie ma powodu wycofywać F-042. Jeśli twierdzenie dotyczy dokładnie tych dziewięciu punktów, F-057 leży poza jego zakresem. Jeśli dotyczy całego przedziału, dziewięć próbek nie stanowi dowodu, a poprawny kontrprzykład wystarcza do obalenia uniwersalnej wersji. Do potwierdzenia pochodzenia i poprawności próbki status „Contested” jest rozsądny.

W makiecie tablica odchyleń jest wpisana w kod, a obserwacje są z niej generowane (wiersz 323). Odtworzenie obliczeń sprawdza rachunek. Niezależność wymaga udokumentowania wspólnych danych, generatora, implementacji i założeń. Zmiana Codex na Claude może dać drugą opinię. Sama zmiana agenta nie zapewnia niezależnej replikacji.

**Docelowe zakończenie scenariusza** powinno pokazać jedną z trzech decyzji. Jeśli błąd tkwił w danych, zachowujemy starą wersję i oznaczamy zależne oceny do przeglądu. Jeśli anomalia się potwierdziła, zapisujemy ocenę konkretnej rewizji twierdzenia. Jeżeli wynik pozostaje nierozstrzygający, zapisujemy brakujące sprawdzenie. Dopiero wtedy powstaje informacja zwrotna dla zainteresowanych projektów.

## 3. Usterki i luki wykazane w makiecie

P0 oznacza ryzyko błędnej decyzji lub utraty śladu badania. P1 oznacza istotną przeszkodę w codziennym użyciu. Numery wierszy odnoszą się wyłącznie do badanej wersji HTML.

| ID | Obserwacja | Konsekwencja i wymaganie odbioru |
|---|---|---|
| P0-01 | Findings liczy zadania ze stanem done. Propozycja wysłania F-042 tworzy zakończone zadanie LINKZ i podnosi licznik z 1 do 2. Wcześniej F-042 i F-057 istniały już w kartach. T04, w. 115–126, 472–474. | Wysłanie, odrzucenie i ukończenie zadania administracyjnego nie zmieniają liczby wyników. Zadanie może dać zero, jeden lub wiele wyników. |
| P0-02 | Po zleceniu kontroli s = 0,0125, zmianie zaznaczenia i powrocie z zadania otwiera się s = −0,02. Tekst zlecenia zachowuje poprzednią wartość. T07, w. 248, 327–334, 468–471. | Powrót odtwarza wersję danych, identyfikator próbki, serię, transformację i zaznaczenie. Brak wersji blokuje wykonanie na zamienniku. |
| P0-03 | Zlecenie z R-014 zawiera dawną treść, lecz „Open C-017” prowadzi do obecnego stanu Contested. T08. | Osobne akcje „Otwórz wersję zadania” i „Porównaj z aktualną”. Przejście do bieżącego obiektu ma być jawne. |
| P0-04 | Dwa wywołania obsługi tej samej decyzji review tworzą dwa zadania. T06, w. 268–269. Jest to próba ponowienia komendy, bez symulacji dwukliku w UI. | Ta sama decyzja dostarczona dwukrotnie zwraca jedno ID. Ponowne świadome zlecenie otrzymuje nowe ID wraz z przyczyną. |
| P0-05 | Zakończenie zadania „Format README” aktywuje „Parameter fit”. Powtórne finish tego samego zadania już nie powiela sygnału. T09. | Sonda powinna mieć typ zdarzenia i warunek. Przy braku dopasowania zero powiadomień. Zachować ochronę przed powtórnym zakończeniem. |
| P0-06 | Po odrzuceniu propozycji karta źródłowa nadal pokazuje „Sent to inbox”. T05, w. 389–390. | Źródło i odbiorca pokazują tę samą historię dostarczenia, aktualny stan, powód i wynik przeglądu w dozwolonym zakresie. |
| P0-07 | Widok Coarse podmienia wybraną próbkę z 0,0125 i 0,34% na 0,01 i 0,13%. T12, w. 459. | Wyświetlić „Próbka nie występuje w serii” oraz możliwość powrotu. Zablokować zlecanie kontroli innej próbki bez nowego wyboru. |
| P0-08 | Stan jest w pamięci, identyfikatory projektów i zadań często wynikają z pozycji na liście, a numer 4 oznacza SEED. | Trwałe ID, atomowy zapis, odtwarzanie po awarii. Sortowanie, zmiana nazwy lub odłączenie repo nie zmienia źródła zadania. |
| P1-01 | Mapa laboratorium pokazuje 4 z 5 projektów. Lista sygnalizuje dodatkowy projekt, ale pominięty jest właśnie SEED. Po dodaniu szóstego projektu osobny graf Projects nie zmienia się. T03, T11. | Mapa i lista mają wspólny zbiór oraz jawny filtr. Każdy projekt, również izolowany, można odnaleźć i wycentrować. |
| P1-02 | „Explore evidence” z karty SEED potrafi ponownie otworzyć Projects. T14. | Akcja nazwana Evidence wybiera właściwą perspektywę i ustawia fokus na twierdzeniu. |
| P1-03 | R-041 wskazuje EXP-03 na karcie, brakuje tego związku na grafie Evidence. T15. Widoki relacji korzystają z odrębnych tablic i deduplikacji samych końców. | Każdy związek ma ID i typ. Wspólne końce mogą mieć wiele różnych relacji. Ukryte relacje mają oznaczenie i wyjaśnienie. |
| P1-04 | Zegar staje przy otwartym dialogu i ukrytej karcie. Approve i Keep zmieniają stan i opis logu, bez parametrów wykonania. Terminal zwraca przykład sukcesu. W. 198–205, 267, 481–484. | To właściwe ograniczenia demonstracji. W produkcie zweryfikować rzeczywiste wykonanie, potwierdzenie decyzji i stan po powrocie klienta. |

## 4. Docelowy układ i nawigacja

**Zachować ciemny układ IDE i hierarchię HQ → Lab → Project.** Mockup ma dwie konkurujące nawigacje. SEED jest projektem w drzewie i równocześnie globalną zakładką obok Queue i Dev. Przy dwudziestu projektach takie rozwiązanie przestaje działać.

| Miejsce | Docelowa rola |
|---|---|
| Górny pasek | Bieżące laboratorium, wyszukiwanie, wstecz/dalej, widoczny stan połączenia. |
| Lewy pasek | Research, Queue, LINKZ, Dev, rozszerzenia. Użytkownik może schować Dev. |
| Eksplorator | Projekty, zapisane widoki, obserwowane obiekty i szybkie filtry. SEED pozostaje zwykłym projektem. |
| Środek | Dokumenty różnych projektów otwierane w jednej przestrzeni. Dwie wersje tego samego claimu mogą być otwarte równocześnie. |
| Inspector | Podgląd zaznaczenia, źródło, status, najbliższa czynność. Przypięcie, porównanie i klawiaturowy powrót do obiektu. |
| Dół | Zwijana kolejka, log i decyzje. Pełny widok Queue używa tego samego stanu i tych samych filtrów. |
| Status | Lab, aktywny projekt, świeżość danych, praca lokalna, błędy synchronizacji i wyraźny znacznik demonstracji. |

**Po otwarciu HQ** pokazać podsumowanie laboratoriów z liczbą nowych sprzeczności, otwartych decyzji i niepotwierdzonych sesji. **Po wejściu do SEED** pokazać zmiany od ostatniej wizyty, najważniejsze pytanie i przyczynę zmiany oceny. Powracający badacz może przywrócić ostatnio otwarte dokumenty. Bezpośredni link do F-057 ma pierwszeństwo przed układem domyślnym.

Wybór elementu grafu daje podgląd. Enter otwiera dokument. Zaznaczenie relacji powinno wyjaśnić konkretny związek, pokazać autora, wersję, podstawę i ewentualne zastrzeżenia. Informacje o dwóch końcach grafu nie wystarczają. Nie opierać stanu tylko na kolorze. Dodać listę relacji dostępną z klawiatury, zrozumiałe nazwy przycisków ikonowych i widoczny fokus.

### Grafy i wykresy

- Evidence powinien domyślnie pokazywać uzasadnienie i kontrdowody dla wskazanej rewizji. Knowledge pokazuje pojęcia i modele. Projects pokazuje powiązania projektowe. Impact oblicza osiągalne zależności po wybranych typach relacji, z ochroną przed cyklami i jawnym limitem głębokości. Obecny Impact jest przygotowaną ilustracją.
- Oddzielić kierunek przesłanki od kierunku subskrypcji. „SEED dostarcza założenie” i „SEED-G obserwuje SEED” opisują różne fakty. Wyciszenie sondy nie usuwa wiedzy.
- Dla dużego grafu proponuję sąsiedztwo pierwszego stopnia, licznik ukrytych węzłów, rozwijanie grup, wyszukiwanie ścieżki oraz stabilne pozycje po odświeżeniu. Pełny graf HQ byłby trudny do interpretacji.
- Wykres ma przechowywać źródło, wersję, kolumny, jednostki, przekształcenia, brakujące obserwacje, próg i identyfikator punktu. Przy nakładających się próbkach pokazać oba przebiegi. Linia łącząca próbki nie dowodzi zachowania pomiędzy nimi.
- CSV importowany w makiecie jest osobnym podglądem do 1000 wierszy i 24 kolumn liczbowych. Nie podmienia D-031. W produkcie potrzebne są jawne reguły typów, separatorów, jednostek, braków i kolejności. Dla dowolnego pliku zacząć od punktów. Łączenie według kolejności pliku wymaga świadomego wyboru.
- Formula Explorer zachowuje rozróżnienie między podglądem parametru a zapisaną wersją modelu. Po zleceniu eksperymentu dołączyć formułę, dziedzinę i wartości, nie tylko opis suwaka.

## 5. Minimalny model wiedzy

Graf, karty, tabele, oś czasu i agenci powinni pobierać dane z jednego modelu. Różnice wynikają z zapytania, uprawnień i punktu w czasie.

| Element | Trwałe informacje |
|---|---|
| Lab, Project, Workspace | ID, przynależność, lokalne kopie robocze, dostęp do materiałów. Git i submoduły opcjonalne. |
| Claim, ClaimRevision | Stabilna tożsamość twierdzenia, dokładna wersja, zakres, założenia, próg, autor i uzasadnienie zmiany. |
| Assessment | Ocena konkretnej rewizji, odwołania do dowodów, decydent, czas, powód i zastąpiona ocena. |
| Experiment, Run | Wersja protokołu, wykonanie, kod, konfiguracja, środowisko, wejścia, seed generatora, zakończenie, diagnostyka. |
| Artifact, Sample | Identyfikator treści, format, położenie, jednostki i reguła adresowania fragmentu. |
| Finding | Obserwacja z odniesieniem do przebiegu, metod, wartości, niepewności i ograniczeń. Interpretacja oddzielnie. |
| EvidenceLink | Powiązanie obserwacji z rewizją, kierunek wpływu, uzasadnienie, zakres i wspólne źródła. |
| Task, Attempt, Decision | Cel, zamrożony kontekst, wykonawca, próba, potwierdzony stan, osobne pytanie i odpowiedź. |
| Probe, Delivery | Wersja filtra, źródło i odbiorca, dozwolone pola, dopasowanie, wersja materiału, historia doręczenia i odpowiedź. |

**F-057 jest findingiem.** Conflict opisuje jego rolę wobec C-017. To samo F-057 może wspierać inne twierdzenie. W makiecie rodzaj obiektu „Conflict” miesza obie warstwy. Analogicznie R-031 pełni rolę oznaczenia iteracji i wykonania. Nadać osobne ID iteracjom, wykonaniom, rewizjom i ocenom.

**Historia.** Zapisać osobno czas wystąpienia i czas włączenia informacji do wiedzy laboratorium. Odtworzenie R-014 powinno pokazać wyłącznie dowody dostępne wówczas. Późniejsze ustalenia można dołożyć w wyraźnie oznaczonym trybie porównania. Zmiana treści tworzy rewizję. Zmiana oceny przy tej samej treści tworzy ocenę. Nie przepisywać historii po otrzymaniu spóźnionego wyniku.

**Adresowanie.** Wewnętrzne odwołanie powinno zawierać laboratorium, projekt, rodzaj i ID obiektu, rewizję oraz opcjonalny fragment. Przykładowy format do dyskusji to `pulse://physics/seed/dataset/D-031?rev=3&sample=S013`. Adres nie nadaje uprawnień. Dla zlecenia zapisać też skrót wejścia, wybrane obliczenie, wersję modelu i kryterium odpowiedzi. Przy rozbieżności pokazać porównanie przed ponownym uruchomieniem.

## 6. Queue, LINKZ, MCP i rozszerzenia

### Trzy osobne pytania

1. **Co zrobił agent?** Zlecenie ma próby wykonania. Zakończenie procesu, powodzenie testu i koniec tury to odrębne sygnały. Nieznany stan ma własną reprezentację. Procent tylko przy znanej liczbie kroków.
2. **Co zaobserwowaliśmy?** Po potwierdzeniu źródeł powstaje propozycja findingu z załącznikami. Błąd wykonania też może być cenną obserwacją metodologiczną.
3. **Jak to wpływa na badanie?** Osobna ocena określa znaczenie dla wskazanej rewizji i powiązanych projektów. Liczba agentów głosujących za odpowiedzią nie mierzy jakości dowodów.

### LINKZ w pierwszym wydaniu

- Sonda obserwuje jawny typ obiektu, temat, wersję i zakres projektu. Powiadomienie zawiera powód dopasowania, odbiorcę, podgląd wysyłanych pól i niepewność.
- Domyślnie tylko w obrębie wybranego laboratorium i zgodnie z regułami obu projektów. Przekazywać wskazany fragment oraz dozwolone metadane. Całe repozytorium, rozmowy i pliki środowiska pozostają poza domyślnym zakresem.
- Odbiorca może odrzucić propozycję, odłożyć ją, zlecić weryfikację albo po ocenie przypiąć jako dowód. Źródło widzi dozwoloną część odpowiedzi. Wycofanie źródła oznacza istniejące zależności do ponownej oceny.
- Klucz doręczenia obejmuje źródło, rewizję, odbiorcę i regułę. Ponowienie tej samej komendy nie duplikuje efektu. Zachować identyfikator pierwotnego zdarzenia w łańcuchu A → B → A. Nowa wersja reguły nie powinna samoczynnie wysyłać całego archiwum.
- Rozpocząć od jawnego „Propose”. Automatyczne dopasowanie najpierw uruchomić w trybie podglądu. Mierzyć trafność, pominięcia i liczbę odrzuconych propozycji.

### Granice implementacji

**Rekomendacja projektowa do sprawdzenia** — aplikacja Rust z modułami domeny, zapisu, wykonawców i widoków. Lokalny SQLite dla wersji, relacji, decyzji i zadań, większe artefakty w katalogu identyfikowanym skrótami treści. Zapisywać metadane i zamiar doręczenia w jednej transakcji. Po przerwaniu importu sprawdzić dostępność pliku przed udostępnieniem wyniku. Kopia zapasowa musi obejmować bazę i artefakty. Na początku wystarczy jeden proces. Osobny host ma sens, kiedy sesje muszą przetrwać zamknięcie GUI.

- **GUI** otrzymuje pierwszeństwo. W krótkiej próbie egui sprawdzić etykiety, zoom, ostrość tekstu, zaznaczanie, duże tabele, skalowanie i dostępność na obu systemach.
- **CLI i TUI** korzystają z tych samych identyfikatorów oraz decyzji. Graf w terminalu może być listą sąsiedztwa i ścieżką dowodową.
- **MCP** udostępnia wybrane operacje tej samej domeny. Na start odczyt obiektu z rewizją, pochodzenie, lista sąsiadów i propozycja weryfikacji. Zapis przechodzi przez te same kontrole co GUI. Dostarczony materiał jest treścią do analizy.
- **Adapter** deklaruje potwierdzane możliwości, np. identyfikację tury, wznowienie, anulowanie, pytania. Nieobsługiwane akcje są wyłączone z wyjaśnieniem. Po ponownym podłączeniu nie odtwarzać dawnych zgód. Głos i wyróżnienie zakładki uruchamia pojedyncze nowe zdarzenie wymagające uwagi.
- **Skill** to wersjonowana instrukcja z wejściem i oczekiwanym wynikiem. **Widget** pokazuje dane i wywołuje jawne komendy. **Wtyczka** dodaje zdolność. Ustalić zakres globalny, laboratoryjny i projektowy, pokazać źródło efektywnej konfiguracji. Wyłączenie dodatku nie może uniemożliwić odczytu starych wyników.
- **Dev** zachować jako przejście do dokładnej wersji kodu i terminala. Na początek wystarczy podgląd, diff, otwarcie w zewnętrznym edytorze i przekazanie wersji pliku agentowi. Nie uzależniać pierwszego wydania od własnego IDE, nowego runtime, kompletnego LAMB ani sklepu rozszerzeń.

## 7. Bramy przed pierwszym wydaniem

| Etap | Dostarczany rezultat | Warunek przejścia |
|---|---|---|
| 0. Kontrakt | Słownik, identyfikatory, reguły, przykład SEED i przypadki negatywne | C-017 odczytane w R-014 i R-041 ma właściwą treść, ocenę i różne zestawy dostępnych dowodów. |
| 1. Odczyt | Import lokalnego projektu, historia, graf, karta, tabela i wykres | Po zmianie kolejności próbek i restarcie użytkownik odtwarza tę samą próbkę. Wyniki są wyliczane z danych wejściowych. |
| 2. Zapis | Zadanie z wersją wejść, reprodukcja lokalna, nowy artefakt i ocena | Użytkownik może przejść od zlecenia do wyniku i z powrotem. Zmienione dane powodują oznaczenie nieaktualności. Awaria nie tworzy fałszywego sukcesu. |
| 3. Współpraca | Jeden adapter rzeczywisty, wykonawca testowy oraz ręczna propozycja do drugiego projektu | Ponowienie decyzji, utrata łączności, niedostępne źródło i cykl nie powodują podwójnego zadania, utraty śladu ani niezamierzonego przekazania. |
| 4. Generalizacja | Drugi projekt o innej strukturze, np. benchmark SYNAPSE, oraz drugi adapter | Nowy projekt importuje się bez dodawania nazwy projektu do logiki aplikacji. Ta sama propozycja trafia do różnych agentów z tym samym materiałem. |

**Próba użytkowa przed zamrożeniem UI.** Dać użytkownikowi cztery zadania bez podpowiedzi. Odnaleźć powód zmiany C-017, wyjaśnić znaczenie F-042, zlecić sprawdzenie próbki z F-057 i ustalić decyzję odbiorcy po restarcie. Zanotować czas, liczbę przełączeń, pomyłki i brakujące informacje. Porównać z jego bieżącym procesem na tych samych danych. Minimalny warunek to brak pomyłek dotyczących źródła, odbiorcy, wersji i statusu. Cele szybkości ustalić po pomiarze bazowym.

**Macierz techniczna.** Windows i Linux, małe okno 1366×768, 1920×1080 i skalowanie 125–200%, sama klawiatura, ograniczony ruch, kontrast węzłów, odzyskanie po utracie procesu. Próby z 5, 50 i 500 projektami, grafem z cyklem i odłączonym węzłem, pustymi danymi, dużym CSV i duplikatami próbek. Zmierzyć rozruch, RAM, CPU w bezczynności, koszt aktualizacji widocznego grafu i czas reakcji na zaznaczenie. To plan testów.

## 8. Zakres przyszłej paczki do repozytorium

To lista materiałów do przygotowania w kolejnej fazie. Obecna recenzja nie inicjalizuje repozytorium.

| Ścieżka docelowa | Zawartość |
|---|---|
| README.md, AGENTS.md | Cel, scenariusz, ograniczenia, pierwsze uruchomienie, kryteria zakończenia. |
| docs/product.md, docs/navigation.md | Pytania użytkownika, hierarchia widoków, stany puste, błędy, skróty, powrót z zadania. |
| docs/domain.md, docs/decisions/ | Źródła prawdy, wersjonowanie, identyfikatory, kontekst, granice modułów, uzasadnienia wyborów. |
| schemas/, fixtures/seed/ | Dane syntetyczne, rewizje, surowe CSV, protokół, reguły przeliczeń i oczekiwane wyniki. |
| fixtures/second-project/ | Druga dziedzina, brak powiązań, inne jednostki, ten sam lokalny numer claimu. |
| docs/linkz.md, docs/agents.md | Macierz praw, reguły przejść, ponowienia, ograniczenia adapterów, przykładowe komunikaty. |
| tests/acceptance/, tests/recovery/ | Przypadki z tabeli P0, testy awarii i kontrakty nawigacji. |
| prototypes/PULSE_SEED.html | Niezmieniony wzorzec z listą ograniczeń i oznaczeniem danych syntetycznych. |
| ROADMAP.md, docs/first-task.md | Kolejność bram, pierwszy zakres pracy i oczekiwany raport agenta. |

**Pierwsze zadanie dla repozytorium.** Wczytać dane SEED z zewnętrznych plików, przeliczyć odchylenia, powiązać próbkę z wersją claimu i odtworzyć ścieżkę po restarcie. Test kontrolny zmienia położenie anomalii. Aplikacja musi za nią podążyć bez zmian w kodzie i bez odwołań do numeru wiersza 13. Dopiero po tym włączyć prawdziwego agenta.

## 9. Dziennik prób

T01 potwierdził arytmetykę. T02 sprawdził końce wszystkich 25 wpisów krawędzi w czterech widokach, z powtórzeniami między widokami. T10 potwierdził, że po przekazaniu F-042 do SEED-G zadanie zachowuje referencję do F-042, choć samo przekazanie tworzy nadmiarowy wpis w zadaniach. T13 potwierdził wczytanie dwóch wierszy rozdzielonych średnikiem, odrzucenie pustej wartości i zachowanie pierwotnych 17 próbek. Pozostałe próby opisano w tabeli usterek. Wyniki są obserwacjami aktualnego zachowania, również błędnego.

```text
T01 [17,9,0.16000000000000458,1,0.0125,0.34000000000000696]
T02 [[8,8,true],[5,5,true],[7,6,true],[6,6,true]]
T03 [5,4,4,false]
T04 [1,2,"LINKZ","pending"]
T05 ["Dismissed",true]
T06 [2,"F-057",0]
T07 ["s = 0.0125, residual = 0.34%","Data",-0.02]
T08 ["R-014 · Relative deviation is at most 0.2% over all sampled s.","C-017","Contested"]
T09 [1,"Parameter fit"]
T10 [2,"F-042","SEED-G",4,"F-042"]
T11 [6,true]
T12 [12,0.01,0.13]
T13 [2,true,17]
T14 "Projects"
T15 ["Contested",false,true]
```

### Odtworzenie

Zapisać poniższy blok jako audit.cjs obok oryginalnego PULSE_SEED.html i uruchomić `node audit.cjs`. Skrypt sprawdza sumę pliku i wywołuje logikę HTML w nowym kontekście dla każdej próby. Nie steruje prawdziwym interfejsem. Używać wyłącznie ze wskazanym prototypem.

```js
const fs=require('node:fs'),vm=require('node:vm'),crypto=require('node:crypto')
const html=fs.readFileSync(process.argv[2]||'PULSE_SEED.html','utf8')
if(crypto.createHash('sha256').update(html).digest('hex')!=='ba933c9a43b159a3a47c1252ae95dec7141264597a245d7aa7b153240da38ab1')throw Error('Different prototype')
const js=html.split('<script>')[1].split('</script>')[0]
function test(name,expr){
 const els={},fake=()=>({value:'',classList:{add(){},remove(){},toggle(){}},style:{},querySelector(){return null},focus(){},setAttribute(){},showModal(){this.open=true},close(){this.open=false}})
 const ctx={innerWidth:1440,window:{},setInterval(){},setTimeout(){},clearTimeout(){},document:{body:fake(),getElementById(id){return els[id]??=fake()},addEventListener(){}}}
 console.log(name,JSON.stringify(vm.runInNewContext(js+'\n;(()=>{'+expr+'})()',ctx)))
}
test('T01',`const d=scan.map(([x,y])=>100*(y/Math.exp(x)-1));return [d.length,d.filter((v,i)=>i%2===0).length,Math.max(...d.filter((v,i)=>i%2===0).map(Math.abs)),d.filter(v=>Math.abs(v)>.2).length,scan[d.findIndex(v=>Math.abs(v)>.2)][0],Math.max(...d)]`)
test('T02',`return Object.values(graphs).map(([p,e])=>[Object.keys(p).length,e.length,e.every(([a,b])=>!!(rec[a]&&rec[b]&&p[a]&&p[b]))])`)
test('T03',`act('view:0');return [L.projects.length,($('map').innerHTML.match(/class="node"/g)||[]).length,L.edges.filter(e=>e.on).length,!!$('map').innerHTML.includes('project:4')]`)
test('T04',`let n=L.jobs.filter(x=>x.s==='done').length;act('rx:open:F-042');act('rx:send:4');return [n,L.jobs.filter(x=>x.s==='done').length,L.jobs.at(-1).agent,L.signals[0].state||'pending']`)
test('T05',`act('rx:open:F-057');act('rx:send:4');act('dismiss:0');return [L.signals[0].state,propagation('F-057').includes('Sent to inbox')]`)
test('T06',`act('rx:open:F-057');act('rx:send:4');let n=L.jobs.length;act('review:0');act('review:0');return [L.jobs.length-n,L.jobs.at(-1).object,L.jobs.at(-1).p]`)
test('T07',`act('rx:locate:13');act('rx:ask:D-031');$('queryX').value='check';$('whoX').value='Codex';act('rx:queue');let j=L.jobs.at(-1);act('view:4');act('rx:point:0');act('view:1');act('job:4');act('rx:open:'+j.object);return [j.snapshot,doc,scan[point][0]]`)
test('T08',`act('rx:revision:3');act('rx:ask:C-017');$('queryX').value='check';act('rx:queue');let j=L.jobs.at(-1);act('rx:open:'+j.object);return [j.snapshot,doc,rec[doc][3]]`)
test('T09',`let n=L.signals.length;enqueue(4,'Format README','Codex');let j=L.jobs.at(-1);finish(L,j);finish(L,j);return [L.signals.length-n,L.edges[L.signals[0].edge].label]`)
test('T10',`let before=L.jobs.length;act('rx:open:F-042');act('rx:send:4');act('review:0');const j=L.jobs.at(-1);return [L.jobs.length-before,j.object,L.projects[j.p].n,j.source,L.jobs[j.source].object]`)
test('T11',`let n=JSON.stringify(graphs.Projects);act('add');$('label').value='NEW';$('q').value='demo';act('create');return [L.projects.length,n===JSON.stringify(graphs.Projects)]`)
test('T12',`act('rx:locate:13');act('rx:series:Coarse');return [point,scan[point][0],scan[point][3]]`)
test('T13',`act('rx:open:Data');parseX('a;b\\n1;2\\n3;4');let k=imports.rows.length;parseX('a,b\\n1,');return [k,!!$('errCSV').textContent,scan.length]`)
test('T14',`act('rx:mode:Projects');act('rx:open:SEED');act('rx:open:Graph');return mode`)
test('T15',`return [rec['C-017'][3],graphs.Evidence[1].some(([a,b])=>a==='EXP-03'&&b==='R-041'),detailX('R-041')[0].includes('EXP-03')]`)
```
