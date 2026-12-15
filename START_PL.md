# PULSE · Punkt startowy dla właściciela projektu

**PULSE ma być lokalnym kokpitem badawczym dla Windows i Linuksa.** Badacz wraca po kilku dniach, widzi zmiany wymagające oceny, przechodzi od twierdzenia do danych i zleca weryfikację wybranemu agentowi. Może używać terminala i pisać kod. Najważniejszą jednostką pracy pozostaje badanie.

## Jak rozpocząć

1. Rozpakuj cały katalog. Otwórz [START.html](START.html) lub bezpośrednio [PULSE_SEED.html](prototypes/PULSE_SEED.html). To główna makieta offline. Pozostałe cztery pokazują ewolucję projektu.
2. Przejdź do C-017, F-057 i próbki S013. Sprawdź również F-042. Dziewięć poprawnych punktów nie wystarcza do potwierdzenia twierdzenia o całym przedziale.
3. Przeczytaj [recenzję 04](archive/reviews/PULSE_REVIEW_04_PL.md) i [recenzję 05](archive/reviews/PULSE_REVIEW_05_PL.md). Zawierają konkretne błędy demonstracji i eksperymenty z poprawkami.
4. Katalog PULSE jest przygotowany jako zawartość główna przyszłego repozytorium. Do pustego repozytorium przenieś jego zawartość wraz z plikami ukrytymi. Przy istniejących plikach najpierw porównaj różnice. Paczka nie tworzy zdalnego repo i nie zawiera katalogu .git.
5. Pierwszy agent otrzymuje [INITIAL_AGENT.md](prompts/INITIAL_AGENT.md). Pierwszy zakres obejmuje powtarzalny odczyt danych i odtworzenie kontekstu. [ROADMAP.md](ROADMAP.md) prowadzi dalej do GUI, rzeczywistej pracy agentów i LINKZ.

Dokumenty wdrożeniowe są po angielsku, aby kolejni agenci korzystali ze spójnych nazw. Zachowałem polskie recenzje. Dane SEED i SYNAPSE są sztuczne. Służą jako sprawdziany produktu. Przyszłe, równolegle prowadzone badanie można podłączyć osobno. Nie wybrałem za Ciebie jego tematu.

## Podział odpowiedzialności

- **PULSE** jest właścicielem przestrzeni pracy, nawigacji, kontekstu zadania i historii decyzji.
- **LINKZ** dobiera i przekazuje propozycje do innych projektów, niezależnie od dostawcy LLM. Odbiorca sam ocenia znaczenie informacji.
- **LAMB** pozostaje samodzielnym kierunkiem badawczym. W przyszłości może wykonać analizę i dostarczyć metadane do kontrolek lub wykresów. Do uruchomienia PULSE nie trzeba kończyć języka.
- **PULSE-LAB** może grupować eksperymenty i przypięte wersje zależności. Produkt ma działać po pobraniu samego repozytorium PULSE.
- **Dev** jest włączaną na żądanie przestrzenią do kodu i terminala. Research pozostaje domyślną perspektywą.

## Co zachować z makiety

Jedna przestrzeń dokumentów, wybór obiektu na grafie, inspektor, historia, wykres połączony z tabelą, szybkie kierowanie zadań do agentów. Poprawić przede wszystkim powrót do właściwej rewizji, odrębne liczenie obserwacji i zadań, zachowanie po restarcie i widoczność kontrdowodów. Otwieranie wcześniejszego zlecenia nie może uruchomić pracy na nowszych danych bez wiedzy badacza.

## Czego jeszcze nie ustaliliśmy

Technologia renderowania, stały proces w tle, publiczny format rozszerzeń, nazwa handlowa i licencja wymagają odrębnych decyzji. Rust, egui i SQLite są rekomendowaną bazą do prób. Nie potwierdzono wydajności natywnej aplikacji, pełnej współpracy z rzeczywistymi agentami ani zachowania pod Windows. [Rejestr decyzji](docs/DECISIONS.md) rozróżnia intencje, rekomendacje i pytania.

Pakiet przekazuje dotychczasowe prace i nowe kryteria odbioru. Nie zawiera gotowej aplikacji natywnej. Do zachowania odtwarzalności dołączono pierwotne modele testowe i ich wyniki.
