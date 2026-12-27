# Czytelność okna PULSE: co poprawić i w jakiej kolejności

**Stan: zapis** z 2026-12-26 · nieaktualizowany · dziś: [THEME.md](THEME.md)

Propozycja dla właściciela. Do decyzji wystarczą sekcje 1–6 i 10. Sekcje 7–9 są dla wykonawców, a dodatki zawierają szczegóły.

## 1. Wniosek i decyzje

**Właściciel ma rację: problemem jest układ, a nie fiolet.** Przy oknie 1440x900 strona zajmuje 32% jego powierzchni, wiersze mają około 124–127 znaków, a odstępy często nie pokazują, co do czego należy. Środek powinien być dokumentem badawczym: tytuł, stan, streszczenie, numerowane sekcje, tabela dowodów, uwagi i odnośniki. Panel dolny i szczegóły powinny otwierać się na żądanie. Punkt wyjścia do próby to tekst 17/26 w kolumnie 600 px, czyli około 79 znaków w wierszu. Listy, drzewo i panele zostają przy 13 px. Zwykłe egui 0.38 na to pozwala, bez forka. Żaden gotowy skill tu nie pasuje, więc wystarczy jeden mały własny. **Najpierw trzeba jednak zrobić nowe obrazki**, bo dotychczasowe pokazują inną czcionkę niż program.

| Decyzja | Zalecenie |
|---|---|
| 1. Czy środek ma być dokumentem, a panele mają się domyślnie chować? | Tak, najpierw na dwóch stronach: teza i pytanie. |
| 2. Pismo strony: rozmiar, szeryfy, grubość tytułu. | Zacząć od Inter 17/26 i tytułu w grubości 500. Ocenić obok 16/24 i jednej czcionki szeryfowej. |
| 3. Tło: neutralne czy fioletowe. | Zrobić dwa zestawy kolorów na jednym układzie. Domyślny wybrać na obrazkach, według upodobania. |
| 4. Czy dodać jasną stronę do czytania? | Tak, jako przełącznik, ale dopiero po przyjęciu układu. |

Rodzaj podstawy podajemy słowem:

- **badanie**: zmierzone w badaniu;
- **konwencja**: norma, wytyczna lub decyzja twórców innego programu;
- **nasz pomiar**: zmierzone na zrzutach makiety albo policzone z plików projektu;
- **propozycja**: nasz wniosek do sprawdzenia.

Dopisek „streszczenie” lub „wyciąg” znaczy, że nie czytaliśmy pełnego tekstu.

## 2. Co jest dziś źle

Liczby w tabeli to nasze pomiary na zrzutach makiety, 1440x900, jeśli nie podano inaczej.

| Problem | Pomiar | Skutek |
|---|---|---|
| Strona ma mało miejsca | 756 z 1440 px szerokości i 554 px wysokości: 32% okna. W oknie programu 1200x760 (starszy wygląd) około 23%. | Dowody na stronie tezy nie mieszczą się na pierwszym widoku. |
| Panele powtarzają to samo | Panel dolny jest niemal identyczny w 12 z 15 stanów, Szczegóły w 10 z 15. | Pomoc i Start pokazują obok tezę C-017. |
| Wiersze są za długie | 124 znaki (teza) i 127 (pytanie). Przy 1920: 145 i 136. | Kolumna 820 px przy piśmie 13 px niczego nie ogranicza. |
| Nagłówki nie trzymają się treści | Na stronach wyniku i przeglądu odstęp nad nagłówkiem bywa mniejszy niż pod nim (stosunek 0,8–0,9). | Nie widać, gdzie zaczyna się część. |
| Nie ma jednej skali nagłówków | Na 6 ekranach tytuł sekcji ma ten sam rozmiar co tytuł strony. Tytuł zaczyna się na wysokości od 128 do 182 px. | Strona nie ma stałego początku. |
| Za dużo plakietek | Oznaczeń pochodzenia w całym oknie: teza 13, porównanie 14, wyszukiwanie 17. | Wszystkie cztery powody tezy mają to samo „only described”, więc niczego ono nie wyróżnia. |
| Za dużo linii | 10–14 linii w 554 px na tezie, porównaniu, przeglądzie i w pomocy. Na stronie pytania 2. | Linia bywa między wartością a jej własnym objaśnieniem. |
| Powtórzenia | „Te same 9 punktów” 4 razy na stronie tezy, „C-017” 9 razy w oknie. | Czytelnik szuka tego, co nowe. |

**Główny błąd w „fleksie” ma jedno źródło.** Rozpychacz (`Spacer`) stoi w wierszu, który się zawija (`Row.css`). Gdy tekst jest długi, plakietka spada do nowego wiersza. Raz ląduje po prawej (1440), a raz po lewej (1920). Tak zbudowano 26 szablonów wierszy na 10 stronach. Każde takie zawinięcie kosztuje 24 px. Drugie źródło to `KeyValue`: linia należy do pola, a objaśnienie jest osobnym elementem pod linią.

**Obrazki makiety pokazują złą czcionkę.** Makieta tylko wymienia Inter i jej nie zawiera, więc wszystkie dotychczasowe zrzuty są w Segoe UI, a tytuł jest w nich półgruby (600). Program zawiera wyłącznie Inter Regular i Medium, więc półgrubego pisma nie ma w nim wcale. Inter jest o około 8% szerszy, dlatego wiersze połamią się inaczej. Obrazki do bramki G1 trzeba wykonać od nowa.

Najlepiej z zestawu wypada strona pytania. Ma najmniej linii, odpowiedź na górze i trzy grupy zamiast ośmiu. To nasza ocena, nie pomiar.

## 3. Co wiadomo z badań, a co jest zwyczajem

| Temat | Co ustalono | Podstawa |
|---|---|---|
| Długość wiersza | 55 znaków dało lepsze zrozumienie niż 100. Inne badanie nie znalazło różnicy między 45, 76 i 132 ([przegląd Dyson](https://gwern.net/doc/design/typography/2004-dyson.pdf)). | badania, wyniki mieszane |
| Górna granica | Najwyżej 80 znaków, bez justowania, interlinia co najmniej 1,5 ([WCAG 1.4.8](https://www.w3.org/TR/WCAG22/)). | konwencja, poziom AAA |
| Rozmiar | 104 osoby: przy 10 i 12 pt zrozumienie było gorsze niż przy 18 pt ([slajdy autorów](https://www.slideshare.net/slideshow/make-it-big-the-effect-of-font-size-and-line-spacing-on-online-readability-62004998/62004998)). Ekran był starszy, więc 18 pt nie przenosimy wprost. | badanie |
| Bliskość | Rzadsze grupy znajdowano szybciej ([Halverson i Hornof](https://doi.org/10.1177/154193120404801615), streszczenie). Nie znaleźliśmy badań siatki 4 px ani stosunku 2:1. | badanie; liczby to propozycja |
| Jak czyta się prace naukowe | W ankiecie wśród biologów 60 z 88 osób, które udzieliły rad, zalecało czytanie wybiórcze. Wszystkie grupy stawiały ryciny i tabele wyżej niż tekst wyników ([Hubbard i Dunbar](https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0189753)). | badanie, deklaracje z jednego wydziału |
| Miejsce dla treści | Linear przyciemnił nawigację ([Linear](https://linear.app/now/behind-the-latest-design-refresh)). Figma wycofała pływające panele, bo ścieśniały obszar pracy i spowalniały ludzi ([Figma](https://www.figma.com/blog/our-approach-to-designing-ui3/)). | decyzje twórców, bez opublikowanych liczb |

Nikt, o ile wiemy, nie zbadał strony generowanej z zapisów badawczych i wyglądającej jak artykuł. To pomysł do sprawdzenia, a nie gotowa recepta.

## 4. Strona jako dokument

Przejmujemy budowę artykułu, a nie wygląd kartki. Zostają: streszczenie, numerowane sekcje, podpisane tabele i ryciny, odnośniki. Odpadają: dwie kolumny, justowanie, drobny druk i ryciny odsunięte od tekstu.

### Części strony

| Kolejność i część | Co zawiera | Co mamy | Czego brakuje |
|---|---|---|---|
| 1. Rodzaj, numer, wersja | jedna cicha linia | mamy dla tezy i pytania | daty, autor |
| 2. Tytuł | zdanie; pod nim krótki stan słowami | tytuł pytania; krótki tytuł tezy jest dziś tylko w drzewie i Szczegółach | jeden sposób budowy nagłówka |
| 3. Streszczenie | odpowiedź, liczba, która rozstrzyga, i to, co niepewne | odpowiedź pytania; powody i stan tezy | jeden akapit dla tezy, napisany lub zatwierdzony przez człowieka |
| 4. Treść i zakres | dokładne brzmienie | brzmienie, zakres | brzmienie wersji 1 |
| 5. Metoda | jak sprawdzono, próg, założenia | opis sprawdzenia, kryterium | krok siatki jest tylko w dymku; założeń nie zapisano |
| 6. Wyniki | tabela za i przeciw, rycina z podpisem | dwa wyniki, dane skanu, wykres na stronie pomiarów | rycina na stronie tezy i pytania; niepewność pomiaru |
| 7. Ograniczenia | czego wynik nie pokazuje, co jest nieaktualne | uwagi do tezy, „What it cannot show” | – |
| 8. Uwagi | pochodzenie danych, raz na stronę | teksty plakietek | część „uwagi” |
| 9. Odnośniki i historia | jedna lista, każdy wpis z opisem | powiązania, 8 kroków historii | jedna pisownia numerów, daty |

Puste pole ma mówić „nie zapisano”. Jeśli wiersz zniknie, czytelnik uzna, że wszystko jest w porządku.

### Szkic: teza

Teksty są po angielsku, jak w makiecie. Tabela i rycina są skrócone.

```
Claim C-017, version 2 · current since step R-023

Follows exp(s) within 0.2%
Challenged: a result disagrees                       [Judge]  [More v]

Summary.  For every s from -0.02 to 0.02, the measured value differs
from exp(s) by at most 0.2%.(a)  Result F-057 found point S013 over the
limit (0.34% against 0.2%).  The only supporting result, F-042, uses
the same 9 points, so the two are not added up.  Nobody has written
down a judgement of version 2.

1  What it says          exact words, range, why it was narrowed
2  How it is tested      measure, limit, assumptions: none written down

3  For and against
Table 1.  Results that bear on version 2.(b)
----------------------------------------------------------------------
Result             Points     Largest difference   Limit   Effect
----------------------------------------------------------------------
F-042 Coarse grid   9 of 17   0.16%                0.2%    supports
F-057 Fine grid    17 of 17   0.34% at S013        0.2%    disagrees
----------------------------------------------------------------------
[plot]  Figure 1.  Point S013 is over the limit.  Data: D-031.

4  Limits                review out of date, made-up points
----------------------------------------------------------------------
Notes        a  Reading written for the mockup; not part of the claim.
             b  Only described in the history file; PULSE has not run it.
References   D-031, F-042, F-057, H-03 (not written down), C-017 v1
History: 8 steps >                          Where this comes from >
```

### Szkic: pytanie

```
Research question · SEED · Q-grid

Does checking the points in between change the answer?

Summary.  9 points stay within the limit; with all 17 points, one is
over it.  At the 9 points of the coarse grid the largest difference is
0.16%, within the limit of 0.2% [F-042].  With all 17 points, point
S013 is over the limit, with a difference of 0.34% [F-057].(a)

1  How it is checked
   EXP-03: 9 points against 17 points of the same data [D-031].
             100 x (measured / exp(s) - 1)                        (1)
   Both checks use the same 9 points, so they are not two separate
   confirmations.

2  What the data show    Table 1 and Figure 1, as on the claim page
3  Related               C-017, D-031, H-03, EXP-03, one line each
----------------------------------------------------------------------
a  Calculated by PULSE from seed.csv.  Nobody has written this answer
   down, and both runs are only described: PULSE did not run them.
> Where this comes from
```

### Zasady treści

- **Odnośnik stoi w zdaniu**, przy fakcie, którego dotyczy. Znacznikiem jest numer rekordu (F-057), a nie [7], bo numer kolejny zmieni się po przebudowie strony (propozycja). Podgląd po najechaniu lub fokusie pokazuje nazwę, rodzaj, stan i jedno zdanie. Pełna lista jest na końcu. W badaniu z 27 osobami podgląd definicji skrócił szukanie z 3,0 do 2,2 minuty, ale [nie poprawił trafności](https://ar5iv.labs.arxiv.org/html/2009.14237).
- **Link prowadzi do dokładnego źródła.** Cytowania podnosiły zaufanie [nawet wtedy, gdy były losowe](https://arxiv.org/abs/2501.01303) (badanie, streszczenie).
- **Tabela ma trzy linie** i żadnych pionowych, a jednostki stoją w nagłówku kolumny. To [konwencja składu tabel](https://ctan.math.illinois.edu/macros/latex/contrib/booktabs/booktabs.pdf).
- **Podpis ryciny mówi, co widać**, a nie tylko jak ją czytać.
- **Dokument nie może udawać pewności.** Wygląd artykułu sugeruje rzecz skończoną i sprawdzoną. Stan i uwaga o pochodzeniu muszą być widoczne bez najeżdżania.

## 5. Wartości do próby

### Tekst i kolumna

Były dwie sprzeczne propozycje. Audyt zrzutów podawał 15/24 w 620 px, ale z jego własnej tabeli wychodzą 92 znaki, więcej niż 80 z WCAG 1.4.8. Przegląd badań o typografii wskazywał 17–18 px i 60–70 znaków. Rozstrzygamy to rachunkiem: **znaki = szerokość kolumny : (rozmiar × średnia szerokość znaku)**. Z pomiarów audytu znak Inter ma średnio 0,447 rozmiaru. Sprawdziliśmy to na pliku czcionki z repozytorium: inna próbka angielska dała 0,458, a polska 0,494.

| Pismo / wiersz | Średni znak | Znaki przy 560 px | Znaki przy 600 px | Znaki przy 620 px | Kolumna na 80 znaków | Kolumna na 70 znaków | Małe litery mają 0,2° do odległości |
|---|---|---|---|---|---|---|---|
| 15/24 | 6,7 px | 84 | 89 | 92 | 536 px | 469 px | 62 cm |
| 16/24 | 7,2 px | 78 | 84 | 87 | 572 px | 501 px | 66 cm |
| **17/26** | **7,6 px** | 74 | **79** | 82 | 608 px | 532 px | 70 cm |
| 18/28 | 8,0 px | 70 | 75 | 77 | 644 px | 563 px | 74 cm |

Ostatnia kolumna korzysta z progu, poniżej którego [czytanie zwalnia](https://doi.org/10.1167/11.5.8) (przegląd badań, streszczenie). Zakłada monitor 96 punktów na cal.

**Punkt wyjścia: 17/26 w kolumnie 600 px.** Środek 756 px minus dwa marginesy po 32 px to 692 px, więc kolumna mieści się z zapasem 92 px. To górna część dozwolonego zakresu, a pojedyncze wiersze mogą przekroczyć 80 znaków. Do porównania warto dać 16/24 w 560 px. Polski tekst będzie miał w tej samej kolumnie około 71 znaków. Wynik trzeba ocenić na obrazkach.

Większy tekst wymaga większych tytułów, bo obecny tytuł sekcji (15 px) byłby mniejszy od treści. Propozycja tylko dla stron: treść 17/26, sekcja 20/28, tytuł 24/32, tabele i podpisy 13/20. Tytuł pytania ma przy 24 px około 662 px, więc zajmie dwa wiersze. Tabele i wykresy mogą być szersze niż kolumna, ale zaczynają się od tej samej lewej krawędzi.

W listach i panelach 13 px to kompromis na rzecz gęstości. Na ciemnym tle drobny tekst traci najwięcej, dlatego powiększanie okna musi działać bez ucinania.

### Odstępy

| Miejsce | Wartość |
|---|---|
| wartość i jej objaśnienie; etykieta nad wartością | 4 |
| wiersze w jednej grupie; nagłówek i jego treść | 8 |
| akapit i akapit; wnętrze ramki | 16 |
| grupa i grupa w jednej sekcji | 24 |
| sekcja i sekcja; margines strony | 32 |

Reguła: odstęp między grupami jest co najmniej dwa razy większy niż wewnątrz grupy. Nad nagłówkiem jest co najmniej trzy razy więcej miejsca niż pod nim. Linie zostają tylko w tabelach i między panelami. Objaśnienie należy do pola i stoi przed linią. Wiersz to siatka: znak, tekst, dopisek. Tekst zawija się we własnej kolumnie, a dopisek nie zmienia strony. Wszystkie te liczby są propozycją. Na obrazku odstęp wygląda na 6–9 px większy niż w arkuszu, bo dochodzi interlinia.

### Kolor, jasność i krój

| Pytanie | Co wiadomo | Propozycja |
|---|---|---|
| Neutralne czy fioletowe tło | Nie znaleźliśmy badania samego odcienia przy równym kontraście. [Jedyne z fioletem](https://hrcak.srce.hr/file/493249) miało różne teksty dla różnych teł, więc nic nie rozstrzyga. | Rzecz gustu. Dwa zestawy na jednym układzie. Akcent nadal tylko dla linku, fokusu, zaznaczenia i głównego przycisku. |
| Ciemna czy jasna strona | Ciemny tekst na jasnym wypadał lepiej w większości badań, tym bardziej im [mniejsze pismo](https://doi.org/10.1177/0018720813515509). Przy równej jasności ekranu [przewaga znikała](https://doi.org/10.1080/00140130802641635) (oba: streszczenia). | Ciemna zostaje domyślna, z większym pismem. Jasny środek dodać jako przełącznik. Układu „jasny środek, ciemne boki” nikt w tych źródłach nie badał. |
| Szeryfowa czy bezszeryfowa | Najczęstszy wynik to [brak różnicy](https://link.springer.com/chapter/10.1007/978-3-030-90984-0_14) (przegląd, wyciąg). | Wybrać na obrazkach. Kandydaci: [Literata](https://github.com/googlefonts/literata) lub [Source Serif 4](https://github.com/adobe-fonts/source-serif). |

Poprzedni fioletowy zestaw nie może wrócić bez zmian: pasek i strona miały kontrast 1,01, więc się zlewały. Dodatek B podaje fioletowe tła o tej samej jasności co neutralne.

Kursywa wymaga prawdziwego pliku czcionki. W repozytorium go nie ma, a egui bez niego tylko pochyla zwykłe litery. Do tego czasu kursywy nie używamy.

## 6. Panele, plakietki i błędne zdania

### Panele według szerokości okna

Rachunek zakłada obecne wymiary makiety: pasek ikon 64, drzewo 300, Szczegóły 320 px. Progi są propozycją opartą na [klasach szerokości okna](https://developer.android.com/develop/ui/compose/layouts/adaptive/use-window-size-classes) (konwencja).

| Okno | Domyślnie | Środek dziś | Środek po zmianie |
|---|---|---|---|
| od 1600 px | drzewo i strona; Szczegóły mogą być przypięte | 1236 (dla 1920) | 1556, a z przypiętymi Szczegółami 1236 |
| 1200–1599 px | drzewo i strona; Szczegóły na żądanie | 756 (dla 1440), 516 (dla 1200) | 1076 i 836 |
| 840–1199 px | drzewo albo Szczegóły, nigdy oba; drugie jako nakładka zamykana Escape | – | 660 (dla 1024) |
| poniżej 840 px | jeden panel naraz i powrót | bez paneli bocznych (dla 780) | bez zmian |

Panel dolny jest domyślnie paskiem zakładek o wysokości 35 px z licznikami i zaczyna od „Ta strona”. Przy 1440x900 daje to stronie 749 px wysokości zamiast 554. **Razem ze schowanymi Szczegółami strona zajmie około 62% okna zamiast 32%.** Program pamięta wybór użytkownika.

Szczegóły pokazują to, czego strona nie zawiera: opis elementu zaznaczonego na stronie albo rekordu wybranego w drzewie. Jeśli zaznaczony rekord to otwarta strona, panel nie powtarza jej tytułu ani streszczenia. Gdy nie ma nic do dodania, jest zamknięty.

### Plakietki

Plakietka oznacza wyjątek. Zwykłe pochodzenie, na przykład „tylko opisane”, podajemy raz w uwadze pod stroną lub nad listą. Przy samym fakcie zostają słowa „missing” i „example only”. Stan tezy stoi w jednym miejscu, pod tytułem. Osobno nazywamy stan pracy (zakończony przebieg) i stan wiedzy (teza podważona).

### Zdania do poprawienia

| Dziś | Powinno być |
|---|---|
| „0.34% over the limit of 0.2%”, „over the limit by 0.34%” | „0.34% against the limit of 0.2%”. Przekroczenie wynosi 0,14 punktu procentowego. |
| C-017 „is tested by” H-03 (Szczegóły, Wyszukiwanie, wpływ zmian) | Teza C-017 sprawdza hipotezę H-03. Tak mówi zapis w `fixtures/seed/history.json`. |
| R-031 i R-041 raz jako kroki historii, raz jako przebiegi | Kroki: R-031, R-041. Przebiegi zawsze: RUN-031, RUN-041. |
| „Checked at 9 of 17 points” na tezie | „Support covers 9 of 17 grid points”. Wynik przeciwny obejmuje wszystkie 17. |
| H-03 „not written down”, a mapa podaje jej tytuł | Usunąć tytuł z mapy albo opisać go jako przykład makiety. |

## 7. Co da się zrobić w egui 0.38

Sprawdzono kod źródłowy egui 0.38.1 i opisy bibliotek. Niczego nie skompilowano.

| Potrzeba | Sposób | Ocena |
|---|---|---|
| Marginesy, kolumna, ramka | `Frame`, `set_max_width` | gotowe |
| Wiersz z dopiskiem po prawej | [`Sides`](https://github.com/emilk/egui/blob/0.38.1/crates/egui/src/containers/sides.rs) ze zwężaniem tekstu | gotowe |
| Kolumny stałe i elastyczne | `StripBuilder`; komórki [nie rosną z treścią](https://github.com/emilk/egui/blob/0.38.1/crates/egui_extras/src/strip.rs) | gotowe, wysokość trzeba zmierzyć |
| Akapit z odnośnikami w zdaniu | jeden [`LayoutJob`](https://github.com/emilk/egui/blob/0.38.1/crates/epaint/src/text/text_layout_types.rs) i własna obsługa kliknięć | własna część, robić pierwszą |
| Podgląd odnośnika | `Popup`, także z klawiatury | gotowe |
| Uwagi na marginesie | własne układanie i kolizje | później |
| Zawijane karty równej wysokości | [egui_flex 0.10](https://github.com/lucasmerlin/hello_egui/blob/main/crates/egui_flex/README.md); autor sam radzi używać oszczędnie | tylko gdy konieczne |
| Wzory matematyczne | znaki Unicode; dla złożonych [RaTeX](https://github.com/erweixin/RaTeX) do SVG | dopiero, gdy będą potrzebne |
| Justowanie, [dzielenie wyrazów](https://github.com/emilk/egui/issues/2179) | justowanie wygląda źle, dzielenia nie ma | nie używać |
| Cyfry równej szerokości | [brak ustawienia](https://github.com/emilk/egui/pull/8843) | patrz niżej |

**Decyzja D53 zakłada cyfry równej szerokości, a dołączony Inter domyślnie ich nie ma** (nasz pomiar: „1” ma 833 jednostki, „4” 1323). Makieta włącza je w CSS, więc pokazuje coś, czego okno teraz nie potrafi. W kolumnach liczb trzeba wyrównywać do przecinka, dzieląc liczbę na dwie części, albo dobrać czcionkę z takimi cyframi.

## 8. Skille: jeden własny, mały

Nie znaleźliśmy skilla do dokumentów naukowych w programie desktopowym. Dowody na pożytek z gotowych skilli są słabe. W jednym teście 92 z 98 publicznych skilli [nie dało istotnej zmiany](https://arxiv.org/abs/2603.15401). W innym dobrane skille podniosły wynik [z 33,9% do 50,5%](https://arxiv.org/abs/2602.12670). Żaden z tych testów nie dotyczył ulepszania istniejącego interfejsu desktopowego.

**Zalecenie:** napisać `.claude/skills/reviewing-ui/SKILL.md`, 100–150 wierszy. Powinien zawierać kolejność źródeł prawdy, dokładne polecenia do obrazków i kontroli, zakaz pokazywania okna na pulpicie, 8–10 pytań oceny, wyjątki dla gęstych ekranów i stały format uwagi. Agent najpierw ogląda obrazki i zapisuje uwagi, a dopiero potem uruchamia kontrolę. Najwyżej dwie rundy poprawek.

| Źródło | Co przejąć | Czego nie robić |
|---|---|---|
| [impeccable](https://github.com/pbakaus/impeccable) (Apache-2.0) | rozdzielenie oceny wzrokiem od kontroli automatycznej; zasady układu | nie instalować: dodaje hooki, detektor działa tylko dla stron WWW |
| [ux-audit-skill](https://github.com/paulunemoon/ux-audit-skill) (MIT) | format uwagi, poziomy pewności, „gęstość bywa zaletą” | – |
| [refactoring-ui](https://github.com/edisonmbli/refactoring-ui-skill) (MIT) | przypadki testowe, w tym gęsty, poprawny ekran | – |
| [egui-skill](https://github.com/giorberr/egui-skill) (bez licencji) | tylko do przeczytania | nie kopiować tekstu |
| [frontend-design](https://github.com/anthropics/skills/tree/main/skills/frontend-design) (Apache-2.0) | plan przed kodem | nie używać do dopracowania ustalonego motywu |
| ui-ux-pro-max, taste-skill, skille Figmy | nic | nie instalować: inny cel |

**Bezpieczeństwo.** Skill działa z prawami agenta. W skanie 3984 skilli 13,4% miało [problem krytyczny](https://snyk.io/blog/toxicskills-malicious-ai-agent-skills-clawhub/). Dlatego czytamy pliki w ustalonym commicie, sprawdzamy licencję i zapisujemy reguły własnymi słowami, bez hooków, skryptów i pobierania z sieci. [egui_mcp](https://github.com/rerun-io/egui_crates/blob/HEAD/crates/egui_mcp/README.md) pasuje wersją, ale do zrzutów potrzebuje widocznego okna, czego zabrania `AGENTS.md`. Obrazki zostają przy `egui_kittest`.

## 9. Jak sprawdzić, że jest lepiej

**Z właścicielem, krótkie zadania na czas przy każdej bramce** (propozycja). Przed pokazaniem obrazków zapisujemy zadania i poprawne odpowiedzi:

1. Czy można polegać na tej tezie i dlaczego nie?
2. Który punkt przekracza próg i o ile?
3. Z jakich danych pochodzi wynik przeciwny?
4. Czego nikt nie sprawdził ani nie uruchomił?
5. Co zmieniło się między wersjami?
6. Co trzeba teraz zdecydować?

Najpierw pokazujemy ekran na około 15 sekund i pytamy, o czym jest i jaki jest stan. Potem mierzymy czas odpowiedzi, błędne kliknięcia i liczbę otwartych paneli. Część zadań zaczyna się od starego ekranu, część od nowego. Dane powinny się różnić, bo właściciel zna przykład. Jedna osoba nie daje statystyki, więc szukamy wyraźnych potknięć. Po tygodniu pracy warto zapisać, które panele są od razu zamykane.

**Automatycznie.** Zostają `tools/mockup.py check` i `tools/test_mockup_readable.py`. Proponujemy dodać:

- czcionki programu wbudowane w makietę;
- średnio najwyżej 80 znaków w tekście strony;
- więcej miejsca nad nagłówkiem niż pod nim;
- brak rozpychacza w zawijanym wierszu;
- brak uciętych nazw przy 1200, 1440 i 1920 px;
- kontrast w obu zestawach kolorów.

Czysta kontrola nie dowodzi dobrego układu. Ocena przez AI też go nie zastąpi: w jednym badaniu starszy model, GPT-4o, znalazł na zrzutach [14 z 66 problemów](https://arxiv.org/html/2506.16345v1) wskazanych przez ekspertów. Uwagi AI traktujemy jako niepotwierdzone.

## 10. Kolejność prac

Rozmiar: mały to do około 3 plików, średni to jedna część i strony, które jej używają, duży to wiele stron lub nowy format treści.

| Etap | Zakres | Co da | Rozmiar | Gotowe, gdy |
|---|---|---|---|---|
| 0. Prawdziwe obrazki | Inter i JetBrains Mono w makiecie (sposób jest w `tools/layout_compare.py`); pięć błędnych zdań; nowe zrzuty | Każda następna ocena dotyczy właściwej czcionki i prawdziwej treści | mały | obrazki 1440 i 1920 są w czcionkach programu, a zdania zgadzają się z zapisami |
| 1. Próba | Strony tezy i pytania w makiecie: wzorzec, pismo, odstępy, schowane panele, jedna uwaga o pochodzeniu. Osobne warianty: rozmiar, krój, tło | Pokazuje cały kierunek najmniejszym kosztem | średni | właściciel odpowiedział na zadania z sekcji 9 i podjął decyzje 1–3 |
| 2. Zapis zasad | Zmiana D53 i `docs/THEME-READABLE-PL.md`, nowe kontrole, własny skill | Ustalenia nie rozmyją się przy kolejnych stronach | mały | kontrola wykrywa celowo wstawione błędy, a skill nie zgłasza gęstości jako wady |
| 3. Wspólne części | Nagłówek strony, skala sekcji, wiersz jako siatka, `KeyValue` z objaśnieniem, domyślne panele, plakietki | Usuwa powtarzalne błędy na wszystkich ekranach naraz | duży | wszystkie 15 stanów ma obrazki przed i po; strona zajmuje około 60% okna 1440x900 |
| 4. Odnośniki, tabele, ryciny | Odnośniki w zdaniach, wspólna lista, podpisy, porównanie jako jedna tabela, czytelna mapa | Dowód stoi przy zdaniu, którego dotyczy | duży | od każdej liczby w streszczeniu da się przejść do źródła, a napisy się nie zasłaniają |
| 5. Okno egui | Akapit z odnośnikami, potem sekcja, tabela, podpis, lista, podgląd. Strony: teza, pytanie, wynik, projekt, reszta | Program dostaje sprawdzony układ | duży | obrazki okna zgadzają się z makietą, klawiatura działa, właściciel przyjął bramkę G2 |
| 6. Dodatki | Jasna strona, uwagi na marginesie, wzory | Wygoda; nie warunkują reszty | średni | każdy dodatek przyjęty osobno na obrazkach |

Etapu 3 nie zaczynamy przed przyjęciem etapu 1. Inaczej ta sama praca może być zrobiona dwa razy.

## 11. Co się zmienia i czego nie sprawdzono

### Zmiany względem wcześniejszych ustaleń

| Wcześniej | Teraz |
|---|---|
| Kolumna 820 px, treść 13/20 (`docs/THEME-READABLE-PL.md`) | Na stronach 600 px i 17/26 do próby. 13/20 zostaje w panelach, listach i tabelach. |
| Odstępy tylko do 24 px | Dochodzi 32 px między sekcjami. |
| Neutralne szarości jako domyślne (D53) | Dwa równorzędne tła; domyślne wybiera właściciel. |
| Główne zalecenie: mniej fioletu (`docs/UI-PHOTOCRAFT-PL.md`) | Ograniczony akcent zostaje, ale najpierw układ. |
| Bramka G1 na gotowych obrazkach | Obrazki od nowa, z nowym układem dwóch stron. |

### Czego nie sprawdzono

- Żadnego czytelnika nie testowano. Kolejność według efektu to ocena ekspercka oparta na pomiarach.
- Oceniono nieruchome obrazki. Przewijania, fokusu, dymków i zmiany rozmiaru paneli nie widziano. Dolne części kilku stron znamy tylko z kodu.
- Zrzuty samego okna pokazują starszy wygląd. Łamanie wierszy w Inter jest policzone, nie obejrzane.
- Nie sprawdzono pisma szeryfowego w egui na ciemnym tle ani polskich znaków w proponowanych krojach.
- Przykład ma jedną tezę i dwa wyniki. Długie tytuły, szerokie tabele i dziesiątki odnośników mogą zepsuć ten układ.
- Wiele badań znamy ze streszczeń, a prace o długości wiersza dotyczą starych ekranów i angielskiego.
- Odstęp akapitów 16 px nie jest zgłaszany jako zgodny z poziomem AAA. Trzeba najpierw sprawdzić, jak WCAG go mierzy.

## Dodatek A. Ekran po ekranie

Na podstawie zrzutów makiety i jej źródeł.

| Ekran | Główny problem | Zmiana |
|---|---|---|
| Start | Największa jest uwaga o danych przykładowych, podana 5 razy. | Uwaga w jednej linii, najpierw to, co się zmieniło. |
| Teza | Osiem grup walczy o uwagę, dowody są na końcu. | Układ z sekcji 4, narzędzia w menu „More”. |
| Pytanie | 127 znaków w wierszu, odnośniki poza zdaniami. | Węższa kolumna, odnośniki w tekście, tabela i rycina. |
| Pomiary i ufność danych | Tytułem jest nazwa pliku. Podziałka ma wartości typu 0,4096, a próg nie jest na niej podpisany. | Tytuł mówi, co widać; okrągła podziałka i próg na osi. |
| Historia | Najnowszy krok jest ucięty na dole. | Najnowsze na górze. |
| Porównanie | Wiersze wersji nie są równo, „What differs” jest poza pierwszym widokiem. | Jedna tabela: pole, wersja 1, wersja 2; różnice najpierw. |
| Mapa | Napisy zasłaniają słowa „supports” i „disagrees with”. | Rozsunąć napisy, usunąć legendę z sześcioma takimi samymi kropkami. |
| Przegląd | Wybory wyglądają jak zwykłe słowa, przyciski zapisu są poniżej widoku. | Widoczne pola wyboru, pytanie blisko swoich odpowiedzi. |
| Kontrole | Wyniki ucięte w dwóch miejscach, środek nadal pokazuje tezę. | Lista kontroli na środku, słowo wyniku nigdy nie ucinane. |
| Projekt | Pięć fioletowych tytułów decyzji o tej samej wadze. | Jedna decyzja na początku, reszta jako lista. |
| Lab | Nazwa strony i nazwy projektów mają ten sam rozmiar. | Wspólna skala nagłówków. |
| Wyszukiwanie | Każdy wynik zajmuje 3–4 wiersze, 17 oznaczeń pochodzenia. | Wiersz dwupiętrowy: nazwa i opis; pochodzenie raz. |
| Repozytorium | 10 z 13 wierszy mówi „title not in the fixtures”. | Jedna uwaga nad listą. |
| Pomoc | 11 linii i nierówny początek definicji. | Lista z dwiema stałymi kolumnami, bez linii. |

## Dodatek B. Dwa tła na jednym układzie

Fioletowe wartości policzyliśmy tak, aby miały niemal tę samą jasność co neutralne (odcień 250°, nasycenie 13%). To punkt wyjścia do obrazka, a nie gotowy motyw. W fioletowym zestawie użyto dotychczasowych kolorów tekstu.

| Warstwa | Neutralne | Fioletowe | Kontrast do warstwy niżej (oba zestawy) |
|---|---|---|---|
| `chrome` | `#121212` | `#121116` | – |
| `panel` | `#1e1e1e` | `#1f1d26` | 1,12 i 1,13 |
| `raised` | `#282828` | `#292732` | 1,13 i 1,13 |
| `overlay` | `#323232` | `#33303f` | 1,15 i 1,14 |

Na fioletowym `panel` główny tekst ma kontrast 13,4:1, zwykły 10,5:1, a przygaszony 6,9:1. Dla linku jest to 8,0:1. Próg 1,12 między warstwami to nasza reguła, nie wynik badania.
