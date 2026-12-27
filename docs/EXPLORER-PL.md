# Drzewo labu, panel Details i strony zamiast okienek

**Stan: plan** · zrobione: część pierwsza w makiecie v2, a w oknie labu drzewo „By topic” i „Files”, panel Details dla zaznaczonej rzeczy, strony labu i projektu, krótkie nazwy i streszczenia; zostało: wiersze Details i Files jak w makiecie (#59) oraz to, co z §11 nie weszło.

Propozycja z 2026-12-19, przyjęta tego samego dnia (O31–O33). Opisy „dziś” w §2 i dalej są z tego dnia. Jak okno działa teraz: [UX.md](UX.md).

**Makieta:** otwórz `design/mockup/workbench.html#scenario=lab&step=1`. Pięć kroków pokazuje lab, projekt, dymek z pełną treścią, pliki i brakujący folder.

**Wcześniejszy szkic do klikania:** [`design/sketches/explorer.html`](../design/sketches/explorer.html). Otwórz plik w przeglądarce. Poszczególne stany otwiera końcówka adresu: `#project`, `#lab`, `#claim`, `#files`, `#missing`, `#csv`, `#add`, `#parts`.

Punktem wyjścia są uwagi właściciela: projekty powinny być drzewem i się rozwijać, po prawej brakuje inspektora, a wzorem jest Solution Explorer z plikami i referencjami.

## 1. W skrócie

1. **Jedno drzewo: lab → projekt → grupa → rzecz.** Projekt rozwija się w miejscu i ma najwyżej 4 poziomy.
2. **Dwa widoki tego samego drzewa.** „By topic” układa rzeczy według sensu, „Files” pokazuje prawdziwe pliki i to, co PULSE z nich czyta.
3. **Węzeł „Folders and references”** odpowiada References z VS. Pokazuje, z czego projekt korzysta i czy to się znalazło.
4. **Panel Details po prawej działa dla każdego węzła,** także dla projektu, folderu, eksperymentu i pliku. Zawsze ma ten sam układ.
5. **Okienka stają się stronami.** Z 18 okienek prototypu jako okienko zostaje jedno: paleta poleceń.

## 2. Co jest dziś

| Miejsce | Stan |
|---|---|
| Prototyp (zrzuty właściciela) | Projekty to płaska lista. Zawartość wybranego projektu leży w osobnej sekcji i miesza rzeczy (C-017), strony („Data explorer”) i akcje („Open CSV”). |
| Makieta v2, lewy pasek | Drzewo jednego projektu („Study SEED”). SYNAPSE to zwykły wiersz na końcu. Labu nie ma. |
| Makieta v2, panel Details | Panel istnieje, ale zna tylko 8 obiektów: tezę, 2 wyniki, 2 przebiegi, zbiór danych, punkt i hipotezę. Nie zna projektu, folderu, eksperymentu ani pytania. |
| Prawdziwe okno, widok badań | Lista z wcięciem 9 px na poziom, bez rozwijania (`ui/src/solution/board.rs`, `browser`). Dokumenty i eksperymenty leżą pod nią jako osobne płaskie listy. |

Rdzeń ma za to prawie wszystko, czego potrzebuje drzewo (`src/solution/manifest.rs`):

| W VS | W PULSE | Dane |
|---|---|---|
| Solution | Plik labu `*.solution.json` i jego węzeł `entry` | jest |
| Solution folder | Węzeł `Kind::Group`, dowolnie zagnieżdżany | jest |
| Project | Węzeł `Kind::Research` | jest |
| References / Dependencies | `Binding` z rolą `Main`, `Records`, `Code`, `Data` albo **`Reference`** | jest |
| Zepsuta referencja | Lista `unavailable` z powodem | jest |
| „Kto tego używa” | `Manifest::uses` | jest |
| Add → New Project | Setup: dodaje badanie, grupę, repozytorium, folder i eksperyment | jest |

## 3. Drzewo

```
SEED + SYNAPSE                       [+] [pokaż otwartą stronę] [zwiń]
2 projects · 2 folders found
[ By topic | Files ]   [ Filter this tree ]

▾ SEED                                              ◆ 5
   ▾ Questions
        Change the answer?        Q-grid
        Hypothesis H-03           not written down
   ▾ Claims
        Within 0.2% of exp(s)     C-017 v2            ◆
   ▾ Experiments
      ▸ Grid comparison           seed-grid
   ▾ Data
      ▾ seed.csv                  D-031 · 17 points
           Coarse grid            9 points
           Fine grid              17 points           ▲ 1
   ▸ Results                                          ◆
   ▾ Folders and references
        seed-data                 main folder, data
▸ SYNAPSE                                           ▲ 1

▸ Other repositories on this computer · 2
```

**Zmiany:**

| Nr | Zmiana | Skąd | Dane | Prio |
|---|---|---|---|---|
| D1 | Nazwa labu jest nagłówkiem, nie poziomem drzewa. Kliknięcie otwiera przegląd labu. | Oszczędza poziom | jest | P1 |
| D2 | Projekt rozwija się w miejscu. Kilka projektów może być otwartych naraz. | Uwaga właściciela | jest | P1 |
| D3 | Najwyżej 4 poziomy. Grupy projektów (`Kind::Group`) dodają poziom tylko wtedy, gdy ktoś je założył. | VS Code: unikać głębokiego zagnieżdżania | jest | P1 |
| D4 | Grupy w kolejności badania: pytania, tezy, eksperymenty, dane, wyniki, foldery. Pustej grupy nie widać. | RESEARCH-MODEL-PL §1 | jest | P1 |
| D5 | Wiersz to zawsze **rzecz**. Mapa, historia i porównanie wychodzą z drzewa i są otwierane z tezy. Akcje są pod „+” i w menu. | VS Code: elementy drzewa to nie przyciski | – | P1 |
| D6 | Najpierw krótka nazwa, potem szary kod. Gdy brakuje miejsca, ucinany jest kod, nie nazwa. | PLAIN-LANGUAGE-PL §4.2 | patrz E3 | P1 |
| D6a | Po najechaniu myszą albo wejściu klawiszem otwiera się dymek: rodzaj, nazwa, kod, jedno proste zdanie, powód znaku i dokładne słowa z pliku. Dymek zostaje, gdy najedzie się na niego myszą. Esc go zamyka. | Właściciel, O33 | patrz E3 | P1 |
| D7 | Jeden znak w wierszu: `!` folderu nie ma, `◆` wymaga decyzji, `▲` ponad limit, `●` zmienione od wizyty. Pierwszy pasujący wygrywa. Zwinięty wiersz pokazuje znak tego, co ma w środku. **Nie ma znaku zielonego.** Znaki są objaśnione pod drzewem, w dymku i w Help. | WORKBENCH-LAB-PL §5 | wyliczalne | P1 |
| D8 | Przełącznik „By topic / Files”. | VS: Switch Views (widok Solution i Folder) | jest | P1 |
| D9 | „Files” pokazuje też pliki, których PULSE nie używa, z dopiskiem „not used”. | Nic nie jest ukryte | jest | P2 |
| D10 | Filtr drzewa. | VS: pole wyszukiwania nad drzewem | – | P2 |
| D11 | Przyciski „pokaż otwartą stronę w drzewie” i „zwiń wszystko”. | VS: Sync with Active Document, Collapse All | – | P2 |
| D12 | Klawisze: ← → zwija i rozwija, ↑ ↓ Home End chodzi, Enter otwiera, litery szukają po nazwie. | W3C, wzorzec tree view | – | P1 |
| D13 | Kliknięcie otwiera kartę podglądu (kursywa), dwuklik ją przypina. | VS: Preview Selected Items; VS Code | – | P2 |
| D14 | „Show only this project” w menu projektu. Zakres widać w polu szukania i na pasku stanu. | Dwa projekty mają te same numery, patrz niżej | jest | P2 |
| D15 | „History of this claim” przechodzi z lewego paska do tezy. Drzewo dostaje całą wysokość. | Dziś dolne panele zajmują prawie połowę paska | – | P1 |
| D16 | „Other repositories” zbiera repozytoria spoza labu i zastępuje osobną ikonę „Repository”. | Zależy od O23 | jest | P2 |

**Dlaczego projekt musi być widoczny zawsze:** SEED i SYNAPSE mają po swojej tezie C-017, swoim zbiorze D-031 i swoim punkcie S013. To różne rzeczy o tych samych numerach. Bez nazwy projektu obok numeru łatwo je pomylić.

## 4. Folders and references

Każdy wiersz odpowiada na trzy pytania: po co projekt to ma, czy się znalazło i kto jeszcze z tego korzysta.

| Rola w pliku labu | Napis | Przykład |
|---|---|---|
| `main` | main folder | zapisy i dokumenty projektu |
| `records` | more records | dodatkowe zapisy |
| `data` | data | pomiary |
| `code` | code | skrypty analizy |
| `reference` | reference | cudze dane, artykuły, wzorce |

| Nr | Zmiana | Dane | Prio |
|---|---|---|---|
| R1 | Jeden wiersz na folder, role po przecinku. SEED używa jednego folderu w dwóch rolach: „main folder, data”. | jest | P1 |
| R2 | Brak folderu: `!` przy folderze **i** przy projekcie, szare to, czego nie da się odczytać, oraz jedno zdanie „Nothing was deleted” z przyciskiem „Find the folder…”. | jest | P1 |
| R3 | Przy braku folderu widać dalej pytanie i metodę, bo są w pliku labu. Tezy nie widać, bo jej treść leży w brakującym folderze. | jest | P1 |
| R4 | „Also used by”: inne projekty korzystające z tego samego folderu. | wyliczalne | P2 |
| R5 | Odnośniki do źródeł w sieci (DOI, adres), z datą sprawdzenia. Wzór: RO-Crate opisuje zasoby sieciowe obok plików. | **nowy zapis** | P3 |

## 5. Panel Details

Panel ma zawsze pięć bloków w tej samej kolejności. Blok bez treści znika.

1. Co to jest (rodzaj, projekt, nazwa, jedno zdanie).
2. Stan.
3. At a glance: najwyżej 4 wiersze.
4. Links: co z czym się łączy. Kliknięcie przenosi także zaznaczenie w drzewie.
5. Where this comes from, a pod nim akcje.

| Nr | Węzeł | Co pokazuje | Dane | Prio |
|---|---|---|---|---|
| S1 | Lab | projekty, znalezione foldery, plik labu | jest | P1 |
| S2 | Projekt | pytanie, ile decyzji i braków, sprawdzenia, dane, foldery | jest | P1 |
| S3 | Folder | rola, miejsce na dysku, czy jest, kto używa, co przestaje działać | jest | P1 |
| S4 | Eksperyment | metoda, reguła i limit, dane, pytanie, przebiegi | jest | P1 |
| S5 | Pytanie | treść, kto je zadaje, czy ma odpowiedź | jest | P2 |
| S6 | Siatka | liczba punktów, największa różnica, limit | jest | P2 |
| S7 | Plik | co PULSE z niego czyta, odcisk, czy zgodny z opisem | jest | P2 |
| S8 | Grupa („Claims”) | spis zawartości i zdanie, że to nie jest folder na dysku | – | P3 |
| S9 | Komórka w podglądzie CSV | co jest źle i co zrobić | nowe | P3 |

Details **streszcza**, strona pokazuje całość. Panel nie powtarza treści strony słowo w słowo, poza nazwą.

## 6. Okienka

Reguła: okienko tylko wtedy, gdy program nie może iść dalej bez odpowiedzi. Strona, gdy potrzebne jest to, co okienko by zasłoniło. Tak radzą Nielsen Norman Group i Smashing Magazine (§9).

| Okienko prototypu | Co się z nim dzieje |
|---|---|
| `project` (zrzut SEED-G) | Strona **SEED overview** i panel Details |
| `csv` (zrzut Open numeric CSV) | Na stronie pomiarów: **What is in this file?** (§7) |
| `labs` | Strona **Lab overview** |
| `settings`, `help` | Strony |
| `add`, `editplan`, `ask` | Formularz na stronie projektu albo tezy, obok tego, czego dotyczy |
| `changes` | Istniejący widok **What changed** |
| `palette` | Zostaje okienkiem |
| `widgets` | Poza tą propozycją. Prawdziwy odpowiednik jest w Setup („Edit dashboard”) |
| `probe`, `connect`, `job`, `attach`, `skill`, `disabled`, `reset` | Znikają. Opisują agentów, LINKZ i dane demo, których PULSE nie ma (O7) |

Z makiety v2 zniknęło pięć resztek prototypu: `job`, `probe`, `connect`, `disabled` i `csv`.

**Strona projektu** odpowiada po kolei na pytania czytelnika: jakie jest pytanie, co się twierdzi, co wymaga decyzji, jak to sprawdzono, z czego projekt się składa.

| Przycisk na zrzucie SEED-G | W propozycji |
|---|---|
| Queue verification | „Check again”. PULSE liczy sprawdzenia lokalnie. |
| Edit plan | „Edit question and method…”. Setup już to umie i zapisuje **nowy** plik labu. |
| Linked probes | „Links” w Details: tylko powiązania, które są zapisane |
| Tasks, + New task, Dev | Znikają (O7) |

## 7. Look at a CSV file

**Zastąpione 2026-12-19 (O34 → O35).** Właściciel: CSV to jeden z wielu formatów, a badanie samo powinno określać format danych. Nowy projekt jest w [DATA-TYPES-PL.md](DATA-TYPES-PL.md). Ustalenia C2–C6 zostają w mocy dla podglądu pliku, który nie ma opisu.

PULSE ma dwie różne potrzeby, które prototyp łączy:

- **Dodać dane do projektu.** To jest „Experiment in SEED…”: plik CSV i plik z opisem muszą już leżeć w folderze danych. Setup to umie.
- **Tylko spojrzeć na plik.** To jest strona CSV. Rdzeń jej nie ma, to nowa funkcja (E4).

| Nr | Zmiana | Prio |
|---|---|---|
| C1 | Strona zamiast okienka. Pierwsze zdanie: „You are only looking. Nothing is saved, and no project changes.” | P2 |
| C2 | Trzy ustawienia z tym, co PULSE wykrył: znak między kolumnami, znak dziesiętny, pierwsza linia. Każde można zmienić. | P2 |
| C3 | Tabela pokazuje obok siebie zapis z pliku i liczbę, którą PULSE odczytał: `0,0100` → `0.01`. | P2 |
| C4 | Błąd stoi przy komórce i mówi, co jest nie tak. PULSE nie zgaduje wartości i nie zmienia pliku. | P2 |
| C5 | Wykres z dobrych wierszy. Pominięty wiersz jest zaznaczony, a linia się w tym miejscu przerywa. | P2 |
| C6 | Gdy przecinek może być i znakiem dziesiętnym, i znakiem między kolumnami, PULSE pokazuje oba odczyty i pyta. | P2 |

Powód jest praktyczny: polski Excel zapisuje CSV ze średnikami i przecinkiem dziesiętnym. Prototyp odrzuca taki plik w całości jednym zdaniem i nie mówi, gdzie jest kłopot.

## 8. Dodawanie i menu

| Nr | Zmiana | Dane | Prio |
|---|---|---|---|
| M1 | „+” w nagłówku drzewa: projekt, eksperyment, folder lub referencja, grupa, a osobno „Look at a CSV file… (not saved)”. | jest (Setup) | P2 |
| M2 | Pod menu stoi zdanie: „New items go into a new lab file. Your research files are not changed.” Zgadza się to z rdzeniem: `create` nigdy nie nadpisuje pliku. | jest | P2 |
| M3 | Menu projektu: otwórz przegląd, tylko ten projekt, pokaż pliki, edytuj pytanie i metodę. | jest | P2 |
| M4 | Menu tezy: otwórz, historia, mapa powiązań, gdzie jest użyta, poproś o sprawdzenie. | jest | P2 |
| M5 | Najwyżej 3 przyciski widoczne w samym wierszu, reszta w menu. | – | P3 |

## 9. Źródła

**Przeczytane strony:**

- [Solution Explorer, Microsoft Learn](https://learn.microsoft.com/en-us/visualstudio/ide/use-solution-explorer): Switch Views, Sync with Active Document, Collapse All, Show All Files, Preview Selected Items, filtr zmian.
- [Properties window, Microsoft Learn](https://learn.microsoft.com/en-us/visualstudio/ide/reference/properties-window): F4, właściwości zaznaczonego obiektu, szare pola tylko do odczytu.
- [Managing references, Microsoft Learn](https://learn.microsoft.com/en-us/visualstudio/ide/managing-references-in-a-project): węzeł References albo Dependencies, referencje między projektami.
- [Views, VS Code UX Guidelines](https://code.visualstudio.com/api/ux-guidelines/views): bez głębokiego zagnieżdżania, bez elementów drzewa w roli przycisków, do trzech akcji w wierszu.
- [Tree View Pattern, W3C](https://www.w3.org/WAI/ARIA/apg/patterns/treeview/): klawisze i szukanie po literach.
- [Project Explorer, OriginLab](https://docs.originlab.com/origin-help/project-explorer/): drzewo folderów, zawartość i podgląd po najechaniu, komentarz do folderu.
- [Lab Notebook, openBIS](https://openbis.readthedocs.io/en/20.10.0-11/user-documentation/general-users/lab-notebook.html): przestrzeń, projekt, eksperyment jako konkretne pytanie, kroki połączone jako rodzic i dziecko.
- [Modal and Nonmodal Dialogs, NN/g](https://www.nngroup.com/articles/modal-nonmodal-dialog/) oraz [Modal vs. Separate Page, Smashing Magazine](https://www.smashingmagazine.com/2026/03/modal-separate-page-ux-decision-tree/).
- [Text/CSV, Power Query](https://learn.microsoft.com/en-us/power-query/connectors/text-csv): podgląd z wyborem separatora i wykrywaniem typów.
- [Data Entities, RO-Crate 1.1](https://www.researchobject.org/ro-crate/specification/1.1/data-entities.html): pliki, foldery i zasoby sieciowe w jednym opisie.

**Czego źródła nie potwierdzają:**

- Strona o Solution Explorerze nie opisuje ikon stanu plików. Strona o referencjach nie opisuje wyglądu zepsutej referencji. Znaki z D7 i R2 są więc naszym projektem, a nie kopią VS.
- Strona Power Query nie mówi nic o znaku dziesiętnym. Ustawienie C2 wynika z potrzeby polskiego użytkownika, nie ze wzorca.
- Nie znaleziono badania, które podaje właściwą liczbę poziomów drzewa. „4” to nasz wybór w duchu zalecenia VS Code. Sprawdzi go dopiero test z człowiekiem.

## 10. Decyzje właściciela

Wpisane do [OWNER-DECISIONS.md](OWNER-DECISIONS.md) jako O31–O34.

| Nr | Pytanie | Decyzja z 2026-12-19 |
|---|---|---|
| E1 = O31 | Drzewo labu, Details dla każdego węzła i strony zamiast okienek (§3–§6)? | **Tak** |
| E2 = O32 | Słowo „Project” zamiast „Study”? | **„Project”**, czyli projekt badawczy. Oba słowa znaczą to samo. |
| E3 = O33 | Krótkie nazwy rzeczy („Within 0.2% of exp(s)”)? Pliki ich dziś nie mają. Szkic używa przykładowych. | **Tak, a po najechaniu dokładnie co to jest i streszczenie zrozumiałe dla każdego.** Oba pola są nieobowiązkowe. Bez nich drzewo pokazuje początek pełnej treści. To zmiana formatu: plik labu odrzuca nieznane pola. |
| E4 = O34 | Strona „Look at a CSV file”? To nowa funkcja poza zapisem badań. | **Inaczej:** typ danych opisuje samo badanie (O35) |

## 11. Kolejność

1. **Zrobione 2026-12-19. Makieta v2, część pierwsza:** D1–D8, D12, D15, R1–R3, S1–S4, strony projektu i labu, bez pięciu okienek prototypu. Przy okazji weszły D9 (pliki nieużywane), S5, S6 i S7.
2. **Zrobione 2026-12-19. Test czytelnika:** 6 z 7 dobrych odpowiedzi, wynik w PLAIN-LANGUAGE-PL §8. Pytania o drzewo stały poza progiem, żeby wynik dał się porównać z poprzednimi.
3. **Makieta v2, część druga:** pozostałe P2, czyli filtr drzewa, „pokaż otwartą stronę”, karta podglądu, menu i „+”, „Show only this project”.
4. **Prawdziwe okno:** projekcja drzewa w `src/solution/`, potem lewy pasek zamiast `browser` w `board.rs`, potem Details.

## 12. Poprawki do wcześniejszej wypowiedzi

Pierwszy opis tego pomysłu (rozmowa z 19.12) zawierał błędy. Obowiązuje ten dokument.

- Drzewo miało 6 poziomów. Teraz ma 4.
- „2 z 2 znalezione” stało przy SEED. To liczba dla całego labu, SEED ma jeden folder w dwóch rolach.
- „Edit plan wypada” było nieprawdą. Setup umie zmienić pytanie i metodę.
- Podpowiedź `0,2` w okienku CSV nie jest błędem. To dwie kolumny: x = 0, y = 2. Prawdziwy kłopot opisuje §7.
