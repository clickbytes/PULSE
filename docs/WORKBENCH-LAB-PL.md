# Stół roboczy oczami naukowca: szczegółowy projekt

**Stan: plan** · zrobione: część w makiecie v2 i w oknie labu (między innymi „Can I rely on this?”, „Needs attention”, „To review”, „What changed”); zostało: reszta, śledzona w #67.

Projekt powstał przed oknem labu w dzisiejszej postaci; kolumny i zdania „dziś w makiecie” są z dnia napisania. Jak okno działa teraz: [UX.md](UX.md), jakimi słowami: [PLAIN-LANGUAGE-PL.md](PLAIN-LANGUAGE-PL.md).

Ten dokument przekłada raport [Na co patrzy naukowiec w laboratorium](research/lab-scientist/REPORT-PL.md) na konkretny projekt okna PULSE. Notatki źródłowe czterech badaczy leżą w [research/lab-scientist/notes](research/lab-scientist/notes/). Punktem wyjścia jest układ z [RESEARCH-MODEL-PL.md](RESEARCH-MODEL-PL.md) i makieta v2 (`design/mockup/workbench.html`).

Wniosek raportu w jednym zdaniu: **szkielet IDE zostaje, zmienia się znaczenie stanów**. Okno ma pokazywać dwie rzeczy: co naukowiec sprawdza, zanim zaufa wynikowi, oraz czego w zapisie brakuje. Nie ma nagradzać stanu „wszystko zielone”.

## 0. Jak czytać

Przy każdej pozycji stoją cztery informacje.

| Pole | Wartości |
|---|---|
| **Dowód** | Skrót źródła z raportu, np. *Pimentel 2019*. Znak † oznacza liczbę, której nie sprawdzono ponownie w źródle. |
| **Dane w PULSE** | **jest**: rdzeń już to zapisuje (plik i typ); **wyliczalne**: da się policzyć z tego, co jest; **nowy zapis**: rdzeń musi zapisać coś nowego; **poza zakresem**. |
| **Makieta** | Plik w `design/mockup/workbench/`, który trzeba zmienić. |
| **Priorytet** | **P1** zmienia znaczenie albo chroni przed błędnym odczytem; **P2** dodaje ważną informację; **P3** wygoda albo później. |

Etykiety interfejsu są po angielsku, tak jak w produkcie. Opis jest po polsku.

---

## 1. Kim jest użytkownik i w jakim trybie pracuje

### 1.1 Dwa tryby pracy

Raport (rozdział o dniu naukowca) opisuje dwa tryby o różnych regułach:

| | Przy stole laboratoryjnym | Przy biurku |
|---|---|---|
| Co robi | Chwyta wartości i obserwacje w chwili zdarzenia | Przepisuje, łączy z plikami z aparatów, analizuje, opisuje, ocenia |
| Czym | Papier, czasem tablet; komputer tylko przy aparacie | Komputer, pliki, arkusze, notebooki |
| Ograniczenia | Rękawiczki, odczynniki, clean room, brak sieci | Przerwy, zebrania, wiele narzędzi naraz |
| Dowód | Kanza i in. 2017 (n=24, obserwacja 4 laboratoriów); Rainbow 2023; 74% martwi się podwójnym wprowadzaniem (Dial-a-Molecule, n=169) | Jäger i in. 2026: arkusze 87%, papier 85%; Rule i in. 2018: notebooki „personal, exploratory, and messy” |

**PULSE jest narzędziem trybu biurkowego.** Nie projektujemy pełnego stołu roboczego na tablet przy stole laboratoryjnym, bo brakuje dowodów, że to działa, a ograniczenia sprzętowe są twarde. Okno musi za to dobrze przyjmować materiał, który przychodzi ze stołu późno i we fragmentach: skany, zdjęcia, wartości przepisane z papieru (§4.7, §6.16).

### 1.2 Persona do scenariuszy

Postać jest fikcyjna. Służy tylko do sprawdzania scenariuszy.

**Ewa, doktorantka w trzecim roku.** Prowadzi badanie SEED: czy dla |s| ≤ 0,02 błąd względny wobec exp(s) mieści się w 0,2%. Pracuje na zbiorze `seed.csv` (17 próbek), widokach coarse (9) i fine (17) oraz regule exp-v1. Programuje jako samouk, jak 90% naukowców (Wilson i in. 2014). Jej promotor, dr Nowak, przegląda wyniki raz w tygodniu na zebraniu zespołu. Za pół roku Ewa przekaże badanie nowemu doktorantowi, Tomkowi.

Ewa nie pyta „czy testy przeszły?”. Pyta:
- czy mogę temu zaufać;
- czego tu brakuje;
- co się zmieniło, odkąd ostatnio patrzyłam;
- co zrobiłam, zanim zobaczyłam dane, a co potem;
- czy dwa potwierdzenia to naprawdę dwa.

---

## 2. Dzień w laboratorium, godzina po godzinie

Każdy wiersz pokazuje, o co Ewa pyta, co PULSE pokazuje, w którym miejscu okna i czego okno **nie może** zrobić. Kolumna „Dziś w makiecie” mówi, czy makieta v2 już to ma.

| Godz. | Sytuacja | Pytanie Ewy | Co pokazuje PULSE (element) | Czego nie robić | Dowód | Dziś w makiecie |
|---|---|---|---|---|---|---|
| 08:30 | Otwiera okno po dwóch dniach | Co się zmieniło? Gdzie skończyłam? | **Start**: „Since your last visit” z listą zmian i ich pochodzeniem. Nowa sekcja „Where you left off”: ostatni dokument, pozycja, ostatnie sprawdzenie i otwarte zakładki. **Checks**: licznik `stale` po nocnym ponownym imporcie danych | Strumień powiadomień zamiast różnicy; dymki na starcie | Parnin i DeLine: wskazówki wznawiania podwoiły odsetek ukończonych zadań; Iqbal i Horvitz 2007 | Częściowo: jest „Since your last visit”, brakuje „Where you left off” i stanu stale |
| 08:45 | Przegląda zmiany | Czy coś dotyczy moich tez? | **History**: zmiany pogrupowane w czasie. Przy każdej: czy dotyczy tez własnych albo zależnych. Przycisk **Mark as seen** zamiast „Mark as reviewed” | Słowo „reviewed” dla „widziałam”; dzwonek przy każdej zmianie | 21 CFR 11.50 †: podpis musi mieć znaczenie; Borkin i in. 2013: grupowanie w czasie | Zmienić etykietę |
| 09:00 | Planuje analizę na dziś | Chcę zapisać plan, zanim zobaczę nowe dane | **Claim editor**: „Freeze analysis plan” zapisuje kryterium, wykluczenia i widoki z numerem w sekwencji zapisu. Późniejsza rewizja tezy ma etykietę liczoną z kolejności: `before data` albo `after data` | Wymuszanie formularza; plan bez znacznika czasu | Simmons i in. †: elastyczność analizy daje 60,7% fałszywie pozytywnych; Claesen i in.: 9 z 27 nie ujawniło odstępstw | Brak (P1, §4.4) |
| 09:30–12:00 | Pracuje przy stole i aparacie | (nie pyta PULSE) | Nic. PULSE nie wymaga obecności przy stole | Udawanie trybu tabletowego | Kanza 2017; Rainbow 2023 | – |
| 12:30 | Wraca z kartką i plikami z aparatu | Gdzie to wpiąć? | **Tasks → Bench material**: wpisy nieuzgodnione (skan, zdjęcie, przepisane wartości). Każdy wpis ma czas wykonania i czas zapisu, a duża różnica między nimi jest oznaczona | Przepisywanie bez śladu źródła; kasowanie kartki | MHRA §6.17: odsyłacze między papierem a systemem; FDA Q12: zakaz kartek do kosza | Brak (P2, §6.16) |
| 13:30 | Uruchamia sprawdzenie na nowych danych | Czy wynik jest ważny? | **Checks**: stan, typ sprawdzenia, pokrycie, środowisko. **Properties → Before you trust this**: lista kontrolna (§3) z jawnym `not recorded` | „Passed”, zielony = prawda | Pimentel 2019: działa 24%, odtwarza 4%; Oreskes i in. †: skończony test nie dowodzi tezy ogólnej | Częściowo: stan i pokrycie są, brakuje typu, środowiska i listy kontrolnej |
| 14:30 | Widzi S013 +0,34% w widoku fine | Błąd danych czy kontrprzykład? | **Problems** w rodzinie *Evidence tensions*: znak `needs decision`, a nie ✕. Peek tezy z danych. Stos pochodzenia pogrupowany w czasie. Niezależność: „F-042 and F-057 share 9 samples” | ✕ „error”, które sugeruje, że trzeba to usunąć; surowy graf jako widok domyślny | FDA Q13: zakaz „testing into compliance”; Errington i in.: werdykt zależy od kryterium (18–79%) | Częściowo: jest peek, stos i wspólne wejścia, ale P1 ma ✕ |
| 15:30 | Kusi ją zawężenie zakresu tezy | Co się stanie, jeśli zawężę? | **Quick fix → Draft narrower scope**: tworzy szkic @3 z etykietą `after data`, odsyłaczem do F-057 i podglądem skutków. Zapis wymaga powodu | Ciche zawężenie; quick fix, który zapisuje od razu | Kerr 1998 † (HARKing); Nosek i in. † (predykcja a postdykcja) | Częściowo: szkic i podgląd są, brakuje etykiety `after data` |
| 16:30 | Zebranie zespołu, promotor ocenia | Co dokładnie przejrzałem i co podpisuję? | **Review**: diff, a obok dane surowe i ślad zmian ocenianego obiektu. W formularzu: zakres (raw data / analysis / interpretation) i znaczenie (reviewed / approved / authored). Wynik: `no issues found` albo `issues found` | Jedna odznaka „approved” na wszystko; ocena bez zakresu | MHRA §6.13–6.15; Wright i in. †: ok. 73% opiekunów nie przejrzało danych surowych | Częściowo: jest diff, powód i Accept/Dismiss, brakuje zakresu, znaczenia i danych surowych |
| 17:30 | Kończy dzień | Co zostawiam na jutro? | **Tasks**: otwarte decyzje. Kontekst zapisuje się automatycznie, a wpis „abandoned because…” kosztuje jedno pole | Wymuszanie podsumowania dnia | Kery i in. 2018: porzucone próby giną pierwsze | Brak (P2) |
| (za miesiąc) | Wycofano zbiór referencyjny używany przez inne badanie | Czy to dotyka mojej tezy? | **Problems**: `possibly affected` z zakresem, który można później zrewidować. Podgląd skutków pokazuje zależnych | Ciche przenoszenie prawdy albo jej brak; ostateczny zakres podany od razu | Hsiao i Schneider: 5,4% cytowań odnotowuje wycofanie; Eklund i in.: zakres sprostowano po fakcie | Brak (P2, §4.1) |
| (za pół roku) | Tomek przejmuje badanie | Gdzie są dane, która wersja jest ostateczna, co nie działało, kogo pytać? | **Handoff package**: miejsce i wersja kanoniczna, porzucone próby z powodami, uzasadnienia decyzji, osoba do kontaktu i „na co uważać” | Release bez uzasadnień | DSJ 2020: 8 z 16 bez dostępu do własnych danych; Vines i in. †: −17% rocznie | Brak (P2, §6.17) |

---

## 3. Lista „Before you trust this”

Raport (rozdział o zaufaniu) pokazuje, że listy kontrolne pism i inspektorów zbiegają się na tych samych pozycjach. Pokazuje też, że same listy słabo zmieniają zachowanie: w Nature pełne raportowanie wzrosło z 0% do ok. 16%, a wymóg ARRIVE nic nie dał w randomizowanym badaniu PLOS ONE. Wniosek: PULSE **wypełnia listę z rekordów**, a braki pokazuje spokojnie. Nie każe wypełniać formularza.

Lista jest sekcją w **Properties** dla obiektów: wynik (finding), sprawdzenie (check), próbka, widok i zbiór. Każda pozycja ma jeden z trzech stanów: wartość z rekordu, `not recorded` (rekord nie mówi) albo `not applicable` (z powodem).

| # | Pozycja (etykieta) | Pytanie naukowca | Skąd PULSE wie | SEED dziś | Stan w Problems |
|---|---|---|---|---|---|
| 1 | **Unit and N** | Co jest jednostką analizy i ile ich jest? | **jest**: `rules::Coverage.samples`, `View.ids` | 17 próbek (fine), 9 (coarse); jednostka: punkt siatki s | – |
| 2 | **Replicates** | Biologiczne czy techniczne? Ile? | **nowy zapis**: pole w manifeście zbioru | `not recorded`. Każde s występuje raz | info: „N counts grid points, not replicates” |
| 3 | **Controls** | Czy są kontrole pozytywne i negatywne? | **nowy zapis** | `not applicable` (porównanie z funkcją analityczną), z powodem | – |
| 4 | **Exclusions** | Co wykluczono i według jakiej reguły? | **wyliczalne**: różnica wierszy zbioru i widoku (`ViewOverlap.left_only` / `right_only`) | Nic nie wykluczono: coarse to podzbiór siatki, a nie wykluczenie | info, gdy wykluczenie nie ma reguły |
| 5 | **Material identity** | Czy materiał jest jednoznaczny (seria, RRID, uwierzytelnienie)? | **nowy zapis**; dla zbioru danych **jest** skrót (`FrozenInput.hash`) | D-031@1, skrót sha256, `synthetic: true` | info dla danych syntetycznych |
| 6 | **Randomisation / blinding** | Czy kolejność i ocena były zaślepione? | **nowy zapis** | `not applicable`, z powodem | – |
| 7 | **Planned before data?** | Czy kryterium i analizę ustalono przed obejrzeniem danych? | **wyliczalne** z sekwencji zapisu (§4.4) | Kryterium: **tak**, R-009 „Tolerance declared before comparison.”, przed R-014. Zakres @2: **nie**, R-023 „Scope restricted to the interval [-0.02, 0.02].” po R-019 „Wider scan reported a violation outside the later domain. Raw file unavailable.” | warning: „Scope narrowed after data (R-019 → R-023)” |
| 8 | **Effect and uncertainty** | Jak duży efekt i z jakim przedziałem? | **jest** wartość (`Observation.value`); przedział: **nowy zapis** | max 0,16% (coarse), S013 +0,34% (fine); przedział `not recorded` | – |
| 9 | **Environment** | W jakim środowisku liczono (interpreter, biblioteki, system, ziarno)? | **nowy zapis**: `Observation` ma `input_hash`, ale nie ma środowiska | `not recorded` | info dla sprawdzeń obliczeniowych |
| 10 | **Independent of** | Od czego ten dowód jest niezależny, a od czego nie? | **jest** dla próbek (`ViewOverlap.shared`); reszta: **nowy zapis** (§4.6) | F-042 i F-057 dzielą 9 próbek; reszta `not recorded` | warning (P2 w danych makiety) |

**Jak to wygląda.** Sekcja ma nagłówek `Before you trust this · 4 of 10 recorded`. Pozycje `not recorded` mają szary kolor i puste kółko, bez czerwieni. Kliknięcie w pozycję otwiera rekord, z którego pochodzi wartość, albo miejsce, gdzie można ją dopisać. Wszystkie pozycje mieszczą się w jednym zwijanym bloku, więc wystarczają dwa poziomy ujawniania (Nielsen).

**Ważna obserwacja z danych SEED.** Historia SEED (`fixtures/seed/history.json`) sama zawiera zawężenie po obejrzeniu danych:
- R-019 brzmi „Wider scan reported a violation outside the later domain. Raw file unavailable.”;
- R-023 brzmi „Scope restricted to the interval [-0.02, 0.02].”.

Zakres C-017@2 dostaje więc etykietę `after data`, a mimo to F-057 podważa tezę w nowym zakresie. To jest dokładnie przypadek, który literatura opisuje jako HARKing.

Druga obserwacja z tego samego wpisu: dane surowe wyniku, który wywołał zawężenie, są niedostępne („Raw file unavailable”). Lista kontrolna pokazuje to jako `raw data unavailable` przy R-019. Oba fakty są zadeklarowane, a nie zapisane przez PULSE, i makieta powinna je pokazać wprost (§10, P1).

---

## 4. Katalog stanów

### 4.1 Stany sprawdzenia (Checks)

Dziś rdzeń ma trzy wyniki (`verification::CheckResult`), a makieta dokłada dwa stany bez wyniku. Raport wskazuje trzy brakujące stany: `stale` (Origin, KNIME, `dvc status`), `disabled` (MATLAB) i `possibly affected` (Eklund).

Każdy stan ma kształt, słowo i kolor. Kolor tylko wzmacnia, nigdy nie występuje sam (WCAG 1.4.1; zaburzenia widzenia barw ma 8% mężczyzn, Crameri i in.).

| Stan (etykieta) | Kształt | Kolor | Co znaczy | Czego **nie** znaczy | Skąd | Priorytet |
|---|---|---|---|---|---|---|
| `within threshold` | ✓ | zielony | Wartość nie przekracza progu na sprawdzonych próbkach | Że teza jest prawdziwa; że próbki pokrywają zakres tezy | **jest**: `CheckResult::AtOrBelowThreshold` | – |
| `above threshold` | ▲ (zamiast ✕) | czerwony | Wartość przekracza próg | Że trzeba to „naprawić”; że dane są błędne | **jest**: `AboveThreshold` | P1 |
| `unavailable` | — | szary | Nie da się policzyć (brak wartości, nieskończoność, brak celu) | Że wynik jest zły | **jest**: `Unavailable` | – |
| `declared` | ◌ (przerywany okrąg) | szary | Przebieg opisany w pliku, nigdy niewykonany przez PULSE | Że przebieg się odbył | **jest** w makiecie (`history.json`) | – |
| `not run` | ○ | szary | Sprawdzenie zdefiniowane, nieuruchomione | – | **wyliczalne** | – |
| `stale` | ◐ | bursztyn | Wejścia zmieniły się od przebiegu (skrót pliku ≠ zamrożony skrót) | Że wynik jest błędny; tylko że jest nieaktualny | **wyliczalne**: `Observation.input_hash`, `FrozenInput.hash` (`src/verification.rs`) wobec bieżącego pliku | **P1** |
| `disabled` | ⊘ | szary | Sprawdzanie wyłączone albo reguła niedostępna | Że nie ma problemów | **wyliczalne** (brak reguły albo celu) | P2 |
| `possibly affected` | ◇ | bursztyn | Wspólne źródło (narzędzie, zbiór, odczynnik) zostało wycofane lub poprawione; zakres jeszcze niepewny | Że wynik jest na pewno zły | **jest** mechanizm: `EditorialChange::Withdraw`, `ReviewGraph::direct_dependents` (DOMAIN, reguła 4: „marks dependents for review”) | P2 |

**Zbiorcze przeliczenie.** Stan `stale` grupuje się w jeden wpis, np. „37 checks stale after re-import of seed.csv”, z akcją `Re-run stale checks`. Raport (rozdział o uwadze) definiuje powódź jako ponad 10 zdarzeń w 10 minut (IChemE, źródło wtórne).

### 4.2 Typ sprawdzenia

Każde sprawdzenie ma jeden typ. Typ ma stały opis tego, czego wynik pozytywny **nie** dowodzi. Opis jest widoczny w Properties i w podpowiedzi stanu (Goodman i in. †; Oberkampf i Trucano †).

| Typ (etykieta) | Co sprawdza | Wynik pozytywny nie dowodzi, że… | SEED |
|---|---|---|---|
| `computation` | Obliczenie daje deklarowaną wartość z danych | …dane lub metoda są właściwe | – |
| `internal consistency` | Dane zgadzają się ze sobą (sumy, jednostki, zakresy) | …dane odpowiadają rzeczywistości | – |
| `methods reproduction` | Ta sama metoda na tych samych danych daje ten sam wynik | …wynik powtórzy się na nowych danych | – |
| `results replication` | Nowe dane, ta sama metoda, zgodny wynik | …teza zachodzi poza zbadanym zakresem | – |
| `threshold check in scope` | Wartości mieszczą się w progu na próbkach z zakresu tezy | …teza zachodzi między próbkami albo poza siatką | exp-v1 na coarse i fine |

**Surowość** (Mayo 2018 †). Pole `Could this check have failed?` przyjmuje `yes` (podać, jaki wynik byłby negatywny), `no` albo `not recorded`. Sprawdzenie z `no` jest rysowane słabiej, a CodeLens go nie liczy. Dla SEED: exp-v1 na fine **mógł** wypaść negatywnie i wypadł (S013), więc ma pełną wagę.

### 4.3 Status tezy

Status już jest wyliczany, nie ustawiany (RESEARCH-MODEL §3). Zostaje. Dochodzą kwalifikatory przy statusie:

| Kwalifikator | Kiedy | Przykład SEED |
|---|---|---|
| `after data` | Rewizja zakresu lub kryterium zapisana po wyniku, który ją wywołał (§4.4) | C-017@2: zakres z R-023 po R-019 |
| `0 independent` | Wszystkie dowody wspierające dzielą wejście (§4.6) | Jest tylko F-042, więc wsparcie nie ma niezależnego potwierdzenia |
| `stale evidence` | Któryś dowód ma stan `stale` | – |
| `review outdated` | Ostatnia ocena powstała przed nowszym dowodem | Supported przy R-031, a F-057 od R-041 |

Status pokazuje się z linkiem `Why?`. Kwalifikatory to małe etykiety obok statusu, każda ze źródłem.

### 4.4 Czas: zdarzenie, zapis i „przed danymi albo po danych”

DOMAIN, reguła 3, rozdziela czas zdarzenia i czas zapisu. Rdzeń już to robi dla redakcji i ocen: `EditorialEvent { sequence, recorded_at, occurred_at }` i `RecordedAssessment { sequence, occurred_at }`. Raport (rozdział o brakach) dodaje trzecią oś: **chwila decyzji względem danych**.

**Reguła wyliczenia.** Rewizja tezy (zakres, kryterium, próg, założenia) dostaje etykietę `after data`, gdy w sekwencji zapisu jest wcześniej wynik dotyczący tej tezy lub jej poprzedniej rewizji, a rewizja powołuje się na ten wynik albo zmienia część, której on dotyczył. W przeciwnym razie dostaje `before data`. Gdy sekwencja jest nieznana (historia tylko zadeklarowana), etykieta brzmi `order declared`, z pochodzeniem `declared`.

| Etykieta | Wygląd | Dane w PULSE |
|---|---|---|
| `before data` | szara, z sekwencją | **wyliczalne** dla zapisów w dzienniku |
| `after data` | bursztyn, z linkiem do wyniku-przyczyny | **wyliczalne** dla dziennika; dla SEED **zadeklarowane** (kolejność R-019 → R-023 z `history.json`) |
| `order declared` | szara przerywana | dla historii z pliku |

**„Freeze analysis plan”** to nowy zapis: kryterium, widoki i reguły wykluczeń z numerem w sekwencji. Plan nie blokuje pracy. Pozwala tylko później wyliczyć etykiety i pokazać odstępstwa mechanicznie, a nie zostawiać tego autorowi (Claesen i in.).

### 4.5 Ocena (Review)

Rdzeń ma: `verification::Assessment { decision: Accept|Dismiss, reviewer, reason }`, rolę dowodu `EvidenceRole { Supports, Challenges, Inconclusive, OutsideScope }` i stan przeglądu `ReviewState { Proposed, Accepted, Dismissed, Withdrawn }`. Raport (rozdział o przeglądzie) dodaje dwa wymiary znane z praktyki regulowanej:

| Pole | Wartości | Dowód | Dane |
|---|---|---|---|
| **Scope reviewed** | `raw data`, `analysis`, `interpretation` (wybór wielokrotny) | MHRA §6.13–6.15; FDA Q7–Q8 | **nowy zapis** |
| **Meaning** | `reviewed`, `approved`, `authored` | 21 CFR 11.50 †; MHRA §6.14 | **nowy zapis** |
| **Finding of the review** | `no issues found`, `issues found` (z listą) | MHRA §6.15: przegląd kończy się wyraźnym stwierdzeniem | **nowy zapis** |
| Decision | `Accept`, `Dismiss` | – | **jest** |
| Reason | tekst, wymagany | 21 CFR 58.130 | **jest** |

**Problem w Problems:** „Raw data not reviewed by a second person” (info) pojawia się, gdy żadna ocena przyjętego dowodu nie ma zakresu `raw data` od innej osoby niż autor.

### 4.6 Niezależność dowodów

DOMAIN, reguła 5: „A shared dataset is a dependency, not an independent replication.” Rdzeń liczy wspólne próbki (`ViewOverlap.shared`). Raport (rozdział o zgodności pozornej) podaje kolejne wymiary: replikacje z udziałem autorów oryginału udają się w ok. 92% przypadków, niezależne w ok. 65% (Makel i in.).

| Wymiar | Pytanie | Dane |
|---|---|---|
| Samples / data | Czy dowody dzielą wiersze albo zbiór? | **jest** (`ViewOverlap`) |
| Material | Ta sama seria odczynnika, linia komórkowa, próbka fizyczna? | **nowy zapis** |
| Instrument | Ten sam aparat albo kalibracja? | **nowy zapis** |
| Code and version | Ten sam skrypt i ta sama wersja biblioteki? | **nowy zapis** (z §3, pozycja 9) |
| People and lab | Ci sami autorzy albo to samo laboratorium? | **jest** częściowo: `author` i `reviewer` w zapisach |
| Analysis decisions | Te same wybory analityczne (próg, wykluczenia)? | **wyliczalne** z reguły i widoku |
| Primary source | To samo źródło pierwotne (podwójna publikacja)? | **nowy zapis** |

**Wygląd.** W CodeLens: `1 supports (0 independent) · 1 challenges · coverage 9/17`. Przy dowodzie w Properties: lista wymiarów z ✓ „independent”, ● „shared” albo ○ „not recorded”. Brak zapisu nie liczy się jako niezależność.

### 4.7 Zobaczone a ocenione

Rdzeń i interfejs mają już „Since confirmed visit” (`ui/src/solution/visits.rs`, `Basis::Confirmed`). Zmiana dotyczy tylko słów:

| Dziś | Po zmianie | Dlaczego |
|---|---|---|
| „Mark as reviewed” (makieta) | **Mark as seen** | W praktyce regulowanej „reviewed” to znaczenie podpisu. Potwierdzenie „widziałam” nie może się z nim zlewać |
| „reviewed at R-031” (CodeLens) | **seen at R-031** | Jak wyżej |
| „Since confirmed visit” | bez zmian | Opisuje zapis wizyty, a nie ocenę |

---

## 5. Panel Problems: dwie rodziny zamiast jednej listy błędów

### 5.1 Dlaczego

W IDE każdy wpis w Problems to wada do usunięcia, a cel to zero. W badaniu przekroczenie progu albo sprzeczny dowód to **informacja**, nie wada. Nagradzanie zera popycha do ponawiania testu, aż przejdzie (FDA Q13 zabrania tego wprost), i do zawężania tezy po obejrzeniu danych. Raport (rozdział o IDE) dodaje do tabeli różnic w RESEARCH-MODEL §5 trzy wiersze: cel, eksploracja i chwila decyzji.

### 5.2 Nowy podział

| Rodzina (nagłówek) | Co obejmuje | Znak | Akcje | Cel |
|---|---|---|---|---|
| **Record issues** | Wady zapisu: brak jednostki, serii, celu, zerwany link, `stale`, `not recorded` w liście kontrolnej, brak oceny danych surowych | ⚠ ostrzeżenie, ⓘ info | Quick fixes (dopisz, przelicz, połącz) | Mogą zejść do zera |
| **Evidence tensions** | Przekroczenie progu, sprzeczne dowody, wspólne wejścia, przestarzała ocena, zawężenie po danych | ◆ `needs decision` | Tylko decyzje: ocena z powodem, rewizja jako szkic, `Mark inconclusive` | **Nie** mają schodzić do zera. Kończą się decyzją zapisaną z powodem |

Rodziny są dwiema grupami w jednym panelu, z osobnymi licznikami w zakładce: `PROBLEMS 3 · TENSIONS 4`. Pasek stanu też liczy je osobno (§6.15).

### 5.3 Problemy P1–P7 z makiety po zmianie

| Dziś | Rodzina i znak po zmianie | Nowy tekst (EN) | Dlaczego |
|---|---|---|---|
| P1 ✕ error „S013 +0.34% exceeds 0.2%” | Tension ◆ | „S013 +0.34% above the 0.2% threshold · C-017@2 · fine” | To kontrprzykład, a nie błąd zapisu |
| P2 ⚠ „RUN-031 and RUN-041 share 9 inputs” | Tension ◆ | „F-042 and F-057 share 9 samples: not independent” | Napięcie w ocenie dowodów |
| P3 ⚠ „Scope is the entire interval, but checks cover only finite grids” | Tension ◆ | „Claim covers the whole interval; checks cover 17 grid points” | Wymaga decyzji o zakresie albo typie sprawdzenia |
| P4 ⓘ „declared, not executed” | Record issue ⓘ | bez zmian | Stan zapisu |
| P5 ⓘ „H-03 target unavailable” | Record issue ⚠ | „H-03 has no record: the test link points nowhere” | Zerwany link, który da się naprawić |
| P6 ⓘ „Dataset is synthetic” | Usunąć z Problems | znacznik na pasku tytułu i w Properties | To kontekst, a nie problem (§7) |
| P7 ⚠ „Status Supported at R-031 rests on F-042…” | Tension ◆ | „Review outdated: Supported at R-031 predates F-057 (R-041)” | Wymaga nowej oceny |
| nowy | Tension ◆ | „Scope narrowed after data: R-019 → R-023 (raw file of R-019 unavailable)” | §3, pozycja 7; `history.json` |
| nowy | Record issue ⓘ | „N counts grid points; replicates not recorded” | §3, pozycja 2 |
| nowy | Record issue ⓘ | „Raw data of F-057 not reviewed by a second person” | §4.5 |

### 5.4 Przyczyna przed skutkiem

Jeżeli problem wynika z innego (np. `stale` po imporcie powoduje 12 przestarzałych statusów), przyczyna stoi na górze, a skutki są zwinięte pod nią. Tak robi LabVIEW Error List. Każdy wpis ma adres i otwiera się podwójnym kliknięciem (MATLAB, LabVIEW). Szum eksploracji, czyli duplikaty, porzucone warianty i nieużywane wpisy, **nie** trafia do Problems (Kery i Myers).

### 5.5 Quick fixy: dokładne etykiety i skutki

Każdy quick fix mówi, co utworzy, i niczego nie zapisuje bez powodu.

| Etykieta | Tworzy | Zapis wymaga | Uwagi |
|---|---|---|---|
| `Draft narrower scope (after data)` | Szkic rewizji z etykietą `after data` i linkiem do wyniku-przyczyny | Powodu; podgląd skutków otwiera się pierwszy | Słowo „after data” jest w samej etykiecie, nie w przypisie |
| `Mark inconclusive…` | Szkic oceny z rolą Inconclusive | Powodu; pokazuje, jakie efekty przedział wyklucza, jeśli przedział jest zapisany | Wynik nieistotny to nie „brak efektu” (Amrhein i in. †) |
| `Request independent check` | Lokalne zadanie weryfikacji na zamrożonej próbce | – | Opisuje, w którym wymiarze nowe sprawdzenie będzie niezależne |
| `Re-run stale checks` | Nowe próby (`Action::Retry`) | – | Nie nadpisuje starych wyników; stare zostają w historii (21 CFR 58.130) |
| `Record replicates…` | Wpis w manifeście zbioru | – | Opcjonalny |
| `Open the run that produced it` | Nic | – | Nawigacja |

---

## 6. Okno element po elemencie

W każdej tabeli: **Z**: zostaje, **D**: dochodzi, **M**: zmienia się, **U**: usunąć.

### 6.1 Pasek tytułu

| | Element | Szczegół | Dowód | Prio |
|---|---|---|---|---|
| Z | Back / Forward, Command Center | – | – | – |
| Z | Znacznik `synthetic data` | Przejmuje rolę dawnego P6 | MHRA: dane surowe to „first-capture” | – |
| M | Dzwonek | Tylko zmiany w tezach własnych lub zależnych, zawsze z powodem, bez dymków i dźwięku (§7) | Iqbal i Bailey; Stothart i in. | P1 |

### 6.2 Activity bar

| | Element | Szczegół | Prio |
|---|---|---|---|
| Z | Explorer, Search, History, Checks, Review, Records | – | – |
| M | Liczniki | Checks liczy `above` + `stale`, a nie tylko `above`. History liczy zmiany dotyczące **moich** tez. Review liczy oczekujące na **mnie** | P2 |

### 6.3 Explorer

| | Element | Szczegół | Dowód | Prio |
|---|---|---|---|---|
| Z | Drzewo badania i dekoracje problemów | – | – | – |
| M | Dekoracje | Dwa znaki: ◆ napięcie i ⚠ wada zapisu, a nie jedna kropka | §5 | P2 |
| D | Węzeł `Bench material (n)` | Wpisy ze stołu nieuzgodnione | MHRA §6.17 | P2 |
| D | Węzeł `Abandoned (n)` | Porzucone próby z powodem, domyślnie zwinięte | Kery i in. 2018 | P3 |

### 6.4 Search

| | Element | Szczegół | Dowód | Prio |
|---|---|---|---|---|
| Z | References (Shift+F12) | – | – | – |
| D | Filtr po dacie i okresie | Dawną pracę szuka się po dacie | Kanza 2017; odnajdywanie to najczęstsze życzenie, 83% (Jäger 2026) | P2 |

### 6.5 History

| | Element | Szczegół | Dowód | Prio |
|---|---|---|---|---|
| M | „Mark as reviewed” → **Mark as seen** | §4.7 | 21 CFR 11.50 † | **P1** |
| D | Etykiety `before data` / `after data` przy rewizjach | §4.4 | Simmons †; Claesen | **P1** |
| D | Grupowanie w czasie (dzień, tydzień) | Grupowanie w czasie bije surowy graf | Borkin i in. 2013 | P2 |
| D | Dwa zegary w wierszu | „occurred 12 Mar · recorded 14 Mar”, z flagą przy dużej różnicy | DOMAIN, reguła 3; ALCOA „contemporaneous” | P2 |
| D | Korekty | Oryginał przekreślony, ale widoczny; obok powód, autor i data | 21 CFR 58.130(e); MHRA §6.9 | P2 |

### 6.6 Checks (widok boczny i zakładka panelu)

| | Element | Szczegół | Dowód | Prio |
|---|---|---|---|---|
| Z | Linia podsumowania z pokryciem i uwagą „within threshold on a finite grid is not a proof” | – | Oreskes † | – |
| M | Stany | Pełny katalog z §4.1 i kształty z §4.1 | Origin, KNIME, MATLAB | **P1** |
| D | Kolumna typu (§4.2) i surowości | – | Goodman †; Mayo † | P2 |
| D | Kolumna środowiska | `rustc 1.83 · seed 42 · Windows`, z flagą, gdy sprawdzenie biegło w innym środowisku niż poprzednie | Glatard †; Henderson † | P3 |
| D | `Re-run stale checks` | Zbiorczo, bez nadpisywania | – | P1 |

### 6.7 Review (widok boczny)

| | Element | Szczegół | Prio |
|---|---|---|---|
| Z | Lista oczekujących | – | – |
| M | Podział | `Waiting for me` oraz `Waiting for others` | P2 |

### 6.8 Records

Bez zmian w tej fazie: decyzja O23 jest otwarta.

### 6.9 Start

| | Element | Szczegół | Dowód | Prio |
|---|---|---|---|---|
| Z | Since your last visit | – | – | – |
| D | **Where you left off** | Ostatni dokument z pozycją i zaznaczeniem, ostatnie sprawdzenie, otwarte zakładki, ostatnia niedokończona decyzja | Parnin i DeLine | **P1** |
| M | Liczniki w nagłówku | „3 record issues · 4 tensions · 2 stale”, zamiast „errors” i „warnings” | §5 | P1 |
| D | Kolejka materiału ze stołu | Liczba nieuzgodnionych wpisów i najstarszy z nich | MHRA §6.17 | P2 |

### 6.10 Edytor tezy

| | Element | Szczegół | Dowód | Prio |
|---|---|---|---|---|
| Z | Status z „Why?”, sekcje Statement / Scope / Criterion / Assumptions | – | – | – |
| M | CodeLens | `1 supports (0 independent) · 1 challenges · coverage 9/17 · 8 revisions · seen at R-031` | Makel; Errington | **P1** |
| D | Etykieta przy zakresie | `after data · R-019 → R-023` | §3, pozycja 7 | **P1** |
| D | `Freeze analysis plan` | §4.4 | – | P2 |
| D | Kryterium „powtórzone” przy każdym werdykcie | Np. „replicated: same sign and within 2× effect” | Errington: 18–79% w zależności od kryterium | P2 |
| U | Szablony obowiązkowe | Szablony mają być opcjonalne i edytowalne | Kanza 2017; 79% chce własnych szablonów (Jäger 2026) | – |

### 6.11 Edytor danych

| | Element | Szczegół | Dowód | Prio |
|---|---|---|---|---|
| Z | Reszty, wybór widoku, linie ±0,2%, wspólna próbka | – | – | – |
| D | Przy małym n domyślnie punkty, bez słupków średnich | – | Weissgerber i in.: 85,6% prac z fizjologii używało wykresów słupkowych | P2 |
| D | Typ słupka błędu i n w etykiecie osi, a nie w legendzie | SD / SE / CI | Belia i in. †: mylenie SE i CI | P2 |
| D | Próg opisany jako reguła decyzji | „Decision rule: |Δ| ≤ 0.2% (exp-v1, declared at R-009)” | ASA 2016 † | P2 |
| D | Wykluczenia widoczne na wykresie | Puste znaczniki z powodem | MHRA §6.9: wszystkie przetworzenia widoczne | P3 |

### 6.12 Compare

| | Element | Szczegół | Prio |
|---|---|---|---|
| Z | Diff @1 ↔ @2 z „not recorded for @1” | – | – |
| D | Przy porównaniu dwóch efektów przedział **różnicy**, a nie dwa osobne | Nieuwenhuis i in. †: połowa prac myliła „istotne a nieistotne” z różnicą | P3 |
| D | Etykiety `before data` / `after data` po obu stronach | – | P1 |

### 6.13 Edytor Review

| | Element | Szczegół | Dowód | Prio |
|---|---|---|---|---|
| Z | Diff, dowody, powód wymagany | – | – | – |
| D | Zakładki `Raw data` i `Audit trail` obok diffu | „similar to assessing cross-outs on paper” | FDA Q7–Q8 | **P1** |
| D | Pola Scope reviewed, Meaning i wynik przeglądu | §4.5 | MHRA §6.13–6.15 | **P1** |
| M | Accept / Dismiss | Napis na przycisku mówi, co zostanie zapisane, np. „Accept: record reviewed (raw data, analysis)” | 21 CFR 11.50 † | P2 |

### 6.14 Properties

| | Element | Szczegół | Prio |
|---|---|---|---|
| Z | Tożsamość, rewizja, pochodzenie, stos pochodzenia, relacje | – | – |
| D | Sekcja **Before you trust this** (§3) | – | **P1** |
| D | Sekcja **Independence** (§4.6) | – | P2 |
| M | Stos pochodzenia | Pogrupowany w czasie, zwijany poziomami (Borkin; trzy profile Workflow Run RO-Crate) | P2 |

### 6.15 Pasek stanu

| | Dziś | Po zmianie | Dowód | Prio |
|---|---|---|---|---|
| M | `✕ 1 ⚠ 3 · checks 1/4` | `3 issues · 4 tensions · 1 within · 2 above · 2 stale · checked 12:04` (kształt plus słowo) | MATLAB: zielony wskaźnik i osobny stan „disabled”. „1/4” bywa czytane jako odsetek sukcesów (do sprawdzenia, §10) | **P1** |
| D | – | Stan „checks off” albo „not run yet”, wyrażony wprost | Krytyka ciemnego kokpitu: brak sygnału nie może udawać „wszystko w porządku” | P2 |
| Z | `as of …`, `local · read only`, `2 / 2 sources` | – | – | – |

### 6.16 Materiał ze stołu (nowy)

Wpis ze stołu to rekord typu `external or paper` z polami:
- **źródło:** skan, zdjęcie albo przepisanie;
- **czas wykonania** i **czas zapisu**;
- **kto przepisał**;
- **kto zweryfikował i kiedy**;
- **odsyłacz** do strony zeszytu albo pliku.

Wpis bez weryfikacji ma stan `unreconciled` w Tasks. Duża różnica między wykonaniem a zapisem dostaje flagę z progiem do ustalenia. Dane: **nowy zapis**. Priorytet P2, faza do decyzji (O26).

### 6.17 Paczka przekazania (rozszerzenie S-E)

Pola:
- miejsce i wersja kanoniczna danych;
- porzucone próby z powodami;
- decyzje z uzasadnieniem, w stylu ADR (Nygard †);
- osoba do kontaktu;
- „na co uważać”.

Kryterium przekazania: każde napięcie ma zapisaną decyzję z powodem. Nie „zero problemów”. Eksport do PROV i RO-Crate ma poziomy szczegółowości. Dane: częściowo **jest** (rewizje, relacje, oceny), reszta to **nowy zapis**. Priorytet P2.

### 6.18 Graf dowodów

| | Szczegół | Dowód | Prio |
|---|---|---|---|
| M | Otwiera się tylko na żądanie. Domyślny widok pochodzenia to stos w Properties | Borkin i in. 2013 | P2 |

---

## 7. Budżet uwagi

Zasady zarządzania alarmami pochodzą z przemysłu i medycyny. Do oprogramowania badawczego przenosimy je **przez analogię** (raport, rozdział o uwadze). Liczby to cele projektowe, nie normy.

| Reguła | Szczegół | Dowód |
|---|---|---|
| R1. W normie cisza, ale jawna | Pasek stanu pokazuje wprost „no new issues since 08:30”, a nie pustkę | Ciemny kokpit Airbusa; krytyka jego braku sygnału (opinia) |
| R2. Odzywa się tylko to, co wymaga działania | Dzwonek: zmiany w moich lub zależnych tezach, nowe napięcia, oceny czekające na mnie. Nigdy: każda zmiana w źródłach | Alarmy kliniczne: 72–99% fałszywych albo niewymagających działania (AHRQ) |
| R3. Dostarczanie w punktach przerwania | Koniec przebiegu, zapis, zmiana zakładki. Bez dymków, dźwięku i przejmowania fokusu | Iqbal i Bailey: wstrzymanie do przerwy zmniejsza frustrację |
| R4. Cel: < 1 przerwanie na 10 minut | Mierzone lokalnie; po przekroczeniu grupowanie | ISA-18.2 (źródła wtórne) |
| R5. Powódź jako jeden wpis | > 10 zdarzeń w 10 minut daje jeden zbiorczy wpis z liczbą | IChemE (źródło wtórne) |
| R6. Przyczyna przed skutkiem | §5.4 | LabVIEW Error List |
| R7. Stan kodowany potrójnie | Kształt, słowo i kolor; czytnik ekranu czyta poziom, obiekt, komunikat i działanie | WCAG 1.4.1; Hollifield (źródło wtórne) |
| R8. Kontekst ≠ problem | Dane syntetyczne, tylko do odczytu i widok historyczny to znaczniki, a nie wpisy w Problems | – |
| R9. Najwyżej dwa poziomy ujawniania | Pasek stanu → panel → miejsce w danych | Nielsen |

---

## 8. Słownictwo

### 8.1 Słowa interfejsu

| Etykieta (EN) | Znaczy | Nie używać zamiast |
|---|---|---|
| `within threshold` / `above threshold` | Wynik reguły na sprawdzonych próbkach | `passed` / `failed` |
| `stale` | Wejścia zmieniły się od przebiegu | `invalid` |
| `declared, not executed` | Opisane w pliku, niewykonane | `done` |
| `possibly affected` | Wspólne źródło wycofane lub poprawione; zakres niepewny | `broken` |
| `needs decision` | Napięcie w dowodach | `error` |
| `seen` | Widziałam zmianę | `reviewed` |
| `reviewed` / `approved` / `authored` | Znaczenie podpisu przy ocenie | jedna odznaka `approved` |
| `before data` / `after data` | Chwila decyzji względem wyniku | `pre-registered` (to osobna instytucja) |
| `not recorded` | Rekord nie mówi | `none`, `0` |
| `0 independent` | Żaden dowód wspierający nie jest niezależny | brak etykiety |

### 8.2 Słowa zakazane bez kwalifikatora

`passed`, `valid`, `verified`, `proven`, `significant` (jako dwustanowa odznaka), `approved` bez zakresu, `all green`, `0 problems` jako cel.

### 8.3 Separator dziesiętny

Raport zauważył, że RESEARCH-MODEL miesza „0,2%” z „0.2%”. Reguła: **interfejs po angielsku używa kropki** („0.2%”), a **tekst polskich dokumentów używa przecinka** („0,2%”). Dane w plikach zawsze z kropką. Lokalizacja polskiego interfejsu, jeśli powstanie, musi to rozstrzygnąć osobno. Notatki nie znalazły żadnego źródła o lokalizacji narzędzi naukowych.

---

## 9. Co rdzeń PULSE już ma

| Potrzeba | Stan | Gdzie |
|---|---|---|
| Stan `stale` | **wyliczalne** | `Observation.input_hash`, `FrozenInput { path, revision, hash }` w `src/verification.rs`; porównanie z bieżącym plikiem |
| `Re-run stale checks` bez nadpisywania | **jest** | `verification::Action::Retry`; próby zostają w `Task.attempts` |
| Dwa zegary | **jest** dla redakcji i ocen | `EditorialEvent { sequence, recorded_at, occurred_at }`, `RecordedAssessment { sequence, occurred_at }` |
| `before data` / `after data` | **wyliczalne** z dziennika; dla SEED tylko zadeklarowane | sekwencja wyżej; `fixtures/seed/history.json` (kolejność R-019 → R-023) |
| Ocena: decyzja, recenzent, powód | **jest** | `verification::Assessment`, `Action::Assess` |
| Ocena: zakres, znaczenie, wynik przeglądu | **nowy zapis** | rozszerzenie `Assessment` i `RecordedAssessment` |
| Rola dowodu, stan przeglądu | **jest** | `EvidenceRole`, `ReviewState` w `src/solution/relations.rs` |
| Wycofanie i zależni | **jest** | `EditorialChange::Withdraw`, `ReviewGraph::direct_dependents` w `src/solution/evidence.rs` |
| Niezależność: próbki | **jest** | `ViewOverlap { shared, left_only, right_only }` w `src/solution/experiment/lineage.rs` |
| Niezależność: pozostałe wymiary | **nowy zapis** | manifest zbioru i przebiegu |
| Pokrycie | **jest** | `rules::Coverage { samples, grid_points_declared, grid_points_in_view }` |
| N i jednostka | **jest** częściowo | `Coverage.samples`; „replicates” to **nowy zapis** |
| Środowisko obliczeń | **nowy zapis** | rozszerzenie `Observation` |
| Wizyta potwierdzona | **jest** | `ui/src/solution/visits.rs` (`Basis::Confirmed`); `src/solution/startup.rs` (`StartupStatus`) |
| Plan analizy zamrożony | **nowy zapis** | nowy rekord w dzienniku |
| Materiał ze stołu | **nowy zapis** | nowy rodzaj rekordu |
| Pola przekazania | **nowy zapis**, częściowo z istniejących | rewizje, relacje i oceny są; uzasadnienia i porzucone próby to nowy zapis |
| Eksport PROV i RO-Crate | **poza zakresem** w tej fazie | – |

Wniosek: większość zmian P1 da się zrobić **bez nowych zapisów w rdzeniu**:
- stan `stale`;
- kształty i słowa stanów;
- dwie rodziny problemów;
- „Mark as seen”;
- etykiety `after data` dla dziennika;
- CodeLens z niezależnością próbek;
- liczniki na pasku stanu.

Nowych zapisów wymagają: zakres i znaczenie oceny, środowisko, wymiary niezależności, plan, materiał ze stołu i przekazanie.

---

## 10. Zmiany w makiecie v2

**Stan 2026-12-18:** wiersze P1 są wprowadzone do makiety v2 (`design/mockup/workbench.html`). Doszedł też scenariusz S-G (`#scenario=stale`), oznaczony jako hipotetyczny, bo w fixture'ach nie ma nowszego `seed.csv`. Nowe zdjęcia: `trust`, `independence`, `stale`, `review-scope`, `review-raw` i `review-audit`. Wiersze P2 i P3 czekają na decyzje O25–O28.

**Słowa:** teksty interfejsu idą za słownikiem prostego języka w [PLAIN-LANGUAGE-PL.md](PLAIN-LANGUAGE-PL.md) (O29).

| Prio | Plik | Zmiana |
|---|---|---|
| P1 | `data/workbench.json` | `problems`: pole `family` (`record` albo `tension`), znak `needs decision`, nowe teksty i trzy nowe wpisy z §5.3; P6 usunięty. `checks`: stany `stale` i `disabled` z przykładem (jeden przestarzały wynik po ponownym imporcie). `checklist` dla S013, F-057, F-042 i D-031 z §3. `independence` dla F-042 i F-057 |
| P1 | `screens/panel.json` | Dwie grupy `Record issues` i `Evidence tensions` z osobnymi licznikami; ikony z §4.1 |
| P1 | `screens/workbench.json` | Pasek stanu z §6.15; liczniki zakładki Problems |
| P1 | `screens/sidebar.json` | History: `Mark as seen`, etykiety `before data` / `after data` |
| P1 | `documents/claim.json` | CodeLens z §6.10; etykieta `after data · R-019 → R-023` przy zakresie |
| P1 | `screens/properties.json` | Sekcje `Before you trust this` i `Independence` |
| P1 | `documents/review.json` | Zakładki `Raw data` i `Audit trail`; pola Scope, Meaning i wynik przeglądu |
| P1 | `documents/start.json` | `Where you left off`; nowe liczniki |
| P2 | `screens/sidebar.json` | Explorer: `Bench material`; Search: filtr daty |
| P2 | `mockup.json` | Scenariusz **S-F** „Materiał ze stołu” (kartka → wpis nieuzgodniony → weryfikacja → dowód); scenariusz **S-G** „Nieaktualne po imporcie” (nowa wersja seed.csv → 2 × stale → re-run → nowe wyniki obok starych); scenariusz **S-H** „Wycofane źródło” (possibly affected → podgląd skutków → zawężony zakres po sprawdzeniu) |
| P2 | `documents/claim.json` | `Freeze analysis plan` i kryterium „replicated” |
| P3 | `screens/sidebar.json` | `Abandoned` w Explorer; kolumna środowiska w Checks |
| P3 | `catalog.json` | Nowe props: `family` w ProblemGroup, stany `stale`, `disabled` i `possibly-affected` w CheckItem |

Każda zmiana zachowuje zasady makiety: pochodzenie przy każdym elemencie, akcje oznaczone `simulate` i nic wykonanego bez zapisu.

---

## 11. Pytania do sprawdzenia na makiecie

Raport kończy się trzema pytaniami, na które nie ma dowodów w literaturze. Sprawdzamy je na makiecie przed decyzjami O22–O24, z właścicielem i, jeśli się da, z 2–3 osobami prowadzącymi badania.

| # | Pytanie | Jak | Kryterium |
|---|---|---|---|
| T1 | Czy „checks 1/4” jest czytane jako odsetek sukcesów? | Pokazać pasek stanu przez 5 sekund i zapytać: „ile sprawdzeń się udało?” | Jeżeli ≥ 1 z 3 osób odpowie „25%” albo „1 z 4 przeszło”, zmiana z §6.15 jest konieczna |
| T2 | Czy „Mark as reviewed” myli się z oceną? | Scenariusz S-A i pytanie: „co zapisałaś tym przyciskiem?” | Odpowiedź „oceniłam” albo „zatwierdziłam” potwierdza zmianę z §4.7 |
| T3 | Czy ✕ przy kontrprzykładzie skłania do „naprawiania” tezy? | Scenariusz S-B w dwóch wersjach (✕ i ◆) i pytanie: „co zrobisz teraz?” | Przy ✕ częściej „zawężę zakres” niż „zapiszę ocenę z powodem” |
| T4 | Czy lista „Before you trust this” pomaga czy męczy? | Wybrać S013 i zapytać: „czy możesz temu zaufać i dlaczego?” | Odpowiedź odwołuje się do pozycji listy; nikt nie mówi „za dużo” |
| T5 | Czy etykieta `after data` jest zrozumiała bez wyjaśnienia? | Pokazać zakres C-017@2 i zapytać: „co ona znaczy?” | ≥ 2 z 3 osób wyjaśniają ją poprawnie |

Wyniki zapisujemy w `docs/OPEN-ITEMS.md` jako wiersze z datą i odpowiedziami.

---

## 12. Decyzje dla właściciela

Nowe pytania, poza O22–O24, są w [OWNER-DECISIONS.md](OWNER-DECISIONS.md):

| # | Pytanie | Rekomendacja |
|---|---|---|
| O25 | Czy Problems dzielimy na *Record issues* i *Evidence tensions*, a kontrprzykład dostaje znak `needs decision` zamiast ✕? | Tak (§5) |
| O26 | Czy PULSE przyjmuje materiał ze stołu (skany, zdjęcia, przepisane wartości) jako nowy rodzaj rekordu? | Tak, jako P2, po fazie S2 |
| O27 | Czy ocena dostaje pola zakresu i znaczenia (zmiana zapisu w rdzeniu)? | Tak (§4.5) |
| O28 | Czy sprawdzenia obliczeniowe zapisują środowisko (zmiana `Observation`)? | Tak, jako P3 |

---

## 13. Kolejność prac

1. **Teraz, tylko makieta:** zmiany P1 z §10. Potem zdjęcia i testy T1–T5 z właścicielem.
2. **Po decyzjach O22–O28:** aktualizacja planu `PLAN-SEED-UI-PL.md`:
   - S1: rama, pasek stanu, Mark as seen;
   - S2: dokumenty, lista kontrolna, `after data`;
   - S3: graf na żądanie;
   - S4: przegląd i paczka przekazania.
3. **Rdzeń, osobnymi falami i z testami:**
   - stan `stale` (wyliczalny);
   - etykiety `before data` / `after data` z dziennika;
   - zakres i znaczenie oceny (O27);
   - środowisko (O28);
   - materiał ze stołu (O26).

Każdy krok rdzenia zachowuje zasady z AGENTS.md: nic nie udaje wykonania, oczekiwane wyniki bazowe się nie zmieniają, a każdy nowy rekord ma autora, powód, źródło i miejsce w sekwencji zapisu.
