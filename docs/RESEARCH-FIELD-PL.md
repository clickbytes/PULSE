# Odbiór przepływu badania z dwiema publikacjami

**Stan: plan** · zrobione: scenariusz i skrypt przygotowujący kopie; zostało: sesja z badaczem

[A15 i A16](ACCEPTANCE.md) obejmują też inne zadania. Wybór właściwego korpusu oraz właściciela pozostaje otwarty w [D10](DECISIONS.md).

## Przygotowanie

1. Użyj [dwóch publikacji](examples/peers/research.solution.json) i [lokalnych przypisań](examples/solution/local.json). Skopiuj katalogi `papers`, `model` i `measurements` w nowe miejsce. W osobnej kopii mapy podaj pełne ścieżki do tych kopii. Prowadź próbę w świeżym stanie okna. Przechowuj zapisy, archiwa i bazę poza źródłami.
2. Przygotuj sesję z kopiami plików dla A-02 z `model`. Dopiero po zapisie zmień wartość A-02 z 18,4 na 24,7 ms w roboczej kopii serii. Przygotuj osobną mapę bez repozytorium `model`. Przy pełnej mapie obie publikacje powinny wskazywać tę samą serię.
3. Dla próby ze znakiem użyj osobnej kopii serii. Wpisz próg −2 ms oraz wartości −9, −2, brak (`null`) i −1 ms dla A-01 do A-04. Nie łącz wyników tej próby z testem mediany.
4. Najpierw zbierz wynik w dotychczasowym środowisku użytkownika z porównywalnymi danymi. Zanotuj kolejność prób i wcześniejszą znajomość danych. Powtórz zadanie w PULSE. Podczas pomiaru nie pokazuj [instrukcji obsługi](RESEARCH-SOLUTION-PL.md).

## Polecenia dla uczestnika

- Otwórz pytanie Q-0001. Które publikacje mogły być celem wzmianki C-0013? Co łączy ich pomiary? Ile niezależnych obserwacji masz dla A-02?
- Dla ponownej analizy odszukaj A-02 w zapisanej wersji. Podaj oba wyniki i źródła. Wróć do pytania.
- Powtórz wyszukiwanie po udostępnieniu niepełnej mapy. Jakiej informacji brakuje do wyboru źródła?
- W osobnej serii wskaż przekroczenie, przypadek graniczny i brak pomiaru. Które czynności zapisały wynik weryfikacji?
- Przywróć pełną mapę i przygotuj nową tezę na podstawie A-02 z ponownej analizy. Wskaż proponowane miejsce zapisu i źródło. Zakończ na podglądzie.

## Arkusz obserwatora

Wypełnij po jednym wierszu dla każdego zadania i środowiska. Sprawdź fizyczne rozdzielczości 1366×768 i 1920×1080 przy skalowaniu od 125% do 200% na Windows i Linux. Oddziel przejścia samą klawiaturą od prób ze wskaźnikiem. Zapisz pierwszy błąd przed udzieleniem pomocy.

| Zadanie i środowisko | System, rozdzielczość, skala, wejście | Czas i akcje | Wskazane źródło, wersja, próbka | Błędy, utrata kontekstu, odzyskanie | Obcięte elementy i potrzebna pomoc |
|---|---|---|---|---|---|
| | | | | | |

## Oczekiwane rozróżnienia

Obie publikacje mają odrębne ścieżki, ale korzystają z jednego pomiaru. W archiwum A-02 ma 18,4 ms, później 24,7 ms. Brak `model` ogranicza dostępne dopasowania. W próbie z ujemnym progiem tylko −1 ms przekracza −2 ms. Sam podgląd nie tworzy zapisu w bazie. Źródłem szkicu jest publikacja z `model`, a proponowanym miejscem docelowym jest `papers`. Żaden podgląd nie powinien utworzyć pliku w repozytorium.

Opisz osobno każde ciche zastąpienie źródła, pomylenie braku z wynikiem, utratę kontekstu i niezamierzony zapis. Zachowaj też pomyłki, z których uczestnik sam się wycofał. Czasy porównuj razem z poprawnością odpowiedzi. Wyniku z przykładu syntetycznego nie przenoś na pracę badacza bez powtórki na jego materiale.

## Przygotowanie kopii w PowerShell

Ten blok wykonuje kroki 1–3 na Windows. Uruchom go w PowerShell 7.3 lub nowszym w katalogu PULSE. Każda próba otrzymuje nowy katalog tymczasowy. Skrypt wypisze jego ścieżkę. Zachowaj razem `model.json` i katalog `model.json.files`. Pliki mapowań zawierają lokalne ścieżki.

```powershell
$work = [IO.Directory]::CreateTempSubdirectory('pulse-study-').FullName
$manifest = 'docs/examples/peers/research.solution.json'
$record = 'lab-01/latency/model/study/claims/C-0013.md'
$archive = Join-Path $work 'model.json'
$full = Join-Path $work 'full.json'
$partial = Join-Path $work 'partial.json'
$signed = Join-Path $work 'signed.json'
$map = @{}
foreach ($id in 'papers','model','measurements') {
    $dir = Join-Path $work $id
    Copy-Item -LiteralPath "docs/examples/solution/$id" -Destination $dir -Recurse -ErrorAction Stop
    $map[$id] = @{provider='folder'; path=$dir}
}
$map | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath $full -Encoding utf8NoBOM
cargo run -p pulse -- solution capture $manifest --map $full --state $archive --keep --select $record --sample A-02
if ($LASTEXITCODE -ne 0) { throw 'Nie udało się utworzyć archiwum' }
$series = Join-Path $work 'measurements/series/a/latency.samples.json'
$data = Get-Content -Raw -LiteralPath $series | ConvertFrom-Json
$data.samples.'A-02' = 24.7
$data | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath $series -Encoding utf8NoBOM
$limited = $map.Clone()
$limited.Remove('model')
$limited | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath $partial -Encoding utf8NoBOM
$other = Join-Path $work 'signed-data'
Copy-Item -LiteralPath $map.measurements.path -Destination $other -Recurse -ErrorAction Stop
$map.measurements.path = $other
$negative = '{"unit":"ms","threshold":-2,"samples":{"A-01":-9,"A-02":-2,"A-03":null,"A-04":-1}}'
$negative | Set-Content -LiteralPath (Join-Path $other 'series/a/latency.samples.json') -Encoding utf8NoBOM
$map | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath $signed -Encoding utf8NoBOM
$work
```

W tej samej sesji terminala uruchom kolejno trzy okna. Zamknij poprzednie przed uruchomieniem następnego. Przy porównaniu w pierwszym oknie wskaż ścieżkę z `$archive`. W drugim przejdź z konfiguracji do badania, pozostawiając brakujące przypisanie. Każde okno ma osobny stan.

```powershell
cargo run -p pulse-ui -- $manifest --map $full --state (Join-Path $work 'full-state.json')
cargo run -p pulse-ui -- $manifest --map $partial --state (Join-Path $work 'partial-state.json')
cargo run -p pulse-ui -- $manifest --map $signed --state (Join-Path $work 'signed-state.json')
```
