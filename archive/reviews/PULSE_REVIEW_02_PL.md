# PULSE · Recenzja 02 · Które ryzyka zmieniają projekt

**15 grudnia 2026 · Clickbytes · Ocena przed ustaleniem zakresu**

**Rekomendacja.** Zachować koncepcję samodzielnego produktu. Najpierw ocenić go w roli lokalnego narzędzia, które pozwala wrócić do właściwej sesji, rozpoznać pytanie i sprawdzić, czy wynik testu nadal dotyczy bieżących plików. Własny host terminala, publiczny system wtyczek i automatyczna wymiana wiedzy mają trzy oddzielne warunki uzasadnienia. Żaden z nich nie powinien warunkować pozostałych.

W recenzji 01 pytaliśmy, czy warstwy do siebie pasują. Teraz sprawdzamy, która błędna decyzja najdrożej nas kosztuje, jaki dowód już mamy i co mogłoby zmienić werdykt. Oceny są jakościowe. Brak danych nie obniża ryzyka. Przyjęcie mniejszego zakresu ogranicza ekspozycję wyłącznie w tym zakresie.

## 1. Rejestr dziesięciu ryzyk

| ID i ryzyko początkowe | Decyzja recenzencka | Sprawdzenie i konsekwencja niepowodzenia | Stan po tej iteracji |
|---|---|---|---|
| R01 · Zbyt wiele technologii · krytyczne | Jeden produkt użytkowy, równolegle najwyżej jeden eksperyment integracyjny w samym PULSE. LAMB, LINKZ i NERVE mogą prowadzić badania niezależnie. | Czysta kompilacja i start PULSE bez labu, .NET, Pythona, LAMB, usług sieciowych ani konta dostawcy. Jeśli którakolwiek zależność opcjonalna blokuje lokalny terminal, wyciąć ją ze ścieżki startowej. | Można ograniczyć przez wybór zakresu. Brak kompilacji produktu. |
| R02 · Powielanie rozwiązań · krytyczne | Porównać zwykły terminal, gotowy host z dodatkiem oraz osobną aplikację na tym samym zadaniu. | Jeżeli dodatek osiągnie podobną skuteczność i czas przy mniejszym koszcie utrzymania, zachować warstwę projektów i wyników, zrezygnować z własnego hosta. | Otwarte. Istnieją konkretni kandydaci do integracji. |
| R03 · Stan agenta · krytyczne | Oddzielić turę, pytanie, proces, test i odbiór zadania. Alert ze źródła niepewnego otwiera sesję. | Zero fałszywych sukcesów i decyzji przekazanych do błędnej sesji w zestawie kontrolnym. Osobno mierzyć pominięcia. Wadliwy adapter przechodzi w tryb podglądu. | Nadal krytyczne. Model przeszedł 32 scenariusze. Brakuje śladów wykonania prawdziwych CLI. |
| R04 · Złożone wtyczki · wysokie | Wewnętrzny rejestr komend i moduły Rust. Jeden zewnętrzny sposób komunikacji dopiero dla rzeczywistej integracji. | Zasymulować brak adaptera, złą wersję, awarię, brak odpowiedzi i nadmiar danych. Terminal, inne sesje i anulowanie mają działać. Jeśli nie, zmienić granicę procesu. | Otwarte. Publiczne SDK, WASM i własny język widoków odroczone. |
| R05 · LAMB jako cały .NET · wysokie | Oddzielić język do nauki, automatyzację i generowanie Rust. Dla PULSE rozpatrywać na razie jeden typowany eksperyment. | Ten sam katalog operacji i limity dla LAMB, wywołań strukturalnych i Python + MCP. Brak korzyści po wliczeniu błędów i napraw wstrzymuje integrację danej funkcji. | Poza ścieżką krytyczną PULSE. Nadal wysokie w samym LAMB. |
| R06 · Wymiana wiedzy · wysokie | Brak domyślnego eksportu. Oddzielić propozycję, wydanie informacji i przyjęcie przez odbiorcę. | Próbki kontrolne z prywatną treścią, zmianą celu i wycofaniem zgody. Jakikolwiek nieuprawniony przepływ blokuje wysyłanie. | Krytyczne przed włączeniem wysyłki. Nie wykonano integracji. |
| R07 · Windows i Linux · wysokie | Jeden właściciel PTY obsługuje dane także przy zamkniętym oknie. Sterowanie i rozmiar należą do jednego aktywnego klienta. | Oba systemy muszą zachować proces, wejście i ekran przy przejęciu sesji. W razie porażki ograniczyć deklarowaną trwałość. | Wysokie. 31 prób Linux PTY. Windows, emulator i prawdziwi klienci pozostają otwarte. |
| R08 · RAM i energia · nieznane | Porównywać taki sam strumień, historię, obciążenie i liczbę klientów. | Dodatkowy koszt zaakceptować tylko przy mierzalnej korzyści dla użytkownika. Jeśli jej nie ma, usunąć usługę lub zmienić domyślne ustawienia. | Nieznane. Przepływ danych w PTY nie mierzy energii ani kosztu aplikacji. |
| R09 · Nazwa · do rozstrzygnięcia | PULSE pozostaje oznaczeniem roboczym. Wstrzymać publiczne identyfikatory i rozszerzenie pliku związane z nazwą. | Dla krótkiej listy nazw sprawdzić produkty z tej kategorii, menedżery pakietów, polecenia w PATH i rozpoznawanie przez użytkowników. Zmienić nazwę, jeśli myli się z narzędziem o tej samej funkcji. | Potwierdzona zbieżność produktowa, bez oceny prawnej. Nie blokuje prototypu. |
| R10 · Estetyka GUI · niskie | Zachować kierunek graficzny. Osobno sprawdzić możliwość prawidłowej obsługi wielu sesji. | Przy 12 i 20 sesjach na 1366×768 oraz większym ekranie, przy skalowaniu 125% i 150%, znaleźć właściwego agenta bez myszy i bez kolorów. Pomyłka adresata wymaga zmiany interfejsu. | Niskie dla estetyki, wysokie dla wyboru właściwej sesji. Brak badania użytkowników. |

## 2. Co rzeczywiście sprawdzono

### R03 · Kontrakt narzędzia i interpretacja danych

W środowisku testowym wyeksportowałem schematy za pomocą `codex app-server generate-json-schema` dla `codex-cli 0.172.0-alpha.2`. Lokalna definicja typu TurnStatus używana w TurnCompletedNotification obejmuje cztery wartości, w tym `inProgress`. [Dokumentacja zdarzenia](https://developers.openai.com/codex/app-server/) wymienia trzy statusy końcowe. To różnica między zakresem współdzielonego typu i regułą konkretnego zdarzenia. **Nie zaobserwowano wysłania inProgress na żywo.**

| Sygnał | Interpretacja w PULSE |
|---|---|
| Codex turn/completed z completed | Odpowiedź zakończona. O wyniku testu decyduje osobne źródło. |
| To samo z interrupted lub failed | Pokazać przerwanie albo błąd tury. |
| Niespójny lub nieznany status końcowy | Oznaczyć brak rozstrzygnięcia, zażądać aktualnego stanu, zachować diagnostykę. |
| Codex serverRequest/resolved | Usunąć oczekujące pytanie. Sam komunikat może też oznaczać wyczyszczenie po przerwaniu. Nie rejestrować zgody. |
| [Codex PermissionRequest](https://developers.openai.com/codex/hooks) | Inny hook może rozstrzygnąć żądanie. Potwierdzić, czy potrzebny jest człowiek. |
| [Claude Stop](https://code.claude.com/docs/en/hooks#stop) i zadania w tle | Poinformować o odpowiedzi i pokazać stan pracy w tle. Brak pól traktować jako brak danych. |
| Wskazówka z ekranu lub nieskorelowana prośba | „Sprawdź sesję”. Bez przycisku zdalnej zgody. |
| Zmiana pliku w trakcie testu i powrót do poprzedniej treści | Dla testu pracującego na żywym katalogu oznaczyć wynik jako wymagający ponowienia, jeśli zmiana była zaobserwowana. Izolowana niezmienna kopia wejść daje lepszy punkt odniesienia. |

**Wynik modelu.** 32 z 32 ręcznie opisanych sekwencji spełniły oczekiwane warunki końcowe. Model obejmuje m.in. przerwania, duplikaty, wygasłe pytanie, nieaktualny wynik, sprzeczne wyniki i obce identyfikatory. Przykładowo ponowne dostarczenie pytania w drugim widoku daje jeden alert w modelu. Dwa różne aktywne pytania pozostają niezależne.

Ograniczenia są istotne. Testy i reguły powstały w tej samej iteracji. Wejścia są syntetyczne, znormalizowane i dotyczą jednej sesji, jednej tury i jednego sprawdzenia naraz. Nie testowano parserów, systemów powiadomień, trwałości po awarii ani kolejek równoległych. Model nie wysyła zgód. Wskaźnik 32/32 nie jest pomiarem trafności rozpoznawania prawdziwych agentów. Skrypty Python są materiałem laboratoryjnym, pozostają poza zależnościami produktu Rust.

### R07 · Kontrola negatywna na prawdziwym PTY

Na Linux x86-64, Python 3.12.16 uruchomiono niezależne próby pseudoterminala w trzech grupach. W każdej próbie celowo wstrzymano odczyt. Proces potomny pisał nieblokująco do pierwszego EAGAIN. Następnie host wznowił odczyt, zweryfikował wszystkie bajty, zmienił rozmiar PTY i wysłał jedną odpowiedź.

| Maksymalna liczba równoległych zadań w grupie | Poprawne próby | Bajty zapisane przed EAGAIN | Zweryfikowany ładunek |
|---:|---:|---:|---:|
| 1 | 1/1 | 11 776 | 1 MiB |
| 10 | 10/10 | 11 776–13 824 | 10 MiB |
| 20 | 20/20 | 11 776–13 824 | 20 MiB |

Każdy proces potwierdził zmianę ze 120×40 na 80×24 i zakończył się kodem 0. Załączony wynik pojedynczej próby kontrolnej jest oddzielny i nie wchodzi do 31. Dokładna wartość EAGAIN jest zmienna. To obserwacja chwilowej niedostępności zapisu, bez pomiaru stałej pojemności bufora lub przepustowości. Grupy nie synchronizowały wszystkich dzieci w jednym momencie.

**Decyzja.** Po minimalizacji możemy zatrzymać rysowanie. Odbieranie bajtów i aktualizacja stanu emulatora muszą trwać, jeśli obiecujemy ciągłość. Test nie obejmuje emulatora VT, prawdziwego odłączenia klientów, TUI, GUI, agenta, Windows ani pełnej obsługi grup procesów. [ConPTY na Windows](https://learn.microsoft.com/en-us/windows/console/creating-a-pseudoconsole-session) wymaga własnej próby odczytu, zapisu i zamknięcia kanałów.

## 3. Jak uniknąć dublowania produktu

Najciekawszy wariant po tej recenzji to własne, cienkie środowisko projektowe nad wymiennym źródłem sesji. Zachowuje własną tożsamość graficzną i może uruchomić się bez zewnętrznego hosta w trybie nietrwałym. Pełnego mechanizmu podmiany silników nie trzeba projektować z góry.

| Możliwość | Wariant o niskim koszcie wejścia | Granica wiarygodności |
|---|---|---|
| Podgląd działającej sesji | [asd](https://github.com/benenen/asd/blob/380b7f030783f72ac04c2cf90ca32aa67130bf54/README.md) z peek i attach -r, wariant bez domyślnego GUI | Podgląd tylko do odczytu nie gwarantuje wyłączności innych klientów. Sprawdzić wymagane narzędzia i zgodność wersji hosta. |
| Obserwacja aktywności | [ThinkTerm](https://github.com/RoversX/ThinkTerm/blob/24f22e4240dd47c517b95763e7cd5d7800971c39/README.md) z get-text, wait, events | [Autorzy opisują ograniczenia ekranu](https://github.com/RoversX/ThinkTerm/blob/main/docs/thinkterm/agent-collaboration.md). Strumień terminala nie określa wyniku zadania. |
| Pytanie do użytkownika | Obsługiwany protokół agenta lub przejście do sesji | Nie wolno wysłać odpowiedzi do powłoki po wyjściu agenta. |
| Test projektu | Bezpośredni wynik wykonawcy z identyfikatorem przebiegu i stanem istotnych wejść | Nie utożsamiać kodu wyjścia CLI, końca odpowiedzi i akceptacji użytkownika. |

Powyższe dwa hosty oceniono na podstawie dokumentacji. Nie zostały uruchomione. **Pytanie o wybór hosta i pytanie o sens PULSE są niezależne.** Jeśli gotowy host rozwiązuje problem sesji, nadal warto ocenić kolejkę decyzji, kontrolę wersji wyników i zmianę agenta.

### Próba wartości produktu przed kosztowną decyzją

Proponuję porównać trzy sposoby obsługi identycznego obciążenia. A oznacza używany dziś terminal i ręczną pracę. B oznacza gotowy menedżer agentów z jego własnymi powiadomieniami. C wykorzystuje ten sam host co B i dodatkową warstwę PULSE. Różnica C względem B pokazuje wkład PULSE. Własny host wymagałby dopiero osobnego uzasadnienia.

W każdej serii 12 sesji, dwie kopie tego samego projektu i cztery różne pytania. Wprowadzić także duplikat, anulowanie, prawidłowy test, zmianę wejścia po teście i zwykły komunikat przypominający sukces. Niezależny dziennik określa, które reakcje były prawidłowe. Zmieniać kolejność wariantów i rozkład sesji. Wliczać pominięcia i limit czasu. Mierzyć medianę czasu do poprawnej reakcji, liczbę błędnych adresatów, przegapionych pytań, powtórek alarmów oraz fałszywie aktualnych wyników. Każde narzędzie oceniać względem tego samego celu użytkownika, dopuszczając ręczną kontrolę.

**Proponowany próg wstępny, do ustalenia przed pomiarem.** C daje przynajmniej 20% krótszą medianę czasu niż B bez wzrostu pominięć albo wyraźnie ogranicza błędy przy czasie nie gorszym o więcej niż 10%. W drugim wariancie proponuję co najmniej o połowę mniej pominięć przy co najmniej czterech takich błędach w B w całym badaniu. W obu wariantach wymagane zero pomyłek adresata i fałszywych potwierdzeń w zestawie kontrolnym. Mała próba lub rozbieżne wyniki pozostają nierozstrzygnięte. Progi są roboczym kryterium użyteczności, bez roszczenia do istotności statystycznej.

## 4. Warunki ograniczające skutki pozostałych ryzyk

**R01, R04 i R05.** Jeden przekrój produktu powinien działać nawet po wyłączeniu wszystkich integracji badawczych. Użytkownik otwiera katalog, uruchamia dwie sesje, odnajduje pytanie i rozpoznaje wynik testu. Solution zapisuje wybór projektów, szablon tworzy pliki na starcie, adapter opisuje operacje, a uprawnienie do ich wykonania ma osobne źródło. Utworzenie katalogu z szablonu nie nadaje mu zaufania. LAMB pozostaje samodzielnym badaniem. Przed tworzeniem pełnej refleksji warto wykazać przewagę nad opisem typowanych argumentów w jednym realnym eksperymencie. Własny edytor, SDK rozszerzeń graficznych i LUMEN pozostają poza testem wartości.

**R06.** Dla LINKZ najbezpieczniejszą funkcją demonstracyjną jest lokalny podgląd pakietu. Właściciel widzi projekt źródłowy, odbiorcę, cel, zakres, skrót artefaktu, ograniczenia i czas ważności. Domyślnie wyłączone są treści terminala, pełna historia rozmowy, dane środowiskowe, sekrety i surowy kod. Zmiana odbiorcy lub zawartości unieważnia poprzednią decyzję. Otrzymanie materiałów nie zezwala na wykonanie kodu. Przy wycofaniu dowodu wskazać konkretną zależność do ponownej oceny, zachowując inne źródła. Weryfikacja obejmuje także ścieżki poboczne, np. logi, eksport raportu, TTS i kontekst wysyłany do dostawcy. Potrzebne są osobne testy zgodności z [LINKZ v2](https://github.com/clickbytes/LINKZ/blob/6bb4ebf0248f96c51084122420a3de337b0a9f01/spec/v2/README.md).

**R08.** Stałe wejście i limit przewijania. Osobne pomiary dla 1, 10 i 20 sesji, widoku aktywnego, minimalizacji i ponownego otwierania. Raportować całość wraz z hostem i dodatkami oraz oddzielnie procesy agentów. Uwzględnić pamięć prywatną i dzieloną, zimny start, 95. percentyl opóźnienia klawisza, czas CPU w bezczynności i pamięć po zamknięciu. Dla energii zapisywać mierzone dżule, źródło odczytu i zakres sprzętu. Brak licznika oznacza brak pomiaru. Nie przedstawiać CPU jako energii. Wcześniejsze limity pamięci pozostały hipotezami.

**R09 i R10.** Nazwa pokrywa się z [Pulse dla Claude Code](https://github.com/pulsebridge/pulse) i [Pulse do koordynacji agentów](https://pssah4.github.io/pulse/). Zmianę ułatwi oddzielenie wyświetlanej nazwy od identyfikatorów protokołu. Na makiecie większy efekt od kolejnej zmiany kolorystyki da pole odbiorcy „Projekt / kopia robocza / agent”, jawny zakres paska postępu i kolejka pytań dostępna bez myszy. Głos domyślnie podaje tylko alias i rodzaj zdarzenia. Etykieta przeczytania alertu nie powinna zamykać pytania.

## 5. Decyzja po iteracji

- **Wystarczająco uzasadnione do prototypowania** są wspólny model zdarzeń, kolejka decyzji, czytelne oznaczenie braku danych, wskazanie adresata i wynik testu powiązany z wejściami.
- **Wymagają dowodu** własny host, rzeczywiste działanie obu klientów, przewaga nad gotowymi narzędziami, wiarygodność adapterów na żywych sesjach oraz niskie zużycie zasobów.
- **Pozostają wyłączone w proponowanym eksperymencie** zdalne zatwierdzanie poleceń, automatyczny transfer do innych repozytoriów, obowiązkowy LAMB i wspólne środowisko wykonawcze wszystkich projektów.

Największa zmiana wobec recenzji 01 dotyczy odpowiedzialności. PULSE może pomóc użytkownikowi ocenić wynik od pierwszego dnia, nawet jeżeli niezależny program nadal zarządza terminalami, a projekty badawcze rozwijają się osobno.

