# PULSE · widok badań według makiety SEED

**Stan: zapis** z 2026-12-18 · nieaktualizowany · dziś: [UX.md](UX.md)

Plan fali 2, zatwierdzony przez właściciela 18.12.2026. Zastępował fale 2a i 2b z planu prac. Obowiązujące decyzje są w [DECISIONS.md](DECISIONS.md) i [OWNER-DECISIONS.md](OWNER-DECISIONS.md) (O19, O20).

**Wzorzec:** [prototypes/PULSE_SEED.html](../prototypes/PULSE_SEED.html), makieta z danymi symulowanymi. Obraz makiety pokazuje układ, nigdy wynik. Zdjęcia jej widoków robi `py -3 tools/prototype_shots.py` (headless, bez okien, makieta pozostaje nietknięta).

## 1. Dlaczego widok badań

**Klasyczne okno** ma już większość wyglądu makiety. Zrobiono w nim D1–D9 z [THEME-COMPARE.md](THEME-COMPARE.md): rail, Explorer z pasami, nagłówek z wyszukiwaniem, karty z ikonami, Inspector, oś czasu i graf.

**Widok badań** (Ctrl+Shift+O, `ui/src/solution/**`) wygląda inaczej:
- pasek zwykłych przycisków (`ui/src/solution/controls.rs:4-88`);
- trzy kolumny kart (`ui/src/solution/board.rs:46-313`);
- własne prymitywy (`ui/src/solution/widgets.rs`).

A to właśnie on ma prawdziwe dane SEED z makiety:
- teza C-017@2;
- zbiór D-031 z 17 próbkami i widokami coarse i fine;
- próbka S013 z wynikiem +0,34% przy granicy 0,2%.

Ma też już karty dokumentów, Back/Forward i nawigację w rdzeniu (`src/command.rs:12-281`). Docelową ramę opisał wcześniej [PLAN-RESEARCH-SOLUTION-PL.md](PLAN-RESEARCH-SOLUTION-PL.md) (sekcja z makietą ramy).

## 2. Pochodzenie każdego elementu

Makieta pokazuje więcej, niż PULSE wie. Każdy element widoku ma jedno z czterech pochodzeń. Element bez zapisu nosi w oknie znaczek pochodzenia (decyzja O19).

| Pochodzenie | Znaczenie | Przykład SEED |
|---|---|---|
| **Zapisane** | Zdarzenie zapisane w dzienniku ocen, w editorial albo w lokalnym magazynie sprawdzeń | Ocena w dzienniku, wynik lokalnej weryfikacji S013 |
| **Wyliczone** | PULSE liczy z danych i metody przy każdym odczycie | Δ = 100 × (observed / exp(s) − 1), przekroczenie granicy, 9 wspólnych wierszy coarse i fine |
| **Zadeklarowane** | Autor wpisał w pliku historii, a nic tego nie wykonało | `fixtures/seed/history.json`: kamienie milowe R-003…R-041, przebiegi RUN-031 i RUN-041, wyniki F-042 i F-057, relacje supports, challenges i tests |
| **Brak** | Nie istnieje w PULSE | Model M-01 z parametrem `a`, kolejka agentów, LINKZ, Dev, Voice |

Zasady:
- Przebieg zadeklarowany ma napis „declared, not executed”.
- Cel H-03 jest „target unavailable”, bo `ui/src/solution/lineage/history.rs:213-218` tak go już nazywa.
- Żaden element nie dostaje statusu sukcesu bez zapisu.
- Identyfikatory pochodzą z fixture'a: RUN-031 to przebieg, R-041 to kamień milowy. Makieta używa jednego ID dla obu, czego [DOMAIN.md](DOMAIN.md) zabrania („SEED walkthrough”).

## 3. Makieta region po regionie

| Region makiety | PULSE dziś | Źródło danych | Faza |
|---|---|---|---|
| Nagłówek: logo, „lab / All labs”, wyszukiwanie z Ctrl K, akcje | Klasyczne okno: `panels::top_bar`. Widok badań: pasek przycisków | Zapisane (manifest rozwiązania) | S1 |
| Rail z ikonami widoków i ustawieniami na dole | Klasyczny `panels::rail`. W widoku badań brak | — | S1 |
| Research explorer: projekty z kropkami stanu, dokumenty badania, Knowledge, Workspace | Klasyczny Explorer. W widoku badań lista węzłów i dokumentów w karcie | Zapisane (węzły, dokumenty), wyliczone (liczniki) | S1 |
| Pasek ścieżki „Physics / SEED / Relation graph”, „Synthetic data”, „Hide inspector” | Klasyczne `panels::breadcrumbs` bez Back/Forward. W widoku badań Back/Forward i tytuł | Zapisane | S1 |
| Karty dokumentów, przypięty graf, reszta z × | Widok badań: `nav.tabs` jako `selectable_label` | Zapisane (nawigacja w pamięci) | S0 (klucze), S1 |
| Inspector po prawej: chip ID, rodzaj, tytuł, status, rewizje, akcje, relacje | Klasyczny `inspector.rs`. W widoku badań kolumna Provenance | Różne, zob. §4 | S1, S2 |
| Pasek stanu w kolorze akcentu | Klasyczny `panels::status_bar`. W widoku badań brak | Zapisane | S1, S5 |
| Widoki Research, Queue, LINKZ, Dev | Brak: symulacje agentów | Brak | Poza zakresem |

## 4. Dokumenty SEED

### 4.1 Graf relacji (S3)

**Makieta:**
- tryby Evidence, Projects, Knowledge i Impact;
- węzły w kolorze rodzaju z ikoną, pod nimi ID i tytuł;
- opisane krawędzie: supports na zielono, challenges na różowo i przerywaną linią;
- wybór krawędzi pokazuje relację w Inspektorze;
- przełącznik 1 hop, legenda, Fit.

**Dziś:**
- Graf widoku badań (`ui/src/solution/board/relationships/graph.rs`) to lista z strzałkami. Zna tylko Study, Document i Measurement (`src/solution/relations.rs:10`), więc nie pokazuje żadnego obiektu SEED.
- Klasyczny `ui/src/graph.rs` rysuje płótno jak w makiecie, ale czyta `&Model` i trzyma stan pod globalnymi `Id::unique`.

| Element | Źródło |
|---|---|
| Pytanie Q-grid, protokół grid-comparison@1 | Zapisane (lineage, `annotated.solution.json`) |
| Eksperyment seed-grid, zbiór D-031@1, widoki coarse i fine | Zapisane (manifest), wyliczone (przynależność wierszy) |
| Przebiegi RUN-031 i RUN-041, wyniki F-042 i F-057 | Zadeklarowane (`history.json`) |
| Krawędzie input i subset | Wyliczone |
| Krawędzie defines i yields | Zadeklarowane (pola `artifact_experiment` i `finding`) |
| Krawędzie supports, challenges i tests | Zadeklarowane, albo zapisane z oceną w dzienniku lub editorial |
| Cel H-03 | Zadeklarowany cel, niedostępny |
| Tryby Projects i Knowledge, model M-01 | Brak |

### 4.2 Teza C-017@2 (S2)

**Makieta:** nagłówek z chipem, statusem „Contested” i „8 revisions”. Pod nim bilans dowodów (karta F-042 Supports, karta F-057 Challenges) i notka „Both scans share inputs”. Akcje: Evidence graph, Analyze impact, History.

| Element | Źródło |
|---|---|
| Treść, kryterium exp-v1, granica 0,2% absolute | Zapisane (`fixtures/seed/manifest.json`) |
| Status „Contested” | Zadeklarowany ostatni kamień milowy R-041 |
| Karty supports i challenges z uzasadnieniem („sampled subset only”, „S013”) | Zadeklarowane (`history.json` relations); oceny z dziennika i editorial liczone osobno ([RESEARCH-GAPS.md](RESEARCH-GAPS.md) #1) |
| Wspólne wejścia | Wyliczone (`ViewOverlap`, 9 wierszy) i zadeklarowane (`shared_inputs`). Istniejący tekst „not independent evidence” (`ui/src/solution/board/document.rs:35-42`) |

### 4.3 Przebieg i wynik (S2)

**Makieta:** sekcje Provenance, Reproduction i Limitations, propagacja przez LINKZ, akcje Queue verification i Find counterexample.

**PULSE:**
- Provenance: protokół, D-031@1 z SHA-256, widok, ponowne użycie RUN-031.
- Reproduction: wyliczona z `Method` i widoku.
- Limitations: z deklaracji albo „not declared”.
- Bez LINKZ i bez Find counterexample (brak).
- Queue verification prowadzi do istniejącej lokalnej weryfikacji.

### 4.4 Historia tezy (S2)

**Makieta:**
- oś 8 rewizji z suwakiem;
- Inspector ze stanem rewizji, różnicą treści na czerwono i zielono oraz statusem poprzedni → bieżący;
- dowody w danej rewizji.

**PULSE:**
- 8 kamieni milowych w kolejności, bez dat, bo plik ich nie ma. Pochodzenie: zadeklarowane.
- Różnica treści istnieje tylko między rewizjami zakresu @1 (od R-014) i @2 (od R-023), z `ClaimScopeRevision`.
- Dla pozostałych kamieni: „no statement recorded for this milestone”.

### 4.5 Eksplorator danych (S2)

**Makieta:**
- wykres reszt lub wartości z liniami ±0,2%, z serią coarse i fine;
- wybrana próbka podświetlona na wykresie i w tabeli (s, observed, exp(s), Δ%);
- Inspector z wartościami i „Outside tolerance”.

| Element | Źródło |
|---|---|
| 17 wierszy (id, s, observed) z `seed.csv` | Zapisane |
| exp(s), Δ%, przekroczenie | Wyliczone (exp-v1) |
| Widoki coarse 9 i fine 17 | Zapisane (manifest), wyliczone (przynależność) |
| Powiązane wyniki próbki | Zadeklarowane |

Do zrobienia:
- oś X według `s`, bo dziś punkty są rozstawione według rangi (`ui/src/solution/widgets/residuals.rs:60`);
- tabela eksperymentu;
- jedna zaznaczona próbka dla wykresu, tabeli i Inspektora;
- „Restore source series” (U12).

Uwaga: obie serie to dwa widoki jednego zbioru, więc w 9 wspólnych punktach mają te same wartości.

### 4.6 Formuła (S2)

**Makieta:** interaktywny model α(s)/α₀ = e^(as) z suwakiem nachylenia.

**PULSE:** tylko wzór metody exp-v1 jako dokument statyczny. Suwak wymaga modelu, którego nie ma ([PLAN-UXUI-PL.md](PLAN-UXUI-PL.md): „later”).

### 4.7 Przegląd badania (S4)

**Makieta:**
- mapa projektów z postępem agentów i sondami LINKZ;
- skrzynka decyzji;
- kolejka agentów.

**PULSE:**
- mapa węzłów seed i synapse z prawdziwym pokryciem (9/17) i przekroczeniami;
- powiązanie przez wspólny D-031;
- zmiany od wizyty;
- Mark as reviewed z wersją (U08);
- skrzynka z `InboxSnapshot` po jawnym „Load research inbox”;
- dolne zakładki Local checks i Findings zamiast Agent queue i Probes.

## 5. Fazy

| Faza | Kto | Zakres | Gotowe, gdy |
|---|---|---|---|
| S0 | lead, A, B | Ten dokument, `tools/prototype_shots.py`, model obiektowy makiety w `design/mockup/` (§9), snapshoty „przed” widoku badań, typowany klucz karty `DocKey` w `src/command.rs`. Nawigacja żyje tylko w pamięci (`Navigation` nie jest zapisywana), więc stare karty nie wymagają migracji | `tools/mockup.py check` bez błędów; 12 zdjęć modelu obok zdjęć makiety; snapshoty „przed” w repozytorium; test, że `DocKey` przechodzi przez Back/Forward i zamykanie kart |
| S1 | A | `ui/src/chrome.rs` (nagłówek, rail, ścieżka, karty, pasek stanu na zwykłych danych). Klasyczne okno na niej bez zmiany pikseli. Widok badań w ramie: rail (Research, Checks, Inbox, Draft claim, Startup review, Setup), Research explorer, karty, Inspector, pasek stanu; przełączanie Records ↔ Research | 17 klasycznych snapshotów identycznych; nazwy AccessKit przycisków bez zmian; test wąskiego okna na 6 rozmiarach |
| S2 | B | Dokumenty z §4.2–4.6 w `ui/src/solution/docs/` | Snapshoty 1440×900; testy pochodzenia; wspólna zaznaczona próbka |
| S3 | B rdzeń, A rysowanie | `src/solution/research_graph.rs` z pochodzeniem każdej krawędzi; graf z `ui/src/graph.rs` na `&GraphView` ze stanem na instancję, stylem krawędzi, wyborem krawędzi, układem od lewej do prawej; tryby Evidence, Impact, Documents; tabela równoważna | Snapshot grafu Evidence; klasyczne Relations bez zmian; test wyboru krawędzi |
| S4 | B treść, A rama | Przegląd z §4.7 | Snapshot przeglądu; test pierwszej wizyty i braku zmian |
| S5 | A | Klasyczne okno: przyciski Inspektora na całą szerokość, DIRECT RELATIONS jako wiersze, pasek stanu w kolorze akcentu, style krawędzi z S3 | Przejrzane i zaakceptowane nowe snapshoty |

## 6. Poza zakresem

| Element | Powód |
|---|---|
| Kolejka agentów z postępem, „+ New task” do agenta | Nie ma adaptera wykonawcy (O7) |
| LINKZ | Kamień milowy M4 |
| Dev z terminalem, Voice, znaczek DEMO | Nie ma w PULSE |
| Model M-01 z suwakiem | Nie ma modelu |
| Tryby grafu Projects i Knowledge | Brak danych |
| Find counterexample | Brak akcji |

## 7. Ryzyka

- **Testy widoku badań sprawdzają układ.** Dotyczy to około 3,6 tys. linii w `ui/tests/solution_*.rs` i 6,3 tys. w testach w crate. Sprawdzają położenie paska, próg wąskiego okna, liczbę pól tekstowych i prostokąty wykresów.
  - Nazwy przycisków zostają.
  - Testy zmienia się tylko przy zamierzonej zmianie UI, a każdą zmianę wymienia opis PR.
- **Próg wąskiego okna.** Rail i Inspector zabierają miejsce. Próg liczy się więc od szerokości okna (900 px), jak w klasycznym.
- **Dwa grafy na ekranie.** Stan grafu pod globalnymi kluczami by się mieszał, dlatego S3 przenosi go na instancję.
- **Deklaracje mylone z wynikami.** Chroni przed tym znaczek pochodzenia i testy, które wymagają go na każdym elemencie niezapisanym.

## 8. Porównanie z makietą

1. `py -3 tools/prototype_shots.py graph claim history data` zapisuje zdjęcia makiety do `%TEMP%\pulse-prototype-shots`.
2. `cargo test -p pulse-ui --features snapshots` odświeża snapshoty okna w tym samym rozmiarze.
3. Lead ogląda pary i opisuje różnice w PR. Ocenę „wygląda jak makieta” wydaje właściciel.

## 9. Model obiektowy makiety

Decyzja właściciela z 18.12: pełna makieta w formacie obiektowym, którą da się potem przetłumaczyć na kod okna (Rust i egui). Model leży w [design/mockup](../design/mockup/README.md).

**Z czego się składa:**
- ekrany i dokumenty jako drzewa typowanych komponentów;
- zmienne stanu;
- słownik akcji;
- dane z pochodzeniem.

**Oznaczenia elementów.** Każdy element ma pochodzenie (§2, rozszerzone o `static` i `simulated`). Ma też status planu: `built`, `partial`, `planned` albo `out`, razem z fazą S0–S5 i najbliższym istniejącym kodem PULSE.

**Wpływ na fazy:**
- Każda faza S1–S5 zaczyna od węzłów modelu, które mają jej fazę i status `planned` (`py -3 tools/mockup.py check --summary`).
- Testy okna używają identyfikatorów węzłów jako nazw.
- Dane bierze się ze strony `real`, nigdy z wartości symulowanych.

**Sprawdzanie.** `tools/mockup.py check` sprawdza model, a `build --verify` sprawdza, czy `design/mockup/mockup.html` odpowiada modelowi. `shots` robi zdjęcia o tych samych nazwach co `tools/prototype_shots.py`.
