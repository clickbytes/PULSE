# PULSE-LAB · Review 02 · Materiał do odtworzenia

Python 3.10+ ze standardową biblioteką. Skrypty służą wyłącznie do sprawdzenia hipotez. Nie wdrażają PULSE, nie wysyłają poleceń do żywych sesji i nie zmieniają repozytoriów. Uruchamiać wewnątrz rozpakowanego katalogu. Zapisane wyniki pochodzą z oryginalnego pomiaru, a poniższe polecenia zapisują oddzielne pliki.

## Model zachowania, dowolny system z Pythonem

```sh
python3 review_model.py > local_model.json
```

Na Windows można użyć `py -3` zamiast `python3`. Oczekiwano 32 zgodnych sekwencji. Kod wyjścia 1 oznacza co najmniej jedną rozbieżność. W model_results.json są zdarzenia, oczekiwany podzbiór końcowego stanu oraz rzeczywisty wynik dla każdego przypadku. Nie oceniano wszystkich stanów pośrednich. Dane są sztuczne. To przykłady regresji do przeniesienia do testów przyszłej implementacji Rust. Wersja modelu zakłada jedno zadanie, jedną sesję S1, epokę E1 i turę T1. Numery przebiegów muszą być unikalne. Liczba alertów jest licznikiem logicznym w pamięci, bez testu TTS.

## Pseudoterminal, tylko Linux

```sh
python3 linux_pty_smoke.py > local_pty.json
python3 pty_batch.py > local_batch.json
```

Pojedyncza próba jest oddzielna od serii 1+10+20. Wymaga działającego devpts i możliwości tworzenia procesów. EAGAIN po zmiennej liczbie bajtów to zamierzona kontrola ujemna. Brak tego zachowania oznacza nierozstrzygniętą kontrolę i przerwanie skryptu. Wartości granicznej nie porównywać bajt po bajcie między systemami. W pty_batch_results.json sprawdzić result, verified_payload_bytes_without_viewers, initial_columns_rows, resized_columns_rows, same_child, input_writes i child_exit. Nie wykonano testów emulacji ekranu, klientów sieciowych ani ConPTY.

## Opcjonalna inspekcja zainstalowanego Codex CLI

```sh
python3 probe_codex.py > local_schema.json
```

Wymaga dostępnej w PATH wersji z poleceniem app-server generate-json-schema i strukturą v2 jak w codex-cli 0.172.0-alpha.2. Skrypt odczytuje wersję i wybrane definicje z tymczasowego eksportu. Inna wersja może dać inne pola lub błąd inspekcji. To nie jest ślad rzeczywistej sesji. Zapisany wyciąg znajduje się w codex_schema_results.json.
