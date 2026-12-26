# Motyw „Czytelny”: zasady i wartości

Stan: specyfikacja z 26 grudnia 2026 dla prac z epiku „Czytelny motyw i wzorzec strony”. Uzasadnienie i porównanie z PhotoCraft: [UI-PHOTOCRAFT-PL.md](UI-PHOTOCRAFT-PL.md). Decyzja: D47 w [DECISIONS.md](DECISIONS.md).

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
6. **Odstępy.** Tylko 4, 8, 12, 16, 24. Wyjątek: wymiary własnego rysunku części (ikona, znak), nazwane i opisane.
7. **Strona do czytania.** Tekst w kolumnie o szerokości najwyżej 820, wyrównanej do lewej, z marginesem 32. Tabele, wykresy i grafy mogą zająć całą szerokość.
8. **Wzorzec strony.** Od góry: rodzaj i identyfikator (podpis), tytuł jako zdanie, odpowiedź lub stan, treść, powiązania z opisem, na końcu zwinięte źródło i sumy kontrolne.
9. **Pismo maszynowe** tylko dla sum kontrolnych, ścieżek i kodu. Identyfikatory rekordów zwykłym pismem.
10. **Cyfry** równej wysokości: czcionka motywu nie może mieć cyfr nautycznych jako domyślnych.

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
| `mono` | 12 / 18 | 400 | sumy kontrolne, ścieżki, kod |

Wersja półgruba (600) tytułu strony i sekcji powstaje tylko jako obrazek porównawczy do bramki G1.

### Wymiary

| Nazwa | Wartość |
|---|---|
| odstępy `xs` `s` `m` `l` `xl` | 4, 8, 12, 16, 24 |
| kolumna strony | 820 |
| margines strony | 32 |
| odstęp między sekcjami strony | 24 |
| wiersz drzewa i listy | 28 |
| wiersz tabeli | 32 |

## 4. Bramki

- **G1:** właściciel ocenia obrazki makiety przed i po (pierwszy widok, teza, pytanie, pomiary; 1440 i 1920) i wybiera grubość tytułu.
- **G2:** właściciel ocenia obrazki okna i okno poza ekranem w obu motywach.
