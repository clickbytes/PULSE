# Wygląd okna: czego uczy PhotoCraft i jak do tego podejść

**Stan: zapis** z 2026-12-26 · nieaktualizowany · dziś: [THEME.md](THEME.md)

Analiza i propozycja dla właściciela.

Źródła: `storytold/photocraft` w `be38fb56` i jego biblioteka interfejsu `storytold/craft-libs` w `bcdf58ee` (obie MIT OR Apache-2.0). Przeczytano dokumenty, motywy, tokeny, reguły lintera i obrazki z README. Programu nie uruchomiono. Po stronie PULSE: gałąź `iter/workbench-layout` w `7dc45344`.

## 1. Wniosek

PhotoCraft nie wygląda dobrze dzięki lepszej palecie ani innemu egui. Wygląda dobrze, bo ekrany składa się z gotowych części, a odstępy, rozmiary i kolory pochodzą z jednego zestawu wartości, czego pilnuje linter. PULSE ma już tokeny (`ui/src/theme.rs`) i części (`ui/src/solution/look/`), ale strony często je omijają. Brakuje trzech rzeczy: spokojniejszego użycia koloru, wzorca strony i pilnowania reguł.

Zalecenie: przejąć zasady PhotoCraft, bez zależności od jego bibliotek, i sprawdzić je najpierw na jednej stronie.

## 2. Co robi PhotoCraft

| Obszar | Rozwiązanie | Gdzie |
|---|---|---|
| Tokeny | Motyw to kilka barw wyjściowych i wyjątki; reszta jest wyliczana. Osobno: kolory, rozmiary, odstępy, pismo. | `crates/theme`, `docs/suite-themes.md` |
| Kontrast | Tekst co najmniej 4,5:1 na każdej powierzchni; sprawdzane przy wyliczaniu motywu. | `docs/suite-themes.md`, „Contrast rules” |
| Pismo | Inter i JetBrains Mono. Tekst 12, etykieta 11,5, podpis 10,5, tytuł 13 i nagłówek 15 półgrube. Każda rola ma też wysokość wiersza. | `crates/theme/sizes/compact.json` |
| Rytm | Jednostka 4. Kontrolka i wiersz 24, odstęp między wierszami 8, między sekcjami 12. | `docs/ui-design.md`, „Panel and dialog layout” |
| Kolor | Szare powierzchnie i jeden akcent, na zaznaczeniu, fokusie i głównym przycisku. | `themes/pro.json`, obrazki z README |
| Wiersz listy | Ikona, nazwa jasna, pod nią rodzaj przygaszony. Znaczniki tylko wyjątkowo. | obrazek panelu Layers |
| Fakty | Wartość tylko do odczytu to jedna przygaszona linia „Etykieta: wartość”. | `docs/ui-design.md` |
| Strona do czytania | Kolumna o szerokości 820 z marginesem 40. | `compact.json`, `size.page` |
| Pilnowanie | Linter zgłasza liczby wpisane na sztywno, surowe kolory i zwykłe kontrolki egui. Istniejące naruszenia można zapisać jako stan wyjściowy i blokować tylko nowe. | `crates/design-lint` |
| Odbiór | Zmiana panelu wymaga obrazków przed i po. | `docs/ui-design.md` |

## 3. PULSE na tym tle

| Obszar | PULSE dziś | Skutek |
|---|---|---|
| Czcionka | Wbudowany motyw używa Inter. Lokalny, ignorowany przez git `ui/theme.json` może ją podmienić w wersji debug; u właściciela ustawia Corbel, którego cyfry w tekście mają różną wysokość. | „C-017” czyta się jak „C-o17”. Obrazki testowe tego nie pokazują. |
| Warstwy | Pasek `#17181e` i strona `#181920` mają kontrast 1,01, strona i panel boczny 1,09. W motywie Pro tło i panel mają 1,30, płótno i panel 1,15. | Pasek i strona zlewają się; granice niosą tylko linie. |
| Akcent | Fiolet jest w linkach, przyciskach, plakietkach „only described”, znakach decyzji, liczniku, zaznaczeniu, ikonach tez i na całym pasku stanu. | Nic się nie wyróżnia. To także odejście od zapisu w `theme.rs`: „violet means interaction only”. |
| Rozmiary | Około 300 stałych liczbowych w 50 plikach `look/`. Pismo w użyciu co najmniej: 10; 10,5; 11; 11,5; 12; 13; 16; 19. | Zmiana rytmu wymaga poprawek w wielu plikach. |
| Części | Około 620 bezpośrednich wywołań kontrolek egui (`ui.label`, `ui.weak`, `ui.link` i podobne) w 64 plikach `board/`. | Strona może ominąć cały system. Tak powstaje m.in. strona pytania (`explorer/details.rs`, `draw`). |
| Pilnowanie | Brak `clippy.toml` i reguł wyglądu. | Każda runda poprawek z czasem się rozmywa. |

Liczby wywołań i stałych pochodzą z wyszukiwania wzorcem, więc są przybliżone. Kontrast policzono wzorem WCAG z wartości motywów.

Rundy poprawek z grudnia (`THEME-COMPARE.md`) dotyczyły głównie tokenów i pojedynczych paneli. Kolejna taka runda da prawdopodobnie podobny skutek.

## 4. Drogi

| Droga | Za | Przeciw | Ocena |
|---|---|---|---|
| A. Zależność od `craft-libs` | Gotowe części | Wymaga forka egui 0.37 i forka winit dla całego programu (`crates/craft/src/egui_fork.rs`); PULSE ma egui 0.38 i `egui_dock`. Sprzeczne z D22. | Nie |
| B. Kopiowanie wybranych części | Licencja pozwala, z zachowaniem nagłówków | Części opierają się na własnej warstwie nad egui, więc ciągną ją za sobą | Nie, poza drobnymi wyjątkami |
| C. Przejęcie zasad na obecnym `look/` | Zgodne z D22; zostają testy, dostępność i układ okna | Wymaga przejścia stron jedna po drugiej | **Tak** |
| D. Inna gotowa biblioteka | `re_ui` (Rerun) ma dojrzałe tokeny, `tokito_ui` deklaruje egui 0.38 | `re_ui` jest robione pod Rerun i jego wersje egui; dokumentacja i README `tokito_ui` podają różne wersje egui | Tylko jako źródło pomysłów |
| E. Inny zestaw narzędzi niż egui | Bogatsza typografia w przeglądarce | Przepisanie okna; PhotoCraft pokazuje, że egui wystarcza | Nie |

## 5. Czego nie przenosić

- Gęstości na strony z treścią. PhotoCraft to narzędzie z panelami, a PULSE służy głównie do czytania. Gęstość 24 pasuje do drzewa i list, na stronie potrzeba więcej powietrza.
- Półgrubego pisma bez decyzji. Właściciel odrzucił je 17 grudnia jako za ciężkie. Hierarchię da się zbudować rozmiarem, odcieniem i odstępem.
- Nazwy, znaków i zasobów ArtCraft (D22).

## 6. Proponowane zasady dla PULSE

1. **Trzy widoczne warstwy.** Pasek, strona i panel boczny różnią się odcieniem na tyle, że linie są dodatkiem.
2. **Fiolet tylko dla interakcji.** Link, fokus, zaznaczenie, główny przycisk. Pasek stanu szary, „only described” jako szara plakietka. Bursztyn, róż i zieleń tylko dla stanu.
3. **Pięć rozmiarów pisma** z wysokością wiersza, wszystkie w motywie: podpis, drobny, tekst, tytuł sekcji, tytuł strony.
4. **Jedna siatka.** Odstępy tylko 4, 8, 12, 16, 24.
5. **Kolumna do czytania** około 820 punktów; tabele i wykresy mogą być szersze.
6. **Jeden wzorzec strony:** rodzaj i identyfikator, tytuł jako zdanie, odpowiedź lub stan, treść, powiązania z opisem, na końcu zwinięte źródło i sumy kontrolne.
7. **Pismo maszynowe** tylko dla sum kontrolnych, ścieżek i kodu.
8. **Reguły pilnowane automatycznie,** ze stanem wyjściowym, który może tylko maleć.

## 7. Kolejność prac

| Krok | Zakres | Gotowe, gdy |
|---|---|---|
| 0 | Czcionka: Inter w lokalnym motywie; DevTool ostrzega, gdy wybrana czcionka ma cyfry nierównej wysokości. | „C-017” wygląda tak samo w oknie i na obrazku testowym |
| 1 | **Próba na jednej stronie:** pytanie Q-budget z zasadami 1–7, obrazek przed i po w 1440 i 1920. | Właściciel akceptuje kierunek albo go odrzuca |
| 2 | Tokeny i makieta: te same wartości w `ui/src/theme.rs` i `design/mockup/workbench/theme/tokens.json`. | Test kontrastu tekstu i odstępu między warstwami przechodzi |
| 3 | Wzorzec strony i brakujące części w `look/`; rozmiary przeniesione do motywu. | Strona pytania nie woła kontrolek egui wprost |
| 4 | Reguły: `clippy.toml` z zakazem zwykłych kontrolek i stan wyjściowy dla obecnych wywołań. | Nowe wywołanie poza `look/` nie przechodzi kontroli |
| 5 | Pozostałe strony: teza, projekt, lab, pomiary, przegląd, potem panele. | Każda strona ma obrazek przed i po, a licznik wywołań spada |

Krok 1 jest bramką: bez akceptacji nie ma sensu ruszać pozostałych stron.

## 8. Decyzje właściciela

1. **Makieta.** Epik #67 każe dopasować 41 stanów okna do makiety, a makieta ma te same kolory i ten sam nadmiar fioletu. Zalecenie: po akceptacji kroku 1 najpierw zmienić styl makiety, a zadania #60–#66 kończyć już w nowym stylu. Inaczej ta sama praca zostanie wykonana dwa razy.
2. **Odcień.** Zostać przy ciemnym fioletowo-szarym albo przejść na neutralne szarości. Zalecenie: neutralne szarości z fioletem jako jedynym akcentem, najbliżej motywu Studio, lecz z wyraźniejszymi warstwami.
3. **Półgrube pismo** w samych tytułach: tak lub nie. Zalecenie: rozstrzygnąć na obrazkach z kroku 1.

## 9. Kierunek podany przez właściciela (26 grudnia 2026)

Wygląd ma być motywem. Motywów będzie kilka, a pierwszy ma być najbardziej czytelny. Wynika z tego podział:

| Należy do motywu | Wspólne dla wszystkich motywów |
|---|---|
| Kolory i role akcentu | Kolejność treści na stronie (tytuł, odpowiedź, treść, powiązania, źródło) |
| Czcionki, rozmiary pisma, wysokość wiersza | Słowa zamiast żargonu, opis przy każdym powiązaniu |
| Odstępy, wysokości wierszy list, gęstość | Zwijanie szczegółów technicznych |
| Szerokość kolumny do czytania | Stan podany także tekstem i znakiem, nie samym kolorem |
| Promienie, linie, cienie | Dostępność i obsługa klawiatury |

Dziś motyw (`ui/src/theme.rs`) niesie kolory, czcionki i skalę odstępów, ale nie wysokość wiersza ani szerokość kolumny, a około 300 rozmiarów części jest wpisanych w `look/`. Zanim powstanie drugi motyw, te wartości muszą przejść do motywu (krok 3). Pierwszy motyw staje się wbudowanym domyślnym, a jego czytelność sprawdzają testy: kontrast tekstu, odstęp między warstwami, cyfry równej wysokości.

## 10. Czego nie sprawdzono

- PhotoCraft oceniono z kodu, dokumentów i obrazków, nie z działającego okna.
- Nie porównano ostrości tekstu obu programów na tym samym ekranie. Plan migracji ich forka opisuje głównie języki, edycję tekstu i klawiaturę, ale nie przejrzano wszystkich jego zmian.
- Nie zmierzono czytelności z użytkownikiem. Zasady z sekcji 6 są propozycją do sprawdzenia w kroku 1.
