# Szkielet okna: konteksty, miejsca, panele i połączenia

**Stan: aktualny** · sprawdzony z kodem 2026-12-27

Szkielet działa w makiecie v2 (`design/mockup/workbench.html`), a ramę, panele i strony ma też okno labu w programie. §1–§9 opisują makietę, §10 to, co z tego jest w oknie.

**Po co:** interfejs będzie się jeszcze długo zmieniał. Dlatego każda rzecz, którą łatwo zmienić, jest zapisana **w jednym miejscu**, a narzędzie pilnuje, czy reszta się z nią zgadza. Makieta ma przy tym taki podział na części, jaki później dostanie kod w Rust (§9).

**Gdzie to jest:** folder [`design/mockup/workbench`](../design/mockup/workbench). Spis paneli, stron, rodzajów i połączeń: [`framework.json`](../design/mockup/workbench/framework.json).

**Plik `workbench.html` jest gotowym wydrukiem.** Składa go program z ponad stu małych plików. Dlatego w środku widać wszystko naraz. Zmienia się małe pliki, a nie ten jeden.

**Jak to zobaczyć:** otwórz `design/mockup/workbench.html`.
- Ctrl+P, potem „How the window is built”: strona z całym szkieletem. Rysuje się z tego samego pliku.
- Alt+F: każda część okna pokazuje swoją nazwę i to, za czym podąża.
- Alt+S, potem S-I: krótki pokaz z opisem po polsku.

## 1. W skrócie

1. **Pięć kontekstów, jeden w drugim:** program → lab → projekt → strona → zaznaczenie.
2. **Osiem miejsc w oknie.** Panel mówi, w którym miejscu mieszka. Nikt inny tego nie wie.
3. **Stronę wybiera rodzaj rzeczy**, a nie jej kod. Nowa teza nie wymaga nowej strony.
4. **Ty i AI używacie tych samych działań.** Każdy zapis mówi, kto go zrobił.
5. **Każda część zna tylko to, co dostała.** Widget nie wie, w którym panelu stoi. Panel nie wie, gdzie w oknie mieszka.
6. **Kontekst zmienia tylko komenda.** Żaden widok nie robi tego sam.
7. **Sprawdzanie jest automatyczne.** Jeśli część sięgnie po coś, czego nie zadeklarowała, `tools/mockup.py check` to zgłosi.

## 2. Konteksty

Kontekst odpowiada na pytanie „czego to dotyczy i jak długo żyje”.

| Kontekst | Co w nim jest | Ile ich jest | Do kiedy żyje | Gdzie się zapisuje |
|---|---|---|---|---|
| **App** (program) | otwarte panele, wyszukiwarka, okienka, komunikaty | jeden | do zamknięcia PULSE | na tym komputerze |
| **Lab** | foldery, drzewo, otwarte strony, lista spraw, zmiany od ostatniej wizyty | jeden naraz | do otwarcia innego labu | plik labu; widok na tym komputerze |
| **Project** (badanie) | łańcuch od pytania do decyzji, przebiegi, dane, oglądany krok historii | jeden na projekt | tak długo jak lab | pliki projektu |
| **Page** (strona) | jak patrzysz: siatka, zbliżenie, wybrany krok, niedokończony formularz | jeden na kartę | do zamknięcia karty | na tym komputerze |
| **Selection** (zaznaczenie) | jedna wskazana rzecz | jedno | do wskazania innej | na tym komputerze |

**Twój „research context” to Project.** Nazwa jest ta sama, której używa drzewo.

**Zaznaczenie ma adres:** projekt, rodzaj, kod, wersja i część, na przykład SEED / zbiór danych / D-031 / wersja 1 / punkt S013. Panel Details, podgląd i działania potrzebują tylko tego adresu.

**AI nie jest kontekstem.** Pracuje w projekcie tak jak Ty: tymi samymi działaniami, z podpisem „AI”.

**Trzy zasady:**
1. Zmiana wyższego kontekstu zmienia wszystkie niższe. Po otwarciu innego labu stare zaznaczenie znika.
2. Zmienna należy do jednego kontekstu. Jeśli pasuje do dwóch, to są dwie zmienne. Każda karta ma własny stan strony, więc dwa wykresy mogą mieć różne zbliżenie.
3. Na dysk projektu trafia tylko wiedza o badaniu. Układ okna i zbliżenie wykresu zostają na komputerze.

## 3. Miejsca i panele

| Miejsce | Do czego służy | Panele |
|---|---|---|
| Top bar | wstecz, dalej, szukanie, pomoc | – |
| Icon bar | wybór lewego panelu | – |
| Left panel | znajdowanie rzeczy | Lab, Find, What changed, Checks, To review, Repository (w oknie: Records) |
| Pages | czytanie i praca, także dwie strony obok siebie | strony z §4 |
| Bottom panel | listy spraw | Needs attention, Checks, Decisions, To do, Log, AI at work (przykład) |
| Right panel | zaznaczona rzecz | Details |
| Status bar | co jest otwarte i ile folderów labu znaleziono | – |
| On top | szukanie, okienka, komunikaty | – |

**Panel zapisuje o sobie:** nazwę, ikonę, skrót, miejsce, licznik i zawartość. Tytuł panelu rysuje miejsce, w którym panel stoi. Konteksty, które panel czyta i zmienia, **wylicza narzędzie** z jego zawartości, więc nikt ich nie wpisuje.

**Reszta okna mówi tylko „pokaż panel X”.** Działanie `show` samo znajduje miejsce i je otwiera. Wcześniej położenie panelu było wpisane w 25 miejscach makiety.

**Próba:** w kopii makiety przeniosłem „What changed” na dół i „To do” na lewo, po jednej linijce. Paski, skróty, komendy, scenariusze i zdjęcia działały dalej, bez ani jednego błędu.

## 4. Strony

Start, Lab overview, Project, Question, Claim, Record, Measurements, Formula, History, Compare, Experiments side by side, Map of connections, To review, Help, How the window is built. Planowana: Paper.

- **Rodzaj rzeczy wskazuje stronę.** Wynik, przebieg i eksperyment otwierają się jako Record.
- **Strona nie zmienia zaznaczenia sama z siebie**, a panel Details nie zmienia strony.

## 5. Rodzaje rzeczy

Kolejność to łańcuch z [RESEARCH-STRUCTURE-PL.md](RESEARCH-STRUCTURE-PL.md): question → claim → experiment → run i data → result → decision.

Obok łańcucha stoją: review, **your note**, source, task, paper, model, folder i file.

Każdy rodzaj ma zapisane: nazwę, ikonę, kolor, kod, krok, kto go tworzy, grupę w drzewie i stronę. Drzewo i Details muszą używać tych samych nazw i ikon.

**Your note** to Twoja uwaga do eksperymentu, tezy albo wyniku, na przykład „w B zły zakres”. AI czyta ją przed następnym krokiem.

## 6. Połączenia

Każde połączenie ma nazwę w obie strony i mówi, skąd PULSE o nim wie.

| Skąd PULSE wie | Przykłady |
|---|---|
| Z plików | projekt **zawiera** tezę |
| Z przebiegu | przebieg **czyta** dane |
| Ktoś zapisał | eksperyment **sprawdza** tezę, wynik **popiera** ją albo jej **przeczy** |
| PULSE policzył | dwa przebiegi **używają tych samych punktów** |

**Planowane:** odpowiada na, decyduje o, jest kontynuacją, dotyczy (Twoja uwaga), ocenia, cytuje.

## 7. Działania i Twoja zgoda

| Działanie | Kto | Potrzebna Twoja zgoda |
|---|---|---|
| Zadać pytanie, dodać tezę, zaplanować i uruchomić eksperyment | Ty albo AI | nie |
| Poprawić eksperyment (zapisać uwagę) | Ty | nie |
| Zmienić treść tezy (nowa wersja) | Ty albo AI | **tak** |
| Zmienić limit po obejrzeniu wyniku | Ty albo AI | **tak** |
| Uznać pomiar za zepsuty | Ty albo AI | **tak** |
| Zapisać decyzję albo zamknąć kierunek | Ty albo AI | **tak** |

To **propozycja** na później. Decyzja z 2026-12-19 (O40): na razie powstaje sam interfejs, bez podłączania modeli. To, co robi AI, pokazujemy jako przykład i oznaczamy „example”. PULSE nie uruchamia dziś żadnego AI.

Scena S-J w panelu **AI at work** pokazuje, jak wynik C uzasadnia sprawdzenie starej linii odniesienia. Badacz może odłożyć ocenę A i B, podać powód i wrócić do tej samej oceny. Trzy pomiary pozostają widoczne na każdym etapie oceny. Stan tej sceny jest przechowywany w pamięci makiety.

**Dlaczego tak:** AI może dużo liczyć, ale nie może po cichu przesunąć celu. „Zły wynik” to dwie różne rzeczy:
- **pomiar się zepsuł:** powtarzamy eksperyment, teza zostaje;
- **pomiar jest dobry, a teza nie pasuje:** to jest wynik i trzeba podjąć decyzję.

## 8. Jak coś zmienić

Po każdej zmianie: `py -3 -X utf8 tools/mockup.py check`, potem `build`.

| Chcę… | Co zmienić |
|---|---|
| przenieść panel | jego `place` w `framework.json` |
| zmienić nazwę, ikonę lub skrót panelu | jego wpis w `framework.json` |
| zmienić napis | `words/en.json` |
| zmienić kolor albo ikonę | `theme/tokens.json` albo `theme/icons.json` |
| zmienić wygląd jednego widgetu | jego plik `.css` w `viewer/widgets/`, obok kodu |
| zmienić wygląd widgetu tylko w jednym miejscu okna, np. w panelu z boku | `viewer/style/places.css` |
| dodać panel albo stronę | jeden plik w `components/` i wpis w `framework.json` |
| dodać zmienną okna | wpis w `contexts/`; zmienną samej strony wpisuje się w pliku strony |
| dodać komendę | wpis w `commands.json` i funkcja w `viewer/commands/` |
| dodać widget | wpis w `widgets.json` i jeden plik w `viewer/widgets/` |
| zmienić dane przykładu | `content/` |
| dodać rodzaj rzeczy albo połączenie | wpis w `kinds` albo `relations` w `framework.json` |

## 9. Jak zbudowana jest makieta i co z tego powstanie w Rust

| Folder | Co w nim jest | W Rust |
|---|---|---|
| `contexts/` | wspólny stan okna, po jednym pliku na kontekst | jedna struktura na plik |
| `commands.json`, `viewer/commands/` | jedyne miejsce, w którym konteksty się zmieniają | `enum Command` i `apply` |
| `widgets.json`, `viewer/widgets/` | 78 małych elementów; każdy ma swój plik z kodem i obok plik z wyglądem | jedna funkcja `show` na widget, ze stałymi wyglądu w tym samym pliku |
| `components/` | ramy okna, panele, strony, okienka i ich wspólne kawałki | jeden typ na plik |
| `framework.json` | co jest panelem, co stroną i gdzie mieszka | rejestr paneli i stron |
| `content/` | dane przykładu SEED | zastąpią je prawdziwe dane projektu |
| `words/` | wszystkie napisy | plik języka |
| `theme/` | 31 kolorów i ikony, każdy pod nazwą | `ui/src/theme.rs`, `ui/src/icons.rs` |
| `viewer/style/` | to, co wspólne: tło, pismo, paski przewijania, wygląd w wąskich miejscach | `ui/src/theme.rs` |
| `mockup.json` | skróty, zdjęcia i scenariusze jako listy komend | testy, które wykonują te same komendy |

**Kontekst widgetu.** Widget dostaje jeden obiekt i nic więcej. Przez ten obiekt czyta swoje właściwości, rysuje to, co włożono do środka, i zgłasza zdarzenie, na przykład „kliknięto”. Nie widzi labu, projektu ani innych widgetów. W Rust będzie to parametr `cx` funkcji `show`.

**Kolory.** Widget nie zna wartości koloru, zna tylko nazwę, np. `green` albo `text_2`. Kolory tła, linii i tekstu nazywają się tak samo jak w `ui/theme.json`. Pole `theme` mówi, który kolor okna gra tę samą rolę; `null` znaczy, że okno go jeszcze nie ma. Motyw okna „readable” ma kolory makiety, a test w `ui/src/theme.rs` je porównuje ([THEME.md](THEME.md)).

**Jedna część, jeden powód do zmiany:**

| Część | Wie | Nie wie |
|---|---|---|
| Widget | jak wygląda i na co reaguje | co pokazuje i w którym panelu stoi |
| Panel, strona | co pokazać i jaką komendę uruchomić | gdzie stoi i jak widget wygląda |
| Komenda | co się zmienia | kto ją uruchomił |
| Kontekst | jaki ma stan | kto go czyta |
| Treść | dane przykładu | jak są pokazane |

**Czego pilnuje narzędzie** ([`mockup_contracts.py`](../tools/mockup_contracts.py), [`mockup_registry.py`](../tools/mockup_registry.py), [`mockup_code.py`](../tools/mockup_code.py), [`mockup_styles.py`](../tools/mockup_styles.py)):
- część czyta tylko to, co zadeklarowała, i nie deklaruje niczego na zapas;
- widget dostaje właściwości zgodne ze swoim opisem, a jego kod używa dokładnie tych;
- komenda zmienia tylko te konteksty, które wymieniła;
- widok nie zawiera napisów, kolorów ani kodów z przykładu, takich jak C-017;
- plik wyglądu dotyczy tylko swojego widgetu, a kolor ma zawsze nazwę;
- nic nie wskazuje na stronę, panel, ikonę lub wiersz, którego nie ma;
- nic nie leży nieużywane: ani widget, ani komenda, ani napis, ani dane, ani kolor, ani ikona.

Każda z tych zasad ma test, który psuje makietę i sprawdza, czy narzędzie to zauważy ([`test_mockup_structure.py`](../tools/test_mockup_structure.py)).

## 10. Co z tego jest w prawdziwym oknie

| Część | W oknie dziś |
|---|---|
| Miejsca i panele | Lewe, dolne i prawe miejsce oraz rejestr paneli w `ui/src/solution/workbench_layout.rs`. Panele: Lab, Find, What changed, Checks, To review, Records; Needs attention, Check results, Decisions, To do, Log, AI at work; Details. Skróty i działanie okna opisuje [UX.md](UX.md). |
| Strony | Rodzaje stron w tym samym pliku (`PageKind`). Nie ma osobnej strony Question ani Paper. Są Narrowing the claim, Finding, Run, Object details. |
| Ramka i widgety | `ui/src/solution/look/`; wartości wyglądu w motywie ([THEME.md](THEME.md)). |
| Konteksty | Nie są rozdzielone: stan trzymają `Model` (`ui/src/model.rs`) i `Studio` (`ui/src/solution/mod.rs`). |
| Komendy | `Command` i `CATALOG` (`src/command.rs`) są osobne od poleceń palety okna labu. |
| Rodzaje rzeczy i połączeń | `EntityKind` (`src/solution/relations.rs`) zna trzy rodzaje. Makieta ma 17 rodzajów i 16 połączeń. |
| Repozytorium | Druga twarz tej samej ramki w `ui/src/solution/repo/`, na razie za przełącznikiem `PULSE_NEW_FRAME=1` (#33). |

Różnice wobec makiety, stan po stanie, śledzi epik #67.

## 11. Czego jeszcze nie ma

- **Planowane wpisy są tylko nazwane.** Nie mają osobnego ekranu: Paper, Decision, Your note i większość działań.
- **Kod `D` ma dwa znaczenia.** W przykładzie SEED to zbiór danych (D-031), a w boilerplate decyzja. Trzeba wybrać przed nowym układem plików.
