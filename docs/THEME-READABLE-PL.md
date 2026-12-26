# Motyw „Czytelny”: zasady i wartości

Stan: specyfikacja z 26 grudnia 2026 dla prac z epiku „Czytelny motyw i wzorzec strony”. Uzasadnienie i porównanie z PhotoCraft: [UI-PHOTOCRAFT-PL.md](UI-PHOTOCRAFT-PL.md). Badanie układu: [UX-RESEARCH-PL.md](UX-RESEARCH-PL.md). Decyzja: D47 w [DECISIONS.md](DECISIONS.md).

Zmiana z 26 grudnia 2026, po uwadze właściciela o układzie, odstępach i dokumencie z odniesieniami: strony rekordów są dokumentami, panele otwierają się na żądanie, doszły role pisma do czytania. To propozycja zbudowana w makiecie; czeka na bramkę G1.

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
7. **Strona do czytania.** Tekst dokumentu w kolumnie 600 na środku strony (średnio 75 znaków w wierszu, najwyżej 80), z marginesem 32. Tytuł, tekst, tabela i przypisy mają jedną lewą krawędź. Szeroka tabela lub wykres może wyjść w prawo, do 820. Strony do przeglądania i formularze są gęste: pismo 13/20, kolumna do 820.
8. **Wzorzec strony.** Strona rekordu jest dokumentem badawczym: rodzaj i identyfikator (podpis), tytuł, stan ze znakiem i słowem, podsumowanie, numerowane sekcje, wzór z numerem, tabela z trzema liniami i rysunek z podpisem, odnośniki w zdaniu, lista odniesień, przypisy, na końcu zwinięte źródło i sumy kontrolne. Jeden fakt stoi na stronie raz. Czego nie ma w zapisach, jest nazwane („not written down”).
9. **Pismo maszynowe** tylko dla sum kontrolnych, ścieżek i kodu. Identyfikatory rekordów zwykłym pismem.
10. **Cyfry** równej wysokości: czcionka motywu nie może mieć cyfr nautycznych jako domyślnych.
11. **Panele na żądanie.** Na początku widać lewy panel i stronę. Details jest zamknięty, dolny panel jest paskiem kart. Poniżej 1200 px widać jeden panel boczny naraz.
12. **Nic nie jest ucięte w środku.** Nazwa się zawija, słowo stanu widać zawsze, a element paska stanu bez miejsca znika w całości. Identyfikator (F-057) nie łamie się na łączniku.
13. **Pochodzenie.** Zwykłe pochodzenie wyjaśnia jeden przypis; plakietkę dostaje tylko wyjątek („example only”, „missing”).

## 3. Wartości początkowe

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
| kolumna dokumentu | 600 |
| kolumna strony gęstej, szeroka tabela | 820 |
| margines strony | 32 |
| odstęp między sekcjami | 24; w dokumencie 32 |
| wiersz drzewa i listy | 28 |
| wiersz tabeli | 32 |

## 4. Bramki

- **G1:** właściciel ocenia obrazki makiety przed i po (pierwszy widok, teza, pytanie, pomiary; 1440 i 1920) i wybiera: wzorzec dokumentu i chowane panele (tak lub nie), pismo (Inter 17/26, Inter 16/24 albo Literata 17/26), tło (szare albo fioletowe). Wartości fioletowego tła są w załączniku B do UX-RESEARCH-PL.md.
- **G2:** właściciel ocenia obrazki okna i okno poza ekranem w obu motywach.
