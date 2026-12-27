# Badanie z pierwszych zasad i stół roboczy w stylu IDE

**Stan: plan** · zrobione: okno badań ze stołem roboczym (drzewo, karty, panele problemów, sprawdzeń i decyzji, paleta, szczegóły); zostało: zgodność z makietą (#67) i zwykłe repozytoria w nowym oknie (#33)

Propozycja z 18 grudnia 2026. Prośba właściciela:
- praca w PULSE ma przypominać pracę w Visual Studio 2026 i Visual Studio Code, bo badanie przypomina projekt programistyczny;
- aplikacja ma być **user first**;
- najpierw trzeba rozłożyć badanie na części pierwsze i przeanalizować ich powiązania.

Ten dokument robi to rozłożenie i z niego wyprowadza układ okna. Ten układ jest dla PULSE propozycją. Sprawdza go makieta v2 w [design/mockup](../design/mockup/README.md) (`workbench`), a decyzje zapadną dopiero po jej obejrzeniu (§9). Makieta v1, wierna kopia prototypu, zostaje jako punkt odniesienia. Słowniczek terminów z IDE jest w §10.

## 1. Z czego składa się badanie

Badanie to praca nad zmniejszeniem niepewności co do pytania. Ktoś formułuje tezę, sprawdza ją metodą na materiale, ocenia wynik i przekazuje go dalej. Każdy etap ma własne obiekty. Kolumna „PULSE dziś” mówi, co z tego istniało w kodzie 18 grudnia 2026.

| Warstwa | Pytanie, na które odpowiada | Obiekty | PULSE dziś |
|---|---|---|---|
| Intencja | Po co? | Pytanie, hipoteza lub model | Rekordy Q (`questions/`); Q-grid w rozwiązaniu. Hipoteza H-03 jest tylko celem relacji w `history.json`, a modelu M-01 brak. |
| Twierdzenie | Co mówimy? | Teza i jej rewizje: brzmienie, kwantyfikator, zakres, kryterium, założenia | Rekordy C. W rozwiązaniu `rules::Claim` i `Scope` (C-017@2); rewizje zakresu w `ClaimScopeRevision`. |
| Metoda | Jak sprawdzamy? | Protokół, reguła, parametry | `rules::Method` (exp-v1, próg 0,2%, absolute); protokół grid-comparison@1. |
| Materiał | Na czym? | Zbiór danych, próbka, widok | `rules::Dataset`, `Sample`, `View`, `Grid` (D-031@1, S000–S016, coarse 9, fine 17). |
| Wykonanie | Co się stało? | Przebieg, próba, środowisko | Lokalna weryfikacja (`verification::Task`, `Attempt`). Przebiegi RUN-031 i RUN-041 są tylko zadeklarowane. |
| Obserwacja | Co zobaczyliśmy? | Wynik: wartość, jednostka, niepewność, ograniczenia | `verification::Observation` z `CheckResult` (powyżej progu, w progu, niedostępne) i `ProposedFinding`. F-042 i F-057 są zadeklarowane. |
| Ocena | Co o tym sądzimy? | Powiązanie dowodowe, ocena, decyzja | `verification::Assessment` (accept/dismiss z powodem), dziennik ocen (`RecordedAssessment`, `ReviewGraph`), rekordy D. |
| Komunikacja | Kto musi wiedzieć? | Zadanie, prośba, sonda, przekazanie | Rekordy T, skrzynka (`InboxSnapshot`), szkic tezy i przekazanie. Sondy LINKZ to dopiero M4. |
| Czas | Kiedy? | Kiedy się zdarzyło, kiedy zapisano, wizyta | Historia Git, sekwencja dziennika, wizyty (`visits`), widoki historyczne. |

## 2. Powiązania

```
Pytanie ─motywuje→ Hipoteza ─przewiduje→ Teza@rewizja ◄─ocenia── Ocena (podstawa: wyniki)
                                              ▲    │
                         wspiera / podważa /  │    ├─zależy od→ Teza@rewizja w innym projekcie
                         nierozstrzyga        │    └─poprzednia rewizja→ Teza@rewizja
                                              │
           Protokół × Zbiór danych(widok) ──→ Przebieg ──→ Wynik
                                     └─ wspólne wejścia ─┘ (zależność, nie powtórzenie)
```

| Od | Relacja | Do | Co znaczy | Kto ją zapisuje |
|---|---|---|---|---|
| Pytanie | motywuje | Hipoteza, Teza | Teza odpowiada na pytanie | autor |
| Teza@n | poprzednia rewizja | Teza@n-1 | Zmiana brzmienia, zakresu, kryterium lub założeń | autor, Git |
| Teza | sprawdzana przez | Protokół | Jak tezę testować | autor |
| Protokół, Zbiór danych(widok) | wykonane w | Przebieg | Konkretne wykonanie na konkretnym materiale | wykonawca |
| Przebieg | daje | Wynik | Obserwacja z wartościami | wykonawca |
| Przebieg | dzieli wejścia z | Przebieg | Wspólne próbki, czyli brak niezależności | wyliczone |
| Wynik | wspiera, podważa, nie rozstrzyga, poza zakresem | Teza@n | Dowód z powodem | recenzent |
| Ocena | ocenia | Teza@n, podstawa: wyniki | Decyzja człowieka | recenzent |
| Teza@n | zależy od | Teza@m w innym projekcie | Wycofanie po jednej stronie oznacza przegląd po drugiej | autor |
| Zadanie | dotyczy | dowolny obiekt@rewizja | Zamrożony cel pracy | autor, wykonawca |

## 3. Status tezy jest wyliczany, a nie ustawiany

Status (Proposed, Formalized, Preliminary, Supported, Contested, Revised, Withdrawn) jest skrótem trzech osobnych rzeczy:
- najnowszej rewizji;
- powiązań dowodowych do tej rewizji;
- ocen człowieka.

Okno pokazuje ten skrót zawsze razem z odpowiedzią „dlaczego”: które wyniki i która ocena. Wycofanie zachowuje oryginał i oznacza zależne tezy do przeglądu. Okno nie przenosi prawdy samo (`DOMAIN.md`, reguła 4).

## 4. Odpowiedniki w IDE

Badanie da się czytać jak projekt programistyczny. **Teza jest plikiem**, wokół którego wszystko się kręci. Wyniki są jej testami. Zależności między projektami działają jak pakiety.

| Badanie | Visual Studio / VS Code | Wniosek dla okna |
|---|---|---|
| Laboratorium, badanie (manifest rozwiązania) | Solution, workspace | Solution Explorer: drzewo badania |
| Teza, pytanie, protokół (dokumenty) | Pliki źródłowe | Edytor z zakładkami, Outline, breadcrumbs |
| Identyfikator C-017, D-031, S013 | Symbol | Go to definition (F12), Find all references (Shift+F12), Peek, hover |
| Kryterium tezy (próg, zakres) | Asercja w teście | Checks jak Test Explorer |
| Protokół z parametrami | Konfiguracja uruchomienia, tasks.json | Run: uruchomienie sprawdzenia na wybranym widoku |
| Przebieg, próba | Build, przebieg testów | Output, Tasks w dolnym panelu |
| Przekroczenie progu, brak danych, dowód kolisty, wspólne wejścia | Błędy i ostrzeżenia kompilatora | **Problems: linter badań** |
| Rewizje tezy, dziennik | Historia Git, blame, timeline | History: diff rewizji, „dlaczego się zmieniło” |
| Ocena rewizji | Code review, pull request | Review: diff i dowody, ocena z powodem |
| Zależna teza w innym projekcie | Zależność pakietu | Podgląd skutków jak refactor preview |
| Wybrana próbka i łańcuch jej pochodzenia | Debugger: punkt zatrzymania, watch, call stack | Stos pochodzenia; przewijanie historii jak time-travel debugging |
| Zmiany od ostatniej wizyty | Source Control: zmiany do zatwierdzenia | Changes; „Mark as reviewed” jak commit |
| Przekazanie | Release, tag | Paczka rewizji tez z dowodami |

## 5. Gdzie analogia się łamie

Te różnice wyznaczają reguły okna. Okno, które ich nie pokazuje, sugeruje pewność, której nie ma.

| Różnica | W programowaniu | W badaniu | Reguła okna |
|---|---|---|---|
| Rozstrzygnięcie | Test przechodzi albo nie | Skończona siatka nie dowodzi tezy ogólnej; dowód bywa niejednoznaczny | Bez „wszystko zielone = gotowe”. Checks pokazuje pokrycie („9 z 17 próbek, tylko punkty siatki”) i trzy stany: powyżej progu, w progu, niedostępne. |
| Kto rozstrzyga | Test | Człowiek na podstawie dowodów | Wynik sprawdzenia i ocena to osobne wiersze z osobnym autorem. |
| Czas | Jedna historia commitów | Kiedy się zdarzyło i kiedy zapisano | Widok historyczny ma w pasku stanu znacznik „as of”. Późniejsze poprawki są podpisane osobno. |
| Niezależność | Dwa buildy tego samego commita to jeden wynik | Dwa przebiegi na wspólnych danych to nie dwa potwierdzenia | Problems ostrzega o wspólnych wejściach; bilans dowodów ich nie sumuje. |
| Deklaracja | Kod jest wykonywalny | Przebieg opisany w pliku nie jest wykonanym przebiegiem | Znaczek pochodzenia na każdym elemencie niezapisanym (O19). Puste kółko w Checks. |
| Dane syntetyczne | Fixture jest jawnie testowy | Dane syntetyczne łatwo wziąć za pomiar | Znacznik „synthetic data” w pasku stanu i w nagłówku zbioru. |

## 6. Zasady user first

1. **Przedmiotem pracy jest teza i jej dowód, nie narzędzie.** Agent, kolejka i wykonawca to środki, więc trafiają do dolnego panelu.
2. **Każdy problem ma miejsce.** Problem prowadzi pod adres `C-017@2 · fine · S013` tak, jak błąd kompilatora prowadzi do `plik:linia`. Podwójny klik otwiera to miejsce.
3. **Niepewność zawsze na wierzchu.** Pochodzenie, pokrycie i „dlaczego” są widoczne bez najeżdżania myszą.
4. **Nic nie dzieje się samo.** Propozycja spod żarówki tworzy szkic, a zapis wymaga powodu. Zmiana z zależnymi obiektami najpierw pokazuje podgląd skutków.
5. **Ten sam obiekt wygląda wszędzie tak samo.** Chip identyfikatora ma kolor rodzaju, a okno Properties zawsze ten sam układ.
6. **Klawiatura i odkrywalność.** Paleta pokazuje skróty. Ctrl+P przechodzi do obiektu, Ctrl+Shift+P uruchamia polecenie. Po Esc fokus wraca, a Back i Forward przywracają widok.
7. **Stopniowe ujawnianie.** Na start wystarczą Explorer, edytor i Problems. Graf, historia i porównania otwiera się na żądanie.

## 7. Scenariusze

| Scenariusz | Kroki w oknie |
|---|---|
| S-A · Poranek | Strona startowa pokazuje „od ostatniej wizyty”: zmiany, nowe problemy i decyzje. Klik otwiera obiekt w edytorze. Po przejrzeniu „Mark as reviewed” z widoczną rewizją. |
| S-B · Problem | Problems: „S013 +0,34% exceeds 0.2%”. Podwójny klik otwiera dane ustawione na S013 ze stosem pochodzenia w Properties. Peek pokazuje tezę bez opuszczania danych. Żarówka podsuwa „Draft narrower scope”, „Request independent check” albo „Mark inconclusive (reason required)”. |
| S-C · Rewizja tezy | Edytor tezy ma pola brzmienie, zakres, kryterium i założenia, a CodeLens nad nimi pokazuje bilans. Diff do poprzedniej rewizji. Przed zapisem podgląd skutków: które zależne tezy w których projektach wymagają przeglądu. |
| S-D · Przegląd | Widok Review listuje rewizje czekające na ocenę. Diff z dowodami, potem ocena z powodem. |
| S-E · Przekazanie | Wybór rewizji tez. Problems bez otwartych błędów albo z każdym błędem świadomie przyjętym. Paczka z dowodami. |

## 8. Układ stołu roboczego

```
┌ ‹ ›  PULSE  [ SEED · Go to record (Ctrl+P) · Commands (Ctrl+Shift+P) ]     synthetic ⚠   🔔 ┐
├──┬─────────────────┬──────────────────────────────────────────────┬──────────────────┤
│📁│ EXPLORER · SEED │ C-017 ×   D-031 Data ×   Evidence graph ×  ⇆ │ PROPERTIES       │
│🔍│ ▾ Questions     │ Physics › SEED › Claims › C-017 @2           │ C-017@2 · Claim  │
│⑂ │ ▾ Claims        │ 1 support · 1 challenge · checks 1/2 · 8 rev │ origin: recorded │
│✓ │   C-017   ⚠     │ For |s| ≤ 0.02 …                             │ scope, criterion │
│👁│ ▸ Protocols     │ Scope   Criterion   Assumptions              │ PROVENANCE STACK │
│  │ ▸ Data          │                                              │ ← F-057          │
│  │ ▸ Runs (decl.)  │                                              │ ← RUN-041 (decl.)│
│  │ TIMELINE        │                                              │ ← D-031@1        │
├──┴─────────────────┴──────────────────────────────────────────────┴──────────────────┤
│ PROBLEMS 2 │ CHECKS │ DECISIONS 1 │ TASKS │ OUTPUT                                       │
│ ✕ S013 +0.34% exceeds 0.2% · C-017@2 · fine · RUN-041 (declared)        Open   💡      │
│ ⚠ RUN-031 and RUN-041 share 9 inputs: not independent evidence                         │
├────────────────────────────────────────────────────────────────────────────────────────┤
│ ⑂ C-017@2 · now │ ✕1 ⚠1 │ checks 1/2 │ synthetic data │ local · read only               │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

| Obszar | Zawartość | Klawisze |
|---|---|---|
| Pasek tytułu | Back/Forward, nazwa badania, centrum poleceń (Ctrl+P, Ctrl+Shift+P), znaczniki zaufania (synthetic), powiadomienia | Alt+←/→, Ctrl+P, Ctrl+Shift+P |
| Pasek aktywności | Explorer, Search, History, Checks, Review, Records (klasyczne repozytorium jako widok w tym samym oknie). Na dole Settings. | Ctrl+Shift+E, F, G jak w VS Code; Checks i Review z palety |
| Panel boczny | Widok wybrany na pasku aktywności. W Explorerze pod drzewem są Outline i Timeline dla otwartego dokumentu. | Ctrl+B |
| Edytor | Zakładki dokumentów, podział na dwie grupy do porównań, breadcrumbs, CodeLens, hover i peek | Ctrl+W, Ctrl+\\, Ctrl+Tab |
| Properties | Ten sam układ dla każdego obiektu: tożsamość, rewizja, pochodzenie, stos pochodzenia, relacje. Akcje są w menu kontekstowym i pod żarówką. | F4, Ctrl+. |
| Panel dolny | Problems, Checks, Decisions, Tasks, Output | Ctrl+J, Ctrl+Shift+M |
| Pasek stanu | Rewizja albo „as of”, liczniki problemów, stan sprawdzeń, znacznik danych syntetycznych, tryb lokalny i tylko do odczytu | |

**Zmiany względem prototypu:**

| Prototyp | Stół roboczy | Powód |
|---|---|---|
| Górne zakładki Research / Queue / LINKZ / Dev / SEED | Pasek aktywności, zakładki dokumentów, panel dolny | Projekt, panel i tryb nie są równorzędnymi zakładkami |
| Kolejka agentów jako główna treść | Tasks w panelu dolnym | Zasada 1 |
| Mapa 2×2 z postępem agentów | Explorer badania i dokument Overview z pokryciem i problemami projektów | Postęp agenta nie mówi nic o stanie wiedzy |
| Inspector z przyciskami akcji | Properties o stałym układzie; akcje w menu kontekstowym, pod żarówką i na pasku tytułu edytora | Zasada 5 |
| Widok Dev (edytor kodu, terminal) | Usunięty; Output w panelu, „Open in external editor” | PULSE nie jest edytorem kodu |

**Nowe elementy:**
- Problems;
- Checks;
- CodeLens;
- hover i peek;
- stos pochodzenia;
- porównanie obok siebie;
- Changes i strona startowa;
- podgląd skutków;
- Review;
- Outline i Timeline;
- centrum poleceń;
- powiadomienia.

## 9. Propozycje do decyzji właściciela

Każda z tych propozycji zapadnie dopiero po obejrzeniu makiety v2 (`design/mockup/workbench.html`). W `docs/OWNER-DECISIONS.md` są to otwarte pytania O22–O24. Badanie pracy naukowca w laboratorium ([research/lab-scientist/REPORT-PL.md](research/lab-scientist/REPORT-PL.md)) zostało przełożone na szczegółowy projekt w [WORKBENCH-LAB-PL.md](WORKBENCH-LAB-PL.md); stamtąd pochodzą pytania O25–O28.

| # | Propozycja | Rekomendacja | Co zmienia |
|---|---|---|---|
| O22 | Pełna metafora IDE | Tak | Prototyp przestaje być wzorem układu, zostaje wzorem treści |
| O23 | Jeden stół roboczy dla Records i Research | Tak | O20 („wspólna rama, dwa widoki”) staje się „jeden stół, kilka widoków bocznych” |
| O24 | Nazwy Checks i Problems | Tak | „Tests” sugeruje rozstrzygnięcie, którego badanie nie daje |

## 10. Słowniczek terminów z IDE

| Termin | Znaczenie |
|---|---|
| Activity bar (pasek aktywności) | Pionowy pasek ikon przy lewej krawędzi okna; wybiera widok w panelu bocznym |
| Breadcrumbs | Ścieżka nad edytorem, np. Physics › SEED › Claims › C-017 @2 |
| CodeLens | Linijka informacji nad fragmentem dokumentu, np. liczba odwołań lub wynik testów |
| Command center, centrum poleceń | Pole wyszukiwania na pasku tytułu, które otwiera paletę poleceń |
| Go to definition, Find all references | Skok do miejsca, gdzie obiekt jest zdefiniowany; lista miejsc, gdzie jest użyty |
| Hover | Karta z podsumowaniem obiektu po najechaniu myszą |
| Peek | Podgląd innego obiektu w okienku wewnątrz bieżącego dokumentu |
| Outline | Spis elementów otwartego dokumentu |
| Problems | Panel z listą błędów i ostrzeżeń, każde z miejscem, którego dotyczy |
| Properties | Okno z cechami zaznaczonego obiektu (F4 w Visual Studio) |
| Quick fix (żarówka) | Lista proponowanych poprawek do problemu (Ctrl+.) |
| Refactor preview | Podgląd wszystkich miejsc, które zmieni operacja, zanim zostanie zapisana |
| Solution Explorer | Drzewo projektu z jego plikami |
| Test Explorer | Drzewo testów z ich wynikami |
| Time-travel debugging | Przewijanie wykonania wstecz i w przód |
| Call stack, watch | Łańcuch wywołań, który doprowadził do bieżącego miejsca; obserwowane wartości |
