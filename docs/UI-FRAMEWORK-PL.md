# Szkielet okna: konteksty, miejsca, panele i połączenia

**Stan na 2026-12-19:** szkielet działa w makiecie v2 (`design/mockup/workbench.html`). Prawdziwe okno jeszcze go nie ma, §9 mówi, co z tego wynika.

**Po co:** interfejs będzie się jeszcze długo zmieniał. Dlatego każda rzecz, którą łatwo zmienić, jest zapisana **w jednym miejscu**, a narzędzie pilnuje, czy reszta się z nią zgadza.

**Gdzie to jest:** [`design/mockup/workbench/data/framework.json`](../design/mockup/workbench/data/framework.json).

**Jak to zobaczyć:** otwórz `design/mockup/workbench.html`.
- Ctrl+P, potem „How the window is built”: strona z całym szkieletem. Rysuje się z tego samego pliku.
- Alt+F: każda część okna pokazuje swoją nazwę i to, za czym podąża.
- Alt+S, potem S-I: krótki pokaz z opisem po polsku.

## 1. W skrócie

1. **Pięć kontekstów, jeden w drugim:** program → lab → projekt → strona → zaznaczenie.
2. **Osiem miejsc w oknie.** Panel mówi, w którym miejscu mieszka. Nikt inny tego nie wie.
3. **Stronę wybiera rodzaj rzeczy**, a nie jej kod. Nowa teza nie wymaga nowej strony.
4. **Ty i AI używacie tych samych działań.** Każdy zapis mówi, kto go zrobił.
5. **Sprawdzanie jest automatyczne.** Jeśli panel zacznie korzystać z czegoś, czego nie zapisano, `tools/mockup.py check` to zgłosi.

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
2. Zmienna należy do jednego kontekstu. Jeśli pasuje do dwóch, to są dwie zmienne.
3. Na dysk projektu trafia tylko wiedza o badaniu. Układ okna i zbliżenie wykresu zostają na komputerze.

## 3. Miejsca i panele

| Miejsce | Do czego służy | Panele |
|---|---|---|
| Top bar | wstecz, dalej, szukanie, pomoc | – |
| Icon bar | wybór lewego panelu | – |
| Left panel | znajdowanie rzeczy | Lab, Find, What changed, Checks, To review, Repository |
| Pages | czytanie i praca, także dwie strony obok siebie | strony z §4 |
| Bottom panel | listy spraw | Needs attention, Checks, Decisions, To do, Log; planowany **AI at work** |
| Right panel | zaznaczona rzecz | Details |
| Status bar | jedno zdanie o całym labie | – |
| On top | szukanie, okienka, komunikaty | – |

**Panel zapisuje o sobie:** nazwę, ikonę, skrót, miejsce, licznik, zawartość oraz konteksty, które czyta i zmienia.

**Reszta okna mówi tylko „pokaż panel X”.** Działanie `show` samo znajduje miejsce i je otwiera. Wcześniej położenie panelu było wpisane w 25 miejscach makiety.

**Próba:** w kopii makiety przeniosłem „What changed” na dół i „To do” na lewo, po jednej linijce. Paski, skróty, komendy, scenariusze i zdjęcia działały dalej, bez ani jednego błędu.

## 4. Strony

Start, Lab overview, Project, Claim, Record, Measurements, Formula, History, Compare, Map of connections, To review, Help. Planowana: Paper.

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

To **propozycja** (pytanie O40). Wszystkie te działania poza zmianą tezy są dopiero zaplanowane. PULSE nie uruchamia dziś żadnego AI.

**Dlaczego tak:** AI może dużo liczyć, ale nie może po cichu przesunąć celu. „Zły wynik” to dwie różne rzeczy:
- **pomiar się zepsuł:** powtarzamy eksperyment, teza zostaje;
- **pomiar jest dobry, a teza nie pasuje:** to jest wynik i trzeba podjąć decyzję.

## 8. Jak coś zmienić

Po każdej zmianie: `py -3 -X utf8 tools/mockup.py check`, potem `build`.

| Chcę… | Co zmienić |
|---|---|
| przenieść panel | jego `place` w `framework.json` |
| zmienić nazwę, ikonę lub licznik panelu | jego wpis w `framework.json` |
| zmienić skrót | `key` panelu i `keys` w `mockup.json` |
| dodać panel | wpis, szablon w `screens/` i jedna linia w `wb.panels` |
| włączyć panel planowany | szablon, linia w `wb.panels`, `state` na `shown` |
| dodać stronę | wpis w `pages`, szablon w `documents/` i linia w `wb.doc` |
| dodać rodzaj rzeczy | wpis w `kinds` ze stroną, która już istnieje |
| dodać połączenie | wpis w `relations`, z nazwą w obie strony |
| dodać zmienną stanu | wpis w `state.json` z kontekstem |

**Czego pilnuje narzędzie** ([`tools/mockup_framework.py`](../tools/mockup_framework.py)):
- zmienna bez kontekstu albo nieużywana;
- panel lub strona bez miejsca albo bez zawartości;
- panel, który czyta albo zmienia inny kontekst, niż zapisano;
- działanie, które otwiera panel z pominięciem rejestru;
- rodzaj, ikona, kolor, skrót albo połączenie wskazujące coś, czego nie ma.

Każda z tych reguł ma test, który psuje szkielet i sprawdza, czy narzędzie to zauważy.

**Widżety mają cztery poziomy:** podstawowy (tekst, przycisk) → złożony (tabela, drzewo, wykres) → panel → strona. Widżet zna tylko dane, które dostał, i zgłasza działanie. Nie wie, w którym panelu stoi.

## 9. Przejście do prawdziwego okna

| Dziś w kodzie | Docelowo |
|---|---|
| `Model` (`ui/src/model.rs`, 68 pól) trzyma wszystko razem | podział na `AppContext`, `LabContext`, `ProjectContext`, `PageContext` |
| `Studio` (`ui/src/solution/mod.rs`, 39 pól) to drugi taki zbiór, z własną nawigacją | te same konteksty, jedna nawigacja |
| `Tab` i `PanelAction` (`ui/src/shell.rs`) opisują tylko część paneli | jeden rejestr paneli |
| `Command` i `CATALOG` (`src/command.rs`) | zostają; dochodzi „pokaż panel” |
| `EntityKind` (`src/solution/relations.rs`) zna trzy rodzaje | rodzaje i połączenia z §5 i §6 |

**Kolejność:** najpierw rejestr i „pokaż panel”, potem wydzielenie zaznaczenia, na końcu podział `Model` i `Studio`. Każdy krok osobno, bez zmiany wyglądu okna.

## 10. Czego jeszcze nie ma

- **Tytuł panelu.** Lewe panele rysują go same, a dolne nie. Po przeniesieniu tytuł się powtarza albo go brakuje. Powinno go rysować miejsce.
- **Stan strony jest w makiecie wspólny.** Dwie karty z wykresem mają jedno zbliżenie. Prawdziwe okno potrzebuje osobnego stanu dla każdej karty.
- **Niektóre strony ustawiają widok innej strony**, na przykład wybrany krok historii. Docelowo powinny otwierać stronę z parametrem.
- **Planowane wpisy są tylko nazwane.** Nie mają ekranu: AI at work, Paper, Decision, Your note i większość działań.
- **Kod `D` ma dwa znaczenia.** W przykładzie SEED to zbiór danych (D-031), a w boilerplate decyzja. Trzeba wybrać przed nowym układem plików.
