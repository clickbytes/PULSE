# Rozwiązania badawcze w PULSE

**Stan: aktualny** · sprawdzony z kodem 2026-12-27

Ta strona wystarczy, żeby uruchomić przykład i założyć własne badanie. Pozostałe dokumenty, do których prowadzą linki, opisują szczegóły.

## Uruchomienie przykładu

Zrzuty z okna Windows pokazują [układ szeroki](examples/solution/wide.png) i [układ wąski](examples/solution/narrow.png).

Z katalogu PULSE uruchom poniższe polecenie. [Manifest](examples/solution/research.solution.json) i [lokalne przypisania](examples/solution/local.json) wskazują wyłącznie przykładowe dane w tym projekcie. Przykład działa bez Git.

```powershell
cargo run -p pulse-ui -- docs/examples/solution/research.solution.json --map docs/examples/solution/local.json
```

1. Wybierz **PL / EN**. W grupie „Czas odpowiedzi” są „Opóźnienia” i „Replikacja”. Zaznacz „Całe rozwiązanie”, żeby wyszukiwanie nie zawężało się po wejściu w dokument.
2. Otwórz Q-0001, przejdź przez wzmiankę do C-0013. Rozwiń próbki. Wybierz A-02, sprawdź medianę 18,4 ms i pokrycie 3/4. Brak A-03 pozostaje widoczny.
3. Link pod pomiarem prowadzi do drugiego C-0013. Obie karty korzystają z jednej serii. Nazwa „Replikacja” nie potwierdza niezależności próby. „Wstecz” przywraca poprzedni wybór.
4. W „Konfiguracji” (zobacz [Gdzie co jest w oknie](#gdzie-co-jest-w-oknie)) podaj nową ścieżkę zapisu poza źródłami. Włącz **Zachowaj kopie plików**, wybierz **Zapisz nową sesję**, a po zakończeniu zapisu **Otwórz zapis**. Sprawdź oznaczenie historyczne. F5 dla zapisu sprawdza jego wersje. Aby zobaczyć bieżące materiały, ponownie otwórz manifest.
5. Przy małej szerokości otwórz listę przez „Przeglądaj”. Pochodzenie jest w panelu **Szczegóły** (w szerokim oknie po prawej, klawisz F4). Skrócone wersje można tam kliknąć, żeby skopiować pełną wartość.

## Gdzie co jest w oknie

Przy otwartym rozwiązaniu menu **Więcej** (ikona na górnym pasku) zawiera **Weryfikację**, **Sprawy**, **Szkic tezy**, **Konfigurację**, **Odśwież**, **Projekty**, **Przegląd przy starcie** i **PL / EN**. Konfigurację otwiera też ikona ustawień na dole paska ikon. **Sprawy badawcze** wczytuje się z lokalnej bazy w widoku **Weryfikacja**. Panel **Sprawdzenia** na pasku ikon to osobna lista, a nie ten widok.

## Pliki badania

Kreator z następnej części tworzy plik rozwiązania za Ciebie. Można go też napisać ręcznie. Najmniejszy przykład z jednym eksperymentem, na danych z [fixtures/synapse](../fixtures/synapse):

```json
{
  "formatVersion": 1,
  "framework": "research-boilerplate",
  "labId": "lab-01",
  "solutionId": "sol-03",
  "entry": "trial",
  "repositories": [{ "id": "main", "name": "Moje badanie" }],
  "nodes": [{
    "id": "trial", "kind": "research", "name": "Czas odpowiedzi",
    "bindings": [
      { "repo": "main", "role": "main", "root": "." },
      { "repo": "main", "role": "data", "root": "." }
    ]
  }],
  "experiments": [{
    "id": "speed", "node": "trial", "repo": "main",
    "manifest": "manifest.json", "dataset": "synapse.csv",
    "name": "Czasy odpowiedzi a budżet"
  }]
}
```

Plik przypisań mówi, gdzie na tym komputerze leży każde repozytorium. `provider` to `folder` albo `git`.

```json
{ "main": { "provider": "folder", "path": "fixtures/synapse" } }
```

Zapisz je jako `moje.solution.json` i `moje.local.json`, potem z katalogu PULSE sprawdź opis i otwórz badanie:

```powershell
cargo run -p pulse -- solution check moje.solution.json
cargo run -p pulse-ui -- moje.solution.json --map moje.local.json
```

| Plik | Do czego służy | Przykład i opis |
|---|---|---|
| `manifest.json` obok danych | Kontrakt eksperymentu: teza, reguła (`exp-v1` albo `budget-v1`), próg, widoki i skrót SHA-256 pliku CSV. Plik CSV i kontrakt muszą leżeć w powiązaniu **Dane**. | [przykład](../fixtures/synapse/manifest.json), [kontrakt](EXPERIMENTS.md) |
| `claims/C-0013.md` w `main` albo `records` | Rekord tezy w Markdown z metadanymi na początku | [przykład](examples/solution/papers/claims/C-0013.md) |
| `*.samples.json` | Prosta seria: jednostka, próg i próbki | [przykład](examples/solution/measurements/series/a/latency.samples.json) |
| `<nazwa>.data.json` obok CSV | Opis kolumn i jednostek (`"pulse": "data-v1"`, tylko CSV, w powiązaniu **Dane**) | [opis formatu](DATA-TYPES-PL.md#3-opis-danych) |
| plik historii | Etapy, wersje zakresu tezy, przebiegi i wyniki | [zasady](EXPERIMENT-HISTORY.md), [radiowęgiel](examples/radiocarbon/README.md) |

**Nazwy słowami.** Wpis w `experiments` może mieć `name` i `summary`, a także `claim` (`revision`, `name`, `summary`), `runs` i `results` (kluczami są identyfikatory z historii) oraz `data`. Pytanie w `lineage.question` też przyjmuje `name` i `summary`. Wszystkie nazwy są opcjonalne. Nazwa to jedna niepusta linia. Przykład: [named.solution.json](examples/experiments/named.solution.json).

**Zakres tezy.** Wersja w `revision_history` pliku historii może mieć `covers`: `points` (tylko sprawdzone punkty) albo `range` (cały przedział). Bez tego pola okno nie zgaduje zakresu ze słów.

## Własne badanie

Użyj **Ctrl+Shift+O** lub **Research solution…** w oknie projektów. Możesz też przekazać ścieżkę JSON do programu. W „Konfiguracji”, w karcie **Nowe badanie**, da się otworzyć katalog bez zapisu, zacząć od szablonu (**Jedno badanie** albo **Grupa**) albo wybrać **Edytuj strukturę** przy istniejącym opisie. Edytor JSON pozostaje dostępny.

### Dwa badania i wspólny pomiar

1. Wybierz **Jedno badanie**. Węzeł `study` ma już główne repozytorium `main`. Zmień wyświetlane nazwy, jeśli chcesz. Identyfikatory pozostaną te same.
2. Wybierz **Dodaj repozytorium**, wpisz ID `measurements` i nazwę „Pomiary”. Kliknij **Zastosuj zmianę**. Przy pierwszym badaniu wybierz **Dodaj powiązanie**, wskaż „Pomiary”, rolę **Dane** i zakres `series/a`. Wybierz **Zastosuj zmianę**.
3. Przez **Dodaj badanie** utwórz `replica`. Pozostaw główne repozytorium `main` i wybierz **Zastosuj zmianę**. Kreator doda grupę nadrzędną. Do nowego badania dodaj takie samo powiązanie danych i ponownie wybierz **Zastosuj zmianę**. W obu badaniach możesz mieć dokument C-0013. Każdy zachowa własny klucz, a seria pomiarów będzie wspólna.
4. Wybierz **Sprawdź strukturę**. Ten krok nie otwiera źródeł. Sprawdź listę zastosowań każdego repozytorium. Dla przykładu przypisz metodą **Katalog** do `main` folder [papers](examples/solution/papers) i do `measurements` folder [measurements](examples/solution/measurements). Wpisz ich pełne lokalne ścieżki.
5. Użyj **Podgląd bez zapisu** albo podaj ścieżkę nowego pliku `research.solution.json` i wybierz **Utwórz plik**. Zapis obejmuje tylko przenośny opis. **Otwórz utworzone rozwiązanie** sprawdza jeszcze raz lokalizację i treść przed odczytem danych. Istniejący plik pozostaje bez zmian. Kopia w innej lokalizacji wymaga własnych przypisań.

Każde badanie wymaga jednego głównego repozytorium. Grupa porządkuje dzieci bez własnych źródeł. Dodatkowe role to rekordy, kod, dane i materiały. Zakres `.` oznacza całe repozytorium. Git i katalog można mieszać w tym samym rozwiązaniu. **Porzuć zmiany formularza** przywraca poprzedni widok. **Przenieś do edytora JSON** przekazuje opis do dalszej edycji bez zapisania pliku. Zmiana treści JSON wymaga ponownego wskazania źródeł. [Reguły kreatora](SOLUTION-AUTHORING.md) · [Testy układu](WIZARD-VISUAL.md)

Dla [jednego źródła](examples/solution/single.solution.json) przypisz „notebook” do katalogu albo katalogu głównego repozytorium Git. Dla każdej pozycji wybierz metodę odczytu i wpisz ścieżkę. Po zastosowaniu powiązań ustawienia są lokalne w stanie okna. Zmiana treści opisu wymaga ponownego potwierdzenia źródeł. W pliku mapowania ścieżki względne liczą się od katalogu roboczego procesu. Przy przenoszeniu między komputerami warto używać lokalnych ścieżek bezwzględnych.

- Każde badanie zawiera jedno powiązanie `main`. Dodatkowe role to `records`, `code`, `data` i `reference`. Grupa ma dzieci, nie przechowuje własnych rekordów. Badanie z własnymi wnioskami również może mieć dzieci.
- `root` wskazuje zakres względem repozytorium. Używaj separatora `/`. Ścieżki absolutne i wyjścia poza katalog są odrzucane. Nie ma automatycznego pobierania ani inicjalizacji submodułów.
- `main` i `records` udostępniają Markdown. PULSE używa dotychczasowego parsera metadanych research-boilerplate dla plików takich jak `claims/C-0013.md`. Pozostałe dokumenty można czytać w oryginale. Wzmianki są lokalne dla badania. Przy wielu trafieniach wybiera je użytkownik.
- **Otwórz w rekordach** otwiera tekst ze źródła i rewizji wyświetlanej przez Research w nowej karcie tego samego obszaru roboczego. **Wstecz** albo **Alt+←** wraca do karty badawczej i przywraca fokus. Przycisk **Otwórz rekord Git** pozostaje dostępny dla jednoznacznego, standardowego rekordu Git i prowadzi do klasycznego inspektora.
- **Ctrl+P** otwiera paletę stron, a **Ctrl+Shift+P** paletę poleceń. **Ctrl+\** przypina bieżącą stronę w drugim panelu w szerokim oknie. Oba panele można przeglądać niezależnie. Pasek ikon przełącza panele, a ustawienie ich widoczności i rozmiaru jest zapisywane osobno dla każdego rozwiązania.
- Git udostępnia zatwierdzone obiekty. Źródło typu katalog może obejmować niezacommitowane i ignorowane pliki poza katalogami `.git`. Wskaż tylko potrzebne zakresy, szczególnie przed zachowaniem kopii.
- [Przykładowa teza](examples/solution/papers/claims/C-0013.md) ma pole `measurement` wskazujące `repo/ścieżka.samples.json`. [Seria](examples/solution/measurements/series/a/latency.samples.json) zawiera jednostkę, próg i próbki. `null` oznacza brak. Mediana uwzględnia dostępne liczby. Domyślnie słupki pokazują wartości bezwzględne, a etykiety zachowują znak. Włącz **Pokaż próg ze znakiem**, żeby zobaczyć, które wartości przekraczają próg. Przy progu −2 ms wartość −1 ms przekracza próg, −2 ms leży na granicy, a −9 ms jest poniżej. Krzyżyk oznacza brak pomiaru. Podgląd nie zapisuje wyniku weryfikacji. [Przykładowy wykres z ujemnym progiem](examples/authoring/signed-640.png) pochodzi z osobnej serii testowej.

## Dwie publikacje w jednym badaniu

[Przykład](examples/peers/research.solution.json) używa tych samych trzech katalogów co poprzednie rozwiązanie. Tutaj obie publikacje należą do jednego badania. Wybierz ten układ, jeżeli wspólny jest obszar pracy nad tezami i jedno repozytorium ma przyjmować propozycje nowych rekordów.

```powershell
$opis = 'docs/examples/peers/research.solution.json'
$mapa = 'docs/examples/solution/local.json'
cargo run -p pulse-ui -- $opis --map $mapa
```

| Repozytorium | Rola i zakres | Co zobaczysz |
|---|---|---|
| `papers` | `main` w `.` | Pytanie Q-0001, tezę o medianie i domyślną lokalizację nowego szkicu |
| `model` | `records` w `study` | Ponowną analizę oznaczoną tym samym skrótem C-0013 |
| `measurements` | `data` w `series/a` | Jedną serię, z której korzystają obie publikacje |

Na [zrzucie okna Windows](examples/peers/overview.png) są trzy dostępne źródła i dwa ostrzeżenia. Dotyczą dwóch plików o ID C-0013. Ostrzeżenia blokują potwierdzenie wizyty, dopóki nie wyjaśnisz konfliktu.

1. Naciśnij **Ctrl+K**, wpisz `lab-01/latency/papers/questions/Q-0001.md` i otwórz Q-0001. W relacjach sprawdź dwóch kandydatów do wzmianki C-0013. Rola `main` nie rozstrzyga, którego autora pytanie miało na myśli.
2. Otwórz wersję z `papers`, rozwiń próbki i wybierz A-02. Dwa razy użyj **Alt+←**, żeby wrócić do pytania. Powtórz dla `model`. Obie publikacje pokazują 18,4 ms z tego samego pliku. To jeden pomiar.
3. Dla A-02 z `model` utwórz podgląd [przykładowej tezy](examples/peers/claim-draft.json). Odczytaj źródło z `preview.context.source` i cel z `preview.target`.

```powershell
$rekord = 'lab-01/latency/model/study/claims/C-0013.md'
cargo run -p pulse -- solution draft $opis --map $mapa --input docs/examples/peers/claim-draft.json --select $rekord --sample A-02
```

Wynik proponuje `papers/claims/C-0042.md`. Pole `exported` pozostaje równe `false`. Po zamianie ról w kopii opisu proponowany cel zmienia się na `model/study/claims/C-0042.md`. Wybrana publikacja i próbka pozostają te same. Zmienia się skrót manifestu, więc eksport wymaga nowego potwierdzenia. Powtórne użycie istniejącego ID jako nowej tezy jest blokowane w całym badaniu. Do pracy z osobnymi obszarami identyfikatorów użyj dwóch badań pod wspólną grupą.

Gdy zabraknie przypisania `model`, aplikacja otworzy konfigurację. Po powrocie do badania w karcie **Wzmianki** zobaczysz tylko dostępny cel oraz ostrzeżenie o możliwych innych dopasowaniach. Dotyczy ono niedostępnego repozytorium z rekordami w tym badaniu. Sprawdź również ostrzeżenia o pominiętych plikach we wczytanych źródłach. W wynikach CLI interpretuj `resolved` razem z `view.unavailable` i `view.problems`.

[Scenariusz odbioru z badaczem](RESEARCH-FIELD-PL.md) · [Test zamiany ról i odtworzenia](../tests/solution_peers.rs) · [Test klawiatury](../ui/tests/solution_peers.rs) · [Zasady eksportu](CLAIM-DRAFTS.md)

## Konfiguracja widżetów

Opcjonalne pola na poziomie manifestu pozwalają ułożyć przegląd. Poniższy fragment przedstawia wszystkie typy. Pusta lista oznacza układ domyślny. `groupBy` przyjmuje `kind`, `status`, `author` lub `repository`. Lokalnie można ukryć poszczególne widżety. Nawigacja i tekst źródłowy pozostają dostępne.

```json
{
  "widgets": ["overview", "measurements", "dependencies", "timeline", "queue", "changes"],
  "groupBy": "status"
}
```

Widżety korzystają ze wspólnej projekcji. W `ui/src/solution/widgets.rs` są mniejsze elementy, m.in. karta, akcja, metryka, identyfikator, stronicowanie i próbki. `board.rs` składa układ, a `board/` zawiera dokument, przegląd i pochodzenie. `controls.rs` odpowiada za formularze. Odczyty wykonuje wątek roboczy. Nowe żądanie odłącza poprzedni kanał odpowiedzi. Stan nawigacji z kluczami dokumentów zmienia `Navigation::apply` w `src/command.rs`.

## CLI i odtwarzanie

W „Konfiguracji”, w karcie **Historia**, można zaznaczyć „Potwierdź wizytę przy zapisie”. Opcja wymaga bieżącego odczytu bez braków i ostrzeżeń. PULSE zapamiętuje ścieżkę i skrót zapisu w lokalnym stanie okna dla danego laboratorium i rozwiązania. Przy otwarciu z pliku uwzględnia też jego pełną ścieżkę. Kolejne otwarcia oraz F5 porównują dane z tą wizytą. Zastąpienie lub usunięcie potwierdzonego zapisu powoduje ostrzeżenie. Zwykłe otwarcie pliku i porównanie ręczne nie przesuwają punktu odniesienia.

Lista wpływu pokazuje zmiany powiązań, dostępności źródła i plików w zakresie badania. Sam ruch gałęzi Git poza obserwowanym katalogiem pozostaje widoczny na liście repozytoriów. Zmiana wejścia wskazuje miejsce do sprawdzenia. Ocena tezy pozostaje osobną decyzją.

Przy zachowywaniu kopii PULSE sprawdza każdą pozycję z pierwotnego spisu, przygotowuje pliki na tym samym woluminie i publikuje dokument sesji na końcu. Na Windows zapis działa również na exFAT. Na innych systemach publikacja dokumentu bez nadpisywania może wymagać obsługi dowiązań twardych. [Opis odzyskiwania](SOLUTION-RECOVERY.md) podaje zakres testów i zasady kontroli archiwum. Jeśli po przerwaniu pozostał katalog `.files` bez dokumentu, użyj nowej nazwy. Istniejące pliki pozostaną nienaruszone.

```powershell
$solution = 'docs/examples/solution/research.solution.json'
$map = 'docs/examples/solution/local.json'
$save = Join-Path $env:TEMP ("pulse-" + [guid]::NewGuid() + ".json")
cargo run -p pulse -- solution check $solution
cargo run -p pulse -- solution inspect $solution --map $map
cargo run -p pulse -- solution capture $solution --map $map --state $save --keep --select lab-01/latency/papers/claims/C-0013.md --sample A-02
cargo run -p pulse -- solution reopen $save
cargo run -p pulse -- solution compare $solution --map $map --state $save
```

Zapis przechowuje manifest, skróty, wersję importera, identyfikator sesji, wybór i braki. Opcja `--keep` zapisuje obok pliku katalog `.files` z kopiami z dostawcy `folder`. Przenoś oba razem. Dla Git potrzebny jest lokalny klon zawierający odpowiedni commit i `--map`. Wartość `view.unavailable` wskazuje źródła, których nie udało się potwierdzić. Samo poprawne otwarcie rozwiązania nie gwarantuje kompletności danych.

PULSE zapisuje i sprawdza kopie plików przed opublikowaniem pliku zapisu. Tworzy pliki kopii bez nadpisywania i bez dowiązań twardych. Jeżeli po przerwaniu operacji został tylko katalog `.files`, ponów zapis pod nową nazwą. Istniejący katalog pozostaje dostępny do sprawdzenia.

## Zakres i dalszy odbiór

Format v1 jest implementacją w PULSE. Nie był uzgadniany z zewnętrznym wydaniem research-boilerplate. Wykorzystuje istniejące serde, serde_json i sha2 oraz generator ID używany przez UI. Nie wymaga usług ani wtyczek. Obowiązuje limit 4 MiB na podgląd pojedynczego dokumentu lub serii. Większe pliki pozostają w spisie. Duże katalogi wymagają pełnego odczytu i weryfikacji, więc warto zawężać `root`.

PL/EN dotyczy widoku rozwiązań. Teksty badań, surowe pola, część diagnostyki i klasyczne okno repozytorium zachowują język źródłowy. Kolejność iteracji i decyzji wynika z tekstowego pola `date`, najlepiej w ISO 8601. Dowody i korekty historyczne w klasycznym inspektorze zachowują dotychczasową semantykę. W widoku rozwiązania kanał sterowania pozwala wykonać zrzut ekranu. Polecenia sterujące pojedynczym repozytorium pozostają nieaktywne do powrotu do klasycznego okna. Ręczny odbiór obejmuje drugie stanowisko, zmianę mapowania, duże DPI i przejście myszą oraz klawiaturą według [planu](PLAN-RESEARCH-SOLUTION-PL.md).

## Historia oceny i graf

Przykład tworzy syntetyczny dziennik powiązany z dokładnymi wersjami plików w tym katalogu. Z katalogu PULSE uruchom polecenia w PowerShell. Jeśli plik już istnieje, wybierz nową nazwę w obu miejscach. Generator zapisuje tylko nowy plik JSON w katalogu `target` w katalogu PULSE. Ten katalog musi istnieć (przy przekierowanym `CARGO_TARGET_DIR` utwórz go sam).

```powershell
cargo run --example review_journal -- demo-review.json
$m = "docs/examples/solution/research.solution.json"
$j = "target/demo-review.json"
$d = "lab-01/latency/papers/claims/C-0013.md"
cargo run -p pulse -- solution reviews $m --journal $j --at 2
cargo run -p pulse -- solution neighbors $m --map docs/examples/solution/local.json --select $d --journal $j --at 3
```

W oknie otwórz **Konfiguracja → Dziennik ocen**. Wskaż `target/demo-review.json`, wpisz numer 2 i wybierz **Pokaż późniejsze korekty**. Otwórz C-0013 z repozytorium papers i rozwiń relacje. Dla wpisu 2 pomiar wspiera ocenę, a druga analiza odwołuje się do tej oceny i pomiaru. Dla wpisu 3 opóźniona korekta podważa uogólnienie. Wpis 4 wycofuje korektę. Pierwsza ocena nie odzyskuje automatycznie ważności. Historia wskazuje replikację do ponownego sprawdzenia. Jej ocena pozostaje bez zmian.

Numer wpisu wyznacza stan wiedzy według kolejności zapisu. Czas wystąpienia obserwacji może być wcześniejszy. Opcja **Pokaż najnowsze oceny na grafie** nakłada ostatni stan z pliku na widok źródeł. Aby odtworzyć inną wersję źródeł, otwórz właściwy zapis, potem dołącz dziennik. Odświeżenie źródeł odłącza go. Przy braku choć jednej wymaganej wersji aplikacja pokazuje listę braków i pomija całą ocenę w grafie.

Każde różne wejście wspólnej oceny ma osobną krawędź do dokumentu. Inspektor pokazuje całą podstawę, identyfikator wpisu, autora, recenzenta i uzasadnienie. Liczba relacji nie określa siły dowodów. Dziennik jest lokalnym plikiem dostarczonym przez użytkownika. Skrót pozwala rozpoznać treść, lecz nie potwierdza tożsamości autora.

## Porównanie wyników SEED i SYNAPSE

[Widok dwóch eksperymentów w oknie Windows](examples/experiments/example.png) pokazuje wspólny wykres próbek i granice tolerancji dla wybranego widoku SEED.

```powershell
cargo run -p pulse-ui -- docs/examples/experiments/research.solution.json --map docs/examples/experiments/local.json
```

W SEED przełącz `coarse` na `fine` i wybierz **Pierwsze przekroczenie**. S013 ma odchylenie +0,34% przy progu ±0,2%. Powrót do `coarse` pokazuje brak wybranej próbki, ponieważ ten widok obejmuje 9 z 17 punktów. Przełączenie na SYNAPSE zmienia regułę. Tam S013 mieści się w budżecie z zapasem 1 ms, a S002 przekracza go o 4 ms. Przy ocenie liczy się znak wyniku. Na wykresie kwadrat oznacza przekroczenie, a pierścień wskazuje wybraną próbkę. Te same punkty można wybierać klawiaturą.

Rozwiń **Wejścia eksperymentu**, żeby sprawdzić wersję źródła i skróty obu plików. [Kontrakt eksperymentów](EXPERIMENTS.md) opisuje obsługiwane metody i sposób sprawdzania wejść.

Po wybraniu S013 w widoku `fine` przejdź do **Konfiguracji**, podaj nową nazwę pliku i zaznacz **Zachowaj kopie plików**. Wybierz **Zapisz nową sesję**, a następnie **Otwórz zapis**. Po ponownym otwarciu zapisu PULSE przywróci ten sam eksperyment, widok i próbkę. Gdy wybrana próbka jest poza bieżącym widokiem, zapis i zlecenie sprawdzenia są niedostępne. Odzyskaj ją przez powrót do `fine` lub przycisk **Wstecz**.

W **Weryfikacji** podaj ścieżkę nowej bazy poza katalogami źródeł i imię operatora. Zleć sprawdzenie i wykonaj je. Wynik odpowiada jednej obserwacji. Znaczenie wyniku dla tezy wymaga osobnej oceny. [Odtwarzanie próbek](EXPERIMENT-REPLAY.md) i [reguły sprawdzania](EXPERIMENT-CHECKS.md) opisują też polecenia CLI.

## Zmiana konkretnej próbki

Otwórz dokument i wybierz próbkę. Użyj **Porównaj dokument**. Wpisz ścieżkę sesji z zachowanymi kopiami lub wybierz ją z listy ostatnich archiwów. Sprawdź nazwę próbki i kliknij **Porównaj z archiwum**. Ten wybór pozostawia ścieżkę zapisu w konfiguracji bez zmian. [Raport](DOCUMENT-COMPARISON.md) pokazuje oba źródła, zmiany tekstu i metadanych oraz wartości próbki. Ten sam alias w innym repozytorium ma osobną historię. Porównanie przez **Konfiguracja → Historia → Porównaj wybrany dokument** może też korzystać ze znanych przypisań. W terminalu mapę wcześniejszych źródeł można przekazać przez `solution diff --prior-map`. Brak danych, pusta wartość i brak wiersza to odrębne wyniki.

## Przekazanie wyniku eksperymentu

Po akceptacji wyniku otwórz **Więcej → Weryfikacja**, rozwiń **Przekazania lokalne** i wczytaj historię z tej samej lokalnej bazy. Po włączeniu przekazań wybierz inne badanie, podaj cel i utwórz propozycję. Przed zatwierdzeniem możesz sprawdzić próbkę, regułę, zakres i dokładną treść. Zatwierdzenie i dostarczenie są osobnymi działaniami. Z historii decyzji można [wrócić do próbki](EXPERIMENT-HANDOFF.md), jeśli dane nadal pasują do zapisanej rewizji.

## Od obserwacji do oceny tezy

1. W **Więcej → Weryfikacja** wczytaj zadania z lokalnej bazy i podaj nazwę osoby podejmującej decyzję. Otwórz **Decyzje redakcyjne** i wczytaj historię z pustym polem numeru wpisu.
2. Przy zaakceptowanej obserwacji wybierz **Podgląd powiązania**. Sprawdź treść tezy, jej rewizję, źródło i próbkę. Dla SEED w widoku `fine` próbka `S013` ma wartość +0,34% przy progu 0,2%. Rola **Podważa** wymaga decyzji redaktora i uzasadnienia.
3. Potwierdź powiązanie. Można je później skorygować lub wycofać. Wczytanie historii do wpisu 1 pokazuje stan po pierwszym zapisie. Po rozwinięciu wpisu przycisk **Otwórz ocenioną próbkę** przywraca pasujący widok.
4. Historia jest lokalna. Jej numeracja jest osobna dla każdego rozwiązania w bazie. Importowany dziennik ocen ma własną numerację. [Opis komend](EDITORIAL-CLI.md) zawiera też przykład wycofania po utracie dostępu do plików.

Zadania, próby i propozycje przekazania mają osobne strony po 40 pozycji. Zmiana ścieżki bazy usuwa z okna wczytane zadania, notatki i wersje robocze. Po podmianie pliku pod tą samą ścieżką ponownie wczytaj dane.

## Jak porównać zakres eksperymentu

```powershell
cargo run -p pulse-ui -- docs/examples/experiments/annotated.solution.json --map docs/examples/experiments/local.json
```

Wybierz **Pokaż protokół i pokrycie**. W przykładzie SEED obie siatki pochodzą z jednego pliku. Widok `coarse` obejmuje 9 z 17 punktów. Widok `fine` uwzględnia dodatkowych 8 punktów i wykrywa przekroczenie. Przycisk **Sprawdź · fine · S013** otwiera tę próbkę na wykresie. Opis pytania i protokołu pochodzi z przykładowego manifestu. [Raport](EXPERIMENT-LINEAGE.md) wylicza liczebności na podstawie zachowanych danych.

Wpisz `S013` w wyszukiwarce, aby znaleźć widoki zawierające ten identyfikator. Sprawdź badanie i nazwę zbioru przed wybraniem wyniku. W danych SYNAPSE `S013` dotyczy czasu odpowiedzi i ma inne znaczenie niż w SEED.

## Co wymaga decyzji

W panelu **Weryfikacja** podaj istniejący plik SQLite i wybierz **Wczytaj sprawy badawcze**. Wczytanie jest jawne. Lista obejmuje bieżące badanie lub grupę. Przełącznik **Skrzynka całego rozwiązania** rozszerza zakres.

- **Decyzje** obejmują na przykład proponowane ustalenia i przekazania wymagające odpowiedzi.
- **Praca oczekująca** obejmuje wykonanie zaplanowanego sprawdzenia lub przegląd obserwacji.
- **Zablokowane** pokazują brakujący warunek. **Zapisany kontekst** obejmuje wcześniejsze decyzje i aktywne oceny.

Wybierz pozycję i sprawdź jej źródło. **Otwórz w weryfikacji** ponownie odczytuje bazę i przechodzi do właściwego formularza tylko wtedy, gdy zgadza się wpis i jego stan. **Wróć do spraw** zachowuje filtry. Po zmianie rekordu ponownie wczytaj listę. Zatwierdzona wizyta dotyczy zmian plików. Nie wyznacza czasu przeczytania decyzji w lokalnej bazie. Dostępny jest również [odczyt z CLI](INBOX-CLI.md).

## Klawiatura

W widoku badań **Ctrl+K** przenosi fokus do wyszukiwarki. **Esc** wraca do poprzedniego miejsca i zachowuje zapytanie. W wąskim oknie po otwarciu wyniku **Alt+←** wraca do jego wiersza w przeglądarce, a **Alt+→** przywraca treść. Kliknięcie **Wstecz** myszą pozostawia treść na ekranie. Pole edycji zachowuje własną obsługę klawiszy.

## Szkic tezy

W bieżącym rozwiązaniu wybierz **Szkic tezy**. Wskaż badanie, wpisz identyfikator w formacie `C-0042`, tytuł, treść, kwantyfikator, zakres i kryterium. Po wybraniu pomiaru możesz użyć **Dołącz próbkę**. W **Podglądzie tezy** sprawdź źródło, wersję i tekst. Podaj pełną ścieżkę poza powiązanymi repozytoriami, z nazwą zgodną z ID, i wybierz **Potwierdź eksport**. Eksport tworzy nowy plik Markdown. Publikacja i ocena dowodu są osobnymi czynnościami. Zamknięcie aplikacji usuwa szkice z pamięci. [Opis i przykład CLI](CLAIM-DRAFTS.md)

## Powrót do konkretnej wersji

Wybierz badanie, dokument lub widoczną próbkę. W **Konfiguracja → Historia** zapisz sesję lub podaj pasujący zapis. Opcja **Zachowaj kopie plików** pozwala później czytać źródła katalogowe bez oryginału. Kliknij **Przypnij wybór**. Przy otwartym zapisie historycznym przypięcie odnosi się do tego zapisu.

Na liście **Przypięte wersje** możesz otworzyć różne rewizje tej samej tezy. Dla tego samego dokumentu i próbki użyj **Porównaj wersję**. Zmiana pliku zapisu blokuje otwarcie przypięcia. **Odśwież** w przypiętej sesji sprawdza źródła, zachowując pozycję. **Odepnij** wymaga potwierdzenia i pozostawia pliki na dysku. Lista wraca przy następnym uruchomieniu z tym samym stanem okna. [Zasady odtwarzania](SAVED-PINS.md)

## Przegląd przy starcie

1. Otwórz plik rozwiązania z kompletnymi źródłami. W **Konfiguracji** wybierz **Sprawdzaj to rozwiązanie przy starcie**. Sprawdź listę katalogów i zatwierdź przez **Dodaj do przeglądu**.
2. W **Historii** wskaż nowy plik sesji, zaznacz **Potwierdź wizytę przy zapisie** i zapisz sesję. Bez tego kroku wiersz pokazuje pierwszą wizytę. Każda lokalizacja ma własny punkt odniesienia.
3. Uruchom PULSE z tym samym stanem okna bez wybranego projektu. Listę otworzysz też przez **Przegląd przy starcie**. **Sprawdź ponownie** porównuje spisy plików. Nie przesuwa daty ani wersji wizyty. Otwórz rozwiązanie, aby odczytać treść lub sprawdzić próbkę. **Otwórz potwierdzony zapis** prowadzi do zapamiętanej wersji.
4. **Przestań sprawdzać** usuwa po potwierdzeniu tylko wpis z listy. Zapis i repozytoria pozostają na dysku.

Wpisy z listy ostatnich plików nie uruchamiają sprawdzania. Wynik częściowy oznacza, że nie wszystkie źródła dało się sprawdzić. Liczniki lokalnych spraw dotyczą wyłącznie rozwiązania, dla którego wczytano skrzynkę w tym oknie. Przegląd nie zapamiętuje drogi do bazy.

Po aktualizacji starsze przypisania bez ścieżki pliku rozwiązania mogą wymagać ponownego wskazania katalogów i potwierdzenia wizyty. Zmiana powiązań w zarejestrowanym pliku wymaga ponownego dodania lokalizacji. [Zasady odczytu](STARTUP-REVIEW.md) · [Testy](STARTUP-CHECKS.md)

## Co podważyło tezę od poprzedniego przeglądu

W bieżącym rozwiązaniu otwórz **Weryfikacja** i wczytaj sprawy badawcze z lokalnej bazy. Wybierz **Przegląd zakwestionowanych tez**, a następnie **Ustaw punkt przeglądu**. Potwierdź numer ostatniej wczytanej decyzji. Po kolejnych ocenach wybierz **Wczytaj ponownie**.

Lista pokazuje zmiany od potwierdzonego numeru, w tym zakwestionowania wycofane między odczytami. Rozwiń wiersz, aby sprawdzić autora, uzasadnienie, treść tezy i dokładną próbkę. Odmienna wersja źródła blokuje przejście do bieżącej próbki. Wpis pozostaje czytelny. PULSE zapamiętuje identyfikator bazy, zakres rozwiązania, numer i skrót historii ocen. Ścieżkę bazy wskazujesz samodzielnie po uruchomieniu okna.

Punkt przeglądu dotyczy kolejności zapisu decyzji w jednej bazie. Potwierdzenie wizyty w historii plików i otwarcie importowanego dziennika nie zmieniają tego punktu. [Zakres i ograniczenia](RESEARCH-CHALLENGES.md)

### Jak porównać treść i znaleźć zależne oceny

W **Sprawach badawczych** wybierz **Wybierz archiwum** i wskaż zapis z zachowanymi kopiami. Wróć do zakwestionowania lub aktywnej decyzji w sprawach i wybierz **Porównaj treść tezy**. Zobaczysz utrwaloną treść oraz wersję z wybranego zapisu. PULSE pokazuje sekcję `## Scope` tylko wtedy, gdy jest jednoznaczna i pochodzi ze zgodnych bajtów. Sam wybór pliku nie ustala kolejności wersji. [Porównanie](CLAIM-COMPARISON.md)

Po wczytaniu dziennika ocen w **Konfiguracji** przy tezie dokumentowej rozwiń **Zależne oceny w dzienniku do wpisu**. Numer dotyczy dziennika. Każda pozycja cytuje dokładną wersję tej tezy. Otwarcie dokumentu z innego badania zmienia zakres spraw. Wybierz wtedy widok całego rozwiązania, żeby zobaczyć także poprzednie badanie. Zależne oceny wymagają osobnego przeglądu. Dla tezy eksperymentu nie ma jeszcze odpowiedniego typu odwołania w dzienniku. [Zasady dopasowania](CHALLENGE-CONTEXT.md)

## Jak prześledzić historię SEED

```powershell
cargo run -p pulse-ui -- docs/examples/experiments/history.solution.json --map docs/examples/experiments/local.json
```

Wybierz **Pokaż zadeklarowaną historię**. Plik przykładowy opisuje osiem etapów, w tym zawężenie zakresu w R-023. Przy R-019 odnotowano brak surowych danych. Pierwsza rewizja ma tylko opis zakresu. PULSE nie odtwarza z niego treści tezy.

- Przy RUN-031 otwórz widok `coarse`. Obejmuje 9 z 17 punktów. Żaden z tych dziewięciu wyników nie przekracza progu.
- Przy RUN-041 wybierz **Otwórz próbkę · fine · S013**. Odchylenie wynosi +0,34% przy progu ±0,2%. Widok `fine` obejmuje te same dziewięć punktów i osiem dodatkowych.
- Użyj **Alt+←** lub uruchom **Wstecz** z klawiatury, aby przywrócić fokus na wpisie. W **Źródłach historii** sprawdzisz przypisanie plików. Identyfikatory przebiegów i ustaleń pochodzą z syntetycznego opisu. Aplikacja nie zakłada na ich podstawie, kto i kiedy wykonał pomiar.

[Przykład CLI, reguły wiązania i odtwarzanie po zmianie danych](EXPERIMENT-HISTORY.md)

## Od własnego eksperymentu do szkicu tezy

1. W **Konfiguracji** wybierz **Jedno badanie**. Dodaj powiązanie **Dane** dla `main` z zakresem `.` i kliknij **Zastosuj zmianę**. Ten sam katalog główny repozytorium może obsługiwać kilka ról.
2. Wybierz **Eksperymenty → Dodaj eksperyment**. Wpisz `trial`, `manifest.json` i `synapse.csv`. Obie ścieżki liczymy od katalogu głównego repozytorium. Zaznacz **Pytanie badawcze**, podaj `Q-speed` i „Który pomiar przekracza budżet?”.
3. Zastosuj zmianę i wybierz **Sprawdź strukturę**. Dla `main` wybierz **Katalog** i wskaż bezpośrednio [fixtures/synapse](../fixtures/synapse). Dzięki temu odczyt obejmie tylko trzy pliki przykładu. Wskaż nowy plik poza repozytorium i wybierz **Utwórz plik → Otwórz utworzone rozwiązanie**. Lokalne przypisanie zostaje poza manifestem. W widoku `all` próbka S002 przekracza budżet o 4 ms.
4. Po osobnej weryfikacji i akceptacji wyniku otwórz **Sprawy badawcze** i wybierz zaakceptowany wynik. **Dołącz próbkę do szkicu tezy** przenosi dokładne źródło. Treść, zakres i kryterium tezy wpisujesz samodzielnie. Inna próbka w szkicu blokuje podmianę.

[Formularz eksperymentu](EXPERIMENT-AUTHORING.md) · [Historia i dane](EXPERIMENT-HISTORY.md) · [Pochodzenie szkicu](DRAFT-ORIGINS.md)

## Które decyzje dotyczą tej próbki?

Wczytaj **Sprawy badawcze** w **Weryfikacji**, a następnie otwórz dokument tezy albo wynik eksperymentu w **Badaniach**. **Powiązania tezy w sprawach** obejmują aktywne decyzje o zgodnych źródłach. Dla widocznej próbki możesz zawęzić wynik przez **Powiązania próbki w sprawach**. Lista pokazuje bazę i numer ostatniego wczytanego wpisu. Wybierz decyzję i użyj **Wróć do powiązań** lub wróć bezpośrednio do badania.

S013 z widoku `fine` nie występuje w `coarse`. Po zmianie widoku pozostają dostępne decyzje dotyczące tezy. Brak dokładnych dopasowań nie wyklucza decyzji dotyczących wcześniejszych wersji. Szukaj ich na pełnej liście spraw. Ponowne wczytanie spraw pobiera zmiany innych osób. [Reguły dopasowania](EDITORIAL-CONTEXT.md)

## Własny pulpit i ustawienia lokalne

W kreatorze wybierz **Edytuj pulpit**. Przesuwaj widżety w górę lub w dół, ukryj zbędne sekcje i zastosuj zmianę. Przywracany widżet trafia na koniec listy. W przeglądzie struktury rozwiń **Pulpit rozwiązania**, żeby sprawdzić kolejność przed zapisaniem nowego pliku. **Użyj domyślnego pulpitu** przywraca zestaw domyślny. [Zasady układu](DASHBOARD-AUTHORING.md)

**Konfiguracja → Widoczne widżety** zmienia preferencje dla wszystkich rozwiązań na tym urządzeniu. Jeśli ukrywają cały pulpit, można przywrócić widoczność jego sekcji. Dotyczy to również tych samych widżetów w pozostałych rozwiązaniach. Wybór eksperymentu może wyświetlić pomiary na początku, a porównanie może przenieść zmiany przed pozostałe sekcje.

## Jak wrócić do pierwotnego pomiaru

Wybierz **Sprawy badawcze → Wybierz archiwum** i wskaż sesję z zachowanymi kopiami lub użyj ścieżki z konfiguracji. Otwórz ustalenie z zapisaną obserwacją i wybierz **Sprawdź dane z archiwum**. Sprawdź oddzielnie wersję dokumentu i pomiaru albo kontraktu i CSV. Odtworzenie wymaga obu zgodnych źródeł i dokładnie tej samej próbki. Po zmianie zawartości archiwum uruchom sprawdzenie ponownie.

W katalogu PULSE wskaż bazę i identyfikatory zadania oraz próby z [lokalnej weryfikacji](LOCAL-VERIFICATION.md). Próba musi mieć zapisane ustalenie (`verify propose`). Zastąp przykładowe nazwy własnymi. Odtworzenie z archiwum nie wymaga bieżącej kopii źródeł badania.

```powershell
cargo run -p pulse -- verify evidence checks.db --task task:q --attempt attempt:q --receipt original.json
```

Porównaj `recorded` z `retained.observation`. Brak tej drugiej wartości może oznaczać utratę kopii pomiaru. Sprawdź wtedy status i przyczynę w `retained.data`. [Odtwarzanie danych](RETAINED-EVIDENCE.md) · [Składnia poleceń](CLI.md)

W **Przeglądzie przy starcie** lokalne sprawy są dostępne po ręcznym wczytaniu bazy dla otwartego rozwiązania. Punkt przeglądu decyzji ma własny numer wpisu. Potwierdzenie wizyty w repozytorium dotyczy zmian plików. Zakwestionowanie wycofane między przeglądami pozostaje widoczne jako zmiana przejściowa.
