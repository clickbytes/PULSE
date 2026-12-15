# PULSE · Recenzja 03 · Minimalna architektura i odporność na powtórki

**15 grudnia 2026 · Wniosek z przeglądu i lokalnego eksperymentu**

Przyjąłbym jednego właściciela stanu zadania. GUI i TUI pobierają od niego aktualny obraz pojedynczej sesji. CLI może odczytać ten sam obraz jednorazowo. Dzięki temu klienci nie muszą samodzielnie odtwarzać kolejności zdarzeń wszystkich agentów. Sesja terminalowa pozostaje osobną odpowiedzialnością.

## 1. Błąd, którego nie ujawniły 32 testy

Powtórzyłem 32/32 testy poprzedniego modelu. Następnie sprawdziłem jego użycie po stronie widoku, do którego komunikaty mogą docierać ponownie i w zmienionej kolejności.

| Krok | Komunikat | Poprzedni model bez porządkowania | Oczekiwany widok |
|---|---|---|---|
| 1 | Uruchomiono A | A trwa | A trwa |
| 2 | A przeszedł | A zaliczony | A zaliczony |
| 3 | Uruchomiono B | B trwa | B trwa |
| 4 | B nie przeszedł | B błąd | B błąd |
| 5 | Powtórka komunikatu 1 | A trwa | B błąd |
| 6 | Powtórka komunikatu 2 | A zaliczony | B błąd |

Identyfikator przebiegu chronił przed spóźnionym końcem A, dopóki nie powtórzono również jego początku. To rzeczywista luka w takim użyciu modelu. Nie wykazano jej w działającym produkcie ani u dostawcy CLI.

## 2. Próba porównawcza

Dla każdego przypadku ustaliłem oczekiwany wynik końcowy ręcznie. Porównywałem cztery pola obejmujące bieżący test, jego wynik, turę i aktywne pytania. Każdy zestaw zawiera komplet komunikatów oraz określone powtórki. Program wylicza wszystkie różne kolejności tego zestawu.

| Przypadek | Kolejności | Błędy bez porządkowania | Błędy z buforem | Błędy pełnego widoku |
|---|---:|---:|---:|---:|
| Starszy sukces po nowym błędzie | 180 | 165 | 0 | 0 |
| Powtórka pytania przy ponownym połączeniu | 12 | 9 | 0 | 0 |
| Dwa pytania, jedno zamknięte | 12 | 0 | 0 | 0 |
| Zmiana danych unieważnia test | 12 | 10 | 0 | 0 |
| Stary stan po przerwaniu tury | 12 | 8 | 0 | 0 |
| **Suma** | **228** | **192** | **0** | **0** |

Spośród 192 niezgodności w 50 przypadkach pojawił się nieaktualny pozytywny wynik, a w 5 pytanie, które według wzorca nie było już aktywne. Pozostałe różnice dotyczą m.in. stanu tury i identyfikatora testu. To zestaw skonstruowany pod kątem awarii. Pierwszy przypadek stanowi 180 z 228 prób. **Nie należy przeliczać wyniku na częstość błędów w praktyce.**

- **A · bez porządkowania.** Widok stosuje każdy komunikat w chwili odbioru.
- **B · uporządkowane zmiany.** Źródło numeruje komunikaty, widok odrzuca powtórki i czeka na brakujące numery. W eksperymencie bufor jest nieograniczony. W produkcie wymagałby limitu i sposobu odzyskiwania stanu.
- **C · pełny widok pojedynczej sesji.** Źródło tworzy spójny widok po każdej zmianie. Klient przyjmuje wyłącznie nowszą rewizję tego samego projektu, sesji i uruchomienia hosta. Sprawdzono też zgodność po poszczególnych dostawach z najnowszą otrzymaną rewizją.

B i C korzystają z dodatkowej informacji, której A nie posiada. Zakładają poprawną kolejność u właściciela stanu przed dostawą do widoków. Nie porównywano czasu, pamięci ani wielkości komunikatów. Wybór C dla bieżącego widoku wynika z prostoty klienta i zachowania przy luce.

## 3. Kiedy oba rozwiązania zawodzą

| Próba dodatkowa | Zaobserwowany wynik | Konsekwencja |
|---|---|---|
| Brak środkowego komunikatu o zamknięciu pytania | B zatrzymał się na otwartym pytaniu do uzupełnienia luki. C po otrzymaniu nowszego obrazu pokazał przerwanie. | Dla bieżącego stanu preferuję C. |
| Brak ostatniego komunikatu | C zachował nieaktualne pytanie aż do ponownego odczytu. | Po utracie kontaktu pokazać stan niepotwierdzony. Odświeżyć przy powrocie i przed działaniem. |
| Komunikat z poprzedniego uruchomienia o wysokim numerze | C go odrzucił. | Nową tożsamość hosta przyjmować po uzgodnieniu połączenia. Sam większy numer nie wystarczy. |
| Powtórka A trafia do źródła przed numerowaniem | C wiernie pokazał błędny sukces A. | Adapter musi korelować zdarzenia i pamiętać zamknięte przebiegi. Gdy nie potrafi odróżnić powtórki od nowego uruchomienia, wymaga ponownego odczytu albo pokazuje brak pewności. |
| Pytanie otwarto i zamknięto pomiędzy odczytami | Ostatni widok nie zawiera śladu pytania. | Krótka historia decyzji jest osobnym wymaganiem. Migawki nie rekonstruują historii zdarzeń. |

**Ważna granica.** Pełny widok dotyczy niewielkich metadanych. Nie zawiera kopii całego ekranu, bufora terminala, kodu ani promptów. Strumień terminalowy potrzebuje własnej poprawnej kolejności. Nie wolno usuwać jego bajtów według zasady „najnowszy wygrywa”.

## 4. Minimalny podział odpowiedzialności

To granice logiczne. Można je zrealizować jako moduły jednego programu Rust. Osobny proces jest uzasadniony dla części, która musi przetrwać zamknięcie klientów.

| Część | Odpowiada za | Co usunąć z podstawowej wersji |
|---|---|---|
| Projekt i kopia robocza | Otwieranie katalogu bez Git, grupowanie projektów, rozróżnianie dwóch kopii | Obowiązkowy format projektu, wskazywanie stosu przez jeden sztywny typ |
| Obsługa terminala | Start, odczyt, rozmiar, aktywny klient, zakończenie, podłączenie jeśli host to obsługuje | Kilka silników w jednej dystrybucji i własny emulator przed porównaniem gotowych |
| Stan zadania | Przyjmowanie sygnałów, ocena aktualności, kolejka pytań i powiązanie testu z wejściami | Globalny system zdarzeń dla wszystkich projektów, pełne odtwarzanie dziennika w każdym kliencie |
| Klienci | GUI w egui, TUI w Ratatui, komendy i odczyt CLI. Wspólne znaczenie operacji i osobne widoki. | Uniwersalny język kontrolek, pełny debugger, odrębny framework LUMEN |
| Integracje | Konkretne adaptery agentów i wykonawcy testów, opcjonalny głos i podgląd konfiguracji | Publiczny rynek wtyczek, kilka formatów rozszerzeń, automatyczna instalacja przy otwarciu katalogu |

**Minimalny ekran.** Z lewej rozwiązanie i kopie robocze, w centrum terminal, po prawej zwijana kolejka pytań. Na karcie krótka informacja o aktywności, w szczegółach osobno stan tury, testu i aktualność danych. Skrót do pytania przenosi do odpowiedniego miejsca. PULSE nie wprowadza automatycznie odpowiedzi do procesu tylko na podstawie tekstu ekranu. Głos ma jednego nadawcę dla danego zdarzenia. To ostatnie wymaga osobnego testu dwóch klientów.

## 5. Granice laboratorium

| Element | Ocena po iteracji |
|---|---|
| PULSE-LAB | Zachować jako środowisko prób z przypiętymi rewizjami. Nie wymagać pobrania labu do kompilacji produktu. |
| ResearchGraph | Opcjonalny adapter istniejących projektów oraz źródło jednego z szablonów. |
| LINKZ | Lokalny podgląd materiału do przekazania. Do oceny ryzyka eksportu potrzebny osobny test odbiorcy i zawartości. |
| LAMB | Eksperyment offline z pojedynczym typowanym zadaniem. Nie uzależniać protokołu klientów od kompilatora LAMB. |
| NERVE | Opcjonalne operacje na kodzie. Żaden klient nie może wznowić starego planu zapisu na podstawie zachowanego widoku. |

## 6. Werdykt dla kolejnej decyzji

Zachować koncepcję samodzielnego środowiska. Zawęzić własną implementację do tego, co odróżnia pracę z kilkunastoma sesjami od zwykłego przełączania kart. Własny host pozostaje opcją do porównania. Wybór pełnych widoków dla metadanych zmniejsza obowiązki klientów, lecz przenosi odpowiedzialność za prawdę o zadaniu do źródła.

Najważniejszą niewiadomą jest teraz to, które fakty da się odtworzyć po ponownym podłączeniu do konkretnego CLI. Dla każdej integracji potrzebny jest odczyt potwierdzający sesję, aktywne pytania i status tury. Jeśli dany kanał tego nie zapewnia, klient zachowuje terminal i pokazuje ograniczenie. Nie powinien odtwarzać dawnych zgód, głosowo ogłaszać historycznych zdarzeń ani obiecywać aktualności wyniku.

W tej iteracji nie badano rzeczywistych dostaw od agentów, Windows, renderowania, zużycia energii, korzyści czasowej użytkownika ani gotowości do publikacji pod nazwą PULSE. Poprzednie ryzyka pozostają w tych obszarach otwarte.
