# Badanie samo opisuje swoje dane

**Stan: plan** · zrobione: odczyt `.data.json` i CSV (Folder, Git), tabela, kształt i niezgodności, opis poziomej osi wykresu; zostało: wykresy tworzone z deklaracji, plik pomocniczy w `research-kit`, podgląd bez opisu, inne formaty

Propozycja z 2026-12-19. Odpowiada na uwagę właściciela: CSV to jeden z wielu formatów, a badanie, na przykład w Pythonie, powinno samo określać format danych wyjściowych.

**Zmiana z 2026-12-19:** właściciel zdecydował, że zaczynamy bez starych plików i bez przenoszenia, a inne formaty to najwyżej eksport. Opis danych jest częścią nowej struktury badania: [RESEARCH-STRUCTURE-PL.md](RESEARCH-STRUCTURE-PL.md).

Przykład w makiecie jest dostępny pod `design/mockup/workbench.html#shot=datatype`.

## 1. W skrócie

1. Program badawczy zapisuje dwa pliki: **dane** i **opis danych**.
2. Opis mówi, co jest w danych: kolumny, rodzaj wartości, jednostka, zwykłe słowa, co oznacza puste pole i jak to narysować.
3. PULSE czyta opis i dobiera do niego tabelę oraz wykres. **Nie uruchamia programu.**
4. Typ jest więc danymi, a nie kodem PULSE. Nowe badanie z nowym rodzajem wyniku nie wymaga zmiany w PULSE. To jest ten „dynamiczny typ”.
5. Dane leżą w CSV. Inne formaty to eksport, a opis wygląda dla nich tak samo.

## 2. Kształty używane przez reguły sprawdzeń

PULSE zna dwa kształty danych, oba wpisane w kod:

| Kształt | Gdzie | Ograniczenie |
|---|---|---|
| CSV i plik z opisem tezy | `src/rules.rs` | Dwie reguły: `exp-v1` (porównanie z exp(s), w procentach) i `budget-v1` (pomiar minus limit, w ms). Jednostka i sposób porównania są częścią reguły. |
| `*.samples.json` | `src/solution/projection.rs` | Jedna jednostka, jeden próg i lista liczb. |

Inne wyniki, na przykład mapa temperatury, mogą zadeklarować kolumny, jednostki i osie we własnym opisie danych.

## 3. Opis danych

Plik leży obok danych i nazywa się tak samo, z końcówką `.data.json` (`seed.csv.data.json` albo `seed.data.json`). PULSE czyta go tylko w powiązaniu o roli **Dane**. Przykład dla danych testowych SEED (klucz `pulse` dostanie neutralną nazwę, bo format będzie należał do `research-kit`, a nie do PULSE):

```json
{
  "pulse": "data-v1",
  "name": "seed",
  "title": "Scan over a grid",
  "path": "seed.csv",
  "format": "csv",
  "hash": "sha256:4542a486e38f903d52df95148932935334e1badce391fd8471bd8ae2209dd2b7",
  "schema": {
    "fields": [
      {"name": "id", "type": "string", "title": "name of the point"},
      {"name": "s", "type": "number", "unit": "1", "title": "scan parameter"},
      {"name": "observed", "type": "number", "unit": "1", "title": "measured value"},
      {"name": "grid", "type": "string", "title": "which grid the point belongs to",
       "constraints": {"enum": ["both", "fine"]}}
    ],
    "missingValues": [""]
  },
  "shape": {"kind": "series", "x": "s", "y": ["observed"], "group": "grid"}
}
```

| Część | Skąd | Po co |
|---|---|---|
| `path`, `format`, `hash`, `schema` | Data Resource i Table Schema (Frictionless) | Istniejący standard. Inne narzędzia też go czytają. |
| `type`, `title`, `constraints`, `missingValues` | Table Schema | Rodzaj wartości, zwykłe słowa, dozwolone wartości, znak pustego pola |
| `unit` | nasz dodatek | Table Schema nie ma jednostki, ale pozwala dodać własne pola. `"1"` znaczy zwykłą liczbę. |
| `shape` | nasz dodatek | Mówi, co narysować |

**Kształty na początek:**

| `kind` | Co to jest | Co pokazuje PULSE |
|---|---|---|
| `table` | zwykła tabela | tabelę |
| `series` | jedna wielkość wzdłuż drugiej | tabelę i wykres |
| `grid` | wartość na dwóch osiach | tabelę i mapę |
| `values` | kilka pojedynczych wyników, z niepewnością | listę |

Nieznany kształt pokazuje się jako tabela. Nieznany format pokazuje sam opis i zdanie „PULSE cannot open this kind of file yet”. Plik nigdy nie znika z widoku.

## 4. Po stronie Pythona

Wystarczy kilkanaście linii bez dodatkowych bibliotek:

```python
import csv, hashlib, json
from pathlib import Path


def save(path, title, fields, rows, shape):
    """Write the data and, next to them, the description of what they are."""
    path = Path(path)
    with path.open("w", newline="", encoding="utf-8") as out:
        writer = csv.writer(out, lineterminator="\n")
        writer.writerow(field["name"] for field in fields)
        writer.writerows(rows)
    description = {
        "pulse": "data-v1", "name": path.stem, "title": title,
        "path": path.name, "format": "csv",
        "hash": "sha256:" + hashlib.sha256(path.read_bytes()).hexdigest(),
        "schema": {"fields": fields, "missingValues": [""]},
        "shape": shape,
    }
    text = json.dumps(description, ensure_ascii=False, indent=2)
    Path(f"{path}.data.json").write_text(text + "\n", encoding="utf-8")
```

Przykład został uruchomiony 2026-12-19 na danych SEED. Dał dokładnie opis z §3, z jedną różnicą: innym odciskiem pliku. Plik testowy ma końce linii z Windows, a funkcja zapisuje uniksowe.

Kto już opisuje dane w kodzie, nie musi tego robić drugi raz:

| Narzędzie | Co można wykorzystać |
|---|---|
| pandera | Zna kolumny i typy tabeli. Czyta opis Frictionless. Zapisu w tym formacie dokumentacja nie opisuje, więc potrzebna będzie mała funkcja. |
| Pydantic | Z klasy Pythona tworzy JSON Schema. Dobre dla wyników, które nie są tabelą. |
| xarray, HDF5, netCDF | Jednostkę i nazwę trzyma się w atrybutach pliku. Można je przepisać do opisu. |
| Parquet, Arrow | Typ kolumny jest w pliku, a dodatkowe informacje mieszczą się w metadanych. |

## 5. Zasady

| Nr | Zasada | Powód |
|---|---|---|
| T1 | PULSE nie uruchamia programu, żeby poznać typ. | Samo otwarcie projektu nie może wykonywać cudzego kodu. |
| T2 | PULSE porównuje opis z plikiem: czy są wszystkie kolumny, czy liczba jest liczbą, czy odcisk się zgadza. | Opis może się rozjechać z danymi. |
| T3 | Niezgodność jest pokazana przy kolumnie albo wierszu. PULSE niczego nie poprawia. | Dane badawcze zostają nietknięte. |
| T4 | PULSE nie przelicza jednostek i nie porównuje różnych jednostek. | Cicha zamiana ms na s psuje wynik. |
| T5 | Opis nie jest dowodem. Zgodny opis znaczy tylko tyle, że plik jest tym, czym miał być. | Taka sama zasada jak dla sprawdzeń: zgodność nie dowodzi tezy. |
| T6 | Bez opisu PULSE może zgadywać, ale tylko do podglądu. Zgadnięte jest zawsze podpisane „PULSE guessed this”. | Zgadywanie nie może trafić do sprawdzeń. |

T6 zastępuje osobną stronę „Look at a CSV file”. Plik bez opisu otwiera się jako podgląd. PULSE pokazuje, co odgadł (znak między kolumnami, znak dziesiętny, pierwszą linię), i podaje gotowy opis do skopiowania. Polski zapis ze średnikiem i przecinkiem dziesiętnym ma w standardzie swoje pola, więc nie wymaga wyjątku.

## 6. Czego opis nie rozwiązuje

**Sprawdzanie tezy to osobna rzecz.** Opis mówi, że kolumna `observed` jest liczbą. Nie mówi, że ma być bliska exp(s) z dokładnością 0,2%. Dziś takie reguły są dwie i są w kodzie. Opis danych przygotowuje grunt, bo reguła mogłaby wskazać kolumny po nazwie i sprawdzić jednostkę. Otwarcie listy reguł wymaga jednak osobnej decyzji, bo dotyka tego, co PULSE liczy samodzielnie.

## 7. Co zmienia się w PULSE

Obecna implementacja odczytuje jawny opis `.data.json` i CSV z tego samego przypięcia Folder albo Git. Widok pokazuje kolejność kolumn z deklaracji, typy, jednostki, kształt, przypięte źródła i rozbieżności z numerem rekordu CSV lub nazwą kolumny. Obsługiwane typy podstawowe to `string`, `number`, `integer`, `boolean` i `any`. Jednostki zachowują brzmienie deklaracji. Widok dla innych formatów pokazuje opis i stan dostępności, a tabela CSV korzysta z zadeklarowanego separatora i zapisu liczb.

| Miejsce | Zmiana |
|---|---|
| Projekt | Dane i opis leżą w folderze przebiegu, `runs/RUN-0001/`. To nowy układ plików, bez zgodności ze starym. |
| Rdzeń | Nowy moduł, który czyta opis i sprawdza z nim plik (T2–T4) |
| Drzewo i Details | Przy zbiorze danych: kształt, kolumny z jednostkami, „same as described” albo lista niezgodności |
| Strona danych | Tabela i wykres z opisu zamiast wpisanych na stałe |

**Kolejność:**

1. Plik pomocniczy dla Pythona z §4 w `research-kit`, razem ze schematem i przykładem.
2. PULSE czyta opis, porównuje go z plikiem i pokazuje tabelę oraz wykres.
3. Inne formaty dopiero wtedy, gdy będzie ich wymagać konkretna sytuacja. Parquet ma oficjalną bibliotekę w czystym Ruście, a HDF5 wymaga biblioteki C.

## 8. Pytania do właściciela

Wpisane do [OWNER-DECISIONS.md](OWNER-DECISIONS.md).

| Nr | Pytanie | Rekomendacja |
|---|---|---|
| O35 | Czy badanie ma zapisywać opis danych obok danych, w standardzie Table Schema z dodaną jednostką i kształtem? | Tak |
| O36 | Który format po CSV i JSON: Parquet czy HDF5? | **Rozstrzygnięte:** na razie żaden. Formaty to możliwy eksport, zależny od sytuacji. |

## 9. Źródła

- [Table Schema](https://datapackage.org/standard/table-schema/) i [Data Resource](https://datapackage.org/standard/data-resource/), Data Package: typy pól, `missingValues`, `decimalChar`, własne pola, dowolny format pliku.
- [pandera i Frictionless](https://pandera.readthedocs.io/en/stable/frictionless.html): odczyt opisu. Eksport w drugą stronę nie jest opisany.
- [h5py, atrybuty](https://docs.h5py.org/en/stable/high/attr.html): plik, który sam siebie opisuje. Nie ma tam zasady zapisu jednostek.
- [xarray, struktury danych](https://docs.xarray.dev/en/stable/user-guide/data-structures.html): `attrs["units"]` jako dobra praktyka. Biblioteka ich nie interpretuje.
- [Arrow, typy i metadane](https://arrow.apache.org/docs/python/data.html): metadane schematu i pola. Przeczytane tylko w skrócie, do sprawdzenia przed pracą nad Parquet.
