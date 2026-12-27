# Skąd okno weźmie zdania stron „teza” i „pytanie”

**Stan: plan** · zrobione: strona tezy w oknie (`ui/src/solution/board/claim_page.rs` i `claim_page/`); zostało: strona pytania i pozostałe strony (#74, #75).

Spis z 26 grudnia 2026. Dokument należy do kroków 4 i 5 z [THEME-READABLE-PL.md](THEME-READABLE-PL.md), sekcja 6. Numery wierszy w kodzie i kolumna „Liczone dziś?” są z tego dnia, sprzed przebudowy strony tezy.

## Co jest w programie

- Strona tezy jest dokumentem: nagłówek z pełną treścią tezy jako tytułem i stanem, streszczenie, sekcje „What it says”, „How it is tested”, „For and against” (z tabelą wyników i wykresem), „Limits”, „Where it is used”, odnośniki i przypisy. Dokładne zdania są w `claim_page/view.rs` (`summary_text`) i `claim_page/sections.rs`; brzmią miejscami inaczej niż reguły w tabeli niżej.
- Strony pytania okno nie ma. Pytanie widać w drzewie labu i w panelu Details.
- Plik labu może nieść krótką nazwę i streszczenie eksperymentu i tezy, a plik historii lub eksperymentu nazwę i streszczenie pytania ([EXPERIMENT-HISTORY.md](EXPERIMENT-HISTORY.md), D47). Drzewo, Details i karty ich używają. Tytułem strony tezy jest pełna treść, nie nazwa. Żadne z tych pól nie jest oceną tezy ani odpowiedzią na pytanie.

Skróty ścieżek:
- `CP` = `ui/src/solution/board/claim_page.rs`
- `CPv`, `CPs`, `CPw` = `claim_page/view.rs`, `claim_page/sections.rs`, `claim_page/why.rs`
- `CC` = `ui/src/solution/board/claim_compare.rs`
- `EXP` = `src/solution/experiment.rs`, `LIN` = `src/solution/experiment/lineage.rs`, `HIS` = `src/solution/experiment/history.rs`
- `R` = `src/rules.rs`

Uwaga ogólna: fakty z pliku historii są tylko „opisane”. PULSE ich nie sprawdził. Liczby z danych są „obliczone”. Zdanie musi to rozróżniać (`claim_compare/view.rs:20` i `:28`).

## Strona tezy

| Część | Reguła (zdanie w oknie) | Pole i typ | Gdy brak | Liczone dziś? |
|---|---|---|---|---|
| Nad tytułem | `Claim {alias} · version {revision} · current since step {step}` | `Claim.alias`, `.revision` `R:94`; krok: `AuthoredHistory.revision_history` + `milestones` `HIS:81` | bez części „current since” | tak, `CPv:90-103`, `CP:222` |
| Tytuł | `{claim name}`, a bez nazwy `{claim text}` | `ClaimNaming.name` `EXP:35-38` (tylko dla zgodnej `revision`); `Claim.text` `R:97` | pełna treść tezy | treść tak (`CP:213`); krótka nazwa nie jest używana na tej stronie |
| Stan | słowo ze stanu ostatniego kroku; „a result disagrees”, gdy jest wynik przeciw | `Milestone.status` `HIS:108`; rola relacji `HIS:136` | `No status written down` | tak, `CC:359`, `CP:221`, `CP:87` |
| Streszczenie 1 | `The claim is that {claim text}` (cytat, nie parafraza) | `Claim.text` `R:97` | nie ma braku | nie (dziś sam tytuł) |
| Streszczenie 2 | `Result {finding} found point {id} over the limit ({value} against {limit}).` | `Evaluation.samples[id].exceeds/value` `R:137-141`, `threshold` `R:181`; wynik: `AuthoredRun.finding`, `sample` `HIS:124` | bez punktów: `PULSE finds no point of this data set over the limit.`; bez historii: bez „Result F-…” | tak, `CPw:111`, `CP:251`, `figures.rs:52` |
| Streszczenie 3 | `The only supporting result, {finding}, uses {n} of those {m} points, so the two are not added up.` | `AuthoredRun.shared_inputs` `HIS:124`; `View.ids` `R:155` (część wspólna) | brak wspólnych danych: nic | częściowo: `CP:155` i `CP:141`; liczba wspólnych punktów w `problems/tensions.rs:60-112` |
| Streszczenie 4 | `Nobody has written down a judgement of version {revision}.` | brak pola oceny tezy; są tylko oceny pojedynczych punktów w lokalnych sprawdzeniach (`CPs:118` i dalej) | — | NIE; zdanie wolno napisać tylko o punktach |
| 1 Co mówi: dokładne słowa | `The exact words are: “{claim text}”` | `R:97` | — | tak |
| 1: „cały zakres” | `Applies to: {scope}` | `ClaimScopeRevision.scope` `HIS:116` | `Not written down separately from the wording above.` | tak, `CP:225`, `CPs:131` |
| 1: zawężenie | `The claim was changed at step {since}, after step {step} was listed as challenged.` | `milestones`, `revision_history` `HIS:81` | nic | tak, `CPw` (`worth_knowing`), `problems/tensions.rs:250` |
| 2 Jak sprawdzana | `The difference from exp(s), in either direction, is at most {limit}.` | `Evaluation.method`, `threshold` `R:180-181` | — | tak, `CC:339` |
| 2 Wzór | `{method formula}` | `Method::formula` `R:54-56` | — | tak (`CPs`, „Rule …”). Uwaga: kod pisze `observed`, makieta `measured` |
| 2 Siatka | `The experiment declares a grid from {a} to {b} in steps of {c}.` | `Evaluation.declared_grid` `R:183` | nic | tak, `CPs:140` |
| 2 Kiedy ustalono limit | `The history file says at step {id}: “{text}”` | `Milestone.text` `HIS:108` | nic | tylko dla ostatniego kroku (`CPw:64`) |
| 3 Tabela: kolumny Result, Points, Largest, Limit, Effect | `{finding} {view}` · `{points} of {of}` · `{max_abs} [at {id}]` · `{limit}` · `supports/disagrees` | `View.coverage` `R:146-151`, `max_abs` `R:158`, `exceedances`; rola `HIS:136` | bez siatki: sama liczba punktów; bez historii: nie ma kolumny Effect | dane tak (`CP:233-249`, `CPs:24`); tabeli na tej stronie nie ma |
| 3 Wykres i podpis | `Difference from exp(s) in %, at each of the {n} points; dashed lines: the limit ±{limit}. Data: {dataset}.` | `samples` `R:185`, `Dataset.alias` `R:101` | bez punktu ponad granicą: bez pierwszego zdania | wykres tak, ale na stronie eksperymentu (`experiments.rs:341`) |
| 3 Wspólne dane | `The supporting and the disagreeing results use the same input data, so they are not separate confirmations.` | jak Streszczenie 3 | nic | tak, `CP:141` |
| 4 Ograniczenia: dane zmyślone | `Made-up test data.` | `AuthoredHistory.synthetic` `HIS:82` | nic nie mówić | tak, `start_summary.rs:69`, `history_page/view.rs:160` |
| 4 Ograniczenia: granica stosowania | `Within the limit at the points checked does not prove it holds everywhere.` | stałe zdanie | — | tak, `CPs:223` |
| 4 Późniejszy wynik | `“{status}” at step {step} is older than result {finding} that disagrees.` | `milestones`, `runs.at` | nic | tak, `problems/tensions.rs:154-195` |
| 5 Odnośniki: kod, nazwa, opis | `{finding}` · `Result, {view} view.` · `{over} of {points} points over the limit.` | `runs`, `View` | bez historii: tylko zbiór danych | nie jako lista |
| 5 Hipoteza | `{alias} tests {target}: “{qualification}”. No record of it.` | `AuthoredRelation` `HIS:136` | nic | tak, `CP:289`, `CPs` (`uses`) |
| Przypis b | `Only described in the history file; PULSE has not run it.` | `HistoryProjection` `HIS` | nie dodawać | tak, `claim_compare/view.rs:20-22` |

## Strona pytania

| Część | Reguła | Pole i typ | Gdy brak | Liczone dziś? |
|---|---|---|---|---|
| Nad tytułem | `Research question · {project} · {id}` | `AuthoredQuestion.id` `LIN:24`; węzeł `EXP:50` | nie ma strony bez pytania | częściowo, `explorer/details.rs:89` |
| Tytuł | `{question name}`, a bez nazwy `{question text}` | `AuthoredQuestion.name/text` `LIN:24-26` | — | tekst tak, `explorer/details.rs:186` |
| Stan (odpowiedź w jednym zdaniu) | `{n} points stay within the limit; with all {m} points, {k} is over it.` | `View.coverage`, `exceedances` `R:146-159` | jeden widok: `{over} of {points} points over the limit` | liczby tak (`checks_overview.rs:330-341`); zdania nie ma |
| Streszczenie 1 | `At the {n} points of the {view} view the largest difference is {max_abs}, within the limit of {limit} ({finding}).` | `View.max_abs` `R:158` | bez historii: bez `({finding})` | nie jako zdanie |
| Streszczenie 2 | `With all {m} points, point {id} is over the limit, with a difference of {value} ({finding}).` | `samples` `R:137-141` | brak punktów ponad: `no point is over the limit` | jak `CPw:111` |
| Streszczenie 3 | `Nobody has written this answer down.` | brak pola odpowiedzi | — | NIE (pole nie istnieje, więc zdanie zawsze byłoby prawdą z definicji) |
| 1 Jak sprawdza | `Experiment {id}: {protocol description}` | `HistoryBinding.artifact_experiment`, `ExperimentRef.lineage` `EXP:26`; `AuthoredProtocol.description` `LIN:35-38` | bez protokołu: `{experiment summary}` (`EXP:22`), a bez niego sama reguła | nie na stronie pytania |
| 1 Wzór | `{method formula}` | `R:54-56` | — | tak |
| 1 Wspólne dane | jak na stronie tezy | `shared_inputs` | nic | tak, `CP:141` |
| 2 Tabela | jak na stronie tezy, ostatnia kolumna `within the limit / over the limit` | `View` | — | dane tak |
| 2 Wykres | jak na stronie tezy | `samples` | — | strona eksperymentu |
| 2 Znaczenie | `The answer matters for claim {alias}: “{claim text}”` | ten sam eksperyment ma pytanie i tezę (`EXP:50`, `R:176-178`) | — | NIE jako związek „pytanie dotyczy tezy”; to tylko wspólny eksperyment |
| 3 Odnośniki | teza, eksperyment, wyniki, dane, hipoteza | jak wyżej | pomijać brakujące | nie jako lista |
| Przypis a | `Calculated by PULSE from {file}.` | `EXP:50` (`dataset.path`) | — | tak, `claim_compare/view.rs:28-30` |
| Skąd to jest | dokładny tekst, plik laboratorium, plik danych, wersja `{alias}@{revision}`, suma SHA-256 | `LIN:24`, `R:101-105` | — | częściowo, `CPs:179` (zbiór, wersja, SHA-256) |

## Zdania makiety bez pola w programie (nie mogą trafić do okna)

1. `Nobody has written down a judgement of version 2.` Nie ma pola na ocenę całej tezy.
2. `Nobody has written this answer down.` Nie ma pola na odpowiedź na pytanie.
3. `This is a statement about the whole range, not only about the points measured.` Jest tylko swobodny tekst `scope`. Program zgaduje zakres po słowie „point” (`problems/tensions.rs`, funkcja `range`). To za słabe na zdanie.
4. `…narrowed after a wider scan reported a violation… The data of that scan are missing.` To treść `Milestone.text`. Wolno ją tylko zacytować. Nie ma pola „brak danych”.
5. `A limit was written down at step R-009, before the first comparison at step R-014.` Nie ma pól „limit ustalony w kroku” ani „pierwsze porównanie”.
6. `No assumptions are written down for version 2.` Plik eksperymentu nie ma pola na założenia. Okno mówi dziś to (`CPv:49`).
7. `No measurement uncertainty and no separate source of data are written down.` Nie ma takich pól.
8. `The history file records the claim as supported at step R-031…` — da się z `milestones`, ale tylko jako cytat kroku. Słowo „later” wynika z kolejności kroków.
9. `The answer matters for claim C-017` — nie ma relacji pytanie–teza.
10. `A reading in plain words, written for this mockup.` Tylko makieta. W oknie parafrazę może dać wyłącznie `ClaimNaming.summary` (`EXP:40`), pisane przez człowieka.
11. `no file explains what it is` (H-03) — program wie tylko, że w węźle nie ma dokumentu o tym id (`CP:289` i dalej). Zdanie: `No record of it`.
12. Opisy odnośników typu `Result, coarse grid.` Słowo „coarse” to nazwa widoku z pliku. Wolno: `view coarse`.

## Teksty okna, które mówią to samo i można ich użyć

- `claim_page/view.rs:49` — brak założeń.
- `claim_page/view.rs:161` — „1 result supports it”. `:193` — „Support covers n of m grid points”. `:206` — liczba kroków.
- `claim_page/why.rs:51` — brak pliku historii. `:64` — cytat kroku. `:111` — punkt ponad granicą.
- `claim_page.rs:141` i dalej — trzy zdania o braku osobnego potwierdzenia.
- `claim_page/sections.rs:131` — zakres niezapisany. `:140` — siatka. `:223` — „nie znaczy, że wszędzie”.
- `claim_compare.rs:339` — zdanie o kryterium. `:359` — słowa stanu.
- `claim_compare/view.rs:20-31` — „only described” i „calculated”.
- `problems/tensions.rs:92-98` — wspólne punkty. `:135` — „checked only at n points”. `:181-195` — starszy wpis „Supported”. `:250` — zmiana po nieudanym teście.
- Wszystkie te teksty mają już wersję angielską i polską (`l.t`).
