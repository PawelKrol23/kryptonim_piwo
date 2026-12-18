# Format pliku Level Map (PIWO13)

**Level Map** zapisujemy jako plik JSON w kodowaniu UTF-8, zwykle z rozszerzeniem `.json`.
Format jest wersjonowany polem `format_version` na najwyższym poziomie. Obecna wersja to `1`.

Kod: `crates/piwo-io/src/level_map_file.rs`. Przykład pliku, który testy wczytują i zapisują z powrotem
bajt w bajt: `crates/piwo-io/tests/fixtures/level_map_v1.json`.

## Zawartość wersji 1

| Pole | Typ | Znaczenie |
|---|---|---|
| `format_version` | liczba | Wersja formatu, zawsze `1`. |
| `id` | UUID (tekst) | Identyfikator **Level Map** używany w **Map Changed** i **Analysis Result**. |
| `name` | tekst | Nazwa mapy, niepusta. |
| `version` | liczba ≥ 0 | Wersja treści mapy w chwili zapisu. |
| `dimensions` | obiekt | `width` i `height`, dodatnie, najwyżej 4096. Zapisywane także dla pustej mapy. |
| `active_layer_id` | UUID (tekst) | Identyfikator aktywnej **Layer**. Musi wskazywać jedną z warstw. |
| `layers` | lista | Warstwy w kolejności rysowania, co najmniej jedna. |

Każda warstwa:

| Pole | Typ | Znaczenie |
|---|---|---|
| `id` | UUID (tekst) | Identyfikator warstwy, unikalny w mapie. |
| `name` | tekst | Nazwa warstwy, niepusta. |
| `kind` | `terrain` albo `gameplay_object` | Rodzaj warstwy. |
| `order` | liczba ≥ 0 | Kolejność warstwy. |
| `visible` | `true`/`false` | Widoczność w edytorze. |
| `elements` | lista | Zajęte **Cell** tej warstwy. Puste komórki nie są zapisywane. |

Element ma pole `category` oraz współrzędne `x` i `y` (x w prawo, y w dół):

- `"category": "terrain"`: **Terrain Element** z polami `terrain_type` (identyfikator **Terrain Type**,
  np. `rock`) i `variant` (wariant graficzny, liczba 0–65535).
- `"category": "gameplay_object"`: **Gameplay Object** z polem `object_type`: `start`, `exit`, `key`
  albo `enemy`.

```json
{
  "format_version": 1,
  "id": "4f9c2d1e-8a7b-4c3d-9e2f-1a2b3c4d5e6f",
  "name": "Przykładowa jaskinia",
  "version": 9,
  "dimensions": { "width": 5, "height": 4 },
  "active_layer_id": "00000000-0000-4000-8000-000000000002",
  "layers": [
    {
      "id": "00000000-0000-4000-8000-000000000001",
      "name": "Teren 1",
      "kind": "terrain",
      "order": 0,
      "visible": true,
      "elements": [
        { "category": "terrain", "x": 0, "y": 0, "terrain_type": "rock", "variant": 0 }
      ]
    },
    {
      "id": "00000000-0000-4000-8000-000000000002",
      "name": "Obiekty 1",
      "kind": "gameplay_object",
      "order": 1,
      "visible": true,
      "elements": [
        { "category": "gameplay_object", "x": 1, "y": 2, "object_type": "start" }
      ]
    }
  ]
}
```

## Zapis

- Zapis jest deterministyczny. Warstwy mają kolejność z dokumentu, a elementy idą wierszami
  (`y * width + x`). Ta sama mapa zapisana dwa razy daje identyczny plik.
- Plik nie zawiera czasu zapisu. Czas ostatniego otwarcia należy do indeksu **Map Library** (PIWO08).
- Dane trafiają najpierw do pliku tymczasowego `<nazwa>.tmp` w tym samym katalogu, a potem zastępują
  plik docelowy. Nieudany zapis nie zostawia pod docelową nazwą połowy mapy.
- Zapis nie zmienia mapy ani jej `version`.

## Odczyt i walidacja

Odczyt tworzy nową **Level Map** i sprawdza całą treść, zanim zastąpi otwarty dokument. Przy
dowolnym błędzie otwarty dokument, jego plik i wynik analizy zostają bez zmian.

Kolejność sprawdzania:

1. Plik musi dać się odczytać i być obiektem JSON. Inaczej: plik uszkodzony.
2. Pole `format_version` musi istnieć (inaczej: plik uszkodzony) i równać się `1` (inaczej:
   `UnsupportedVersion`, „Nieobsługiwana wersja formatu pliku Level Map”). Wersję sprawdzamy przed
   resztą struktury, więc plik z nowszej wersji formatu dostaje właściwy komunikat.
3. Struktura musi pasować do wersji 1: wszystkie pola, poprawne typy, znane `kind`, `category`
   i `object_type`. Inaczej: plik uszkodzony, z numerem wiersza i kolumny.
4. `dimensions` muszą być dodatnie i nie większe niż 4096.
5. Każdy element musi leżeć w **Dimensions**. Element poza nimi, także o ujemnej współrzędnej, to
   błąd walidacji. Rozmiar mapy nigdy nie zmienia się po cichu (PIWO32).
6. Reguły modelu (`LevelMap::restore`): niepuste nazwy, co najmniej jedna warstwa, unikalne
   identyfikatory warstw, istniejąca aktywna warstwa, element zgodny z rodzajem warstwy, najwyżej
   jeden element w komórce warstwy.
7. Kontrakt 10: najwyżej jeden **Start**, jeden **Exit** i jeden **Key**, każdy w innej komórce.
   Marker stojący na terenie jest dopuszczalny, bo późniejsza edycja terenu może go legalnie
   unieważnić. Taki marker zgłasza dopiero analiza **Route**.

`terrain_type` nie musi należeć do wbudowanego katalogu. Nieznany identyfikator zostaje zachowany,
żeby mapy zapisane z rozszerzonym katalogiem (PIWO29) nie traciły danych.

## Zmiana formatu

Każda niezgodna zmiana podnosi `format_version` i wymaga wpisu w tym dokumencie. Starsze wersje
odczytujemy osobnym typem i konwersją do bieżącego modelu. Wersja nowsza od obsługiwanej zawsze daje
błąd `UnsupportedVersion`.
