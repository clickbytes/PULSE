# PULSE · Punkt startowy dla właściciela projektu

**PULSE ma być lokalnym kokpitem badawczym dla Windows i Linuksa.** Badacz wraca po kilku dniach, widzi zmiany wymagające oceny, przechodzi od twierdzenia do danych i zleca weryfikację wybranemu agentowi. Może używać terminala i pisać kod. Najważniejszą jednostką pracy pozostaje badanie.

## Jak uruchomić

Potrzebny jest Rust, a dla źródeł Git także `git`. Polecenia uruchamia się z katalogu repozytorium.

Przykładowy lab z prawdziwymi danymi, datowanie radiowęglowe 1949 i 2020 ([opis](docs/examples/radiocarbon/README.md)):

```
cargo run -p pulse-ui --release -- docs/examples/radiocarbon/radiocarbon.solution.json --map docs/examples/radiocarbon/local.json
```

Własne repozytorium badawcze:

```
cargo run -p pulse-ui --release -- <ścieżka do repozytorium Git>
```

Więcej przykładów i poleceń: [README.md](README.md), [wiersz poleceń](docs/CLI.md), [wszystkie dokumenty](docs/README.md).

## Co działa dzisiaj

- Lab opisany plikiem `*.solution.json`: projekty, twierdzenia, eksperymenty, pomiary, sprawdzenia i decyzje.
- Strona twierdzenia jest dokumentem złożonym wyłącznie z zapisów. Czego nikt nie zapisał, tego strona nie twierdzi.
- Zwykłe repozytorium zapisów otwiera się w oknie z kolejką, inspektorem, dowodami i historią. To samo repozytorium w wyglądzie okna labu jest w budowie, domyślnie wyłączone (`PULSE_NEW_FRAME=1`).
- Okno startuje w szarym motywie „Czytelny”. Fioletowy można wybrać na stronie Konfiguracja (ikona koła zębatego w oknie labu); wybór jest zapamiętany.
- Agent może czytać i sterować oknem przez [kanał sterowania](docs/CONTROL-CHANNEL.md), domyślnie wyłączony.
- PULSE nie zmienia czytanych źródeł i niczego nie publikuje w sieci.

## Makieta offline

1. Rozpakuj cały katalog. Otwórz [START.html](START.html) lub bezpośrednio [PULSE_SEED.html](prototypes/PULSE_SEED.html). To główna makieta. Pozostałe cztery pokazują ewolucję projektu.
2. Przejdź do C-017, F-057 i próbki S013. Sprawdź również F-042. Dziewięć poprawnych punktów nie wystarcza do potwierdzenia twierdzenia o całym przedziale.
3. Przeczytaj [recenzję 04](archive/reviews/PULSE_REVIEW_04_PL.md) i [recenzję 05](archive/reviews/PULSE_REVIEW_05_PL.md). Zawierają konkretne błędy demonstracji i eksperymenty z poprawkami.

Dane SEED i SYNAPSE są sztuczne. Służą jako sprawdziany produktu. Dokumenty wdrożeniowe są w większości po angielsku, aby kolejni agenci korzystali ze spójnych nazw; recenzje zostały po polsku.

## Podział odpowiedzialności

- **PULSE** jest właścicielem przestrzeni pracy, nawigacji, kontekstu zadania i historii decyzji.
- **LINKZ** dobiera i przekazuje propozycje do innych projektów, niezależnie od dostawcy LLM. Odbiorca sam ocenia znaczenie informacji.
- **LAMB** pozostaje samodzielnym kierunkiem badawczym. W przyszłości może wykonać analizę i dostarczyć metadane do kontrolek lub wykresów. Do uruchomienia PULSE nie trzeba kończyć języka.
- **PULSE-LAB** może grupować eksperymenty i przypięte wersje zależności. Produkt ma działać po pobraniu samego repozytorium PULSE.
- **Dev** jest włączaną na żądanie przestrzenią do kodu i terminala. Research pozostaje domyślną perspektywą.

## Co zachować z makiety

Jedna przestrzeń dokumentów, wybór obiektu na grafie, inspektor, historia, wykres połączony z tabelą, szybkie kierowanie zadań do agentów. Poprawić przede wszystkim powrót do właściwej rewizji, odrębne liczenie obserwacji i zadań, zachowanie po restarcie i widoczność kontrdowodów. Otwieranie wcześniejszego zlecenia nie może uruchomić pracy na nowszych danych bez wiedzy badacza.

## Co pozostaje otwarte

Otwarte prace są w [issues](https://github.com/clickbytes/PULSE/issues). Stały proces w tle, publiczny format rozszerzeń, nazwa handlowa i licencja wymagają odrębnych decyzji. [Rejestr decyzji](docs/DECISIONS.md) rozróżnia intencje, rekomendacje i pytania. Kolejność etapów opisuje [ROADMAP.md](ROADMAP.md).
