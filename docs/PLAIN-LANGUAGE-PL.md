# Interfejs ludzkim językiem

**Stan: aktualny** · sprawdzony z kodem 2026-12-27

Zasady (§2) i słownik (§4, §5) obowiązują. Napisy okna są w kodzie jako pary `l.t(EN, PL)`; tam, gdzie okno pisze coś trochę inaczej niż słownik (nagłówki bez wersalików, słowa dodane później), obowiązuje napis z kodu. Nie każdy wiersz słownika ma dziś miejsce w oknie. §8 to dziennik testów z dni, w których je zrobiono.

Cel: okno PULSE ma zrozumieć ktoś, kto ostatnio prowadził badania 30 lat temu. Taka osoba zna zeszyt laboratoryjny, pomiar, próg i powtórzenie. Nie zna Gita, IDE, ELN ani skrótów w rodzaju „C-017@2”.

Dokument jest kontraktem dla makiety v2 i dla okna w egui. Decyzje: O29 (prosty język domyślnie) i O30 (polskie słowa teraz czy później) w [OWNER-DECISIONS.md](OWNER-DECISIONS.md). Uzupełnia [WORKBENCH-LAB-PL.md](WORKBENCH-LAB-PL.md): tamten mówi, **co** pokazać, ten mówi, **jakimi słowami**.

Interfejs zostaje po angielsku (PRODUCT.md: „English UI follows the prototype. Keep room for localization.”). Słownik w §4 ma już kolumnę polską, bo prawdziwe okno ma przełącznik PL/EN (`widgets::Lang`).

## 1. Czytelnik

**Pan Andrzej, fizyk.** Ostatni projekt badawczy prowadził w latach 90.:
- notował w zeszycie;
- liczył w arkuszu i na kalkulatorze;
- publikował na papierze.

Rozumie „pomiar”, „próg”, „błąd względny”, „seria pomiarów” i „recenzja”. Nie rozumie „commit”, „diff”, „stale”, „provenance”, „scope” w sensie logicznym, „CodeLens”, „@2” ani „R-023” bez objaśnienia.

Każdy ekran musi odpowiedzieć mu na pięć pytań bez szkolenia:

1. **Na co patrzę?** (tytuł zwykłymi słowami)
2. **Czy mogę na tym polegać?** (stan i jego powód)
3. **Co jest nie tak albo czego brakuje?**
4. **Co mam teraz zrobić?** (jedna główna akcja)
5. **Co się stanie, jeśli kliknę?** (napis na przycisku mówi skutek)

## 2. Zasady pisania

| # | Zasada | Przykład: było → jest |
|---|---|---|
| Z1 | **Zdanie zamiast kodu.** Identyfikator idzie na drugie miejsce, a pierwsze zajmuje opis | „C-017@2 · Contested” → „The claim about exp(s) is challenged · C-017, version 2” |
| Z2 | **Mów, co to znaczy dla czytelnika, a nie jak to działa** | „stale” → „Out of date: the data changed after the last check” |
| Z3 | **Jedna myśl w zdaniu, do 20 słów** | – |
| Z4 | **Liczby ze słowami i jednostką** | „coverage 9/17” → „checked at 9 of 17 points” |
| Z5 | **Przycisk to czasownik i skutek** | „Accept” → „Accept the result (saves your decision and reason)” |
| Z6 | **Jedno pojęcie, jedno słowo**, wszędzie tak samo (słownik w §4) | „threshold” albo „limit”? Zawsze „limit” |
| Z7 | **Bez podwójnych przeczeń i strony biernej** | „not independent evidence” → „These two results use the same data” |
| Z8 | **Termin techniczny tylko w podpowiedzi**, nigdy jako jedyny opis | Podpowiedź: „In PULSE terms: stale check (input hash changed)” |
| Z9 | **Pytanie jako nagłówek**, gdy sekcja odpowiada na pytanie | „Before you trust this” → „Can I rely on this?” |
| Z10 | **Brak to też odpowiedź**, spokojna i bez czerwieni | „not recorded” → „not written down” |
| Z11 | **Żadnych ścieżek plików i nazw typów z kodu w tekście.** Należą do podpowiedzi albo do „Show details” | „src/verification.rs Observation has input_hash…” znika z widoku |
| Z12 | **Skrót klawiszowy w podpowiedzi, a nie w etykiecie** | „Find all references (Shift+F12)” → „Where is this used?”, a skrót pokazuje podpowiedź |
| Z13 | **Cytat zostaje dosłowny.** Tekst z zapisu albo z deklaracji w cudzysłowie lub w diffie nie jest parafrazowany; prosty język stoi obok jako „In plain words” | Teza C-017 dosłownie, pod nią „In plain words: …” |

## 3. Co znika, a co chowa się pod „Show details”

Uczciwość zostaje: nic nie wygląda na wykonane bez zapisu. Zmienia się tylko to, **co widać od razu**.

| Element | Dziś | Po zmianie | Dlaczego |
|---|---|---|---|
| Znaczki pochodzenia | Przy prawie każdej linii („recorded”, „computed”, „declared · history.json …”) | Widać tylko **wyjątki**: „only described”, „example only”, „missing”. „From the files” i „calculated by PULSE” są w podpowiedzi i w trybie Alt+O | Zasada ciemnego kokpitu: odzywa się tylko to, co wymaga uwagi. Uczciwość zostaje, bo wyjątki dalej są widoczne |
| Stos pochodzenia w Details | Pięć ramek z kodami i znaczkami | Jedno zdanie, np. „Comes from seed.csv, checked with the rule ‘compare with exp(s), limit 0.2%’”, i przycisk „Show all 5 steps” | Stopniowe ujawnianie, najwyżej dwa poziomy |
| CodeLens (linia faktów) | „1 supports (0 independent) · 1 challenges · coverage 9/17 · 8 revisions · seen at R-031” | Jedno zdanie pod tytułem: „1 result supports it, 1 disagrees. Checked at 17 points. You last looked at step R-031.” Liczby są klikalne | Lista skrótów to żargon |
| „derived, not set” | Przy statusie | Znika. Zostaje „Why?” przy statusie | Czytelnik nie musi znać mechanizmu |
| Notki objaśniające w widokach (np. „A recorded assessment is verification::Assessment…”) | W treści | Znikają z widoku; zostają w polu `note` modelu (dla tłumacza) | Z11 |
| Zakładka Output | W dolnym panelu | Znika z panelu; dostępna z palety jako „Show the log” | Dziennik techniczny to rzecz dla zaawansowanych |
| Notacja „@2” | W tekście | „version 2” w tekście; „@2” zostaje w identyfikatorze i w podpowiedzi | Z1 |
| Nazwy reguł („exp-v1”) | Same | „the rule ‘compare with exp(s), limit 0.2%’”; nazwa w podpowiedzi | Z1 |
| Skróty klawiszowe w etykietach | W etykietach | W podpowiedziach | Z12 |
| Liczniki na pasku aktywności | Wszystkie | Tylko „To review” i „What changed”, bo to rzeczy do zrobienia | Mniej przerwań |
| Słowo „tension” | Nagłówek grupy | „Needs your decision” | Z2 |
| Etykiety `before data` / `after data` | Krótkie znaczniki | „Decided before the results were seen” / „Changed after seeing the results” | Z1, Z2 |

## 4. Słownik

Kolumna „PL” to propozycja do przyszłej lokalizacji. Interfejs makiety jest po angielsku.

### 4.1 Rama okna

| Dziś | Prosto (EN) | PL | Podpowiedź (termin techniczny) |
|---|---|---|---|
| Explorer | **Lab** | Lab | Explorer: the tree of the lab and its projects |
| Study (węzeł badania) | **Project** | Projekt | Research node of the lab file (O32) |
| Solution view / Folder view | **By topic / Files** | Według tematu / Pliki | – |
| References | **Folders and references** | Foldery i źródła | Bindings of a node |
| Znaki w drzewie ◆ ▲ ! | **to decide / over the limit / folder missing** | do decyzji / ponad limit / brak folderu | – |
| Search | **Find** | Szukaj | Search and references |
| History | **What changed** | Co się zmieniło | Changes since your last visit |
| Checks | **Checks** | Sprawdzenia | Checks against limits |
| Review | **To review** | Do oceny | Items waiting for an assessment |
| Records | **Repository** | Repozytorium | Classic records (questions, claims, decisions, tasks) |
| Properties | **Details · selected item** | Szczegóły zaznaczonej rzeczy | Properties (F4) |
| PROBLEMS | **NEEDS ATTENTION** | WYMAGA UWAGI | Problems (Ctrl+Shift+M) |
| CHECKS | **CHECKS** | SPRAWDZENIA | – |
| DECISIONS | **DECISIONS** | DECYZJE | – |
| TASKS | **TO DO** | DO ZROBIENIA | Local tasks |
| OUTPUT | (z palety) „Show the log” | Pokaż dziennik | Output |
| Study / Current document | **Whole lab / This page** | Cały lab / Ta strona | – |
| OUTLINE | **ON THIS PAGE** | NA TEJ STRONIE | Outline |
| TIMELINE | **HISTORY OF THIS CLAIM** | HISTORIA TEJ TEZY | Timeline |
| synthetic data | **Made-up test data** | Dane testowe, wymyślone | `synthetic: true` in the manifest |
| Ctrl+P · Ctrl+Shift+P | **Search or type a command** | Szukaj albo wpisz polecenie | Ctrl+P, Ctrl+Shift+P |
| local · read only | **On this computer · your files are not changed** | Na tym komputerze · pliki bez zmian | Local, read only |
| 2 / 2 sources | **2 of 2 folders found** | Znaleziono 2 z 2 folderów | Sources of the solution |

### 4.2 Obiekty i identyfikatory

Identyfikator zawsze stoi **po** opisie i jest szary.

| Dziś | Prosto (EN) | PL |
|---|---|---|
| Claim C-017@2 | **Claim C-017, version 2** | Teza C-017, wersja 2 |
| milestone R-023 | **step R-023** | etap R-023 |
| Finding F-057 | **Result F-057** | Wynik F-057 |
| RUN-041 | **Run RUN-041** (with: „only described; PULSE never ran it”) | Przebieg RUN-041 |
| Dataset D-031@1 | **Data set D-031** | Zbiór danych D-031 |
| Sample S013 | **Point S013** (s = 0.0125) | Punkt S013 |
| View coarse / fine | **Coarse grid (9 points) / Fine grid (17 points)** | Siatka rzadka / gęsta |
| Rule exp-v1 | **Rule „compare with exp(s), limit 0.2%”** | Reguła „porównaj z exp(s), limit 0,2%” |
| Protocol grid-comparison@1 | **Method „grid comparison”** | Metoda „porównanie na siatce” |
| Hypothesis target H-03 | **Hypothesis H-03** (with: „no record of it”) | Hipoteza H-03 |

### 4.3 Stany tezy

| Dziś | Prosto (EN) | PL | Zdanie „Why?” (przykład SEED) |
|---|---|---|---|
| Proposed | **Proposed** | Zaproponowana | – |
| Supported | **Supported by results** | Wsparta wynikami | – |
| Contested | **Challenged: a result disagrees** | Podważona: wynik się nie zgadza | „Result F-057 found point S013 over the limit (0.34% against 0.2%).” |
| Revised | **Rewritten** | Przepisana | – |
| (kwalifikator) after data | **Changed after seeing the results** | Zmieniona po obejrzeniu wyników | „The claim was narrowed at step R-023, after a wider test failed at step R-019. The data of that test are missing.” |
| (kwalifikator) 0 independent | **No separate confirmation yet** | Brak niezależnego potwierdzenia | „The only supporting result uses the same 9 points as the result that disagrees.” |
| (kwalifikator) review outdated | **The last review is out of date** | Ostatnia ocena jest nieaktualna | „It was made at step R-031; result F-057 came later, at step R-041.” |

### 4.4 Stany sprawdzeń

| Znak | Dziś | Prosto (EN) | PL |
|---|---|---|---|
| ✓ | within threshold | **Within the limit** | W granicy |
| ▲ | above threshold | **Over the limit** | Ponad granicą |
| — | unavailable | **Cannot be calculated** | Nie da się policzyć |
| ◌ | declared, not run | **Described, never run** | Opisane, nieuruchomione |
| ○ | not run | **Not run yet** | Jeszcze nieuruchomione |
| ◐ | stale | **Out of date: the data changed** | Nieaktualne: dane się zmieniły |
| ⊘ | checks off | **Checks switched off** | Sprawdzenia wyłączone |
| ◇ | possibly affected | **May be affected: a source was withdrawn** | Możliwy wpływ: źródło wycofane |

Stałe zdanie pod podsumowaniem Checks: **„Within the limit at the points checked does not prove it holds everywhere.”** (PL: „W granicy w sprawdzonych punktach nie znaczy, że wszędzie”.)

Typ sprawdzenia (`kind`): „threshold check in scope” → **„compares values with the limit at the points of the claim”**.

### 4.5 Wymaga uwagi (Problems)

| Dziś | Prosto (EN) | PL |
|---|---|---|
| Record issues | **Missing or broken information** | Brakujące albo zepsute informacje |
| Evidence tensions | **Needs your decision** | Wymaga twojej decyzji |
| needs decision (◆) | **decide** | do decyzji |
| S013 +0.34% above the 0.2% threshold | **Point S013 is over the limit: 0.34%, limit 0.2%** | Punkt S013 ponad granicą: 0,34% przy granicy 0,2% |
| F-042 and F-057 share 9 samples: not independent | **Two results use the same 9 points, so they are not separate confirmations** | Dwa wyniki opierają się na tych samych 9 punktach |
| Claim covers the whole interval; checks cover 17 grid points | **The claim speaks of the whole range, but only 17 points were checked** | Teza mówi o całym przedziale, a sprawdzono 17 punktów |
| Review outdated: Supported at R-031 predates F-057 | **The last review (step R-031) came before the result that disagrees (step R-041)** | Ostatnia ocena była przed wynikiem, który się nie zgadza |
| Scope narrowed after data: R-019 → R-023 | **The claim was narrowed after a failed test (steps R-019 → R-023); that test’s data are missing** | Tezę zawężono po nieudanym teście; jego danych brak |
| RUN-031 and RUN-041 are declared, not executed | **Runs RUN-031 and RUN-041 are only described; PULSE never ran them** | Przebiegi są tylko opisane; PULSE ich nie uruchomił |
| H-03 has no record: the test link points nowhere | **Hypothesis H-03 is mentioned but not written down anywhere** | Hipoteza H-03 jest wspomniana, ale nigdzie nie zapisana |
| N counts grid points; replicates not recorded | **Each point was measured once; repeats are not written down** | Każdy punkt zmierzono raz; powtórzeń nie zapisano |
| Raw data of F-057 not reviewed by a second person | **No second person has looked at the original data of result F-057** | Nikt drugi nie obejrzał oryginalnych danych wyniku F-057 |

**Poprawki i decyzje (żarówka).** Nagłówek „QUICK FIXES FOR P1 · EACH SAYS WHAT IT CREATES…” → **„What you can do”**. Pozycje:

| Dziś | Prosto (EN) |
|---|---|
| Draft narrower scope (after data) | **Narrow the claim (as a draft; it will say “changed after seeing the results”)** |
| Mark inconclusive… | **Mark as “not enough to decide” (needs a reason)** |
| Request independent check | **Ask for a check on separate data** |
| Re-run stale checks | **Check again with the new data (old results are kept)** |
| Open the run that produced it | **Show where this came from** |

### 4.6 „Can I rely on this?” (dawniej „Before you trust this”)

| Dziś | Prosto (EN) | PL |
|---|---|---|
| Before you trust this · 6/10 | **Can I rely on this? · 6 of 10 answered** | Czy mogę na tym polegać? · 6 z 10 odpowiedzi |
| Unit and N | **How many measurements?** | Ile pomiarów? |
| Replicates | **Was it repeated?** | Czy powtórzono? |
| Controls | **Was there a comparison case?** | Czy była próba kontrolna? |
| Exclusions | **Was anything left out?** | Czy coś pominięto? |
| Material identity | **Is it clear what was measured?** | Czy wiadomo, co zmierzono? |
| Randomisation / blinding | **Could expectations have influenced it?** | Czy oczekiwania mogły wpłynąć? |
| Planned before data? | **Was the test decided before seeing the results?** | Czy test ustalono przed wynikami? |
| Effect and uncertainty | **How big is it, and how sure are we?** | Jak duży efekt i jak pewny? |
| Environment | **Which software and computer?** | Jakie oprogramowanie i komputer? |
| Independent of | **Is it confirmed by separate data?** | Czy potwierdzają to inne dane? |
| not recorded | **not written down** | nie zapisano |
| not applicable | **does not apply** (with the reason) | nie dotyczy |
| Independence | **Separate confirmation?** | Niezależne potwierdzenie? |

### 4.7 Co się zmieniło (History)

| Dziś | Prosto (EN) |
|---|---|
| CHANGES SINCE YOUR LAST VISIT | **SINCE YOU LAST LOOKED** |
| Mark as seen | **I have seen these** (tooltip: „Saves that you saw them. It is not a review.”) |
| before data / after data / order declared | **decided before the results / changed after the results / order only described** |
| revision @1 / @2 | **version 1 / version 2** |
| Compare with @1 | **Compare with version 1** |

### 4.8 Do oceny (Review)

| Dziś | Prosto (EN) |
|---|---|
| Awaiting assessment | **Waiting for your judgement** |
| Diff / Raw data / Audit trail | **What changed / Original data / Change log** |
| Scope reviewed: raw data, analysis, interpretation | **What did you look at? the original data · the calculation · the conclusion** |
| Meaning: reviewed, approved, authored | **Your signature means: I checked it · I approve it · I wrote it** |
| Finding: no issues found, issues found | **What did you find? Nothing wrong · Something is wrong** |
| Reason | **Why? (required)** |
| Accept: record reviewed | **Count this result** (ponad limitem: **Count this result against the claim**); nad przyciskami zdanie o tym, co zostanie zapisane |
| Dismiss: record reviewed | **Do not count this result** (zdanie jak wyżej) |
| Mark inconclusive | **Not enough to decide** |

### 4.9 Edytor tezy

| Dziś | Prosto (EN) |
|---|---|
| WHY THIS STATUS | **WHY IT SAYS “CHALLENGED”** |
| STATUS QUALIFIERS | **WORTH KNOWING** |
| Statement | **What it says** |
| Quantifier & scope | **Where it applies** |
| Criterion | **How it is tested** |
| Assumptions | **Assumptions** |
| Evidence balance | **For and against** |
| Preview impact of narrowing the scope | **What changes if I narrow the claim?** |
| Find all references (Shift+F12) | **Where is this used?** |
| Peek F-057 | **Quick look at result F-057** |
| Apply as draft / Cancel | **Save as a draft (nothing is final) / Cancel** |

### 4.10 Strona startowa i pasek stanu

| Dziś | Prosto (EN) |
|---|---|
| Welcome back | **Welcome back** |
| Since your last visit | **Since you last looked** |
| Where you left off | **Where you left off** |
| Open recent | **Recent** |
| ⚠ 4 record issues · ◆ 5 tensions | **4 things are missing · 5 need your decision** |
| ✓ 1 within · ▲ 2 above · ◐ 0 stale · last check: not recorded | **Checks: 1 within the limit, 2 over · from the files, not a saved run** |
| C-017@2 · now | **Claim C-017, version 2** (a past state shows as “As it was at step …”) |
| as of R-031 | **As it was at step R-031** (tooltip: „Later records are hidden”) |

## 5. Pochodzenie: słowa znaczków

| Pochodzenie | Znaczek (EN) | Widoczny domyślnie? | PL |
|---|---|---|---|
| recorded | from the files | nie (podpowiedź, Alt+O) | z plików |
| computed | calculated by PULSE | nie (podpowiedź, Alt+O) | policzone przez PULSE |
| declared | **only described** (tooltip: „written in the project’s history file; PULSE has not run or checked it”) | **tak** | tylko opisane |
| simulated | **example only** | **tak** | tylko przykład |
| absent | **missing** | **tak**, szary | brak |

## 6. Test „30 lat później”

Pokazujemy Panu Andrzejowi (albo komuś podobnemu: właścicielowi, emerytowanemu naukowcowi, nauczycielowi fizyki) zdjęcia makiety. Każde przez 10 sekund, potem pytanie. Odpowiedzi zapisujemy.

| Ekran | Pytanie | Dobra odpowiedź |
|---|---|---|
| Edytor tezy | „Czy ta teza jest pewna?” | „Nie, jeden wynik się nie zgadza, a zawężono ją po nieudanym teście” |
| Wymaga uwagi | „Co tu jest do zrobienia?” | „Pięć rzeczy wymaga decyzji, cztery informacje brakują” |
| Punkt S013 i „Can I rely on this?” | „Czy można polegać na tym pomiarze?” | Odwołanie do co najmniej dwóch pozycji listy |
| Pasek stanu | „Ile sprawdzeń się udało?” | „Jedno w granicy, dwa ponad”, a nie „25%” |
| Do oceny | „Co zapisze ten przycisk?” | „Że sprawdziłem oryginalne dane i obliczenie i nic nie znalazłem” |
| Co się zmieniło | „Co robi «I have seen these»?” | „Zapisuje, że widziałem, ale to nie jest ocena” |

Kryterium: co najmniej 5 z 6 dobrych odpowiedzi bez podpowiedzi. Każdą złą odpowiedź zapisujemy jako poprawkę słów w tym dokumencie.

## 7. Jak to wprowadzić

1. Makieta v2: wszystkie teksty interfejsu według §4. Znaczki pochodzenia według §5, chowanie według §3. Pole `note` w modelu zachowuje termin techniczny i źródło dla tłumacza.
2. Okno w egui: etykiety są parami `l.t(EN, PL)` w kodzie, z kolumną PL z §4 jako pierwszą propozycją tłumaczenia.
3. Nowe teksty sprawdzamy według zasad Z1–Z13 i testu z §6.

## 8. Wyniki testu czytelnika

Test zastępczy: świeży agent bez dostępu do repozytorium, który gra Pana Andrzeja, patrzy tylko na zdjęcia i odpowiada na pytania z §6 oraz Q7 (strona startowa). To nie jest test z człowiekiem. Zastępuje go do czasu testu z prawdziwą osobą i wyłapuje głównie żargon oraz sprzeczności.

| Wersja | Q1 teza | Q2 do zrobienia | Q3 pomiar | Q4 pasek stanu | Q5 przycisk Review | Q6 „Mark as seen” | Q7 start | Wynik |
|---|---|---|---|---|---|---|---|---|
| P1 (PR #18, przed prostym językiem) | częściowo (podważona, ale nie zauważył zawężenia po teście) | częściowo (pewność 2) | dobrze | częściowo (liczniki sprzeczne) | częściowo (bał się, że podpisze coś, czego nie chce) | źle (nie znalazł przycisku) | dobrze | 2 z 7 dobrze, 4 częściowo |
| Prosty język, runda 1 | częściowo (podważona, wspólne dane; zawężenia nie wymienił) | dobrze („4 brakuje, 5 do decyzji”) | dobrze | częściowo (lista Checks liczy inaczej niż pasek) | częściowo („Accept the result” obok „Nothing wrong” przy punkcie ponad granicą) | dobrze (rozumie, że to nie ocena) | dobrze (pewność 5) | 4 z 7 dobrze, 3 częściowo |
| Prosty język, runda 2 | częściowo (podważona, 9 z 17 punktów; zawężenia nie wymienił, a „Changed after seeing the results” wziął za zmianę granicy) | dobrze (9: 4 brakuje, 5 do decyzji) | dobrze | dobrze („1 within, 2 over, 4 not done”) | częściowo (zdanie o zapisie pod przyciskami, poza ekranem) | dobrze | dobrze | 5 z 7 dobrze (Q1–Q6: 4 z 6), 2 częściowo |
| Prosty język, runda 3 | częściowo (podważona, 9 z 17, te same dane; zawężenie wymienił dopiero w Q3) | dobrze | dobrze | dobrze („1 good, 2 bad, 4 not done”) | dobrze (imię, oryginalne dane, „I checked it”, „No mistake found”, powód, wybór przycisku) | dobrze | dobrze | **6 z 7 dobrze (Q1–Q6: 5 z 6) — kryterium §6 spełnione** |
| Drzewo labu (2026-12-19) | częściowo (podważona, te same 9 punktów; zawężenie wymienił w Q3) | dobrze | dobrze | dobrze („1 worked, 2 over, 4 not carried out”) | dobrze (oryginalne dane, obliczenie, brak błędu, przycisk, podpis; nie wiedział, czy powód też) | dobrze | dobrze (pewność 5) | **6 z 7 dobrze (Q1–Q6: 5 z 6) — kryterium §6 spełnione** |

Pytania spoza progu, zadane przy drzewie labu: jakie projekty są w labie i czego brakuje (dobrze, „nothing was lost”), co znaczą znaki i krótka nazwa (dobrze, trójkąt z pewnością 3), do czego służy opis kolumn (dobrze, pewność 3).

Usterki z rundy „drzewo labu”, poprawione tego samego dnia i nie sprawdzone ponownie:
1. Nic nie objaśniało znaków ◆ i ▲. Teraz objaśnienie stoi pod drzewem, w dymku wiersza i w Help.
2. Pasek stanu mówił „2 over”, a strona projektu „1 over”. Oba były prawdziwe, bo pasek liczy cały lab. Teraz mówi „Lab checks”, a Details „Checks of this project”.
3. Nie było wiadomo, czego dotyczy prawy panel. Nagłówek brzmi teraz „Details · selected item”.
4. „Czy Lab to pokój, czy folder?” Strona labu zaczyna się teraz od zdania, co to jest.
5. Zdanie o zapisie oceny wymienia teraz także powód.

Zostaje: Details tezy powtarza część strony, a kody są nadal niezrozumiałe bez Help.

Usterki, których słownik sam nie naprawia (z testu P1):
1. Liczniki się nie zgadzały: zakładka Checks mówiła 4, a lista miała 7 wierszy. Napis „1 within … last check: not recorded” brzmiał jak sprzeczność.
2. Formularz Review miał domyślnie zaznaczone „no issues found”, choć wartość przekracza granicę. Notka „nothing is recorded” w formularzu budziła lęk.
3. Dosłowny tekst tezy z fixture'a („absolute relative error”) wyglądał na wewnętrznie sprzeczny. Potrzebuje linii „In plain words”.
4. Pomarańczowe kropki na kartach i w drzewie bez słowa („unsaved?”).
5. Strona startowa nie mówiła, czym jest badanie i czy dane są prawdziwe.

Usterki z rundy 1, poprawiane w rundzie 2:
1. Przycisk „Accept the result” nie mówił, co się akceptuje. Teraz słowa zależą od rodzaju pozycji, np. „Count this result against the claim”, a pytanie brzmi „Did you find a mistake in this result?”.
2. Za dużo liczb: zakładka „Needs attention” ma jedną liczbę, Decisions żadnej, a pasek stanu liczy wszystkie sprawdzenia, także „4 not done”.
3. Znaczek ✓ przy złej wiadomości w „Why it says Challenged”: każda linia dowodu ma teraz neutralną ikonę.
4. Diff wyglądał jak kod: słowa „Added / Removed / Unchanged” zamiast + − =, zwykła czcionka.
5. Kody (C, R, F, H…) i stany tezy bez objaśnienia: nowe pozycje w Help.

Usterki z rundy 2, poprawiane w rundzie 3:
1. Zdanie „Clicking a button saves: …” trafia nad przyciski, a pod nimi jest „You can withdraw a judgement later; nothing is erased.”
2. Zawężenie tezy po nieudanym teście jest widoczne w nagłówku tezy jako „Range narrowed after a failed test”, a nie ogólne „Changed after seeing the results”.
3. „example in this mockup” → „example only” (słowo „mockup” to żargon).
4. Zasada dopisana po rundzie 2: tekst zapisany albo zadeklarowany w cudzysłowie lub w diffie zostaje dosłowny, a prosty język stoi obok.

Co zostaje po rundzie 3 (do decyzji właściciela, nie do słownika):
1. **„only described” jest prawie wszędzie**, bo w SEED prawie wszystko jest tylko zadeklarowane w `history.json`. Czytelnik pyta: „co tu jest prawdziwe?”. Znaczek jest uczciwy. Można dodać jeden wyraźny baner na stronie startowej („PULSE has not run anything in this study yet; everything marked *only described* comes from the study’s history file”), a znaczki w wierszach zostawić.
2. **Wiele liczników o różnym znaczeniu** (Needs attention 9, Checks 2, To do 3). Każdy liczy co innego. Pomogłaby podpowiedź na każdym liczniku albo tylko jeden licznik w panelu.
3. **Kody (C-017, R-023, F-057)** są objaśnione w Help, ale czytelnik nie otwiera Help sam. Kandydat: podpowiedź z rozwinięciem kodu na każdym chipie (np. „F-057: result number 57”).
4. **Trzy znaczenia podpisu** (I checked it / I approve it / I wrote it) budzą obawę o skutki prawne. Zależy od O27.
5. **Ten test jest zastępczy.** Model językowy grający fizyka nie zastępuje człowieka. Następny krok to ten sam test z prawdziwą osobą (§6).

