# Biblioteka map (PIWO08)

**Map Library** to lista zapisanych plików **Level Map** z nazwą mapy i czasem ostatniego udanego otwarcia.

## Gdzie jest zapisana

Indeks to plik JSON `map_library.json` w katalogu danych użytkownika (`directories::ProjectDirs` dla `pl.Piwkodziarze.PIWO`, na Windows `%APPDATA%\Piwkodziarze\PIWO\data`). Brak pliku oznacza pustą bibliotekę. Zapis idzie przez plik tymczasowy, więc nieudany zapis nie psuje poprzedniego indeksu.

```json
{
  "format_version": 1,
  "entries": [
    { "path": "C:\\mapy\\arena.json", "name": "Arena", "last_opened": "2026-12-18T20:00:14Z" },
    { "path": "C:\\mapy\\bridge.json", "name": "Bridge", "last_opened": null }
  ]
}
```

Czas jest zapisywany w UTC. Interfejs pokazuje go w lokalnej strefie czasowej.

## Zasady

- Zapis mapy dodaje wpis albo aktualizuje nazwę. Czas ostatniego otwarcia się nie zmienia. Nowo zapisana mapa ma `last_opened: null` („nigdy”).
- Otwarcie mapy (z biblioteki albo przez „Otwórz…”) ustawia czas ostatniego otwarcia **tylko po sukcesie**. Brakujący lub uszkodzony plik zostawia wpis, plik indeksu i otwarty dokument bez zmian.
- „Usuń z biblioteki” usuwa tylko wpis. Plik mapy zostaje na dysku.

## Sortowanie i grupowanie

- Sortowanie po nazwie (bez rozróżniania wielkości liter) albo po czasie ostatniego otwarcia, rosnąco lub malejąco. Mapy nigdy nieotwierane są zawsze na końcu.
- Grupowanie: bez grup, według nazwy albo według daty kalendarzowej ostatniego otwarcia. Mapy nigdy nieotwierane tworzą osobną, ostatnią grupę „Nigdy nieotwierane”.

Kod: `crates/piwo-io/src/map_library_index.rs` (indeks), `crates/piwo-app/src/library.rs` (sortowanie, grupowanie, otwieranie), `crates/piwo-gui/src/map_library_window.rs` (okno).

## Pokaz

1. Zapisz dwie mapy, np. „Arena” i „Bridge”. W oknie „Biblioteka map…” obie mają „nigdy”.
2. Otwórz „Arena” przyciskiem „Otwórz”: pojawia się czas otwarcia. Grupowanie według daty pokazuje grupę z dzisiejszą datą i grupę „Nigdy nieotwierane”.
3. Kliknij nagłówki „Nazwa” i „Ostatnie otwarcie”, żeby zmienić sortowanie i jego kierunek.
4. Uszkodź plik jednej mapy i spróbuj ją otworzyć: pojawia się komunikat błędu, a czas otwarcia się nie zmienia.
5. Zamknij i uruchom aplikację ponownie: czasy otwarcia są takie same.

Testy: `cargo test -p piwo-io map_library`, `cargo test -p piwo-app library`, `cargo test -p piwo-app --test map_library_examples`.
