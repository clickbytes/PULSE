# Układ okna a makieta v2: analiza i plan

**Stan: plan** · zrobione: etapy 0–2, część etapów 3 i 4, a z etapu 5 repozytorium w nowej ramce za przełącznikiem `PULSE_NEW_FRAME=1`; zostało: jedno okno (#33, #57) i zgodność z makietą (#67).

Analiza z 2026-12-25 na wersji `f5ce106` (po PR #24); tabela B pokazuje liczby sprzed zmiany etapu 1 i po niej. Dokument odpowiada na pytanie, dlaczego okno PULSE wygląda inaczej niż `design/mockup/workbench.html`, i co po kolei zmienić. Lista różnic stan po stanie jest w [audycie](WORKBENCH-MOCKUP-GAPS-PL.md).

## 1. Wniosek

Granice paneli zgadzają się z makietą co do piksela. Nie zgadza się to, co jest w środku: pierwszy widok, odstępy w panelach, nazwy, ikony i kolejność treści.

Poprzednie porównanie tego nie pokazało z dwóch powodów:
- testy obrazów najpierw otwierały właściwą stronę, więc nikt nie oceniał widoku zaraz po starcie;
- obrazy testowe mają wokół 8 px pustej ramki, której prawdziwe okno nie ma.

## 2. Jak mierzono

Pierwszy pomiar: prawdziwy program (wydanie `release`) uruchomiony poza ekranem i makieta w Edge, oba w rozmiarach 1200 × 760, 1440 × 900 i 1920 × 1020.

Od etapu 0 mierzy skrypt:

```
py -3 -X utf8 tools/layout_compare.py            # tabela: miejsce, makieta / program, trzy rozmiary
py -3 -X utf8 tools/layout_compare.py --check    # kod wyjścia 1, gdy coś różni się o więcej niż 2 px
py -3 -X utf8 tools/layout_compare.py --dump     # każdy znaleziony wiersz i pas tła
```

- Makietę rysuje Edge albo Chrome bez okna, z czcionkami programu (`ui/assets/fonts`) wpisanymi do kopii strony. Różnica na obrazie jest więc różnicą układu, a nie czcionki komputera. Grubości powyżej 450 rysuje Inter Medium, tak jak program.
- Program jest brany z obrazów testowych `ui/tests/snapshots/workbench_first_view_<szerokość>.png` (okno zaraz po starcie) i `workbench_claim_<szerokość>.png` (otwarta teza). Obrazy testowe nie mają już ramki 8 px: obraz 1440 × 900 jest co do piksela taki sam jak zrzut prawdziwego okna poza ekranem (0 różnych pikseli na 1 296 000).
- Skrypt czyta same piksele: linie ramki, wiersze tekstu i ikon w każdym panelu oraz pasy innego tła (zaznaczony wiersz, nagłówek części zwijanej, nagłówek grupy).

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

Liczby ze skryptu, w pikselach. Położenie jest liczone od lewej krawędzi panelu i od jego górnej krawędzi; „y” to środek wiersza.

| Miejsce | Makieta | Program przed | Program po etapie 1 |
|---|---|---|---|
| Lewy i prawy panel przy oknie 1200 px, szerokość | 300 i 320 | 252 i 268 | 300 i 320 |
| Dolny panel przy oknie 760 px, wysokość | 230 | 195 | 230 |
| Lewy: nazwa labu, od lewej i y | 20 i 44 | 8 i 60 | 20 i 45 |
| Lewy: linia liczników, od lewej i y | 20 i 63,5 | 8 i 88,5 | 21 i 64,5 |
| Lewy: przełącznik „By topic / Files”, y | 93 | 117 | 93 |
| Lewy: pierwszy wiersz drzewa, od lewej i y | 8 i 134 | 16 i 152 | 8 i 134 |
| Lewy: zaznaczony wiersz, odstęp od obu krawędzi | 0 | 9 | 1 (obwódka klawiatury) |
| Details: pierwszy wiersz, od lewej i y | 16 i 51 | 8 i 61 | 16 i 52 |
| Details: pierwsza część zwijana, góra i od lewej | 97 i 16 | 110 (79 przy 1920) i 8 | 97 i 16 |
| Dolny: nagłówek grupy pod kartami, od lewej, wysokość | 0, 0, 22 | 13, 8, 24 | 0, 0, 22 |
| Dolny: tekst nagłówka grupy, od lewej | 12 | 20 | 12 |
| Dolny: pierwszy wiersz, od lewej i y | 37 i 33,5 | 44 i 56 | 36 i 34 |
| Dolny: odstęp między wierszami | 24 | 31 | 24 |

Razem skrypt porównuje 39 miejsc w trzech rozmiarach i dwóch stanach programu (234 liczby). Przed zmianą 115 różniło się o więcej niż 2 px. Po etapie 1 różnią się 2, obie to ta sama rzecz: przy oknie 1200 px karty dolnego panelu stoją w dwóch rzędach (§5). 21 miejsc nie da się porównać w obrazie zaraz po starcie, bo nic nie jest tam zaznaczone i Details nie opisuje tezy. To sprawa etapu 2.

Trzy przyczyny w kodzie (`ui/src/solution/board.rs`) i co się z nimi stało:
1. `padded` dawał każdemu panelowi margines 8 × 6 px. W makiecie panel nie ma marginesu, a każdy element ma własne wcięcie. **Po zmianie:** panele Lab, Details i Needs attention sięgają krawędzi, a wcięcia mają ich części (`look/stack.rs`: `head`, `side`, `fold`, `words`). Pozostałe panele (Find, What changed, Checks, To review, Records, Decisions, To do, AI at work, Output) zachowują stary margines do etapu 4, w którym zmienia się ich treść.
2. Ogólny odstęp egui między elementami dokładał się do wysokości wierszy (24 + 7 px). **Po zmianie:** wiersze paneli z punktu 1 stykają się, a odstępy są podane wprost. Między nagłówkiem panelu a jego treścią nie ma już 7 px.
3. Szerokości boków były ułamkiem szerokości okna. **Po zmianie:** 300 i 320 px, dolny panel 230 px. Boki zwężają się dopiero wtedy, gdy na strony zostałoby mniej niż 420 px (okno węższe niż 1104 px).

W Details kod z rodzajem i pigułki stanu stoją teraz w dwóch osobnych wierszach, jak w makiecie. Dzięki temu części pod nimi zaczynają się na tej samej wysokości w każdym rozmiarze okna.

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
| **0. Uczciwa miara** (zrobione 2026-12-25) | Obrazy testowe bez ramki 8 px. Obrazy zaraz po starcie, w trzech rozmiarach. Makieta rysowana z czcionką Inter. Skrypt mierzący położenie wierszy | Tabela B powstaje sama i pokazuje dzisiejsze różnice |
| **1. Odstępy** (zrobione 2026-12-25 dla paneli Lab, Details i Needs attention) | Usunąć `padded` i ogólny odstęp z paneli; wcięcia przenieść do elementów według CSS makiety; stałe szerokości boków; zaznaczenie na całą szerokość | Każda pozycja z tabeli B różni się o najwyżej 2 px, w trzech rozmiarach. Wyjątek: dwa rzędy kart przy 1200 px (§5) |
| **2. Pierwszy widok** (zrobione 2026-12-25, epik #25) | Świeże okno otwiera Start i ostatnią albo pierwszą tezę; rozwinięty tylko bieżący projekt; wiersz otwartej strony zaznaczony w drzewie także wtedy, gdy otwarto ją z palety; przykłady w README z nazwami; nazwy przebiegów, wyników i części danych | Okno po starcie ma te same karty i to samo zaznaczenie co makieta (A2–A5), a skrypt nie zgłasza miejsc nie do porównania |
| **3. Znaki i pismo** | Ikony rodzajów z `theme/icons.json`; odmiana SemiBold tam, gdzie makieta ma 600–700 | Ten sam rodzaj ma ten sam znak w drzewie, kartach, Details, mapie i palecie |
| **4. Treść stron** | D1–D7, w kolejności: Details i teza, pomiary, Checks, mapa, paleta | Stan jest „pasuje” albo różnica jest zapisana jako celowa |
| **5. Repozytorium w nowym oknie** | half-life-3 otwiera się w tej samej ramce: rekordy w lewym panelu, dokument jako karta, Inspector jako Details, Queue i History w dolnym panelu | `cargo run -p pulse-ui --release` bez argumentów pokazuje nowe okno i nic ze starego nie zginęło |

### Stan etapów 2–4 (2026-12-25, gałąź `iter/workbench-layout`)

Otwarte prace tego planu są od 2026-12-25 w issues repozytorium: epik #25 i jego zadania. Numery stoją niżej przy każdej otwartej pozycji.

**Etap 2, pierwszy widok.**
- Zrobione: po otwarciu labu rozwinięty jest tylko projekt otwartej strony (A5). Projekt raz otwarty zostaje rozwinięty, dopóki człowiek go nie zwinie.
- Zrobione: wiersz otwartej strony jest zaznaczony w drzewie także wtedy, gdy stronę otwarto z palety.
- Zrobione: drzewo nie ma już stron po 32 wiersze. Buduje wiersze widoczne w panelu oraz wiersz z fokusem klawiatury, gdy ten jest poza widokiem.
- Zrobione (#26): lab bez zapisanego stanu otwiera karty Start i pierwszej tezy, z tezą na wierzchu (A2, A3). Wstecz jest wyłączone, a Details opisuje tę tezę. Po restarcie karta Start zostaje. Lab bez eksperymentów otwiera sam Start. Zamknięcie tych kart pokazuje dawny widok. Około 20 starszych testów zakładało pusty pasek kart: każdy zamyka teraz karty pierwszego widoku i sprawdza to, co sprawdzał.
- Zrobione (#27): polecenie z README otwiera lab z nazwami pytania, eksperymentu i tezy; przebiegi, wyniki i zbiór danych mogą mieć nazwę i opis w pliku labu (A4, D47). Bez nazwy wiersz pokazuje kod jak dotąd.

**Etap 3, znaki i pismo.**
- Zrobione: 15 rysunków z `theme/icons.json` i jedna funkcja `icons::of(Thing)`. Ten sam rodzaj ma ten sam znak w drzewie, na kartach, w nagłówku Details, na mapie i w palecie. Panele i polecenia mają znaki z makiety. Wynik, który przeczy tezie, ma trójkąt ostrzeżenia w drzewie, na karcie, na mapie i w palecie; reguła jest w jednym miejscu, `lineage::disagrees`.
- Nie robimy: odmiany SemiBold. Właściciel odrzucił ją 17 grudnia jako za ciężką (zapis w `ui/assets/fonts/README.md`), więc C2 zostaje różnicą celową, dopóki ta decyzja się nie zmieni.

**Etap 4, treść stron.**
- D1 zrobione: „Can I rely on this?” w panelu Details jest zwinięte, a nagłówek pokazuje licznik odpowiedzi. Na stronach tezy, wyniku i punktu część zostaje rozwinięta.
- D2 zrobione: stan i pigułki tezy stoją w jednym pasku, kod tezy na jego prawym końcu. Części strony idą w kolejności makiety.
- D3 zrobione: lewy panel Checks to drzewo (projekt, eksperyment, sprawdzenie) po jednym wierszu 22 px. Opis sprawdzenia pokazuje się pod wybranym wierszem, a sprawdzenie czekające na działanie człowieka ma go od razu. Dolny panel Check results ma wiersze zamiast tabeli.
- D4 zrobione (#29): strzałki mapy mają słowa („read by”, „gave”), jest legenda rodzajów i przycisk historii tezy. Mapa pokazuje eksperyment z linią do każdego przebiegu i hipotezę, którą teza sprawdza, oraz ma przełącznik „Direct neighbours only”; legenda wymienia tylko narysowane rodzaje. Węzeł bez strony i linia do niego są szare i nie przyjmują kliknięcia (#39, 2026-12-26).
- D5 zrobione: paleta pokazuje najpierw rzeczy (tezy, wyniki, przebiegi, dane, decyzje, eksperymenty, hipotezy), strony na końcu. Polecenia idą w kolejności makiety.
- D6 zrobione (#28, #31, #32): pomiary są kartą z tytułem, jednym rzędem narzędzi, wykresem i tabelą widoczną od razu; nie ma przycisków punktów. Protokół i zadeklarowana historia otwierają się przyciskami na karcie (nie zwijanymi częściami, jak chciał opis zadania). Zbiór danych ma jedną kartę, kliknięcie punktu na niej zostaje, a Wstecz cofa jedno kliknięcie. Zbiór otwarty z palety albo z drzewa od razu pokazuje wartości. Oś wykresu bierze wielkość i jednostkę z opisu danych (D49).
- D7 zrobione: nagłówek Details ma narzędzia „otwórz”, „podgląd” i „użycia”. Narzędzie, którego wybrana rzecz nie obsługuje, jest wyszarzone. „Sprawdź” pominięte, bo w makiecie tylko udaje działanie. „Powiększ panel” zniknęło z nagłówka Details i zostało w palecie.
- Odstępy z etapu 1 doszły do pozostałych paneli: What changed, Checks, Find, Records, To review, Decisions, To do, Log, AI at work i Check results.
- Start ma kartę „First steps” z odsyłaczem do pomocy i kartę „Recent” z ostatnio otwartymi stronami tego labu, najwyżej ośmioma (#30).

**Sprawdzenie po tych zmianach.** Testy okna z rysowaniem obrazów: 844 zaliczone, 0 niezaliczonych, 11 pominiętych; clippy z `-D warnings` bez uwag. `tools/layout_compare.py` zgłasza to samo co po etapie 1: 2 z 234 miejsc różnią się o więcej niż 2 px (dwa rzędy kart przy 1200 px, celowo), 21 jest tylko na jednym z obrazów.

**Sprawdzenie po epiku #25 (2026-12-25, gałąź `epic/25-research-window`).** Pełny przebieg obu pakietów bez przerysowania obrazów: 1285 zaliczonych, 0 niezaliczonych, 22 pominięte; clippy z `-D warnings` i `cargo fmt --check` bez uwag; `tools/verify.py` PASS. Wszystkie 50 obrazów okna przerysowane i obejrzane, prawdziwe okno sprawdzone poza ekranem w 1440×900 i 1200×760 na labie z nazwami i na labie radiowęglowym. `tools/layout_compare.py`: 2 z 234 miejsc różnią się o więcej niż 2 px (dwa rzędy kart przy 1200 px, celowo), a miejsc obecnych tylko na jednym z obrazów jest 0 (przedtem 21), bo okno po starcie ma już te same karty co makieta. Obraz folderu i obraz dziennika zależały wtedy od checkoutu; naprawione w #41.

**Kolejność ma powód.** Etap 1 zmienia prawie wszystkie obrazy, więc musi być przed treścią. Etap 5 jest największy i korzysta z poprawionej ramki. O37 (jedno okno dla rekordów i badań) już go przesądza.

**Jak pracować.** Etapy 0–1 robi jedna osoba, bo dotykają wspólnych plików. Etapy 3 i 4 można dzielić między agentów według stron.

## 5. Czego nie kopiujemy

- Zdań „In plain words” i etykiet „example only”, dopóki zapisy ich nie mają.
- Zadań i przebiegów wymyślonych na potrzeby makiety.
- Liczników 4, 5 i 9: program liczy prawdziwe wiersze.
- Kart dolnego panelu uciętych do pierwszych liter. Przy oknie 1200 px makieta pokazuje „NEE…”, „C…”, „DE…”, „T…”, „A…” w jednym rzędzie. Program przenosi karty, które się nie mieszczą, do drugiego rzędu, więc nagłówek ma tam 70 zamiast 35 px. Skrypt to zgłasza i tak ma zostać.

## 6. Decyzje właściciela

1. **Pismo.** 17 grudnia wybrany został Inter bez odmiany SemiBold, bo okno wyglądało za ciężko. Makieta używa pogrubień. Stan 2026-12-25: decyzja z 17 grudnia obowiązuje, SemiBold nie wraca. Gdyby miał wrócić tylko w nazwach i nagłówkach, plik jest w `ui/assets/fonts/dev/`, a lista 16 miejsc w CSS makiety jest policzona.
2. **„Can I rely on this?” w Details.** Zrobione 2026-12-25: sekcja jest zwinięta i ma licznik odpowiedzi w nagłówku. Stoi tam, gdzie w makiecie (między opisem a powiązaniami), a nie pod powiązaniami.
3. **Etap 5 wcześniej?** Rozstrzygnięte 2026-12-25: nie. half-life-3 zniknęło z zapisanego stanu programu, a do klikania służy lab z §7.

## 7. Lab do klikania: datowanie radiowęglem

Od 2026-12-25 okno ogląda się na [labie z prawdziwymi danymi](examples/radiocarbon/README.md): pomiary Arnolda i Libby'ego z 1949 roku i krzywa IntCal20. SEED i SYNAPSE zostają w testach i do porównywania z makietą, bo makieta pokazuje właśnie je. Kopia half-life-3 w `fixtures/` też zostaje, bo używają jej testy.

Nowy lab od razu pokazał rzeczy, których mały przykład nie pokazywał:

| Nr | Co widać | Etap |
|---|---|---|
| E1 | Drzewo dzieliło się na dwie strony (Previous, Next), więc drugi projekt był przecięty | poprawione |
| E2 | Zbiór danych otwarty z palety pokazuje pustą stronę „Select a data view” (#31) | 4 |
| E3 | Oś wykresu pokazuje s (od −1,1 do 0) zamiast lat, bo kontrakt nie ma na to pola (#32) | 4 |
| E4 | Paleta nie znajdowała tezy ani eksperymentu po krótkiej nazwie | poprawione |
