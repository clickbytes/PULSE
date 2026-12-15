# PULSE-LAB · 03

Python 3.10+ ze standardową biblioteką. W rozpakowanym katalogu uruchom `python3 -B check.py` lub `py -3 -B check.py` pod Windows. Program wypisuje JSON. Plik results.json zawiera wynik wzorcowy. Kod wyjścia 1 oznacza niespełnienie oczekiwań modeli uporządkowanych, kontroli ograniczeń lub testów bazowych.

- baseline.py jest kopią review_model.py z iteracji 02. Użycie go bezpośrednio jako klienta podatnego na nieuporządkowane dostawy to celowa próba poza zakresem poprzednich testów.
- check.py generuje wszystkie unikalne permutacje pięciu małych zestawów. Liczby delivery_indices są numerami pozycji w events od 1. Powtórzenie pozycji oznacza identyczną kopię. Oczekiwany stan każdego scenariusza określono ręcznie. Pola porównania to check, run, turn i pending.
- raw_wrong oznacza dowolną różnicę w tych polach. raw_false_pass i raw_phantom_question mierzą wybrane skutki. ordered_wrong dotyczy klienta z buforem, snapshot_wrong klienta pobierającego nowszy pełny stan. snapshot_bad_prefix sprawdza widok po każdej dostawie względem najnowszej odebranej rewizji.
- Kontrole w controls zwracają true, gdy udało się potwierdzić oczekiwane zachowanie, także celowo wywołane ograniczenia. Wynik nie mierzy jakości agentów ani niezawodności rzeczywistej sieci. Nie ma połączeń z usługami, PTY ani repozytorium.
