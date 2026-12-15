# PULSE i PULSE-LAB · Recenzja przed decyzją o architekturze

**15 grudnia 2026 · Clickbytes · Ocena koncepcji, makiety i stanu projektów**

**Werdykt.** Warto rozwijać lekkie, lokalne środowisko do pracy z wieloma agentami. Najlepszy argument za nim brzmi „wiem, co wymaga mojej decyzji, na jakim kodzie pracował agent i czy wynik jest nadal aktualny”. Własny emulator, pełne IDE, język programowania i autonomiczny koordynator wymagają odrębnych uzasadnień. Uzależnienie użyteczności PULSE od ich wspólnego ukończenia byłoby najdroższym błędem.

**Co jest podstawą oceny.** Przejrzałem obie makiety, opis architektury, dokumentację i wskazane niżej pliki projektów Clickbytes, źródła narzędzi porównawczych oraz dokumentację platform. To recenzja projektu. Nie uruchamiałem porównywanych aplikacji ani testów użytkowników. Funkcje konkurentów są deklaracjami autorów. Podane dalej próby to kryteria oceny, bez uzyskanych wyników. Dokument nie ustala harmonogramu ani nie zatwierdza zakresu wdrożenia.

## 1. Kto i po co miałby otwierać tę aplikację

Najważniejszy użytkownik to programista prowadzący jednocześnie kilka repozytoriów. Zleca dłuższe zadania różnym CLI, wraca do nich po przerwie, czasem zmienia agenta i sam ocenia poprawność wyniku. Na wysokiej klasy stacji roboczej również traci czas, jeśli musi odtworzyć przebieg pracy z kilkunastu terminali.

Wartość dla niego da się sprawdzić trzema pytaniami.

1. **Gdzie jestem potrzebny?** Wśród działających sesji ma znaleźć konkretne pytanie, zobaczyć jego skutki i odpowiedzieć dokładnie raz.
2. **Czy mogę polegać na wyniku?** Ma poznać zakres testu, jego rezultat i wersję plików, której dotyczył. Gdy stan się zmieni, powinien widzieć, co trzeba powtórzyć.
3. **Co mogę przekazać dalej?** Drugi agent lub projekt powinien dostać sprawdzalne dane i ograniczenia, bez domyślnego kopiowania całej prywatnej rozmowy.

Pierwsze dwa pytania uzasadniają samodzielny PULSE. Trzecie prowadzi do LINKZ. Osoba uruchamiająca jeden terminal nie powinna konfigurować metodologii badawczej ani instalować całego laboratorium.

### Próba spójności na jednym przykładzie

Codex pracuje na kopii roboczej LAMB. Agent kończy odpowiedź, lecz test referencyjny jeszcze trwa. Claude w PULSE czeka na decyzję o komendzie. Użytkownik zamyka GUI i przechodzi do TUI. Po udanym teście inny proces modyfikuje plik wejściowy. Wynik ma być przydatny także w NERVE.

| Moment | Co powinien zobaczyć użytkownik | Co dyskwalifikuje rozwiązanie |
|---|---|---|
| Koniec odpowiedzi Codex | „Odpowiedź gotowa · test trwa” | Zielony sukces całego zadania |
| Pytanie Claude | Projekt, kopia robocza, polecenie i zakres oczekiwanej decyzji | Pytanie bez adresata lub zgoda na podstawie samego tekstu terminala |
| Zmiana GUI na TUI | Ten sam proces i jedno aktualne pytanie albo jawna informacja, że tryb jest nietrwały | Cichy restart, ponowne wysłanie polecenia lub zniknięcie pytania |
| Pozytywny test i późniejsza zmiana pliku | „Test przeszedł dla poprzedniego stanu” i lista różnic | Wskazanie aktualnej wersji jako przetestowanej |
| Odbiorca NERVE | Źródło, zakres i propozycja niezależnego sprawdzenia | Automatyczne przyjęcie wyniku albo zapis do drugiego repozytorium |
| LINKZ wyłączony | Cała praca lokalna do momentu przekazania pozostaje dostępna | Brak możliwości otwarcia projektu lub sprawdzenia testu |

To najkrótszy sprawdzian całej koncepcji. Przykład jest hipotetyczny. Nie zakłada działającego kompilatora LAMB.

## 2. Unikalność na tle istniejących rozwiązań

Wycofuję wcześniejszą ocenę 9,5/10. Mieszała atrakcyjność pomysłu z jego rzadkością. Przegląd ujawnił odpowiedniki nawet dla połączeń funkcji, które początkowo wydawały się charakterystyczne.

| Obszar | Co już istnieje według autorów | Konsekwencja |
|---|---|---|
| Sesje Rust, Windows i Linux, GUI oraz TUI | [ThinkTerm](https://github.com/RoversX/ThinkTerm) współdzieli sesje między klientami, grupuje agentów i wyświetla ich stan | Trzeba uzasadnić koszt własnej obsługi terminala |
| Jeden proces zarządzający PTY, CLI, Ratatui i GUI | [asd](https://github.com/benenen/asd) ma taki podział, klasyfikację stanu i obsługę alertów | Najbliższy wzorzec techniczny i punkt odniesienia |
| Uwaga operatora | [Muxel](https://muxel.sh/) ma skrót do kolejnej sesji i powiadomienia. [Pulse](https://github.com/pulsebridge/pulse) ma widok agentów Claude Code i głos | Ważne dla wygody, mało wyróżniające. Istnieje też [drugi Pulse](https://pssah4.github.io/pulse/) dla agentów |
| Konfiguracja | [Agenture](https://agenture.md/) łączy pliki instrukcji, skille i MCP. [Scribe](https://github.com/Naoray/scribe) zapisuje wersje i zestawy per projekt. [Agent Deck](https://github.com/asheshgoplani/agent-deck) przypisuje zasoby sesjom | Kolejny katalog skilli ma niski priorytet wobec wyjaśnienia ich faktycznego użycia |
| Diagnostyka | [Agent Customization Inspector](https://github.com/ota-meshi/agent-customization-inspector) pokazuje konfigurację i wyraźnie ogranicza wnioski o jej załadowaniu | Wartość może dać powiązanie konfiguracji ze zdarzeniami konkretnego uruchomienia |
| Przekazywanie pracy | [Codex–Claude Handoff](https://github.com/siglernir-ai/codex-claude-handoff) utrwala stan, zakres i weryfikację w repozytorium | Sam plik przekazania jest słabym wyróżnikiem |
| Pamięć i grafy | [Haft](https://github.com/m0n0x41d/haft) śledzi decyzje i dezaktualizację dowodów. [Code System Graph](https://github.com/dertin/code-system-graph) analizuje wpływ zmian w wielu repozytoriach | LINKZ musi wykazać jakość konkretnych rekomendacji |
| Własny edytor | [VS Code](https://code.visualstudio.com/docs/agents/run/sessions/manage-sessions) rozwija własne zarządzanie sesjami agentów | Koszt zastępowania edytora trzeba porównać z otwieraniem pliku w obecnym IDE |

**Wniosek o nazwie.** PULSE może pozostać nazwą roboczą. Przed publiczną dystrybucją warto rozstrzygnąć mylenie produktów w wyszukiwarce, nazwę pliku wykonywalnego i identyfikatory pakietów. To obserwacja produktowa, bez oceny prawnej.

**Najmocniejsza hipoteza wyróżnika.** Po zmianie narzędzia lub rewizji PULSE potrafi w jednym widoku wyjaśnić, co było dostępne agentowi, co faktycznie potwierdził, której wersji dotyczy test i które decyzje w innych projektach trzeba ponownie sprawdzić. Nie znalazłem podstaw do przypisania tej kombinacji wyłączności. Liczy się mierzalna oszczędność czasu i liczba unikniętych pomyłek względem istniejącego zestawu narzędzi.

## 3. Ocena warstw produktu

| Warstwa | Ocena | Uzasadnienie i granica odpowiedzialności |
|---|---|---|
| Samodzielna aplikacja | Warunkowo trafna | Ma sens przy obsłudze GUI i pracy w zwykłym terminalu bez otwierania IDE. Wtyczka VS Code pozostaje uczciwym wariantem porównawczym. Fork IDE nie rozwiązuje podstawowego problemu ciągłości. |
| Rust | Trafny kandydat | Jeden stos dla procesów, zdarzeń i dwóch klientów. Język nie gwarantuje szybkiego startu, małego zużycia GPU ani łatwego wdrażania wtyczek. |
| Rdzeń | Zachować mały | Tożsamość projektu i sesji, komendy, zdarzenia, routing decyzji, reguły dostępu i minimalna historia zadania. Obsługa języków, dostawców i badań poza rdzeniem. |
| Terminal i procesy | Krytyczne ryzyko | Jedna instancja zarządza żywym PTY, ekranem i wyjściem. Jeśli ma przetrwać zamknięcie GUI, musi funkcjonować poza nim. Można wykorzystać istniejący multiplekser. |
| CLI, TUI i GUI | Spójne pod warunkiem | Ten sam skutek działania i te same dane. CLI wspiera automatyzację, TUI obsługę klawiaturą, GUI równoległy podgląd. Różne komponenty widoku są uzasadnione. |
| Edytor i pełne IDE | Rozdzielić | Podgląd kodu, zmian i diagnostyki od razu pomaga ocenić wynik. Debugger, LSP, refaktoryzacja i pełny edytor to kosztowne funkcje opcjonalne. |
| Adaptery agentów | Wysoka wartość | Adapter odpowiada za konkretne narzędzie i wersję protokołu. Dostawca, model i profil są parametrami. Zwykła powłoka bez agenta pozostaje pełnoprawną sesją. |
| Powiadomienia | Zachować | Alert wynika ze zmiany stanu. Pierwszeństwo mają pytania, bez których agent nie może kontynuować pracy. Rozróżnić odczytanie, rozstrzygnięcie i wygaśnięcie. Głos i treść powiadomień są lokalną preferencją. |
| Solution i projekty | Zachować | Solution przechowuje wybór projektów, konfigurację i widok. Ten sam projekt może trafić do kilku rozwiązań. Nazwa folderu nie wystarcza do identyfikacji kopii roboczej. |
| Szablony | Uprościć | Generator startowy, wersja źródła i podgląd zmian. Brak trwałego wymogu synchronizacji. Przy nakładających się plikach pokazać konflikt i pochodzenie. |
| Wtyczki | Zawęzić | Ustalić jeden sposób odkrywania funkcji i zgłaszania błędów. Wbudowane moduły i jeden protokół zewnętrzny wystarczą do oceny. Własny język widoków, WASM i ABI bibliotek dynamicznych zwiększają koszt utrzymania. |
| Skille, MCP, instrukcje | Przeprojektować | Osobno intencja użytkownika, pliki, przewidywane zastosowanie i potwierdzony stan sesji. Konieczny podgląd zmian przed zapisem. |
| LUMEN | Wstrzymać wydzielenie | Wspólne style i kontrolki mogą pozostać w PULSE. Oddzielny framework uzasadniłby drugi realny klient i udokumentowany brak w dostępnych bibliotekach. |

## 4. Trzy różne znaczenia słowa „wznów”

| Potrzeba | Gdzie żyje stan | Jak uczciwie opisać granicę |
|---|---|---|
| Otwieram TUI zamiast GUI | Proces utrzymujący terminal i program potomny | Wróć do tego samego procesu, dopóki istnieje host. Zapis ekranu nie odtwarza procesu po restarcie komputera. |
| Ponownie włączam tego samego agenta | Historia i mechanizm konkretnego dostawcy CLI | Wznów rozmowę, jeśli wersja narzędzia to umożliwia. Dostęp do historii nie oznacza zachowania uruchomionych narzędzi. |
| Zmieniam Codex na Claude | Projekt i jawny zapis zadania | Utwórz nową rozmowę z celem, zmianami, testami, ograniczeniami i pytaniami. Nie przenoś aktywnych zgód, sekretów ani wewnętrznych uchwytów. |

W praktyce jedno zadanie może obejmować kilka sesji, a w jednej sesji może być wiele tur. Zapis zadania musi istnieć poza obrazem terminala. Dla zwykłego uruchomienia bez trwałości wystarczy proces lokalny aplikacji. Jeśli użytkownik ma przełączać żywą sesję między klientami, niezależny właściciel jej procesu jest konieczny już podczas uruchomienia.

### Konsekwencje techniczne

- **Jedno wejście.** Dla danego PTY proponuję jednego aktywnego klienta sterującego wejściem i rozmiarem. Pozostali obserwują. Przejęcie sterowania jest widoczne. Przy zmianie rozmiaru klienta trzeba odtworzyć aktualny ekran, również w programie pełnoekranowym.
- **Odczyt niezależny od renderowania.** Ukryta karta przestaje rysować. Proces zarządzający terminalem nadal odbiera i przetwarza strumień. W razie przeciążenia wolno połączyć odświeżenia widoku, lecz porzucenie losowych bajtów może zepsuć stan emulatora. Historia ma limit.
- **Jeden właściciel PTY.** [Ratatui](https://docs.rs/ratatui/latest/ratatui/struct.Terminal.html) renderuje własne bufory. Programowi potomnemu potrzebny jest jeszcze emulator. [alacritty_terminal](https://docs.rs/alacritty_terminal/latest/alacritty_terminal/term/struct.Term.html) ma model ekranu i [własną warstwę TTY](https://docs.rs/alacritty_terminal/latest/alacritty_terminal/tty/index.html). [portable-pty](https://docs.rs/portable-pty/latest/portable_pty/) warto porównać jako alternatywę dla warstwy PTY. Łączenie dwóch właścicieli zasobu byłoby błędem.
- **Dwa systemy.** [Windows ConPTY](https://learn.microsoft.com/en-us/windows/console/creating-a-pseudoconsole-session) wymaga poprawnej obsługi równoległego wejścia, wyjścia i zamykania. [Linux](https://man7.org/linux/man-pages/man2/TIOCSWINSZ.2const.html) powiadamia grupę pierwszoplanową o zmianie rozmiaru. Potrzebne próby z PowerShell, Bash, interaktywnym CLI, polskimi znakami, szerokimi znakami, wklejaniem wielu wierszy i Ctrl+C. Praca przez SSH wymaga osobnego sprawdzenia.
- **Przyłączanie klientów.** Lokalny kanał musi rozpoznawać uprawnionego użytkownika. Odłączenie, awaria klienta, utrata hosta oraz świadome zakończenie sesji są różnymi zdarzeniami. Powrót z uśpienia nie może odtwarzać dawnych poleceń ani ponownie wysyłać zgód.

## 5. Agent, stan i granice zaufania

**Dwa tryby obsługi.** Terminal przekazuje klawisze do aktywnego programu. Osobny formularz „Ask Codex” ma sens, gdy aplikacja zna adresata i potrafi skierować wiadomość do konkretnej rozmowy. Gdy CLI zakończyło się i na ekran wróciła powłoka, aplikacja musi zatrzymać zaplanowaną wysyłkę. Przycisk do przeglądu prośby w trybie ogólnym powinien przenosić do sesji. Zdalne zatwierdzenie wymaga potwierdzonego, nadal aktywnego żądania.

Warto korzystać z [Agent Client Protocol](https://agentclientprotocol.com/protocol/overview) tam, gdzie jest obsługiwany. Nawet [odtworzenie rozmowy w ACP](https://agentclientprotocol.com/protocol/session-setup) zależy od deklarowanej możliwości. [Codex App Server](https://developers.openai.com/codex/app-server/) wystawia zdarzenia i zgody. [Codex hooks](https://developers.openai.com/codex/hooks) i [Claude Code hooks](https://code.claude.com/docs/en/hooks) pozwalają obserwować część cyklu pracy. Nie zakładałbym jednej identycznej semantyki we wszystkich wersjach.

| Stan | Przykład | Dopuszczalny wniosek |
|---|---|---|
| Proces | działa, zakończony, kod wyjścia | Stan procesu |
| Tura agenta | pracuje, zakończona, przerwana, nieznana | Co wydarzyło się z odpowiedzią |
| Prośba | oczekuje, rozpatrzona, wygasła | Czy potrzebna jest reakcja człowieka |
| Sprawdzenie | niewykonane, w toku, zaliczone, błąd, nieaktualne | Czy dany test przeszedł dla wskazanych wejść |
| Odbiór zadania | otwarte, gotowe do oceny, przyjęte, odrzucone | Czy spełniono ustalone kryterium odbioru |

Każdy sygnał ma źródło, identyfikator i czas. Natywne zdarzenie ze znanej sesji ma pierwszeństwo przed heurystyką ekranu. Napis „success” w logu, cisza przez minutę i sygnał dźwiękowy są poszlakami. Gdy nie wiadomo, pokazać „brak danych”. Zakres procentów dotyczy wskazanego zadania, np. 72 z 100 prób, a nie ukończenia całej rozmowy.

**Co zapisać przy wyniku.** Identyfikator projektu, kopię roboczą, wersję HEAD o ile istnieje, stan zmienionych i istotnych nieśledzonych plików, polecenie i wersje narzędzi, zakres testu, jego rezultat, czas i odsyłacz do artefaktu. Zmiana w trakcie testu obniża pewność powiązania. Gdy nie znamy pełnych zależności, jawnie oznaczamy niepewność. Sama niezmieniona nazwa gałęzi ani SHA commita nie obejmuje lokalnych poprawek. Dla katalogu bez Git wystarczy jawnie określona lista wejść i ich skróty. Nie kopiujemy bez potrzeby całego źródła, środowiska ani treści terminala.

**Inspektor kontekstu.** Dla każdego elementu trzeba rozróżnić cztery informacje. Plik istnieje, reguły CLI przewidują jego użycie, narzędzie zgłosiło wczytanie, zastosowanie pozostaje nieweryfikowalne. Nawet wczytanie instrukcji nie dowodzi, że model się do niej zastosował. [Codex](https://developers.openai.com/codex/guides/agents-md) buduje łańcuch instrukcji przy starcie z uwzględnieniem katalogu i nadpisań. [Claude Code](https://code.claude.com/docs/en/memory) obsługuje importy i może doczytywać pliki podczas pracy. Zmiana profilu w działającym procesie nie gwarantuje zmiany jego kontekstu. Koszt w tokenach oznaczać jako pomiar, oszacowanie lub brak danych.

**Konfiguracja projektu.** Gdy jeden projekt należy do dwóch rozwiązań, profile sesji nie mogą na zmianę nadpisywać tych samych plików globalnych. Preferować mechanizmy lokalne obsługiwane przez CLI. Przy braku izolacji pokazać ograniczenie i zakres zmiany. Projekt może sugerować skille, serwery MCP lub hooki. Samo otwarcie katalogu wystarcza do pasywnej inspekcji, uruchomienie kodu wymaga ustalonego zaufania. Dobrą referencją jest [Workspace Trust](https://code.visualstudio.com/docs/editing/workspaces/workspace-trust). Udostępnienie treści innemu projektowi lub dostawcy to oddzielna decyzja. Domyślna mowa powinna ograniczać się do rodzaju zdarzenia i bezpiecznego aliasu.

**Granice wtyczek.** Oddzielny proces ułatwia przerwanie pracy i pomiar zasobów. Bez ograniczeń systemowych może nadal mieć pełne uprawnienia użytkownika. Deklaracja w TOML nie stanowi izolacji. [Rust nie gwarantuje stabilności natywnego ABI](https://doc.rust-lang.org/reference/items/external-blocks.html). Wersjonowane komunikaty i uzgadnianie obsługiwanych operacji są bardziej przewidywalne. Protokół wtyczek, ACP, MCP i formaty LINKZ pełnią różne role. Wbudowany agent nie powinien móc przyznać sobie uprawnień samym odkryciem komendy.

## 6. Ocena obu makiet

Pierwsza makieta z głównym terminalem lepiej wyjaśnia podstawową funkcję produktu. Druga z kodem LAMB i panelem LINKZ dobrze pokazuje maksymalny układ laboratorium. Zachowałbym obie jako przykłady tej samej aplikacji. Układ laboratoryjny byłby zbyt ciasny jako jedyny ekran.

| Konkret na makiecie | Decyzja recenzencka |
|---|---|
| Ciemny grafit, mięta, bursztyn i kompaktowe drzewo | Zachować kierunek. Dodać tekst lub kształt do każdego stanu. Nie polegać na pulsowaniu. |
| Nazwa repozytorium i agent w zakładce | Dodać krótkie rozróżnienie kopii roboczej lub zadania, zwłaszcza dla dwóch sesji Codex w LAMB. |
| „Completed” oraz pojedynczy zielony znak | Zastąpić precyzyjnym „Odpowiedź gotowa”, „Test 48/48” lub „Przyjęte”. Obok testu dać dostęp do danych o wersji. |
| „72 / 100” i „Reference sum” | Opisać, co liczy pasek. Suma liczb od 1 do 1 000 000 wynosi 500 000 500 000. To wartość kontrolna. Badanie szybkości wymaga danych, których kompilator nie zredukuje do stałej, i jawnego rozdzielenia kompilacji od wykonania. |
| Pole „Ask Codex” przy terminalu | Wskazać aktywnego odbiorcę, rozdzielić edycję polecenia powłoki od wiadomości do agenta. |
| Trzy karty i trzy panele | Na małym ekranie dać pierwszeństwo terminalowi. Dla 12–20 sesji potrzebna filtrowana kolejka pytań, szybki wybór i powrót do poprzedniego miejsca. |
| „Review impact” obok działającego eksperymentu | Pokazać podstawę rekomendacji i status wyniku. Jeśli trwa test, widok może pokazać zależności, bez sugerowania sprawdzonego rezultatu. |
| Głos i skrót Ctrl+Space | Ograniczyć powtórki po przełączeniu GUI/TUI. Udostępnić zmianę skrótu i tryb bez animacji. Sprawdzić konflikt z uzupełnianiem i aplikacjami wewnątrz terminala. |

[PhotoCraft](https://github.com/storytold/photocraft) pokazuje sens oddzielenia silnika od poleceń interfejsu. [Cargo.toml](https://github.com/storytold/photocraft/blob/main/Cargo.toml) i [opis Craft](https://github.com/storytold/craft-libs/blob/main/docs/craft-framework.md) potwierdzają zależność od konkretnych rewizji własnych forków egui i winit. Przy pilnowaniu minimalizmu punktem odniesienia powinno być standardowe egui i niewielka biblioteka stylów. O przejęciu Craft powinny decydować koszt utrzymania, dostępność z klawiatury, IME, czytelność czcionek przy 125–150% DPI i płynność terminala pod obciążeniem. [Żądanie odmalowania w egui](https://docs.rs/egui/latest/egui/struct.Context.html) umożliwia sterowanie odświeżaniem. Nie dowodzi niskiego poboru energii.

## 7. Spójność projektów Clickbytes

Poniższe odsyłacze wskazują zbadane rewizje. Propozycje z rozmowy nie zmieniają statusu istniejącego kodu.

### ResearchGraph · najlepszy sprawdzian uniwersalności

[Instrukcja CLI przy c5fb7d6](https://github.com/clickbytes/research-boilerplate/blob/c5fb7d60469000b1b6222882eacb2380b08612d7/docs/AGENTS-CLI.md) opisuje odkrywanie operacji, odpowiedź `researchgraph-agent/1`, pole `ok` i kod wyjścia. Niektóre odpowiedzi zawierają jedynie `data.text`. Widok drzewa hipotez potrzebuje rzeczywistych danych strukturalnych. Brak danych nie oznacza zera hipotez. Pusta kolejka może sygnalizować oczekiwanie na autora.

ResearchGraph ma dwie niezależne role. Jest jednym ze źródeł szablonów oraz przykładem istniejącego formatu pracy rozpoznawanego przez adapter. Użytkownik może otworzyć wcześniejszy fork bez utworzenia go w PULSE. Może też zrezygnować z metodologii. Rozpoznanie pliku `research.py` samo w sobie nie upoważnia do jego wykonania. Nie zakładałbym migracji sprawnego CLI do LAMB przed wykazaniem korzyści.

### LINKZ · najlepiej dopasowane rozszerzenie koncepcyjne

[Projekt v2 przy 6bb4ebf](https://github.com/clickbytes/LINKZ/blob/6bb4ebf0248f96c51084122420a3de337b0a9f01/spec/v2/README.md) zawiera robocze schematy. [Dokumentacja](https://github.com/clickbytes/LINKZ/blob/6bb4ebf0248f96c51084122420a3de337b0a9f01/README.md) określa demonstrator jako symulację. [Assessment](https://github.com/clickbytes/LINKZ/blob/6bb4ebf0248f96c51084122420a3de337b0a9f01/spec/v2/assessment.schema.json) już rozróżnia m.in. integralność, niezależność, przydatność, dostarczenie, przyjęcie i autoryzację. To przemawia za wykorzystaniem istniejących pojęć przy wymianie wyników.

PULSE powinien umieć pokazać test lokalnie bez LINKZ. Dopiero jawne zgłoszenie wyniku do wymiany tworzy przesyłkę LINKZ. Czas procesora, kolejne linie terminala i zmiany fokusu nie wymagają obiektów wiedzy. Reguły wydawania poleceń w PULSE nie zastępują [reguł wymiany](https://github.com/clickbytes/LINKZ/blob/6bb4ebf0248f96c51084122420a3de337b0a9f01/docs/03-KNOWLEDGE-EXCHANGE/README.md). Odbiorca może przejrzeć zgłoszenie i je odrzucić.

Należy rozdzielić trzy grafy. Solution zawiera projekty. Graf zależności technicznych opisuje np. użycie biblioteki. Graf dowodów mówi, która decyzja opierała się na których danych. Tylko ostatnia relacja uzasadnia ostrzeżenie o wycofaniu konkretnego dowodu. Gdy pozostaje niezależne wsparcie, odbiorca powinien ponownie ocenić wniosek. Samo wycofanie nie uprawnia do automatycznego cofania cudzych zmian.

### LAMB · trzy różne hipotezy badawcze

[Aktualna hipoteza przy a7215a8](https://github.com/clickbytes/LAMB/blob/a7215a81d4ee4fee7157271aa063ae729ce6606b/HYPOTHESIS.md) dotyczy tokenów na zaakceptowane zadanie przy równoważnym katalogu operacji i progu poprawności względem Python + MCP. [Stan projektu](https://github.com/clickbytes/LAMB/blob/a7215a81d4ee4fee7157271aa063ae729ce6606b/README.md) nadal opisuje wersję roboczą i brak zamkniętej iteracji.

| Teza | Właściwe porównanie | Co nie wystarcza do jej uznania |
|---|---|---|
| Typowane polecenia obniżają koszt pracy LLM | Ten sam model, operacje, wyszukiwanie funkcji, wejścia i kryteria. Python + MCP, bezpośrednie wywołania strukturalne i LAMB. Liczyć również błędy i naprawy. | Mniejsza liczba znaków w poprawnym przykładzie |
| Nakładka na Rust upraszcza rozwój | Ręczny Rust, biblioteka lub makra Rust oraz wygenerowany Rust. Ocenić diagnostykę w oryginalnym pliku, kompilację, alokacje i zachowanie programu. | Jedna funkcja, która się kompiluje |
| LAMB ułatwia naukę samodzielnego programowania | Początkujący rozwiązują równoważne nowe zadania w LAMB i Pythonie. Sprawdzić rozumienie, naprawę i samodzielne powtórzenie po przerwie. | Lepszy wynik modelu językowego |

Generowanie Rust oszczędza pracę nad kodem maszynowym. Pozostawia projektowi reguły typów, kopiowania, własności, błędów, stabilności biblioteki i mapowania [diagnostyki Cargo](https://doc.rust-lang.org/cargo/reference/external-tools.html). „.NET dla Rust” jest zbyt szerokim kryterium odbioru. [bevy_reflect](https://docs.rs/bevy_reflect/latest/bevy_reflect/) i [Rhai](https://docs.rs/rhai/latest/rhai/) warto potraktować jako punkty odniesienia dla refleksji i skryptów. Do opisu polecenia z parametrami wystarcza jawny deskryptor. Pełnej refleksji aplikacji nie uzasadnia sam formularz.

Rozróżniłbym plan typowanych operacji od reprezentacji ogólnego programu z pętlami i funkcjami. Przepisanie pierwszego na składnię drugiego nie rozwiązuje semantyki programu. Jeśli użytkownik ma móc uczyć się LAMB samodzielnie, narzędzia języka muszą działać bez PULSE, LINKZ i dostępu do LLM. Samodzielny wynik kompilacji oraz kompilator wymagający zainstalowanego Rust to dwie różne obietnice dystrybucyjne.

### NERVE · ograniczona edycja i weryfikacja kodu

Na sprawdzonej gałęzi [main](https://github.com/clickbytes/NERVE/blob/main/README.md) README prezentuje Research Boilerplate. Właściwy [NERVE Bridge przy 715c4a7](https://github.com/clickbytes/NERVE/blob/715c4a776021b45284c37f7d146dd5bcddf2665f/README.md) na gałęzi `research/nerve-repository-migration` planuje i weryfikuje precyzyjne edycje obiektów programu w ograniczonym zakresie C# i Pythona. Opisane uruchomienie wymaga własnego zestawu narzędzi .NET i Python. PULSE nie powinien ich wymagać do zwykłego uruchomienia.

[JSONL v1](https://github.com/clickbytes/NERVE/blob/715c4a776021b45284c37f7d146dd5bcddf2665f/protocol/v1/README.md) wiąże uchwyty i plany z procesem i stanem plików. Po zmianie trzeba ponownie rozpoznać cel. [MCL v1](https://github.com/clickbytes/NERVE/blob/715c4a776021b45284c37f7d146dd5bcddf2665f/protocol/mcl/v1/README.md) określa kolejność kroków. Późniejszy błąd nie cofa wcześniejszych zapisów. LAMB może zlecić taką procedurę. Szczegóły edycji pozostają po stronie NERVE. W przypadku niepowodzenia PULSE pokazuje wykonane zmiany oraz pozostałe kroki.

[Rejestr dowodów](https://github.com/clickbytes/NERVE/blob/715c4a776021b45284c37f7d146dd5bcddf2665f/evidence/index.md) podaje 202 udane próby skryptowe na 208 dla określonych historycznych artefaktów. Nie dowodzi to przewagi czasowej nad LLM ani obsługi pięciu języków. Drabinkę pięciu języków i dziesięciu poziomów należy traktować jako cel badań.

### PULSE-LAB · osobne miejsce porównań

**Popieram oddzielenie laboratorium od repozytorium produktu.** PULSE musi dać się zbudować i uruchomić bez całego drzewa eksperymentów. PULSE-LAB może być zwykłym rozwiązaniem otwieranym przez PULSE. Kontrole integracyjne muszą także dać się odtworzyć bez działającego GUI i bez sprawnego prototypu LAMB.

- [LINKZ](https://github.com/clickbytes/LINKZ/blob/6bb4ebf0248f96c51084122420a3de337b0a9f01/docs/DEPENDENCIES.md) przypina LAMB `6e4ad6d`, OmniThreads i MATTER. Badana gałąź główna LAMB wskazuje `a7215a8`. Dwie różne rewizje są dopuszczalne, jeśli raport przypisuje je do dwóch różnych ról. Nie wolno ich po cichu utożsamiać ani aktualizować.
- [Gitlink](https://git-scm.com/docs/gitsubmodules) identyfikuje commit. Do odtworzenia środowiska potrzebne są również wersje narzędzi, konfiguracja, dane, stan lokalnych zmian i polecenie. W przypadku usług LLM zachować parametry i wyniki, bez obietnicy identycznej odpowiedzi przy ponownym uruchomieniu.
- Submoduły są uzasadnione dla komponentów, które faktycznie trzeba razem zbudować w kontrolowanej próbie. Referencje wizualne i materiały porównawcze mogą pozostać odsyłaczami do rewizji. Zależności Rust pozostają pod kontrolą Cargo. OmniThreads powinien wejść do próby dopiero z konkretnym zadaniem, którego zwykły mechanizm współbieżności nie spełnia wystarczająco dobrze.
- [Dokumentacja Git](https://git-scm.com/docs/git-worktree) ostrzega o ograniczeniach wielu kopii roboczych superprojektu z submodułami. Dla równoległych agentów rozważyć worktree w pojedynczym repozytorium roboczym bez takich ograniczeń albo osobne klony. Chronić powtarzalny zestaw laboratoryjny przed bieżącymi zapisami agentów.

## 8. Kto jest źródłem prawdy

| Pytanie | Właściciel | Granica |
|---|---|---|
| Co zawiera rozwiązanie i który projekt oglądam? | PULSE | Wspólne rozwiązanie nie przyznaje dostępu do innych projektów |
| Czy sesja żyje i kto steruje terminalem? | Właściciel PTY | Ekran nie rozstrzyga poprawności zadania |
| Co załadowano i czego dotyczy zgoda? | Agent i jego obsługiwany protokół | W razie braku sygnału inspektor zgłasza ograniczenie |
| Jaki jest wynik testu? | Wykonawca testu i zachowany zapis wejść | Wynik dotyczy wskazanego stanu i zakresu |
| Jak rozumieć rekord badawczy? | Metodologia projektu, np. ResearchGraph | Adapter nie nadaje statusów naukowych |
| Jak wykonać operację na kodzie? | Właściwe narzędzie, np. NERVE | Język wywołujący nie przedłuża ważności planu |
| Co oznacza skrypt LAMB? | Specyfikacja i narzędzia LAMB | Skrypt nie przyznaje uprawnień |
| Który wynik przekazano i gdzie jest używany? | LINKZ i decyzja odbiorcy | Zależność techniczna nie jest dowodem |
| Która kombinacja wersji została zmierzona? | PULSE-LAB | Eksperyment nie zmienia automatycznie konfiguracji produktu |

## 9. Próby, które mogą zmienić werdykt

Poniższe kryteria są propozycją do przyszłej decyzji. Nie są kolejnymi etapami prac.

| Pytanie | Porównanie | Kiedy ograniczyć zakres |
|---|---|---|
| Czy własna aplikacja skraca pracę operatora? | Ten sam zestaw 12 sesji i zdarzeń w PULSE, ThinkTerm lub asd oraz terminalu używanym na co dzień. Zmieniać kolejność, osobno mierzyć czas do poprawnej decyzji, pominięcia i działania w złym projekcie. | Gdy istniejący terminal z małym dodatkiem osiąga taki sam wynik i jest tańszy w utrzymaniu |
| Czy trzeba tworzyć własną warstwę sesji? | Intensywny strumień danych, aplikacja pełnoekranowa, zamknięcie GUI 120×40, podłączenie TUI 80×24, jedna odpowiedź i powrót. Windows i Linux, ten sam proces, poprawny ekran, kontrolowane zamknięcie. | Gdy istniejący host spełni te warunki, preferować integrację. Duplikacja wejścia lub utrata decyzji blokuje obietnicę trwałości. |
| Czy można ufać sygnałom? | Koniec tury przed testem, anulowanie, duplikat, spóźniona wiadomość, zerwane połączenie, ponowne dołączenie i zmiana danych. Osobno liczyć fałszywe sukcesy i nadmierne użycie „nieznane”. | Każdy przypadek błędnego automatycznego uznania sukcesu w kontrolowanej próbie wymaga korekty przed deklaracją niezawodności |
| Czy inspektor pomaga? | Dwa profile nad tym samym repozytorium, kolizja skilli, instrukcja w podkatalogu i różne katalogi startowe. Ocenić czas wykrycia i zgodność z tym, co potwierdza agent. | Jeżeli stan wykonania nie jest obserwowalny, ograniczyć obietnicę do inspekcji konfiguracji |
| Czy LINKZ poprawia decyzje? | Identyczne zadania z ręcznym przekazaniem i z LINKZ. Jeden wynik trafny, jeden podobny słownie, jeden wycofany, jeden z niezależnym wsparciem. Mierzyć trafność i pominięcia, czas oceny i zbędne powtórzenia. | Gdy koszt czytania błędnych rekomendacji przewyższa oszczędność, zachować ręczne przekazanie |
| Czy LAMB dodaje wartość? | Rozdzielić naukę, koszt LLM i wykonanie. Dla kosztu policzyć wszystkie próby, łącznie z nieudanymi, dzieląc przez liczbę zaakceptowanych zadań. Przy zerze sukcesów zgłosić brak sukcesu. | Brak przewagi w jednej kategorii wycofuje tę konkretną tezę, bez automatycznego odrzucenia pozostałych |
| Czy modularność jest realna? | Wyłączyć LINKZ, LAMB, NERVE, Git i mowę. Otworzyć pusty folder, użyć terminala i obsłużyć drugi projekt. Zmierzyć awarię wtyczki oraz próbę otwarcia niezaufanego szablonu. | Jeżeli opcja uruchamia się bez potrzeby, blokuje start lub zmienia uprawnienia, granice modułów wymagają korekty |

### Jak sprawdzić minimalizm

Wcześniejsze wartości 25 MB dla TUI, 80 MB dla GUI i 0,1% CPU były aspiracjami. Nie powinny służyć jako obietnice. Porównanie pustego terminala z całym Visual Studio nie odpowie na pytanie o koszt równoważnej pracy.

Porównać te same rozmiary terminala, liczbę i długość linii historii, odtwarzany strumień, rozdzielczość ekranu oraz 1, 10 i 20 sesji. Raportować osobno koszt klienta, procesu sesji, wtyczek oraz całego drzewa wraz z agentami. Na Windows i Linuksie opisać metodę uwzględniania współdzielonej pamięci. Mierzyć zimny i ciepły start do pierwszego przyjętego klawisza, 95. percentyl czasu od klawisza do widocznego efektu, aktywność w bezczynności, zachowanie po minimalizacji i pamięć po wielokrotnym otwieraniu i zamykaniu sesji. Energię mierzyć tylko wtedy, gdy jest dostępny wiarygodny pomiar z opisanym zakresem. Zużycie CPU samo jej nie wyznacza.

## 10. Konkluzja przed planowaniem

**Zachować** terminal jako główną przestrzeń pracy, rozwiązania obejmujące niezależne projekty, wspólne operacje CLI/TUI/GUI, kolejkę decyzji, sprawdzalny wynik zadania i możliwość używania PULSE bez labu.

**Zmienić** znaczenie statusów, rozdzielić terminal od klienta agenta, ograniczyć obietnicę inspektora do obserwowalnych danych, oddzielić deklarowane funkcje od uprawnień oraz rozróżnić projekty, eksperymenty i zależności.

**Pozostawić otwarte** własny host albo użycie istniejącego, włączenie Craft, nazwę publiczną, optymalny format badań i sens pełnego edytora. Nie ma jeszcze danych uzasadniających własny framework UI, język wymagany przy starcie czy automatyczne propagowanie decyzji.

**Najmocniejszy argument przeciw całemu przedsięwzięciu** to możliwość rozwiązania codziennego problemu gotowym multiplekserem, prostą wtyczką i dobrze prowadzonym zapisem przekazania. Jeśli takie połączenie okaże się równie dobre, wartościową częścią PULSE pozostaną narzędzia pracy z projektem i wynikami. Jeśli podczas zmiany klienta, agenta albo wersji kodu regularnie gubi ono istotny stan, powstaje konkretne uzasadnienie samodzielnego środowiska.

