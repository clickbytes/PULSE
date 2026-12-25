# Układ okna a makieta v2: analiza i plan

**Stan na 2026-12-25, wersja `f5ce106` (PR #24 scalony).** Dokument odpowiada na pytanie, dlaczego okno PULSE wygląda inaczej niż `design/mockup/workbench.html`, i co po kolei zmienić. Lista różnic stan po stanie jest w [audycie](WORKBENCH-MOCKUP-GAPS-PL.md).

## 1. Wniosek

Granice paneli zgadzają się z makietą co do piksela. Nie zgadza się to, co jest w środku: pierwszy widok, odstępy w panelach, nazwy, ikony i kolejność treści.

Poprzednie porównanie tego nie pokazało z dwóch powodów:
- testy obrazów najpierw otwierały właściwą stronę, więc nikt nie oceniał widoku zaraz po starcie;
- obrazy testowe mają wokół 8 px pustej ramki, której prawdziwe okno nie ma.

## 2. Jak mierzono

Prawdziwy program (wydanie `release`) uruchomiony poza ekranem i makieta w Edge, oba w rozmiarach 1200 × 760, 1440 × 900 i 1920 × 1020. Liczby w §3 są z obrazów 1440 × 900.

## 3. Co się różni i dlaczego

### A. Co widać zaraz po starcie (największa różnica)

| Nr | Makieta | Program | Przyczyna |
|---|---|---|---|
| A1 | Repozytorium (half-life-3) jest panelem w tym samym oknie | Zwykłe repozytorium otwiera całkiem inne, stare okno | Nowy wygląd ma tylko lab (`*.solution.json`) |
| A2 | Otwarte karty Start i Claim C-017 | Pusty pasek kart, w środku surowe „Measurements” | Świeże okno nie otwiera żadnej strony |
| A3 | Details opisuje tezę | Details opisuje „Laboratory” | Skutek A2 |
| A4 | Krótkie nazwy: „Follows exp(s) within 0.2%” | Kody: „C-017@2” | Polecenia w README otwierają `history.solution.json`. Nazwy ma tylko `named.solution.json`, a i on nie nazywa przebiegów, wyników i części danych |
| A5 | SYNAPSE zwinięty | Oba projekty rozwinięte, legenda i „On this page” zepchnięte w dół | Drzewo rozwija wszystkie projekty |

### B. Odstępy w panelach

| Miejsce | Makieta | Program | Różnica |
|---|---|---|---|
| Ramka: pasek ikon, lewy, prawy, stopka | x = 64, 364, 1120; y = 36, 878 | tak samo | 0–1 px |
| Lewy panel: początek nazwy labu | x 84, y 76 | x 72, y 91 | 12 px w lewo, 15 px niżej |
| Lewy panel: pierwszy wiersz drzewa (SEED) | y 164 | y 182 | 18 px niżej |
| Zaznaczony wiersz drzewa | tło na całą szerokość panelu | ramka z wcięciem 8 px | inny kształt |
| Details: treść | x 1138, y 84 | x 1129, y 90 | 9 px w lewo, 6 px niżej |
| Dolny panel: pierwszy nagłówek grupy | y 691, tło na całą szerokość | y 706, wcięte | 15 px niżej |
| Dolny panel: odstęp między wierszami | 24 px | 31 px | mieści się o ćwierć mniej wierszy |
| Lewy i prawy panel przy oknie 1200 px | 300 i 320 px | 252 i 268 px | program zwęża je proporcjonalnie |

Trzy przyczyny w kodzie (`ui/src/solution/board.rs`):
1. `padded` daje każdemu panelowi margines 8 × 6 px. W makiecie panel nie ma marginesu, a każdy element ma własne wcięcie.
2. Ogólny odstęp egui między elementami dokłada się do wysokości wierszy (24 + 7 px).
3. Szerokości boków są ułamkiem szerokości okna zamiast stałych 300 i 320 px.

### C. Znaki i pismo

| Nr | Makieta | Program |
|---|---|---|
| C1 | Projekt: sześcian. Teza: tarcza. Eksperyment: kolba. Przebieg: trójkąt. Dane: siatka. Wynik: ptaszek albo ostrzeżenie | Folder, cudzysłów, zlewka, zegar, walec, mikroskop |
| C2 | Nazwy ważnych rzeczy pogrubione (600–700) | Najgrubsza odmiana w programie to Medium (500) |
| C3 | Na tym komputerze Edge rysuje makietę w Segoe UI, bo nie ma czcionki Inter | Inter, tekst szerszy o około 3% |

### D. Treść stron

| Nr | Makieta | Program |
|---|---|---|
| D1 | Details tezy: opis, powiązania, pochodzenie | Po opisie długa lista „Can I rely on this?”; powiązania poza ekranem |
| D2 | Teza: tytuł na y 175 | y 228, bo pigułki zajmują drugi wiersz |
| D3 | Checks: drzewo po jednym wierszu na sprawdzenie | Bloki po 5–7 linii |
| D4 | Mapa: filtry, eksperyment, hipoteza, opisy strzałek, legenda | Sam łańcuch danych |
| D5 | Paleta: rzeczy (tezy, wyniki, dane) | Rodzaje stron |
| D6 | Pomiary: strona z tytułem i jednym rzędem narzędzi | Przyciski i przełączniki jeden pod drugim |
| D7 | Przyciski w nagłówku Details (otwórz, podgląd, szukaj, sprawdź) | Tylko powiększ i ukryj |

## 4. Plan

Każdy etap kończy się obrazami z prawdziwego okna obok makiety i osobnym PR.

| Etap | Co | Gotowe, gdy |
|---|---|---|
| **0. Uczciwa miara** | Obrazy testowe bez ramki 8 px. Obrazy zaraz po starcie, w trzech rozmiarach. Makieta rysowana z czcionką Inter. Skrypt mierzący położenie wierszy | Tabela B powstaje sama i pokazuje dzisiejsze różnice |
| **1. Odstępy** | Usunąć `padded` i ogólny odstęp z paneli; wcięcia przenieść do elementów według CSS makiety; stałe szerokości boków; zaznaczenie na całą szerokość | Każda pozycja z tabeli B różni się o najwyżej 2 px, w trzech rozmiarach |
| **2. Pierwszy widok** | Świeże okno otwiera Start i ostatnią albo pierwszą tezę; rozwinięty tylko bieżący projekt; przykłady w README z nazwami; nazwy przebiegów, wyników i części danych | Okno po starcie ma te same karty i to samo zaznaczenie co makieta (A2–A5) |
| **3. Znaki i pismo** | Ikony rodzajów z `theme/icons.json`; odmiana SemiBold tam, gdzie makieta ma 600–700 | Ten sam rodzaj ma ten sam znak w drzewie, kartach, Details, mapie i palecie |
| **4. Treść stron** | D1–D7, w kolejności: Details i teza, pomiary, Checks, mapa, paleta | Stan jest „pasuje” albo różnica jest zapisana jako celowa |
| **5. Repozytorium w nowym oknie** | half-life-3 otwiera się w tej samej ramce: rekordy w lewym panelu, dokument jako karta, Inspector jako Details, Queue i History w dolnym panelu | `cargo run -p pulse-ui --release` bez argumentów pokazuje nowe okno i nic ze starego nie zginęło |

**Kolejność ma powód.** Etap 1 zmienia prawie wszystkie obrazy, więc musi być przed treścią. Etap 5 jest największy i korzysta z poprawionej ramki. O37 (jedno okno dla rekordów i badań) już go przesądza.

**Jak pracować.** Etapy 0–1 robi jedna osoba, bo dotykają wspólnych plików. Etapy 3 i 4 można dzielić między agentów według stron.

## 5. Czego nie kopiujemy

- Zdań „In plain words” i etykiet „example only”, dopóki zapisy ich nie mają.
- Zadań i przebiegów wymyślonych na potrzeby makiety.
- Liczników 4, 5 i 9: program liczy prawdziwe wiersze.

## 6. Decyzje właściciela

1. **Pismo.** 17 grudnia wybrany został Inter bez odmiany SemiBold. Makieta używa pogrubień. Propozycja: zostaje Inter, a SemiBold dochodzi tylko w nazwach i nagłówkach.
2. **„Can I rely on this?” w Details.** Propozycja: zwinięta sekcja pod powiązaniami, z licznikiem odpowiedzi w nagłówku.
3. **Etap 5 wcześniej?** Rozstrzygnięte 2026-12-25: nie. half-life-3 zniknęło z zapisanego stanu programu, a do klikania służy lab z §7.

## 7. Lab do klikania: datowanie radiowęglem

Od 2026-12-25 okno ogląda się na [labie z prawdziwymi danymi](examples/radiocarbon/README.md): pomiary Arnolda i Libby'ego z 1949 roku i krzywa IntCal20. SEED i SYNAPSE zostają w testach i do porównywania z makietą, bo makieta pokazuje właśnie je. Kopia half-life-3 w `fixtures/` też zostaje, bo używają jej testy.

Nowy lab od razu pokazał rzeczy, których mały przykład nie pokazywał:

| Nr | Co widać | Etap |
|---|---|---|
| E1 | Drzewo dzieli się na dwie strony (Previous, Next), więc drugi projekt jest przecięty | 2 |
| E2 | Zbiór danych otwarty z palety pokazuje pustą stronę „Select a data view” | 4 |
| E3 | Oś wykresu pokazuje s (od −1,1 do 0) zamiast lat, bo kontrakt nie ma na to pola | 4 |
| E4 | Paleta nie znajdowała tezy ani eksperymentu po krótkiej nazwie | poprawione |
