# Układ okna PULSE a dobre praktyki

**Stan: plan** · zrobione: poprawki 1–9 w makiecie (§6), narzędzia układu i strona tezy w oknie (§7); zostało: pozostałe strony (#75).

Analiza z 26 grudnia 2026, na makiecie po zmianie kolumny na 712 px; §1–§4 opisują stan z tego dnia. Reguły, które dziś obowiązują: decyzja D55 i [THEME.md](THEME.md#layout-rules). To uzupełnienie [UX-RESEARCH-PL.md](UX-RESEARCH-PL.md): tam jest typografia i wzorzec dokumentu, tu tylko układ i narzędzia do niego w egui.

## 1. Wniosek

Sam dokument na środku jest zgodny z dobrymi praktykami. Czytanie utrudnia dziś głównie to, co stoi wokół niego: rama ma za dużo tekstu, kontrolki nie mają wspólnych wysokości, a w szerokim oknie miejsce obok tekstu jest puste.

W egui brakuje pięciu małych narzędzi (rozdział 4). Najlepiej dopisać je do własnych części w `ui/src/solution/look/`. Biblioteka układu nie jest na razie potrzebna; próba pokazała, którą wziąć, gdyby stała się potrzebna.

## 2. Jak mierzono

- Dwanaście stron makiety narysowanych bez okna na pulpicie, w 1440×900, 1920×1020 i 1100×800. Skrypt odczytał położenie tekstu, stopnie pisma, wysokości przycisków i rozmiar celów kliknięcia.
- Cztery strony (Start, projekt, teza, problem) obejrzane w pełnej wielkości 1920.
- Liczby dotyczą makiety. Prawdziwego okna nie mierzono.
- Nikt poza autorami nie wykonywał na tych stronach zadań, więc to porównanie z wytycznymi, a nie test z użytkownikami.

## 3. Porównanie

### Co jest dobrze

- Teksty dokumentu mają jedną lewą krawędź: 533 px w oknie 1440 na stronach tezy, pytania, wyniku i porównania.
- Wiersz ma najwyżej 90 liter, a kolumna 712 px mieści się w zakresie 600–900 px, który Quarto podaje jako typowy dla tekstu.
- Poniżej 1200 px zostaje jeden panel boczny, a tekst nadal ma 646 px.

### Co poprawić, od najważniejszego

| Nr | Co widać | Pomiar | Praktyka | Najmniejsza poprawka |
|---|---|---|---|---|
| 1 | Rama mówi głośniej niż strona | Teza w 1440: 89 z 124 kawałków tekstu na ekranie leży poza stroną. Nazwa labu stoi w oknie 3 razy, a `S013` na stronie problemu 11 razy | Pasek stanu VS Code: mało pozycji, krótkie napisy | W pasku stanu zostawić otwartą rzecz i stan folderów; liczniki zostają przy kartach dolnego panelu |
| 2 | Puste boki w szerokim oknie | 1920: 409 px pustego z lewej i 419 px z prawej strony tekstu, a odnośniki są dopiero na końcu strony (2,4–2,9 ekranu w 1440) | Panel pomocniczy obok treści (Android), przypisy na marginesie (Distill, Quarto) | Od 1200 px szerokości strony odnośniki i uwagi w kolumnie 280 px obok tekstu |
| 3 | Kontrolki bez wspólnej wysokości | Siedem wysokości przycisków: 20, 28, 34, 36, 38, 44, 48 px (część z 44 i 48 to wiersze listy) | Jedna skala rozmiarów | Trzy wysokości: 28 w gęstych miejscach, 36 na stronie, 44 dla wiersza listy |
| 4 | Za małe cele | Ikony 23×22 i 17×18, żarówka 20×20, nagłówki paneli 22, pozycje paska stanu 21 px | WCAG 2.5.8: co najmniej 24×24 px albo odpowiedni odstęp | Pole kliknięcia co najmniej 24×24; sama ikona może zostać mniejsza |
| 5 | Główna czynność nie wyróżnia się | Start: „Continue where you left off” stoi cicho z prawej. Projekt: jedna decyzja to wielki przycisk z całym zdaniem, a pozostałe są wierszami | Hierarchia: najważniejsze największe albo najbardziej kontrastowe | Na każdej stronie jeden główny przycisk z krótkim czasownikiem; decyzje jako jednakowe wiersze |
| 6 | Jeden kolor i kształt w kilku rolach | Fiolet oznacza główny przycisk, przełącznik, zaznaczenie i odnośnik; na stronie problemu trzy kontrolki obok siebie mają trzy style | Podobny wygląd znaczy podobne działanie | Wypełniony fiolet tylko dla głównego przycisku; przełącznik szary ze znakiem włączenia |
| 7 | Wykres nie trzyma krawędzi | Strona problemu w 1920: oś zaczyna się około 110 px od krawędzi tekstu, napisy rosną razem z obrazkiem | Wspólna krawędź, stałe stopnie pisma | Napisy osi od krawędzi kolumny; powiększa się rysunek, a nie pismo |
| 8 | Dwie lewe osie | 1920: okruszki od 380 px, tekst od 773 px | Wspólna krawędź porządkuje stronę | Okruszki wyrównać do kolumny tekstu |
| 9 | Drobne różnice | Teza w 1440 ma w całym oknie siedem stopni pisma (11, 12, 13, 15, 17, 20, 24); lab zaczyna się 5 px dalej niż inne strony | Mniej stopni, stałe miejsce na pasek przewijania | Połączyć 11 z 12 i 15 z 17; zarezerwować miejsce na pasek |

Punkt 2 narysowano na próbę dla tezy, pytania i wyniku w 1920. Odnośniki widać od razu obok podsumowania, a tekst zostaje przy 712 px. Do dopracowania: numer rozdziału „References” na marginesie jest mylący, bo stoi obok rozdziału 1. W oknie 1440 z panelem bocznym strona ma 1060 px, więc kolumna obok się nie mieści i odnośniki zostają na końcu.

## 4. Narzędzia układu w egui

### Co już jest

- `look/columns.rs` dzieli szerokość na udziały i ustawia kolumny pod sobą, gdy robi się ciasno.
- `look/table.rs` mierzy treść przed rysowaniem i z tego liczy szerokości kolumn.
- `look/stack.rs` trzyma marginesy, ale jako własne liczby (18, 23, 20, 6, 5, 9, 3), poza skalą 4/8/12/16/24.

### Czego brakuje

| Narzędzie | Dlaczego | Jak |
|---|---|---|
| Odstępy i wysokości kontrolek w motywie | Dziś w `look/` jest 286 stałych liczbowych; motyw nie może zmienić układu | Pola w `Theme`; `stack.rs` i przyciski czytają je stamtąd |
| Rząd „tekst z lewej, przyciski z prawej” z zawijaniem | `egui::Sides` nie przenosi przycisków do nowego wiersza; `page_title.rs` ma na to sztywne 700 i 340 px | Zmierzyć obie strony i dopiero wtedy wybrać jeden albo dwa wiersze |
| Kolumna o stałej albo największej szerokości | `columns.rs` zna tylko udziały, więc nie zrobi strony „712 px + 280 px” | Dodać `Fixed` i `AtMost` do `Width` |
| Komórka tabeli, która się zawija | `table.rs` skraca długi tekst | Wysokość wiersza z najwyższej komórki |
| Kontrola układu w testach | Nikt nie pilnuje wysokości, krawędzi i małych celów | Test na narysowanych stronach: dozwolone wysokości, cel co najmniej 24 px, jedna krawędź |

### Próba bibliotek

Osobny mały program z egui 0.38.1 ułożył trzy przypadki z naszych stron (rząd z przyciskami, tabela, tekst z kolumną obok) w szerokościach 1100, 712 i 300 px.

| Sposób | Wynik | Ocena |
|---|---|---|
| `egui_taffy` 0.17 | Układ poprawny dopiero po wyłączeniu zawijania tekstu; bez tego litery stoją jedna pod drugą. Przy jednym przebiegu układ ustala się po 1–2 klatkach, przy dwóch zwykle od razu. W 300 px tabela wychodzi poza szerokość | Nie teraz |
| `taffy` 0.15 z własnym pomiarem tekstu | Układ dobry od pierwszej klatki i od razu po zmianie szerokości; 70–250 µs na klatkę bez pamięci podręcznej; dwie dodatkowe paczki | Zapas, gdy potrzebne będą układy zagnieżdżone |
| `egui_flex` 0.10 | Zbudował się, ale nie był mierzony. Według jego opisu nie ma zwężania elementów ani największej szerokości, a obu potrzebujemy | Nie |
| Własne części | Tabela już działa tą samą metodą: najpierw pomiar, potem rysowanie | Zalecane |

W próbie z `taffy` tekst był tylko rysowany. Klikalnych części, fokusu i czytnika ekranu nie sprawdzono.

## 5. Proponowana kolejność

1. Makieta: punkty 1–9 z rozdziału 3 i kontrola wysokości, celów i krawędzi w testach makiety.
2. Okno: pola odstępów i wysokości w motywie, potem rząd z zawijaniem, kolumny stałe i zawijana komórka, każde z własnym testem.
3. Okno: strona tezy na tych narzędziach, dalej według [THEME-READABLE-PL.md](THEME-READABLE-PL.md), rozdział 6.

## 6. Stan makiety po poprawkach (26 grudnia 2026)

Wszystkie dziewięć punktów z rozdziału 3 jest wprowadzonych w makiecie. `tools/mockup_measure.py` mierzy narysowane strony według decyzji D55: przed poprawkami zgłaszał 1348 przypadków, teraz 0 (12 stron w trzech rozmiarach okna).

| Punkt | Co zrobiono |
|---|---|
| 1 | Pasek stanu ma otwartą rzecz i foldery; liczby i wynik sprawdzeń są w podpowiedziach kart dolnego panelu. Panele boczne nadal są pełne, więc punkt jest zrobiony częściowo |
| 2 | Od 1200 px szerokości strony odnośniki i uwagi stoją obok tekstu (część `Aside`) |
| 3, 4 | Wysokości 28, 36 i 44 px; cele co najmniej 24×24, także punkty wykresu i słowa na mapie |
| 5 | Jeden główny przycisk na stronie: „Continue where you left off”, „Judge”, „Decide the first one” |
| 6 | Przełączniki i drugie przyciski szare, wybrana część jaśniejsza i podkreślona |
| 7 | Wykres rysowany w pikselach ekranu: napisy zawsze 12 px, oś od krawędzi tekstu |
| 8 | Okruszki zaczynają się nad tekstem; przy szerokiej stronie wszystkie dokumenty mają tę samą krawędź |
| 9 | Pięć stopni pisma (12, 13, 17, 20, 24) i stałe miejsce na pasek przewijania |

Czego nie sprawdzono: czytnika ekranu, prawdziwego przeciągania okna i pracy użytkowników na zadaniach. Wiersze „On this page” w makiecie nadal nie przewijają strony.

## 7. Stan okna (27 grudnia 2026)

Pięć brakujących narzędzi z rozdziału 4 jest w programie. Tabela w rozdziale 4 opisuje stan sprzed tych prac.

| Narzędzie | Gdzie | Uwagi |
|---|---|---|
| Odstępy i wysokości w motywie | grupy `controls`, `stack`, `page` w `ui/src/theme.rs`; wartości w `ui/themes/readable.json` | Panele i paski biorą mniejsze wysokości same, przez `look::dense` |
| Rząd z zawijaniem | `look/bar.rs`; używa go `page_title.rs` | Mierzy obie strony w tej samej klatce, więc nic nie skacze |
| Kolumny o stałej szerokości, odnośniki obok tekstu | `look/columns.rs` (`Fixed`, `AtMost`), `document_with_end` w `look/document.rs` | Od 1200 px szerokości strony |
| Komórka, która się zawija | `look/table.rs`, `look/document/table.rs` | Tabela, która się mieści, wygląda jak dawniej |
| Kontrola układu | `look/layout_rules.rs` | Działa w zwykłych testach; całe okno i strona tezy mają zapisany limit naruszeń |

Strona tezy (`board/claim_page*`) jest dokumentem zbudowanym z zapisów projektu. Czego w zapisach nie ma, o tym strona mówi wprost albo milczy.

## 8. Źródła

- Windows, odstępy: <https://learn.microsoft.com/windows/apps/design/basics/content-basics>
- VS Code, pasek stanu i panele: <https://code.visualstudio.com/api/ux-guidelines/status-bar>, <https://code.visualstudio.com/api/ux-guidelines/panel>
- Android, układy z panelem pomocniczym: <https://developer.android.com/develop/adaptive-apps/guides/canonical-layouts>
- Distill, przypisy i margines: <https://distill.pub/guide>
- Quarto, szerokości strony: <https://quarto.org/docs/output-formats/page-layout>
- WCAG 2.2, rozmiar celu: <https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html>
- NN/g, hierarchia i bliskość: <https://www.nngroup.com/articles/visual-hierarchy-ux-definition/>, <https://www.nngroup.com/articles/gestalt-proximity/>
- egui_taffy: <https://docs.rs/egui_taffy/latest/egui_taffy/>

Progi 28/36/44 px, 280 px i 1200 px są naszą propozycją, a nie liczbami z tych źródeł.
