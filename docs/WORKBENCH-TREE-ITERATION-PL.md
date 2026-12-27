# Iteracja Workbench 9–15

**Stan: zapis** z 2026-12-19 · nieaktualizowany

Okno iteracji 19 grudnia 2026, 15:40–16:40 czasu Warszawy. Punkt wyjścia `4328656` z lokalnym wdrożeniem 1–8. Zakres i kryteria odbioru są w [pakiecie wdrożeniowym](IMPLEMENTATION-WORKBENCH-TREE-PL.md).

## Zadania i zależności

| Obszar | Zależność | Stan |
| --- | --- | --- |
| Klucze obiektów, wspólne okno i historia | Istniejące karty i `Navigation` | Integracja w Rust i sprawdzony powrót między trybami |
| By topic | Wspólny typ obiektu, dane manifestu, historia deklarowana | Projekcja gotowa, testy biblioteki zaliczone |
| Files | Receipt, bindingi, indeks użyć | Projekcja gotowa, testy przypięć i 10 tys. plików zaliczone |
| Details, podgląd, otwieranie i źródło | Obie projekcje i resolver | Połączone z kartami i Setup |
| Niezależny odbiór | Działające wejścia w oknie headless | Zaliczona macierz interakcji dla szerokiego i kompaktowego okna |
| Obrazy 1440 × 900 | Stabilny renderer i fixture z przypiętą historią | Wygenerowane i obejrzane obrazy By topic, Files i źródła bez mapowania |

## Ustalenia i dowody

- 15:43. Współdzielone węzły manifestu mają jeden obiekt i osobne ścieżki wystąpień. `Arc` pozwala zbudować projekcję bez kopiowania każdej ścieżki legalnego DAG. Historia przechowuje stan obu widoków i klucze wierszy.
- 15:55. `rtk cargo test --test solution_inventory --test solution_recovery` przeszło 11/11. Files odróżnia brak mapowania, niedostępność ze źródłowym powodem i nieustaloną dostępność podfolderu. Spis zachowuje stemple z receipt także po przesunięciu Git HEAD.
- 15:57. `rtk cargo test -p pulse-ui --lib explorer --no-fail-fast` przeszło 15/15. Test DAG z ponad 100 mln logicznych ścieżek korzysta z 51 wpisów indeksu. Lista materializuje najwyżej 32 wiersze strony. Próbę skali 10 tys. plików wykonano na danych syntetycznych.
- 16:00. Niezależny odbiór przeszedł m.in. projekt z powtórzoną tezą, deklarowany przebieg do próbki, przypięty rekord Files i powrót w oknie kompaktowym. Obsługa Reveal po wyczyszczeniu filtra oraz regresje etykiet i obszaru klikalnego są w naprawie.
- 16:07. Reveal przywraca fokus po zmianie drzewa wokół wiersza. Find ma własny panel i Ctrl+K prowadzi do jego pola. Escape odtwarza poprzedni tryb, filtr i fokus, co potwierdzono przy szerokościach 560, 730 i 1440 px. Ponowny odczyt zmodyfikowanego pliku wyświetla komunikat o braku przypiętej wersji. Nowe metadane pojawiają się po jawnym otwarciu nowego wpisu.
- 16:15. Niezależna macierz `workbench_tree` przeszła 17/17. Dodatkowe ścieżki prowadzą z przypiętego `history.json` do historii i S013, z pliku danych do pomiaru A-02, a z Details tezy do kontraktu SEED i z powrotem. Sześć testów Files przeszło w normalnej bibliotece Rust. Zestaw `snapshot_workbench` przeszedł 4/4 przy generowaniu i 4/4 przy zwykłym porównaniu. Pięć obrazów obejrzano bez uruchamiania natywnego okna.
- Pierwszy pełny przebieg wskazał regresje selektorów dla powtórzonych etykiet i testy klikające wiersz poza widocznym obszarem. Testy rozróżniają teraz rzeczywisty wiersz drzewa od karty i przewijają element przed kliknięciem. Zachowano końcowe asercje na treści, fokusie i przypięciu. W tej samej próbie test IPC zwrócił `busy` podczas równoległych testów, po czym przeszedł w izolacji.
- 16:24. Testy rozróżniają serię mającą wielu odbiorców w jednym projekcie, serię zamontowaną do dwóch projektów i plik dostępny jako referencja. Dwuznaczny montaż zachowuje zaznaczony obiekt, bez automatycznego wyboru projektu. Zestaw biblioteki przeszedł 204/204 uruchomionych testów. Regresja grafu i 18 scenariuszy `workbench_tree` przeszły razem 19/19 uruchomionych testów.
- Odsyłacze w karcie metadanych w podzielonym oknie otwierają stronę w tej samej połowie, a jej lokalne Wstecz odtwarza fokus odsyłacza. Wejście do Setup wskazuje konkretne repozytorium. Po powrocie okno przywraca fokus powiązania katalogu i filtr Files. Komendy Details są pod blokami podsumowania, relacji i pochodzenia.
- 16:36. `rtk cargo test -p pulse-ui --features snapshots --no-fail-fast -- --test-threads=2` zakończyło się wynikiem 477 zaliczonych i 11 ignorowanych testów w 46 zestawach. W wyniku są m.in. oba dotychczasowe obrazy SEED, trzy nowe obrazy drzewa i 18 scenariuszy `workbench_tree`. Aktualizacja pięciu obrazów Workbench pokazuje hierarchię i stan obu trybów, oznaczenia oraz docelową kolejność bloków Details i pochodzenia.
- 16:38. `rtk cargo test -p pulse-ui --no-fail-fast -- --test-threads=2` zaliczyło 456 testów i miało 8 ignorowanych. `rtk cargo test --test solution_inventory --test solution_recovery -- --test-threads=2` zaliczyło 11/11. Ponowny pomiar czterech testów indeksu dał 16,3 ms dla 10 002 logicznych wierszy Files na tej maszynie. Ostatnia strona materializowała 18 wierszy, a limit strony to 32. Osobny test `graph_window_scale_50k` zaliczył 50 000 par przy szerokościach 650 i 1366 px.
- 16:39. Końcowy przebieg `workbench_navigation` i `workbench_tree` zaliczył 25/25, a testy historii deklarowanej 3/3. `cargo fmt --all -- --check` i `git diff --check` zakończyły się poprawnie. Zweryfikowano rozdzielczość wszystkich pięciu obrazów i działanie lokalnych odsyłaczy raportu.

## Materiały odbiorowe

| Obszar | Dowód |
| --- | --- |
| T1–T4, interakcje i dwa projekty | [Próby Workbench](../ui/tests/workbench_tree.rs) i [regresja kart](../ui/tests/workbench_navigation.rs) |
| T5, SEED do S013 | [Teza 1440 × 900](../ui/tests/snapshots/workbench_claim_1440.png) i [próbka 1440 × 900](../ui/tests/snapshots/workbench_sample_1440.png) |
| T6–T7, zakres, stemple i utrata źródła | [Testy projekcji Files](../ui/src/solution/board/explorer/files/tests.rs), [Files](../ui/tests/snapshots/workbench_tree_files_1440.png) i [SYNAPSE bez mapowania](../ui/tests/snapshots/workbench_tree_unmapped_1440.png) |
| T8, rozmiar i liczba wierszy | [Testy indeksu widocznych wierszy](../ui/src/solution/board/explorer/view/rows/tests.rs) i [By topic 1440 × 900](../ui/tests/snapshots/workbench_tree_topic_1440.png) |
