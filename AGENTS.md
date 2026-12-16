# AGENTS.md

Instrukcje dla agentów AI i osób pracujących w tym repozytorium.

## Projekt

Edytor poziomów gry 2D na siatce (**Level Map**) z analizą geometrii opartą na algorytmach biometrycznych:
**Segmentation**, **Preprocessing**, **Thinning**, **Crossing Number**, **Feature Point**, **Descriptor**,
**Map Similarity** oraz **Route** wyznaczana przez **Anchored Thinning**.

- Wymagania: `specyfikacja.md` (Ubiquitous Language, Processing contracts, User Stories). Przed pracą nad
  zadaniem przeczytaj jego User Story oraz kontrakty, na które się powołuje.
- Zespół: Piwkodziarze, skrót `PIWO`. Zadania w specyfikacji mają identyfikatory `PIWOnn`.
- Język: Rust, edition 2024, toolchain `stable` przypięty w `rust-toolchain.toml` (z `rustfmt` i `clippy`).

## Zasada nadrzędna: algorytmy piszemy sami

Specyfikacja wymaga, by algorytmy biometryczne były zaimplementowane bez dodatkowych bibliotek.
Poniższe elementy powstają ręcznie, w czystym Rust i `std`:

- **Preprocessing**: konwersja barw, filtry (np. medianowy, morfologia) z możliwością wyłączenia (PIWO05).
- **Segmentation** (np. progowanie, Otsu) i wyznaczanie **Component** (PIWO01, PIWO14).
- **Thinning**: dwie różne metody (PIWO15, np. Zhang–Suen i K3M) oraz **Anchored Thinning** (PIWO10, PIWO11).
- **Crossing Number** i klasyfikacja **Feature Point** (PIWO02, PIWO06, PIWO35).
- **Descriptor** i **Map Similarity**: normalizacja, obroty 0°/90°/180°/270°, grupowanie (PIWO09, PIWO26).
- Najkrótsza ścieżka na **Skeleton** (BFS) dla **Route** (PIWO10, PIWO11).
- **Flood Fill** (PIWO04), tabela wariantów terenu (PIWO03), IoU (PIWO07).

Zakazane w całym workspace: `imageproc`, `opencv`, `pathfinding`, `petgraph`, `ndarray`/`nalgebra` do
przetwarzania obrazu oraz `image::imageops::*` i metody `DynamicImage` przetwarzające obraz (`grayscale`,
`blur`, `filter3x3`, `resize`, `thumbnail` itd.). Crate `image` służy **wyłącznie** do zdekodowania pliku do
surowego bufora RGB8.

Nie kopiuj gotowych implementacji z sieci. W `docs/algorithms/` podaj źródło metody (publikację), nie kod.

## Struktura workspace

```
Cargo.toml                 # [workspace] + wspólne wersje w [workspace.dependencies]
rust-toolchain.toml
crates/
  piwo-domain/             # Level Map, Layer, Grid, Cell, Placed Element, Structure, Tool,
                           # Flood Fill, tabela wariantów terenu, historia undo/redo
  piwo-analysis/           # Binary Mask, Preprocessing, Segmentation, Component, Thinning,
                           # Crossing Number, Feature Point, Descriptor, Map Similarity, Route, IoU
  piwo-io/                 # wersjonowany format pliku Level Map, indeks Map Library,
                           # eksport Analysis Result, dekodowanie obrazów
  piwo-app/                # przypadki użycia, konwersja Level Map -> Binary Mask,
                           # worker analizy, Map Library
  piwo-gui/                # binarka eframe/egui
  piwo-cli/                # binarka bez okna (PIWO21)
assets/
  samples/                 # przykładowe Level Map (PIWO18)
  segmentation/            # obrazy i ręczne maski referencyjne (PIWO07)
docs/
  adr/                     # Architecture Decision Records (PIWO38)
  algorithms/              # metody, parametry, konwencje, źródła
```

Kierunek zależności:

- `piwo-domain` i `piwo-analysis` nie zależą od innych crate'ów workspace.
- `piwo-analysis` nie zna `LevelMap`. Przyjmuje własne typy wejściowe (`BinaryMask`, `RgbImage`, pozycje
  markerów). Konwersja **Level Map** do **Binary Mask** (PIWO17) jest w `piwo-app`.
- `piwo-io` zależy od `piwo-domain` i `piwo-analysis`.
- `piwo-app` zależy od `piwo-domain`, `piwo-analysis` i `piwo-io`.
- `piwo-gui` i `piwo-cli` zależą tylko od `piwo-app`. Nie zawierają logiki domenowej ani algorytmów.

## Biblioteki

Wersje trzymamy w `[workspace.dependencies]`; crate'y używają `dep.workspace = true`.

| Crate | Gdzie | Do czego |
|---|---|---|
| `serde` (`derive`) | domain, analysis, io, app | serializacja typów domenowych i wyników |
| `serde_json` | io | format pliku Level Map, indeks Map Library, eksport (PIWO13, PIWO33) |
| `thiserror` | domain, analysis, io, app | typy błędów w bibliotekach |
| `anyhow` | gui, cli | obsługa błędów na poziomie binarek |
| `uuid` (`v4`, `serde`) | domain | identyfikator Level Map dla Map Changed i Analysis Completed |
| `chrono` (`serde`, `clock`) | io, app | czas ostatniego otwarcia, grupowanie po dacie lokalnej (PIWO08) |
| `image` (`default-features = false`, `png`, `jpeg`) | io | tylko dekodowanie pliku do RGB8 |
| `directories` | app | katalog danych aplikacji na indeks Map Library |
| `eframe`, `egui_extras` | gui | GUI, rysowanie siatki przez `egui::Painter`, tabela Map Library |
| `rfd` | gui | natywne okna otwierania i zapisu plików |
| `clap` (`derive`) | cli | argumenty linii poleceń |

Zależności deweloperskie:

| Crate | Gdzie | Do czego |
|---|---|---|
| `proptest` | analysis, domain | testy własności: idempotencja Thinning, zachowanie spójności, Flood Fill w granicach |
| `criterion` | analysis (`benches/`) | czas metod Thinning (PIWO15) i duże wejście (PIWO20) |
| `tempfile` | io, app | testy zapisu i odczytu (PIWO13) |

Uzasadnienie wyborów:

- `egui`: tryb immediate, prosty rysunek własnej siatki, brak runtime'u async, łatwe odświeżanie z wątku workera.
- Brak `tokio`/`rayon`: analiza jest obliczeniowa i jednowątkowa per żądanie. Wystarczą `std::thread`,
  `std::sync::mpsc` i `AtomicBool`.
- `piwo-analysis` ma tylko `serde` i `thiserror`. Każda inna zależność w tym crate wymaga ADR.

Nowa zależność gdziekolwiek: tylko po uzgodnieniu z zespołem, z ADR w `docs/adr/` i wpisem w tabeli powyżej.

## Język domeny i konwencje językowe (PIWO40)

Pełny przewodnik konwencji z przykładami znajduje się w `CONTRIBUTING.md`.

- **Angielski**: kod źródłowy (typy, funkcje, zmienne, moduły), wszystkie komentarze w kodzie (`//`, `///`, `//!`), wiadomości commitów oraz nazwy gałęzi.
- **Polski**: interfejs użytkownika (teksty w GUI/CLI i komunikaty błędów dla użytkownika) oraz dokumentacja projektowa (`docs/`, ADR, `CONTRIBUTING.md`).
- Nazwy typów i modułów to angielskie terminy z Ubiquitous Language, bez synonimów: `LevelMap`, `Grid`,
  `Cell`, `Layer`, `PlacedElement`, `TerrainElement`, `GameplayObject`, `TerrainType`, `ObjectType`,
  `Structure`, `Region`, `Selection`, `Dimensions`, `Tool`, `BinaryMask`, `MaskPolarity`, `Skeleton`,
  `CrossingNumber`, `FeaturePoint`, `Descriptor`, `AnalysisSettings`, `AnalysisResult`, `MapChanged`,
  `StructureChanged`, `AnalysisCompleted`, `MapLibrary`, `MapSimilarity`, `Start`, `Exit`, `Key`,
  `AnchoredThinning`, `Route`, `RouteLength`, `TimeEstimate`.
- Nie wprowadzaj słów spoza słownika (`Tile`, `Level`, `Sprite`, `Path` zamiast `Route` itd.).
  Nowe pojęcie najpierw trafia do Ubiquitous Language w specyfikacji (PIWO39).
- `LevelMap` jest korzeniem agregatu. Każda zmiana idzie przez jego metody. Każda zatwierdzona zmiana
  zwiększa `version: u64` i generuje `MapChanged { map_id, version }`.
- Operacje edycji są atomowe: najpierw walidacja całości, potem zmiana. Błąd oznacza brak jakiejkolwiek
  zmiany (np. wstawienie **Structure** z kolizją, PIWO16).
- Dane analizy są niezmienne. Analiza dostaje snapshot (własność lub `Arc`), nigdy `&mut LevelMap`.
  `AnalysisResult` zawiera `source_id`, `source_version`, `AnalysisSettings` i transformację
  (przesunięcie, skala) do współrzędnych dokumentu.
- **Gameplay Object** nigdy nie trafia do maski terenu.

## Konwencje algorytmów

Wartości domyślne obowiązują, dopóki ADR nie postanowi inaczej.

- Współrzędne: x rośnie w prawo, y w dół, `0 <= x < width`, `0 <= y < height`.
- Siatki i maski: `Vec<T>` w układzie wierszowym, indeks `y * width + x`.
- Kolejność sąsiadów dla **Crossing Number**: P1 = N `(x, y-1)`, dalej zgodnie z ruchem wskazówek zegara:
  NE, E, SE, S, SW, W, NW; P9 = P1. `CN = 1/2 * Σ |P_i - P_(i+1)|`.
- Kategorie: CN=0 `Isolated`, CN=1 `Endpoint`, CN=2 `PathPoint`, CN=3 `Bifurcation`, CN>=4 `Crossing`.
  Obsługuj je jawnym `match`; nie chowaj przypadków pod `_ =>`.
- Brzeg: zero padding poza maską lub **Selection**. **Feature Point** na krawędzi analizowanego obszaru
  ma `at_boundary: true` (kontrakt 6).
- **Thinning** dla analizy daje szkielet 8-spójny. **Anchored Thinning** dla **Route** musi zachować
  4-spójność (ruchy tylko N/E/S/W, kontrakt 11) i nigdy nie usuwa obu końców odcinka. Nie używaj
  zwykłego Zhang–Suen bez dostosowania warunków usuwania.
- **Flood Fill**: sąsiedztwo 4-kierunkowe, iteracyjnie z jawnym stosem lub kolejką, bez rekurencji.
  Gdy wartość docelowa równa się pierwotnej, operacja nic nie zmienia i nie podbija wersji.
- Determinizm: żadnych `HashMap`/`HashSet`, jeśli kolejność iteracji wpływa na wynik (eksport,
  **Descriptor**, grupowanie). Używaj `BTreeMap` lub posortowanych `Vec`. Remisy rozstrzyga
  udokumentowana reguła (np. najmniejszy kąt obrotu).
- Każdy parametr (filtr, próg segmentacji, próg podobieństwa, tolerancja położenia, średni czas kroku,
  opóźnienie odświeżania) jest opisany w `docs/algorithms/` i zapisany w `AnalysisSettings`.

## Współbieżność i GUI

- Analiza nigdy nie działa w wątku UI. `piwo-app` uruchamia ją w `std::thread`, komunikacja przez
  `std::sync::mpsc`.
- Długie algorytmy przyjmują token anulowania (`AtomicBool`) i sprawdzają go w głównej pętli, np. raz na
  iterację **Thinning**. Anulowanie zwraca `Err(Cancelled)` i nie zostawia częściowego wyniku (PIWO20).
- Wynik jest przyjmowany tylko wtedy, gdy `source_version` równa się bieżącej wersji mapy, a żądanie jest
  najnowsze. Starszy wynik nigdy nie zastępuje nowszego (PIWO34).
- Worker budzi GUI przez `egui::Context::request_repaint()`.
- GUI tylko wywołuje `piwo-app` i rysuje stan.

## Błędy i pliki

- Każdy crate ma `#![forbid(unsafe_code)]`.
- Brak `unwrap()`, `expect()` i `panic!` na ścieżkach zależnych od danych użytkownika lub plików.
  Zwracaj `Result` z błędem `thiserror`; GUI pokazuje czytelny komunikat (PIWO27).
- Format pliku: JSON z polem `format_version` na najwyższym poziomie. Nieznana wersja daje błąd
  `UnsupportedVersion`.
- Wczytywanie: parsuj i waliduj do nowego obiektu. Zastąp bieżący dokument dopiero po sukcesie
  (PIWO13). Element poza **Dimensions** to błąd walidacji, nie cicha zmiana rozmiaru (PIWO32).

## Testy

- Jedna komenda uruchamia wszystkie testy: `cargo test --workspace` (PIWO22).
- Każdy algorytm na masce ma testy: pusta maska, pełna maska, linia, rozgałęzienie, pętla, obiekt
  dotykający brzegu. **Thinning**: zachowana spójność oraz `thin(thin(x)) == thin(x)`. **Crossing Number**:
  każda kategoria z otoczenia 3×3.
- Maski w testach zapisuj jako ASCII (`#` = 1, `.` = 0) przez helper `mask_from_ascii`, żeby oczekiwany
  wynik był czytelny.
- Testy jednostkowe w `#[cfg(test)] mod tests` obok kodu; scenariusze całego crate'a w `tests/`.
- Poprawka błędu zaczyna się od testu regresyjnego.

## Komendy

Przed zakończeniem każdej zmiany:

```
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Pozostałe:

```
cargo run -p piwo-gui
cargo run -p piwo-cli -- --help
cargo bench -p piwo-analysis
```

## Git (ustalenia PIWO40)

- Gałęzie (po angielsku, `kebab-case`): `PIWOnn-short-description` (np. `PIWO12-new-document`). Jedna gałąź i jeden PR do `master` na jedno User Story.
- Commity po angielsku w formacie Conventional Commits, tryb rozkazujący (*imperative*), bez kropki na końcu, do 72 znaków:
  `<type>(PIWOnn): <imperative summary>` (`type`: `feat`, `fix`, `refactor`, `test`, `docs`, `perf`, `chore`), np.
  `feat(PIWO04): add flood fill on active layer`, `fix(PIWO34): drop stale analysis result`,
  `test(PIWO22): cover thinning on boundary objects`, `docs(PIWO38): add ADR for GUI framework`.
  Dla zmian przekrojowych zakres to zadanie zespołowe (`PIWO38`, `PIWO39`, `PIWO40`) lub techniczny (`workspace`, `ci`).
- Pull Request do `master` wymaga przejścia CI (`fmt --check`, `clippy -D warnings`, `test`) oraz review min. 1 osoby z zespołu.
- Nie commituj `target/` ani dużych plików binarnych poza `assets/`.

## Dokumentacja

- ADR: `docs/adr/NNNN-tytul.md` z sekcjami Kontekst, Opcje, Decyzja, Konsekwencje. ADR zastępujący
  wcześniejszy linkuje do niego (PIWO38). Zmiana architektury lub nowa zależność wymaga ADR.
- `docs/algorithms/<nazwa>.md`: metoda, źródło (publikacja), parametry i ich zakresy, konwencja
  sąsiedztwa i brzegu, znane ograniczenia.

## Zasady dla agentów

- Nie zmieniaj `specyfikacja.md`, chyba że ktoś o to wprost poprosi.
- Niejasne wymaganie: zapytaj zamiast zgadywać. Ustalenie zapisz (PIWO39).
- Teksty UI nie mogą przedstawiać **Descriptor** ani **Time Estimate** jako potwierdzonej miary trudności gry.
