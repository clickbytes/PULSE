# PULSE i research-boilerplate — projekt środowiska badawczego

**Stan: plan** · zrobione: plik rozwiązania i `pulse solution check`, odczyt z Git i katalogów, zapis i ponowne otwarcie, wiele źródeł, widoki badawcze i kreator; zostało: odbiór ręczny na drugim stanowisku i decyzje z końca dokumentu

[Instrukcja uruchomienia i zakres implementacji](RESEARCH-SOLUTION-PL.md) opisuje wersję dostępną w PULSE. Format pozostaje lokalną propozycją dla research-boilerplate. Obowiązujące decyzje pozostają w [DECISIONS.md](DECISIONS.md).

## Co otwiera użytkownik

Badacz otwiera badanie „Opóźnienia”, wybiera pytanie, przechodzi do tezy i sprawdza pomiar. Tekst tezy może pochodzić z repozytorium publikacji, kod z osobnego repozytorium symulatora, a pomiar z katalogu na dysku. W każdej chwili można ustalić, z jakich wersji składa się oglądany wynik. Druga osoba może przeczytać te same dokumenty bez uruchamiania PULSE.

**research-boilerplate** określa strukturę materiałów i reguły ich interpretacji. Proponowane rozszerzenie to plik `research.solution.json` pełniący rolę pliku rozwiązania w IDE. **PULSE** otwiera ten plik, odnajduje lokalne kopie materiałów i buduje widoki. Ten sam opis powinien wystarczyć narzędziu CLI i agentowi. Właściciel badania wybiera sposób wersjonowania.

| Warstwa | Co w niej zapisujemy | Kto ją udostępnia |
|---|---|---|
| Materiały badania | Markdown, metadane YAML, rejestr ID, kod, dane i artefakty | Autorzy w swoich repozytoriach |
| Plik rozwiązania | Trwałe ID, strukturę badań, role repozytoriów i katalogi wewnątrz źródeł | Autor rozwiązania, razem z materiałami lub osobno |
| Ustawienia na komputerze | Powiązania ID z lokalnymi kopiami, metodę odczytu, ostatni wybór, język i układ | Każdy użytkownik u siebie |
| Zapis odczytu | Dokładne wersje użytych wejść, reguły interpretacji i wybór rekordu | PULSE przy zapisie sesji lub przekazaniu wyniku |

Przeniesienie katalogu zmienia wyłącznie powiązanie lokalne. Zmiana roli repozytorium zmienia opis rozwiązania. Nowy pomiar zmienia wejścia kolejnego odczytu. Żadna z tych operacji nie powinna przepisywać historii wcześniejszej sesji.

## Kiedy potrzeba głównego repozytorium

Rozwiązanie to dokument opisujący zakres pracy. Węzeł z własnym badaniem odpowiada istniejącemu `Project` w obrębie `Lab`. Lokalna kopia to `Workspace`. Repozytorium oznacza tutaj identyfikowalny zbiór materiałów, w tym zwykły katalog bez Git. Rolę przypisujemy w relacji z badaniem.

| Przypadek | Proponowana reguła | Przykład |
|---|---|---|
| Jedno badanie | Dokładnie jedno `main` | Jeden katalog z pytaniami i pomiarami |
| Wiele źródeł | Jedno `main` i dowolnie wiele pomocniczych | Publikacja, kod modelu, wyniki |
| Grupa nadrzędna | Co najmniej jedno dziecko, bez własnych rekordów i bez wymogu `main` | Program badawczy łączący dwie analizy |
| Nadrzędne badanie z własnymi wnioskami | Własne `main` oraz dzieci | Metaanaliza z tezami odwołującymi się do analiz składowych |
| Sam plik w repo nadrzędnym | Miejsce przechowywania opisu nie nadaje roli `main` | Repo z manifestem i submodułami |
| Nowe, puste badanie | Lokalny szkic do momentu wskazania `main` | Kreator przed wyborem folderu |

Brak przypisania `main` w opublikowanym opisie badania jest błędem struktury. Brak lokalnej kopii prawidłowo zadeklarowanego `main` daje stan „Niedostępne” z możliwością wskazania folderu. Pozostałe badania są nadal dostępne.

`main` wyznacza domyślną przestrzeń rekordów. Źródła pomocnicze mogą mieć role `records`, `code`, `data` i `reference`. Jeden zbiór może pełnić różne role w różnych badaniach. Tylko `main` i `records` trafiają domyślnie do indeksu dokumentów badawczych. Samo dołączenie kodu lub danych nie tworzy dowodu na rzecz tezy.

## Przykład do pierwszego testu

Jeden plik opisuje grupę, dwa badania i wspólny zbiór pomiarów. Nazwy i ID są przykładowe. `root` jest ścieżką wewnątrz wskazanego repozytorium. `entry` wybiera początkowy węzeł.

```json
{
  "formatVersion": 1,
  "framework": "research-boilerplate",
  "labId": "lab-01",
  "solutionId": "sol-01",
  "entry": "program",
  "repositories": [
    { "id": "papers", "name": "Publikacje" },
    { "id": "model", "name": "Symulator" },
    { "id": "measurements", "name": "Pomiary" }
  ],
  "nodes": [
    {
      "id": "program", "kind": "group", "name": "Czas odpowiedzi",
      "children": ["latency", "replication"]
    },
    {
      "id": "latency", "kind": "research", "name": "Opóźnienia",
      "bindings": [
        { "repo": "papers", "role": "main", "root": "." },
        { "repo": "model", "role": "code", "root": "." },
        { "repo": "measurements", "role": "data", "root": "series/a" }
      ]
    },
    {
      "id": "replication", "kind": "research", "name": "Replikacja",
      "bindings": [
        { "repo": "model", "role": "main", "root": "study" },
        { "repo": "measurements", "role": "data", "root": "series/a" }
      ]
    }
  ]
}
```

Wariant minimalny dla pojedynczego katalogu, również bez Git.

```json
{
  "formatVersion": 1,
  "framework": "research-boilerplate",
  "labId": "lab-01",
  "solutionId": "sol-02",
  "entry": "notes",
  "repositories": [{ "id": "notebook", "name": "Dziennik" }],
  "nodes": [{
    "id": "notes", "kind": "research", "name": "Obserwacje",
    "bindings": [{ "repo": "notebook", "role": "main", "root": "." }]
  }]
}
```

**Walidacja przed odczytem materiałów**

1. Sprawdź wersję formatu, wymagane pola, unikalność ID w ich przestrzeniach i istnienie wszystkich odwołań. Nieznana wersja pozwala obejrzeć surowy opis z diagnostyką. Nie zapisuj go ponownie.
2. Wszystkie węzły muszą być osiągalne od `entry`. Dopuszczamy dziecko w dwóch grupach. Odrzucamy cykl hierarchii ze wskazaniem pełnej ścieżki. Relacje merytoryczne mogą mieć cykle, więc ich przeglądanie wymaga zbioru odwiedzonych rekordów.
3. Sprawdź reguły ról, odrzuć powtórzone powiązania i niejednoznaczne nakładające się katalogi rekordów w obrębie tego samego badania i repo. `root` musi być względny, bez `..`, liter dysków i UNC. Po rozwiązaniu dowiązań i złączy ścieżka pozostaje w zatwierdzonym folderze.
4. Oddziel błędy struktury od dostępności plików. Diagnostyka wskazuje węzeł, pole i możliwą naprawę. Opis nie uruchamia skryptów, pobierania, checkoutu ani inicjalizacji submodułów.

## Jak wrócić do dokładnie tego samego wyniku

- **Tożsamość.** ID projektu i repozytorium są trwałe w laboratorium, niezależne od nazw, ścieżek i adresu remote. Dwie kopie tego samego repo mogą mieć różne wersje. Użytkownik wybiera kopię, a niezależny fork otrzymuje osobne ID. Nie łączymy projektów na podstawie podobnych nazw.
- **Odwołanie.** Wyszukiwanie używa laboratorium, projektu, repozytorium, katalogu rekordów i lokalnego aliasu. Po rozpoznaniu zapisujemy trwałe ID rekordu wraz z rewizją i pochodzeniem. `C-0013` w dwóch badaniach daje dwa podpisane wyniki. Niejednoznaczny link wymaga wyboru. Współdzielony materiał zachowuje jedno pochodzenie i osobne miejsca użycia.
- **Git.** Odczyt ustala pełny identyfikator obiektu wraz z algorytmem. Widok zatwierdzonej wersji pomija lokalne edycje i mówi o tym wprost. F5 przygotowuje nowy zestaw wersji. Historia pozostaje przy starym zestawie.
- **Katalog.** Dla jawnie wybranego zakresu uporządkuj względne ścieżki, zapisz rozmiar i skrót bajtów każdego pliku, następnie skrót całego spisu. Do ponownego odczytu potrzebne są zgodne bajty ze źródła lub zachowanej kopii. Zmiana w trakcie odczytu przerywa zapis. Sam skrót nie odtwarza pliku.
- **Inne systemy.** Na początek wystarczy wyeksportowany katalog. Dedykowany odczyt ma sens, gdy potrafi wskazać konkretną wersję i pobrać jej treść. Bez tego pokazujemy zakres dostępnej historii. Bez instalacji rozszerzeń.

Przy zapisie utrwal bajty i skrót manifestu, wersję reguł frameworka i importera, identyfikator sesji, uporządkowaną listę źródeł z wersjami, brakami i skrótami, dokładne wejścia wyniku oraz zaznaczenie. To zestaw odczytanych wersji, bez gwarancji jednoczesnego zapisu w niezależnych repozytoriach. Wspólne repo otrzymuje jedną wersję w obrębie zestawu. Każdy odczyt ma własną tożsamość, nawet przy identycznej treści.

Po ponownym otwarciu sprawdź każdy wymagany plik. Jeśli zniknęła seria A, pokaż zachowaną tezę, nazwę brakującej serii i akcję „Wskaż kopię”. Zablokuj ponowne obliczenie tej metryki do czasu potwierdzenia zgodności. Nie podstawiaj najnowszego pliku. Zachowaj rozdział historii i późniejszych korekt z [DOMAIN.md](DOMAIN.md).

## Projekt interfejsu

### Otwarcie

Na ekranie startowym obok ostatnich badań są akcje „Otwórz rozwiązanie”, „Otwórz folder” i „Nowe badanie”. Ostatnia otwiera szkic z wyborem pojedynczego badania lub grupy. Istniejący folder z rozpoznawalnymi materiałami można obejrzeć bez zapisu. PULSE proponuje tymczasowy opis z jednym `main`. Dopiero „Zapisz opis” pokazuje podgląd zawartości i wybór miejsca zapisu. Przy kilku możliwych katalogach użytkownik wybiera właściwy.

Przy pierwszym otwarciu na innym komputerze PULSE wyświetla listę oczekiwanych repozytoriów. Przy każdym są nazwa, wykorzystujące je badania i przycisk „Wskaż folder”. Wspólne pomiary przypisuje się raz. Można wejść do dostępnej części badania. Uszkodzony opis zawsze prowadzi do diagnostyki, także jeśli obok jest poprawny katalog Git.

### Praca z badaniem

Makieta przedstawia fikcyjne dane. Grupa otwiera zestawienie dzieci, wspólnych wejść i braków. Badanie otwiera ostatni dokument lub przegląd pytań. Po wybraniu tezy pierwszeństwo ma jej treść.

```text
 Czas odpowiedzi  /  Opóźnienia  /  C-0013        Szukaj…    Historia   [Odśwież]
───────────────────┬──────────────────────────────────────────┬─────────────────────
 BADANIA           │  Q-0001    [C-0013 ×]    Seria A         │ POCHODZENIE
 ▾ Czas odpowiedzi │                                          │
   ▾ Opóźnienia    │  Czy zmiana skraca czas odpowiedzi?      │ Publikacje
     Przegląd      │  C-0013  ·  Do oceny                     │ Git · a872ce5
     Pytania     3 │                                          │ [Otwórz źródło]
     Tezy       12 │  Mediana w próbie A wynosi poniżej 20 ms.│
     Eksperymenty  │                                          │ Pomiary / seria A
     Decyzje       │  POMIAR                 PRÓG             │ Kopia · 84b3…
   ▸ Replikacja    │  18,4 ms                < 20 ms          │ [Pokaż 40 próbek]
                   │  40 z 50 próbek  ·  10 brakujących       │
 ŹRÓDŁA            │  [Sprawdź braki]    [Porównaj wersje]    │ Używana również w
   Publikacje      │                                          │ → Replikacja
   Symulator       │  Dowody     Relacje     Tekst źródłowy   │
   Pomiary         │  S-0007  ·  Protokół pomiaru             │ [Pokaż zależności]
───────────────────┴──────────────────────────────────────────┴─────────────────────
 Zapis 17    ·    3 z 3 źródeł dostępne    ·    1 wspólny zbiór danych
```

- Drzewo odpowiada na pytanie „co badam”. Sekcja źródeł służy do sprawdzania wersji i naprawy powiązań. Rozwinięcie folderów jest opcjonalne.
- Środek zachowuje otwarty dokument podczas przeglądania innego wyniku w inspektorze. Przejście do źródła i „Wstecz” przywraca badanie, rewizję, aktywną kartę, zaznaczenie i przewinięcie. Dwie karty `C-0013` dostają dopisek z nazwą badania.
- Wąskie okno pokazuje dokument i wysuwane panele. Fokus wraca do wywołującej akcji. Listy, linki i wykresy mają odpowiedniki dostępne z klawiatury. Kolor uzupełnia tekst i ikonę. Skrócone ID można rozwinąć i skopiować.
- Domyślne wyszukiwanie obejmuje aktywne badanie. Przełącznik „Całe rozwiązanie” dodaje nazwę badania i źródło do każdego trafienia. W grupie sumujemy unikalne rekordy, a miejsca użycia raportujemy osobno. Przy niepełnym indeksie pokazujemy zakres przeszukanych źródeł.

### Jak materiały frameworka stają się widokami

| Wejście | Widżet i pytanie użytkownika | Przejście do podstawy |
|---|---|---|
| Pytania, tezy i jawne relacje | Przegląd badania — które pytania mają tezy i gdzie brakuje oceny? | Lista rekordów składających się na licznik |
| Teza, warunek i wskazane próbki | Wynik, jednostka, próg, rozkład i pokrycie — co policzono? | Tabela z zakresem, brakami i wersją obliczenia |
| Źródła i powiązania | Mapa zależności — czy dwie analizy korzystają z tych samych danych? | Obie ścieżki do artefaktu i stan przeglądu relacji |
| Iteracje i decyzje | Oś czasu — co było wiadomo w chwili decyzji? | Oryginał, uzasadnienie i osobno późniejsze korekty |
| Zadania | Kolejka — co wymaga pracy i na jakich wejściach? | Szczegóły zadania, bez automatycznego startu |
| Zestaw wersji | Zmiany od ostatniego zapisu — które wyniki wymagają ponownego sprawdzenia? | Porównanie wejść i zależnych rekordów |

Najpierw dostarczamy wbudowane widoki. W M6 autor mógłby wybierać typ widżetu, pole i kolejność z zamkniętej listy. Układ użytkownika pozostaje lokalny. Nieobsługiwane pola i typy dokumentów mają czytelny widok Markdown z metadanymi. Brak jednostki lub niezgodne zakresy wykluczają wspólny wykres. Wartość poniżej progu sama nie zatwierdza tezy.

Etykiety interfejsu i znane nazwy pól otrzymują słownik PL/EN. Zachowujemy oryginalne klucze YAML, ID, cytaty i tekst tez. Ewentualny przekład treści otwiera się obok oryginału z oznaczeniem wersji źródła i autora przekładu. Zmiana języka nie zmienia tożsamości rekordu.

## Granice implementacji

| Obszar | Zmiana w PULSE | Zachowany kontrakt |
|---|---|---|
| Otwieranie | `src/projects.rs` i powłoka oferują jawny wybór pliku | D40, skan przypiętych lokalizacji pozostaje płytki i bez zapisów |
| Opis | Proponowany `src/solution.rs` parsuje i waliduje strukturę bez I/O | Osobno działa `pulse workspace` z `src/workspace.rs` do kontroli submodułów. Gitlink nie określa roli badawczej |
| Źródła | Warstwa odczytu rozwiązuje lokalne mapowania i wersje poza wątkiem interfejsu | D33 i D37, błędne odświeżenie nie usuwa ostatniego odczytu |
| Sesja | `src/state.rs` rozróżnia stary zapis, nowy zestaw wersji i uszkodzony stan | D25 i D26, historia nie zmienia checkoutu |
| Widoki | `src/view.rs` udostępnia dane dokumentu, pochodzenie i braki. `src/command.rs` obsługuje wybór | D21, panele nie czytają repozytoriów |
| Okno | `ui/src/model.rs`, `shell.rs`, `explorer.rs` i inspektor otrzymują pełny kontekst wyboru | D23, początkowo tylko jedno aktywne repozytorium w oknie |

Przepływ odczytu biegnie od walidacji opisu przez przypisanie lokalnych kopii i ustalenie wersji do istniejących importerów, wspólnego modelu widoku i paneli. Wyniki pracy w tle mają identyfikator żądania i zakres. Spóźniona odpowiedź z poprzedniego badania nie może zmienić aktywnej karty. Odświeżenie publikuje cały nowy zestaw naraz, z jawną listą braków.

JSON pozwala zacząć od prostego, wersjonowanego dokumentu z przykładami testowymi. Markdown i YAML pozostają formatem treści. Na pierwszym etapie wystarczy moduł w istniejącym rdzeniu oraz testy lokalne. Bez nowego procesu usługowego, środowiska wtyczek czy zależności od checkoutu frameworka.

## Kolejność wdrożenia i odbiór

| Etap | Zakres i zależności | Co musi dać się pokazać |
|---|---|---|
| S0 · kontrakt | Niezależnie od GUI. Przenieść oba przykłady do nowych danych testowych, dodać walidator i proponowane polecenie `pulse solution check <plik>` | Oba przykłady przechodzą bez Git i sieci. Błędy wskazują konkretne pole. Żaden plik użytkownika się nie zmienia |
| S1 · jedno badanie | Po S0. Otwieranie pliku z jednym `main`, mapowanie do lokalnego repo Git, tymczasowy opis starego projektu | Ten sam rekord i próbka po otwarciu przez plik oraz dotychczasową ścieżkę. Przeniesienie katalogu wymaga tylko nowego mapowania |
| S2 · wersje | Po S1. Odczyt katalogu bez Git, zapis i ponowne otwarcie zestawu wejść w CLI | Oddzielny proces odtwarza wybór. Usunięcie lub podmiana pliku daje jawny brak. Test ze starym formatem sesji nadal przechodzi |
| S3 · wiele źródeł | Po S2. Najpierw CLI. Okno dopiero po ręcznym przejściu M2 i decyzji rozszerzającej D23 | Dwa `C-0013`, wspólny pomiar, brak jednego repo, powrót z historii i odświeżenie bez pomieszania wersji |
| S4 · widoki badawcze | Po S1 można zacząć przegląd, metrykę i pochodzenie. Po S3 dodać grupy i wspólne wejścia | Pełna droga od pytania do próbki i z powrotem myszą i klawiaturą, w obu językach, na wąskim ekranie i przy wysokim DPI |
| S5 · tworzenie i rozszerzenia | Po ustabilizowaniu odczytu. Osobno kreator zapisu z podglądem, później konfiguracja widżetów w M6 | Ponowne otwarcie utworzonego opisu na drugim stanowisku. Wyłączenie opcjonalnych widżetów zachowuje dostęp do treści i historii |

Etapy S opisują zależności tej funkcji w ramach [mapy rozwoju](../ROADMAP.md). Nie zmieniają kolejności pozostałych prac M3–M6. Walidacja pliku nie oznacza obsługi wszystkich zadeklarowanych źródeł przez bieżące okno.

### Scenariusz odbioru przekrojowego

1. Na nowych danych syntetycznych otwórz „Czas odpowiedzi”. Sprawdź, że grupa nie wymaga czwartego repozytorium. Dodaj do kopii opisu własne badanie nadrzędne i sprawdź wymóg `main`.
2. Wyszukaj `C-0013` w obu badaniach. Otwórz oba wyniki, przejdź z pierwszego do próbki i wróć. Porównaj pełne ID, rewizję i zaznaczenie.
3. Wskaż tę samą serię w dwóch analizach. Oczekuj dwóch użyć jednego wejścia. Nazwa „Replikacja” nie stanowi dowodu niezależności.
4. Zapisz sesję, zmień tylko pomiary w kopii testowej i odśwież. Sprawdź różnicę jednej wersji źródła i obie zależne analizy. Otwórz stary zapis w nowym procesie z dostępną kopią, następnie bez niej.
5. Powtórz z brakującym repo pomocniczym, cyklem grup, nieznaną wersją, błędną ścieżką i spóźnioną odpowiedzią po zmianie projektu. Sprawdź osobno błąd opisu, niepełny widok i odrzuconą odpowiedź.

Wyniki należy zestawić z [ACCEPTANCE.md](ACCEPTANCE.md), szczególnie A01–A08 i A13–A16. Zachować istniejące dane bazowe. Zmiany plików wykonywać wyłącznie w kopiach tymczasowych.

### Decyzje do sprawdzenia przed utrwaleniem formatu

- Czy jedno `main` wystarcza dla każdego badania z własnymi rekordami? Sprawdzić przykład z dwiema równorzędnymi publikacjami. Zacząć od `main` i `records`.
- Czy duże programy potrzebują odwołań do osobnych plików rozwiązań? Zacząć od jednego pliku i współdzielonych ID. Osobne pliki wymagają reguł zgodności wersji i wykrywania cykli między plikami.
- Jak długo zachowywać bajty zbiorów bez Git? Zacząć od jawnego wyboru zachowania kopii z informacją o rozmiarze i konsekwencjach dla odtwarzania.

**Pierwszy krok programistyczny** to S0. Minimalny zestaw negatywny obejmuje brak i podwójne `main`, grupę bez dzieci, duplikat ID, nieistniejące odwołanie, cykl, nieznaną wersję i wyjście poza zakres folderu. Przed przyjęciem nazw pól porównać przykłady z rzeczywistym kontraktem research-boilerplate udostępnionym do takiego przeglądu.
