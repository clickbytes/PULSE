# Motyw „Czytelny”: zasady i wartości

**Stan: plan** · zrobione: makieta (§5), a w oknie kroki 1, 2 i 4 z §6; zostało: kroki 3, 5, 6 i 7 (#74, #75).

Specyfikacja z 26 grudnia 2026 dla prac z epiku „Czytelny motyw i wzorzec strony” (#76). Uzasadnienie i porównanie z PhotoCraft: [UI-PHOTOCRAFT-PL.md](UI-PHOTOCRAFT-PL.md). Badanie układu: [UX-RESEARCH-PL.md](UX-RESEARCH-PL.md). Decyzje: D53, D55 i D56 w [DECISIONS.md](DECISIONS.md). Motyw, jaki program ma dziś, ze wszystkimi polami: [THEME.md](THEME.md).

Zmiana z 26 grudnia 2026, po uwadze właściciela o układzie, odstępach i dokumencie z odniesieniami: strony rekordów są dokumentami, panele otwierają się na żądanie, doszły role pisma do czytania. Właściciel przyjął makietę 27 grudnia 2026.

Wygląd okna jest motywem. Motywów będzie kilka; ten jest pierwszy i domyślny, i ma być najbardziej czytelny. Najpierw dostaje go makieta (`design/mockup/workbench`), potem okno (`ui/`).

## 1. Co należy do motywu, a co nie

| Motyw (może się różnić między motywami) | Wspólne dla wszystkich motywów |
|---|---|
| Kolory i role akcentu | Kolejność treści na stronie |
| Czcionki, rozmiary pisma, wysokość wiersza | Słowa zamiast żargonu, opis przy każdym powiązaniu |
| Odstępy, wysokości wierszy list | Zwijanie szczegółów technicznych |
| Szerokość kolumny do czytania, margines strony | Stan podany słowem lub znakiem, nie samym kolorem |
| Promienie, linie, cienie | Dostępność i klawiatura |

## 2. Zasady

1. **Warstwy.** Pasek (`chrome`), strona (`panel`) i panel boczny (`raised`) różnią się kontrastem co najmniej 1,12 między sąsiednimi. Linie są dodatkiem.
2. **Tekst.** `text` co najmniej 7:1, `text_2` i `text_3` co najmniej 4,5:1 na każdej powierzchni (`chrome`, `panel`, `raised`, `overlay`, `hover`, `selected`). `text_disabled` co najmniej 3:1.
3. **Akcent.** Fiolet tylko dla: linku, pierścienia fokusu, zaznaczonego wiersza lub karty, głównego przycisku. Pasek stanu, plakietki pochodzenia („only described”, „calculated”), liczniki i ikony rodzajów nie są fioletowe.
4. **Stan.** Zieleń, bursztyn i róż tylko dla stanu, zawsze razem ze znakiem lub słowem.
5. **Pismo.** Pięć ról i pismo maszynowe (tabela niżej). W arkuszu ani w części nie ma rozmiaru pisma wpisanego liczbą.
6. **Odstępy.** Tylko 4, 8, 12, 16, 24 oraz 32 jako margines strony i odstęp sekcji dokumentu. Nagłówek ma nad sobą więcej miejsca niż pod sobą. Grupy dzieli odstęp, a nie linia ani ramka. Wyjątek: wymiary własnego rysunku części (ikona, znak), nazwane i opisane.
7. **Strona do czytania.** Tekst dokumentu w kolumnie 712 na środku strony (najwyżej 90 znaków w wierszu; właściciel poprosił 26 grudnia 2026 o szerszą kolumnę niż wcześniejsze 600), z marginesem 32. Tytuł, tekst, tabela i przypisy mają jedną lewą krawędź. Szeroka tabela lub wykres może wyjść w prawo, do 960. Strony do przeglądania i formularze są gęste: pismo 13/20, ta sama kolumna.
8. **Wzorzec strony.** Strona rekordu jest dokumentem badawczym: rodzaj i identyfikator (podpis), tytuł, stan ze znakiem i słowem, podsumowanie, numerowane sekcje, wzór z numerem, tabela z trzema liniami i rysunek z podpisem, odnośniki w zdaniu, lista odniesień, przypisy, na końcu zwinięte źródło i sumy kontrolne. Jeden fakt stoi na stronie raz. Czego nie ma w zapisach, jest nazwane („not written down”).
9. **Pismo maszynowe** tylko dla sum kontrolnych, ścieżek i kodu. Identyfikatory rekordów zwykłym pismem.
10. **Cyfry** równej wysokości: czcionka motywu nie może mieć cyfr nautycznych jako domyślnych.
11. **Panele na żądanie.** Na początku widać lewy panel i stronę. Details jest zamknięty, dolny panel jest paskiem kart. Poniżej 1200 px widać jeden panel boczny naraz.
12. **Nic nie jest ucięte w środku.** Nazwa się zawija, słowo stanu widać zawsze, a element paska stanu bez miejsca znika w całości. Identyfikator (F-057) nie łamie się na łączniku.
13. **Pochodzenie.** Zwykłe pochodzenie wyjaśnia jeden przypis; plakietkę dostaje tylko wyjątek („example only”, „missing”).

## 3. Wartości początkowe

Obowiązujące wartości są w `ui/themes/readable.json`. Tabela pisma różni się od nich: `caption` ma 12 (nie 11), a tytuł paneli i okienek 17.

Agent może je przesunąć, jeśli test zasad 1 i 2 tego wymaga; każdą zmianę podaje w raporcie.

### Kolory

| Nazwa | Wartość | Rola |
|---|---|---|
| `chrome` | `#121212` | paski przy krawędziach, karty, tło rysunków |
| `panel` | `#1e1e1e` | strony i panel dolny |
| `raised` | `#282828` | panele boczne, głowy, karty |
| `overlay` | `#323232` | okna na wierzchu, pola, kody |
| `hover` | `#363636` | wiersz pod wskaźnikiem |
| `selected` | `#3a3558` | zaznaczony wiersz (jedyna powierzchnia z fioletem) |
| `line` | `#3a3a3a` | cienkie linie |
| `line_strong` | `#5a5a5a` | obramowanie pola i przycisku |
| `text` | `#ececec` | nazwy, tytuły |
| `text_2` | `#cfcfcf` | zwykłe wiersze i zdania |
| `text_3` | `#a8a8a8` | podpisy, szczegóły |
| `text_disabled` | `#929292` | wyłączone, brakujące |
| `accent` | `#6d4fd2` | główny przycisk |
| `accent_text` | `#b9a7ff` | link, fokus, linia otwartej karty |
| `accent_soft` | `#3a3558` | drugi przycisk, wybrane słowo przełącznika |
| `green`, `rose`, `amber`, `blue` | bez zmian | stan |
| `kind_*` | jeden neutralny odcień `text_2`, poza `kind_conflict` (róż) | ikony rodzajów nie niosą koloru |

### Pismo (Inter, JetBrains Mono)

| Rola | Rozmiar / wiersz | Grubość | Użycie |
|---|---|---|---|
| `caption` | 11 / 16 | 500, wersaliki, odstęp liter 0,6 | podpisy sekcji, rodzaj nad tytułem |
| `small` | 12 / 16 | 400 | plakietki, szczegóły, pasek stanu |
| `body` | 13 / 20 | 400 (500 dla nazw) | wiersze, zdania, przyciski |
| `section` | 15 / 22 | 500 | tytuł sekcji strony |
| `title` | 20 / 28 | 500 | tytuł strony |
| `reading` | 17 / 26 | 400 (500 dla wyróżnienia) | tekst dokumentu |
| `chapter` | 20 / 28 | 500 | tytuł sekcji dokumentu |
| `headline` | 24 / 32 | 500 | tytuł dokumentu |
| `mono` | 12 / 18 | 400 | sumy kontrolne, ścieżki, kod |

Tytuły zostają średnie (500): okno ma tylko Inter Regular i Medium, a właściciel odrzucił SemiBold 17 grudnia 2026 jako za ciężki.

Cyfry w Inter nie są domyślnie równej szerokości, a egui 0.38 nie ma na to ustawienia. Kolumna liczb w oknie wymaga innego rozwiązania (do rozstrzygnięcia w fazie 2).

### Wymiary

| Nazwa | Wartość |
|---|---|
| odstępy `xs` `s` `m` `l` `xl` | 4, 8, 12, 16, 24 |
| kolumna dokumentu | 712 |
| szeroka tabela lub wykres | 960 |
| margines strony | 32 |
| odstęp między sekcjami | 24; w dokumencie 32 |
| wiersz drzewa i listy | 28 |
| wiersz tabeli | 32 |

## 4. Bramki

- **G1:** właściciel ocenia obrazki makiety przed i po (pierwszy widok, teza, pytanie, pomiary; 1440 i 1920) i wybiera: wzorzec dokumentu i chowane panele (tak lub nie), pismo (Inter 17/26, Inter 16/24 albo Literata 17/26), tło (szare albo fioletowe). Wartości fioletowego tła są w załączniku B do UX-RESEARCH-PL.md.
- **G2:** właściciel ocenia obrazki okna i okno poza ekranem w obu motywach.

## 5. Stan makiety po pracach 26 grudnia 2026

Zrobione w makiecie:

- wszystkie strony mają jeden układ: dokument (teza, pytanie, wynik, uruchomienie, eksperyment, hipoteza, porównanie, historia, dane, mapa, wzór, eksperymenty uzupełniające) albo jego gęstą odmianę (start, projekt, lab, pomoc, ocena, budowa okna);
- 49 stanów narysowanych w 1440x900, 1920x1020 i 1100x800, bez pól błędu;
- trzy niezależne przeglądy: wygląd (21 uwag, drugi przebieg, na końcu trzeci z 10 uwagami, z których poprawiono 6) i zgodność zdań z zapisami (liczby bez błędów, 18 uwag do słów). Dwie z tych uwag zostały świadomie: etykieta „Range narrowed after a failed test” pochodzi z PLAIN-LANGUAGE-PL.md, a treść tezy bez wstępu stoi tylko w polach podpisanych jako teza;
- nowe kontrole: `tools/mockup_clicks.py` (klika każdą stronę i sprawdza klawiaturę), `tools/test_mockup_graph.py` (napisy na mapie nie zachodzą na siebie), reguły 7–9 w `tools/test_mockup_readable.py`.

Oba tła dają ten sam kontrast tekstu (najsłabiej na zaznaczonym wierszu: `text` 9,7, `text_2` 7,4, `text_3` 4,8), a warstwy różnią się o 1,12–1,15. Wybór tła jest więc sprawą upodobania.

Znane ograniczenia:

- przy 1100 px mapa przewija się w bok, bo słowa byłyby za małe;
- strona oceny ma tytuł w innym miejscu niż dokumenty, bo obok stoi formularz;
- `tools/layout_compare.py` nie rozpoznaje nowej ramy (szary pasek stanu, zamknięty Details); poprawka należy do fazy 2, razem z oknem;
- klawiatura jest sprawdzona zdarzeniami w skrypcie, nie prawdziwym klawiszem Tab; czytnik ekranu nie był używany;
- przy 1100x800 trzeci przycisk oceny („Not enough to decide”) jest niżej, trzeba do niego przewinąć;
- przy otwartym dolnym panelu i oknie 1100x800 wykres pomiarów jest ucięty (strona się przewija);
- liczniki na dole, z lewej i na stronie Start mówią o różnych rzeczach (do decyzji, do oceny, braki), a różnicę tłumaczy tylko strona pomocy;
- przycisk główny drugiego rzędu ma to samo tło co wybrana opcja;
- jasny wygląd nie istnieje.

## 6. Przeniesienie do okna (po bramce G1)

Kroki 1, 2 i 4 są zrobione: `ui/src/theme.rs`, `ui/themes/readable.json`, `ui/src/themes.rs`, `ui/src/solution/appearance.rs`, `ui/src/solution/board/claim_page.rs` z katalogiem `claim_page/` i `ui/src/solution/look/document.rs`. Program startuje w motywie „Czytelny”; fioletowy wygląd wybiera się w ustawieniach („Wygląd”). W wersji deweloperskiej plik `ui/theme.json` nadal ma pierwszeństwo przed tym wyborem. Kroki 3, 5, 6 i 7 są przed nami, więc pozostałe strony mają szare kolory, ale stary układ. Narzędzia układu opisuje [LAYOUT-ANALYSIS-PL.md](LAYOUT-ANALYSIS-PL.md), rozdział 7.

| Krok | Co | Gdzie | Gotowe, gdy |
|---|---|---|---|
| 1 | Kolory motywu; dzisiejszy wygląd zostaje jako drugi motyw | `ui/src/theme.rs` (`Colors::default`, profile). `Theme::from_json` przyjmuje już częściowy zapis | oba motywy przechodzą testy kontrastu |
| 2 | Role `reading`, `chapter`, `headline`, wysokość wiersza dla każdej roli, wymiary strony | `Fonts`, `Sizes` w `ui/src/theme.rs`; `document::Style` czyta je z motywu | w `document.rs` nie ma własnych liczb |
| 3 | Details zamknięty, dolny panel jako pasek kart, jeden panel boczny poniżej 1200 px | `Layout::default` w `ui/src/solution/workbench_layout.rs`, `board/workbench_navigation.rs`, `board/problems.rs` | zapisany układ użytkownika zostaje bez zmian |
| 4 | Strona tezy jako dokument | `board/claim_page.rs`, `look/document.rs` | obrazek obok makiety; żadnego zdania z przykładów makiety |
| 5 | Pytanie, wynik, uruchomienie, eksperyment, hipoteza | dziś rysuje je `explorer::details::draw`; nowa strona w `board/` | jak wyżej |
| 6 | Porównanie, historia, dane, mapa, ocena | `claim_compare`, `history_page`, `measurements`, `map_page`, `review_page` | jak wyżej |
| 7 | Start, projekt, lab, pomoc; dopiero potem reszta z #60–#66 | `start_summary`, `project_overview`, `lab_overview`, `help_page` | jak wyżej |

Do rozstrzygnięcia w kroku 2: kolumny liczb. Inter nie ma domyślnie cyfr równej szerokości, a egui nie pozwala ich włączyć. Możliwości: wyrównanie do przecinka w części tabeli albo wersja Inter z włączonymi na stałe cyframi tabelarycznymi.

Zdania strony powstają z zapisów projektu według reguł, a nie z tekstów makiety. Dla każdej strony trzeba więc spisać, które pole daje które zdanie i co pokazać, gdy pola nie ma. To największa praca kroków 4–7. Dla tezy i pytania ten spis już jest: [PAGE-SENTENCES-PL.md](PAGE-SENTENCES-PL.md). Dwanaście zdań makiety nie ma dziś pola w programie i nie może trafić do okna w tej postaci.
