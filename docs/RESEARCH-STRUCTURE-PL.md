# Jedna struktura badania

**Stan: plan** · zrobione: opis danych `.data.json` ([DATA-TYPES-PL.md](DATA-TYPES-PL.md)); zostało: układ plików z §5 i jedno okno dla Records i Research (#33, #57)

Propozycja z 2026-12-19. Odpowiada na trzy uwagi właściciela: zaczynamy bez starych plików i bez przenoszenia, formaty plików to najwyżej eksport, a nauka na pewno ma jakiś uniwersalny układ badania.

Układu plików z §5 PULSE nie czyta; dzisiejsze badanie opisuje plik `research.solution.json` ([RESEARCH-SOLUTION-PL.md](RESEARCH-SOLUTION-PL.md)). Rozkład badania na części jest już w [RESEARCH-MODEL-PL.md](RESEARCH-MODEL-PL.md). Ten dokument sprawdza go ze standardami i robi z niego jeden układ plików i okna.

## 1. W skrócie

1. Uniwersalnego **formatu pliku** nie znalazłem. Uniwersalna jest **kolejność**: pytanie → hipoteza → metoda → wyniki → analiza → wniosek.
2. Projekt badawczy powinien mieć dokładnie taki układ. Wtedy podział na „Records” i „Research” znika, bo to są kawałki jednego łańcucha.
3. W środku wystarczą trzy rodzaje plików: Markdown, JSON i CSV. Wszystko inne to eksport.
4. Nowy format powstaje od zera, w osobnym repozytorium. Projekty podłączają je jako submoduł.

## 2. Co nauka uznaje za standard

| Standard | Co ustala | Co z niego bierzemy |
|---|---|---|
| **IMRaD** (zalecenia ICMJE) | Rozdziały pracy: Introduction, Methods, Results, Discussion. ICMJE pisze, że to „not an arbitrary publication format but a reflection of the process of scientific discovery”. | Kolejność i układ pracy w eksporcie |
| **Octopus** | Osiem rodzajów zapisu: problem, hipoteza, metoda, wyniki, analiza, interpretacja, zastosowania, recenzja. Każdy wskazuje poprzedni. Nie da się tam opublikować wyników bez metody. | **Łańcuch kroków.** To najbliższy odpowiednik tego, co robi PULSE. |
| **ISA** | Trzy poziomy: Investigation → Study → Assay. Powstał dla biologii. | Poziomy: lab → projekt → eksperyment |
| **Rejestracja planu** (OSF, Registered Reports) | Hipoteza, plan i sposób wnioskowania są zapisane przed zebraniem danych. | Przewidywanie i limit przed wynikiem |
| **PROV, RO-Crate** | Co powstało z czego, czym i przez kogo. RO-Crate to folder z jednym plikiem opisu. | Zapis przebiegu i paczka do oddania |
| **CiTO, micropublications** | Jak wynik wspiera tezę albo jej przeczy | Nazwy powiązań |
| **JATS** | Plik XML artykułu dla czasopism | Tylko eksport |

Każdy z nich opisuje inny kawałek. Żaden nie obejmuje całej drogi od pytania do wniosku razem z plikami.

## 3. Łańcuch

Zestawienie kolumn jest moje. Standardy nie odsyłają do siebie nawzajem.

| Krok | Rzecz w projekcie | Octopus | W pracy (IMRaD) | Kto zapisuje | Czy boilerplate to ma |
|---|---|---|---|---|---|
| 1 | **Question** `Q` | Research Problem | Introduction | Ty albo AI | tak |
| 2 | **Claim** `C`, przed wynikiem nazywana hipotezą | Rationale / Hypothesis | Introduction | Ty albo AI | tak |
| 3 | **Experiment** `E`: metoda, przewidywanie, limit | Method | Methods | Ty albo AI, przed wynikiem | tylko jako część iteracji |
| 4 | **Run** `RUN` i jego **dane** | Results | Results | **program, sam** | nie |
| 5 | **Finding** `F`: co dane mówią o tezie | Analysis | Results | Ty albo AI, na podstawie obliczeń | tylko jako część iteracji |
| 6 | **Decision** `D`: co z tego wynika dla tezy | Interpretation | Discussion | AI proponuje, Ty zatwierdzasz (O40) | tak |
| 7 | Nowe pytanie | Applications / Implications | Discussion | Ty albo AI | jako „What it opens” |
| – | **Review**, do każdego kroku | Peer Review | – | druga osoba | folder, bez stałego układu |

Obok łańcucha stoją: **Source** (literatura), **Task** (do zrobienia) i **Paper** (tekst pracy).

**Iteracja** z boilerplate'u zostaje jako runda: jedno pytanie przeprowadzone przez cały łańcuch. Nie trzyma już metody ani wyniku, bo mają własne miejsce.

**Cztery zasady:**
1. Każdy krok wskazuje poprzedni. Wynik bez metody jest widoczny jako brak.
2. Hipoteza i teza to jedna rzecz w różnym wieku. Treść się nie zmienia, zmienia się stan. Nowe brzmienie to nowa wersja.
3. Przebieg i dane zapisuje program, a nie człowiek ani AI. Dzięki temu wiadomo, że naprawdę się wykonał.
4. Każdy krok pokazuje, kto go zapisał: Ty, AI czy program. Możesz wejść w dowolny krok i dopisać swoją uwagę ([UI-FRAMEWORK-PL.md](UI-FRAMEWORK-PL.md) §5 i §7).

### Przykład SEED

| Krok | Zawartość |
|---|---|
| Question | Czy sprawdzenie punktów pośrednich zmienia wniosek? |
| Claim | Wartość różni się od exp(s) najwyżej o 0,2% |
| Experiment | Porównanie siatki rzadkiej i gęstej, limit 0,2% |
| Run i dane | 9 punktów, potem 17 punktów, `seed.csv` |
| Finding | Punkt S013 ma 0,34% i przeczy tezie |
| Decision | jeszcze nie zapisana |

Widać od razu, gdzie badanie stoi: brakuje decyzji. Dane SEED są wymyślone, a jego przebiegi są tylko opisane.

## 4. Records i Research

To były dwa okna, bo powstały w dwóch miejscach. Records czyta rekordy boilerplate'u (pytania, tezy, decyzje, zadania, źródła). Research pokazuje to, czego boilerplate nie ma (eksperymenty, przebiegi, dane, wyniki).

W nowej strukturze oba zestawy są w jednym projekcie, więc wystarczy **jedno okno i jedno drzewo**:

```
SEED
├─ Questions
├─ Claims
├─ Experiments      (w środku przebiegi i ich dane)
├─ Findings
├─ Decisions
├─ Literature
├─ To do
└─ Paper
```

Drzewo w makiecie wygląda już prawie tak. Dochodzą Decisions, Literature, To do i Paper, a osobna ikona Repository znika.

## 5. Pliki i repozytoria

```
moj-projekt/
├─ framework/        submoduł: format, narzędzia, schematy, w jednej przypiętej wersji
├─ project.json      nazwa, wersja formatu
├─ questions/  claims/  experiments/  findings/  decisions/     Markdown, pisze człowiek
├─ runs/RUN-0001/    run.json, dane i opis danych               zapisuje program
├─ sources/  tasks/
└─ paper/
```

| Sprawa | Ustalenie |
|---|---|
| Gdzie powstaje | Publiczne repozytorium [clickbytes/research-kit](https://github.com/clickbytes/research-kit), założone 2026-12-19 z historią `research-boilerplate`. Nowego układu jeszcze w nim nie ma. Funkcja Fork na GitHubie nie pozwala skopiować własnego repozytorium na to samo konto, ale wynik jest ten sam. |
| Submoduł | W każdym nowym projekcie i w PULSE. Nowa wersja to przesunięcie submodułu. Nic się nie kopiuje. |
| Co trzeba zmienić | Narzędzia szukają dziś projektu w folderze nad sobą. W submodule mają brać folder, w którym je uruchomiono. Dotyczy to 17 miejsc w 16 plikach. |
| Stare projekty | Nie ruszamy ich. Nowe narzędzia ich nie czytają i nie ma konwertera. |
| Obecny kod PULSE | Zostaje, dopóki nowy nie działa. Testy na starych repozytoriach też. |

To zmienia moją wcześniejszą radę „fork nie”. Jej powodem było uzgadnianie dwóch wersji. Skoro nie ma przenoszenia, nie ma czego uzgadniać, a osobne repozytorium nie psuje starego szablonu.

## 6. Sytuacje, w których tego używasz

Formaty wynikają z sytuacji, a nie odwrotnie.

| Nr | Sytuacja | Co wchodzi | Co powstaje | Eksport |
|---|---|---|---|---|
| A | Mam pytanie i planuję pomiar | – | pytanie, teza, eksperyment z limitem | – |
| B | Mój program policzył wynik | program | przebieg, dane z opisem | – |
| C | Mam pomiary z przyrządu albo arkusza | CSV | dane z opisem, który proponuje PULSE | – |
| D | Wynik nie zgadza się z tezą | przebieg | wynik, decyzja, czasem nowa wersja tezy | – |
| E | Druga osoba ma to sprawdzić | cały łańcuch | recenzja | – |
| F | Wracam po przerwie | – | nic, widzę zmiany i otwarte decyzje | – |
| G | Piszę pracę | łańcuch | tekst pracy | **DOCX, PDF, HTML, JATS, LaTeX** (boilerplate już to ma) |
| H | Oddaję całość innym | cały projekt | paczka | **RO-Crate w ZIP** (do zrobienia) |
| I | Powtarzam obliczenie po roku | projekt | nowy przebieg obok starego | – |

**Wnioski:**
- W środku są tylko Markdown, JSON i CSV. Da się je otworzyć bez PULSE i porównać w Git.
- Parquet i HDF5 nie są teraz potrzebne. Wrócą, gdy pojawi się badanie z danymi za dużymi na CSV.
- Najpierw A, B i D. Razem dają pełny obieg: plan, wynik, decyzja.

## 7. Kolejność prac

1. **Makieta:** drzewo i strona projektu w układzie z §4, na przykładzie SEED. Żeby zobaczyć, zanim powstanie kod.
2. **`research-kit`:** układ folderów, trzy nowe rodzaje (experiment, run, finding), `tools/data.py`, praca z submodułu.
3. **Jeden nowy projekt** założony od zera, sytuacje A, B i D od początku do końca.
4. **PULSE** czyta nowy układ.
5. Eksport G, potem H.

## 8. Pytania do właściciela

| Nr | Pytanie | Rekomendacja |
|---|---|---|
| O37 | Czy projekt ma mieć układ z §3 i §4, a Records i Research stają się jednym oknem? Zastępuje O23. | Tak |
| O38 | Czy założyć publiczne repozytorium `clickbytes/research-kit` i podłączać je jako submoduł? | **Rozstrzygnięte 2026-12-19:** tak, repozytorium już jest |
| O39 | Które sytuacje z §6 są najważniejsze? | A, B i D |

## 9. Źródła

Strony odczytane 2026-12-19.

- [ICMJE, przygotowanie rękopisu](https://www.icmje.org/recommendations/browse/manuscript-preparation/preparing-for-submission.html): IMRaD i cytat z §2.
- [Octopus, przewodnik dla autorów](https://www.octopus.ac/author-guide): osiem rodzajów i zasada łańcucha.
- [ISA, model](https://isa-specs.readthedocs.io/en/latest/isamodel.html): Investigation, Study, Assay.
- [Registered Reports](https://www.cos.io/initiatives/registered-reports) i [szablon rejestracji OSF](https://osf.io/x4gzt/wiki/Preregistration%20Template): plan przed danymi. Szablon znam z wyników wyszukiwania, nie z samego formularza.
- [RO-Crate 1.2](https://www.researchobject.org/ro-crate/specification/1.2/introduction.html), [pochodzenie w RO-Crate](https://www.researchobject.org/ro-crate/specification/1.2/provenance.html) i [PROV](https://www.w3.org/TR/prov-primer/).
- [CiTO](https://sparontologies.github.io/cito/current/cito.html) (`supports`, `disputes`, `refutes`) i [micropublications](https://jbiomedsem.biomedcentral.com/articles/10.1186/2041-1480-5-28).
- [JATS 1.3, rodzaje rozdziałów](https://jats.nlm.nih.gov/publishing/tag-library/1.3/attribute/sec-type.html).
