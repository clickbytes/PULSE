# PULSE · plan prac UX/UI

**Stan: zapis** z 2026-12-17 · nieaktualizowany · dziś: [UX.md](UX.md)

Propozycja z 17 grudnia 2026 dla gałęzi `iter/it4-debt` przy `aaedc94`. To plan do realizacji. Priorytety i układ ekranów są rekomendacją. Nazwy kontrolek pozostają angielskie zgodnie z [założeniami produktu](PRODUCT.md).

## 1. Co dziś utrudnia pracę

Przegląd obejmuje kod okna, zapisane zrzuty testowe, [specyfikację UX](UX.md), [plan okna](SHELL.md) i zakres [prototypu](../prototypes/PULSE_SEED.html). Zrzuty pokazują wybrane stany. Nie mierzą użyteczności ani czasu reakcji.

| Obserwacja | Ryzyko dla badacza | Pierwsza zmiana |
|---|---|---|
| [Start](../ui/tests/snapshots/window_start.png) ma jedno pole ścieżki, trzy akcje i filtr pustej listy. | Trudno przewidzieć, co zostanie zapamiętane i czy program przeskanuje folder. | Pokazać efekt każdej akcji przy jej nazwie. Ukryć filtr do pojawienia się wpisów. |
| [C-0013](../ui/tests/snapshots/window_c0013.png) ma ucięty opis i źródła po prawej. W centrum zostaje Queue, a poniżej historia z jednym wpisem. | Czytanie wymaga zmiany rozmiaru paneli. Trudno powiązać historię z obiektem. | Otwierać pełny dokument w centrum. Nagłówki paneli zależnych powinny wskazywać ID i wersję. |
| [Wąski układ](../ui/tests/snapshots/window_narrow.png) ukrywa Explorer i łączy trzy panele w dolnym pasku kart. | Po zmianie szerokości łatwo zgubić źródło lub zaznaczenie. | Zachować aktywny dokument i dać jawny powrót do listy, dowodów i decyzji. |
| W `ui/src/shell.rs` karta identyfikuje rekord przez ID. Według S4 wersja jest wspólna, a część akcji korzysta z zaznaczenia listy. | Przy porównaniu można sprawdzić relacje innego rekordu lub wersji. | Najpierw ustalić cel akcji i przypinanie wersji. |
| Ctrl+K obsługuje podpowiedzi i filtrowanie. S6 nie obejmuje jeszcze treści rekordów. | Użytkownik może przypadkiem ograniczyć kolejkę przy szukaniu źródła. | Oddzielić zakres wyszukiwania od filtra listy i pokazywać liczbę ukrytych wyników. |

## 2. Docelowy przebieg pracy

Po otwarciu projektu badacz widzi zmiany od potwierdzonej wizyty. Otwiera zakwestionowane twierdzenie, sprawdza dowód i próbkę, porównuje wersje, zleca weryfikację, ocenia wynik i decyduje, co przekazać do drugiego projektu. Każdy krok ma drogę powrotną do źródła.

**Proponowany układ po otwarciu twierdzenia**

~~~text
‹  ›   Lab / Project       Search records or run a command       HEAD · dfb5cec
──────────────────────────────────────────────────────────────────────────────
Research │ Explorer    │ Overview   Queue   C-0013 ×   Relations │ Inspector
         │             │                                         │ S-0007
Queue    │ Questions   │ C-0013 · reported        Compare…       │ Source details
         │ Claims      │ Pełne brzmienie i zakres                │ Provenance
         │   C-0013    │ Założenia i kryterium oceny             │ Open source
         │ Sources     │                                         │
         │             │ Evidence · 4    Impact    History       │
         │             │ S-0007   Pełny tytuł wybranego źródła   │
──────────────────────────────────────────────────────────────────────────────
Decisions (2)    Tasks    Output    Logs                       Expand panel
──────────────────────────────────────────────────────────────────────────────
half-life-3   ·   Viewing dfb5cec                           Local · Read only
~~~

Makieta przedstawia stan docelowy. Do czasu M3 dolny panel pokazuje dostępne dane i historię. Panel zadań wykonawczych dochodzi wraz z obsługą wykonania. Zachować możliwość przesuwania paneli, resetowania układu i otwierania starszych zapisów.

## 3. P0 · bezpieczne czytanie i porównywanie

| Zadanie | Zachowanie i kryterium odbioru |
|---|---|
| U01 · Cel akcji | Rozróżnić fokus klawiatury, wybrany wiersz i otwarty dokument. Przy zaznaczonym Q-0001 i aktywnej karcie C-0013 przycisk Show relations pokazuje C-0013. J/K porusza się wyłącznie w aktywnej liście. Sprawdzić również po zmianie projektu. |
| U02 · Podgląd i dokument | Pojedynczy klik pokazuje podgląd. Dwuklik lub jawna akcja Open in tab otwiera pełny dokument. Zachować Shift+Enter w podpowiedziach. Enter w kolejce utrzymuje obecny podgląd do czasu uzgodnienia zmiany skrótów. Po wybraniu źródła dokument pozostaje otwarty. |
| U03 · Porównanie | Compare… otwiera dwie wersje tego samego rekordu obok siebie. Każda strona pokazuje projekt, ID i rozwiązaną rewizję. Osobno zaznaczyć zmianę brzmienia, zakresu, oceny i dowodów. Po F5 przypięta wersja pozostaje bez zmian. Brak rekordu ma własny komunikat. |
| U04 · Powrót | Back/Forward przywraca kartę, wersję, filtry, przewinięcie i zaznaczenie. Po restarcie odtworzyć przypięte karty. Jeśli źródła brakuje, wskazać czego brakuje i pozwolić odnaleźć projekt. Nie podstawiać HEAD. |
| U05 · Czytelność | Pełna treść i tytuły źródeł dostępne bez przeciągania separatorów i bez najechania myszą. Wiersze list mogą być skrócone, ale podgląd rozwija tekst. Główna akcja odpowiada bieżącemu zadaniu. Show relations pozostaje dostępne jako akcja pomocnicza. |
| U06 · Dostępność | Widoczny fokus różny od zaznaczenia, nazwy dla czytnika, status opisany tekstem i ikoną, powrót fokusu po Esc. Przy małej szerokości boczne panele otwiera się na żądanie. Po powiększeniu okna wracają wcześniejsze proporcje. Zawsze dostępne decyzje. |

Pierwszy pakiet implementacyjny obejmuje U01 i U02. Zacząć od testu dwóch różnych rekordów w `ui/tests/record_tab.rs`, potem sprawdzić `ui/src/shell.rs`, `keys.rs`, `inspector.rs` i `model.rs`. U03–U04 wymagają osobnego kontekstu projektu i wersji dla dokumentu. Przed zmianą zapisu przeczytać [model domeny](DOMAIN.md) i sprawdzić migrację układu. U05–U06 obowiązują przy każdej zmianie.

## 4. P1 · od projektu do pojedynczej próbki

| Zadanie | Zakres | Odbiór |
|---|---|---|
| U07 · Start i laboratoria | Rozdzielić Open once, Pin project i Add projects folder. Pokazać ostatnie projekty, błędną ścieżkę, skanowanie i pusty wynik. Dodać grupy laboratoriów i przełącznik S5. | Po restarcie użytkownik odróżnia zapisany projekt od wykrytego. Zmiana laboratorium nie przenosi zaznaczenia do innego rekordu o tym samym ID. |
| U08 · Overview | Pokazać pytanie projektu, zmiany od wizyty, nowe zastrzeżenia, blokady i decyzje z odnośnikami. Pierwszą wizytę odróżnić od braku zmian. Zaproponować Mark as reviewed z widoczną wersją. | Samo otwarcie widoku nie kasuje zmian. Porównać start od Overview i od Queue na tych samych zadaniach przed wyborem domyślnego widoku. |
| U09 · Szukanie | Ctrl+K grupuje rekordy, fragmenty treści i polecenia. Wynik pokazuje projekt, typ, ID i pasujący fragment. Filtr Queue ma własne pole i Clear. | Wyszukanie frazy występującej tylko w treści otwiera właściwy rekord. Esc przywraca poprzedni fokus i filtr. |
| U10 · Szczegóły badań | Dla twierdzenia pokazać zakres, kryterium i ograniczenia. Dla wyniku oddzielić obserwację, interpretację, niepewność i metodę. Dla uruchomienia pokazać wejścia, konfigurację, wykonawcę i artefakty. | Użytkownik odróżnia cytowanie od dowodu, dowód przeciwny od wycofania i stan historyczny od późniejszej korekty. Braki danych są jawne. |
| U11 · Graf i wpływ | Rozwinąć Relations o opis krawędzi, kierunek, uzasadnienie, źródło i równoważną tabelę. Dodać filtry, liczniki ukrytych relacji, dopasowanie widoku i anulowanie dużego zapytania. | Lista, graf i inspektor zgadzają się. Przy 50 tys. sąsiadów można odnaleźć pojedyncze zastrzeżenie i wynik nierozstrzygający. A07–A08. |
| U12 · Dane | Połączyć tabelę z wykresem punktowym, liniowym i wykresem reszt. Pokazać jednostki, serię, przekształcenia, próg i identyfikator próbki. | Filtr ukrywający próbkę zachowuje jej ID, blokuje zależne akcje i oferuje Restore source series. Po powrocie zaznaczony jest ten sam pomiar. A03–A04 w GUI. |

## 5. P2 · wykonanie i współpraca

Projektować te ekrany na przykładowych stanach. Udostępniać działania wraz z działającą obsługą w silniku.

| Etap | Ekran i decyzja użytkownika | Warunek odbioru |
|---|---|---|
| M3 | **Verify** pokazuje cel, projekt, próbkę, wersję danych, wykonawcę i zakres. Szkic zachowuje adresata przy zmianie projektu. | Przed wysłaniem widać dokładne wejścia. Po zmianie danych użytkownik świadomie wybiera wersję. |
| M3 | **Queue** ma te same zadania i decyzje w panelu dolnym i pełnym widoku. Rozróżnić oczekiwanie, pracę, blokadę, błąd, nieznany stan i zakończenie. | Po restarcie widać to samo zadanie. Ponowienie wymaga czytelnej informacji o skutku. Zakończenie zadania nie zwiększa licznika wyników. A09–A10. |
| M3 | **Review finding** zestawia propozycję z twierdzeniem, danymi i metodą. Pozwala zapisać ocenę z uzasadnieniem lub poprosić o poprawkę. | Jedna decyzja ma jeden zapis. Po ponownym otwarciu widać autora, wersję i konsekwencje. |
| M4 | **Agents** pokazuje dostępność, aktualne zadanie, ostatni potwierdzony stan, wymagane zgody i możliwość wznowienia. | Utrata połączenia nie sugeruje sukcesu. Jedna decyzja wywołuje jedno powiadomienie. A12. |
| M4 | **LINKZ** pokazuje źródło, odbiorcę, cel i dokładny podgląd udostępnianego fragmentu. Osobne widoki wysłanych, otrzymanych i odpowiedzi. | Zmiana odbiorcy lub źródła unieważnia poprzednią zgodę. Odpowiedź wraca do źródła, bez zapętlenia. A11 i A16. |

Później rozwijać zbiorczy widok HQ, zapisane wyszukiwania, obserwowane obiekty, podgląd formuł i eksport wykresów. Dev, terminal, głos, integracje i rozszerzenia mają pozostać opcjonalne. Pełne IDE jest poza zakresem pierwszego wydania.

## 6. Jak oceniać kolejne wersje

1. **Przed zmianami** przejść [scenariusz klawiaturowy](UI-WALKTHROUGH.md) i powtórzyć go myszą na tej samej wersji danych. Zanotować czas, liczbę akcji, przełączenia paneli, zagubienia i pomyłki.
2. **Po U01–U06** sprawdzić Q-0001 → C-0013 → S-0007 → powrót. Otworzyć C-0012 w dwóch wersjach wokół `9444f6d`. Sprawdzić osobno historyczne `reported`, późniejsze `withdrawn` oraz brak I-0002 w starszej wersji. Powtórzyć po restarcie.
3. **Po każdej zmianie** sprawdzić ładowanie, brak danych, pusty filtr, błąd odczytu i nieaktualną wersję. Dodać test interakcji oraz porównać odpowiednie zrzuty. Przy ponownym błędzie `snapshot_suggestions` zachować różnicę obrazów i log.
4. **Przed odbiorem** Windows i Linux, 1366×768 oraz 1920×1080, skala 125%, 150%, 175% i 200%. Sprawdzić mysz, klawiaturę, dostępne nazwy, długie tytuły, widoczność decyzji i brak uciętych akcji. Zapisać wersję programu, dane, oczekiwany i faktyczny wynik. Oznaczyć pominięte konfiguracje. A15.
5. **Po M4** przejść pełny scenariusz A16 z odpowiedzią odbiorcy i restartem. Pomyłka wersji, próbki lub odbiorcy blokuje odbiór niezależnie od czasu wykonania.

Podstawą odbioru są [kryteria A01–A16](ACCEPTANCE.md). Do ręcznej oceny pozostaje wygoda pracy, w szczególności wybór widoku startowego, łatwość odkrycia porównania i czytelność przy dużej skali.
