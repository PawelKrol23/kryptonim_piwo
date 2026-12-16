# Przewodnik po konwencjach projektu PIWO (PIWO40)

Dokument definiuje obowiązujące w zespole **Piwkodziarze (`PIWO`)** konwencje językowe, nazewnicze, zasady pracy z Git, wybory technologiczne oraz bramki jakości (QA).

---

## 1. Języki w projekcie

| Obszar | Język | Przykłady |
|---|---|---|
| Kod źródłowy (typy, funkcje, zmienne, moduły) | **Angielski** (ściśle wg *Ubiquitous Language*) | `LevelMap`, `MaskPolarity`, `compute_crossing_number` |
| Komentarze w kodzie (`//`, `///`, `//!`) | **Angielski** | `/// Creates an empty level map with a default terrain layer.` |
| Wiadomości commitów i nazwy gałęzi | **Angielski** | `feat(PIWO12): create empty level map`, `PIWO12-new-document` |
| Interfejs użytkownika (UI) i komunikaty błędów dla użytkownika | **Polski** | `"Nowa mapa"`, `"Wymiary mapy muszą być dodatnie"` |
| Dokumentacja projektowa (`docs/`, ADR, opisy algorytmów) | **Polski** | `docs/adr/0001-...`, `docs/algorithms/thinning.md` |

> **Ważne (UI i domena):** Teksty w interfejsie użytkownika oraz w dokumentacji nie mogą przedstawiać **Descriptor** ani **Time Estimate** jako potwierdzonej miary trudności gry.

---

## 2. Konwencje nazewnicze i Ubiquitous Language

Stosujemy standardowe konwencje Rusta (`rustfmt` / RFC 430):
- Typy, struktury, enumy, warianty enumów i traity: `PascalCase` (`LevelMap`, `FeaturePoint`, `TerrainBrush`).
- Funkcje, metody, zmienne, parametry, moduły i nazwy plików: `snake_case` (`mask_polarity`, `flood_fill.rs`).
- Stałe i statyki: `SCREAMING_SNAKE_CASE` (`FORMAT_VERSION`).
- Nazwy crate'ów: `kebab-case` z prefiksem `piwo-` (`piwo-domain`, `piwo-analysis`).

### Słownik domenowy (zakaz synonimów)

Wszystkie pojęcia domenowe nazywamy dokładnie tak jak w sekcji **Ubiquitous Language** w `specyfikacja.md`. Nowe pojęcie domenowe najpierw trafia do słownika (`PIWO39`), a dopiero potem do kodu.

| Poprawnie (Ubiquitous Language) | Niepoprawnie (zakazane synonimy) |
|---|---|
| `LevelMap` | `Level`, `Map`, `Board`, `Stage` |
| `Cell`, `Grid` | `Tile`, `Tilemap`, `Square` |
| `PlacedElement`, `TerrainElement`, `GameplayObject` | `Sprite`, `Entity`, `Actor`, `Item` |
| `Structure` | `Prefab`, `Template`, `Stamp`, `Blueprint` |
| `Route`, `RouteLength` | `Path`, `ShortestPath`, `WalkDistance` |
| `FeaturePoint` | `Minutia`, `Keypoint`, `Node` |
| `BinaryMask`, `Skeleton` | `BitImage`, `Bitmap`, `Centerline` |

---

## 3. Wybory technologiczne i biblioteki (wspólnie z PIWO38)

- **Język i toolchain:** Rust, `edition = "2024"`, kanał `stable` przypięty w `rust-toolchain.toml` wraz z `rustfmt` i `clippy`.
- **Architektura workspace (`crates/`):**
  - `piwo-domain` – model domeny edytora (`LevelMap`, `Layer`, `Grid`, `Cell`, `Tool`, `FloodFill`, warianty terenu, undo/redo). Brak zależności od innych crate'ów workspace.
  - `piwo-analysis` – algorytmy biometryczne i geometryczne (`BinaryMask`, `Preprocessing`, `Segmentation`, `Thinning`, `CrossingNumber`, `FeaturePoint`, `Descriptor`, `MapSimilarity`, `AnchoredThinning`, `Route`, `IoU`). Nie zna `LevelMap`; używa wyłącznie `serde` i `thiserror`.
  - `piwo-io` – wersjonowany zapis/odczyt JSON, indeks `MapLibrary`, eksport `AnalysisResult`, dekodowanie obrazów PNG/JPEG do bufora RGB8.
  - `piwo-app` – przypadki użycia, konwersja `LevelMap -> BinaryMask`, wielowątkowy worker analizy (`std::thread` + `mpsc` + `AtomicBool`), `MapLibrary`.
  - `piwo-gui` (`eframe`/`egui`) oraz `piwo-cli` (`clap`) – cienkie warstwy prezentacji zależne **wyłącznie** od `piwo-app`.

### Zatwierdzone biblioteki (`[workspace.dependencies]`)

- **Produkcyjne:** `serde`, `serde_json`, `thiserror` (błędy w bibliotekach), `anyhow` (tylko w binarkach `piwo-gui` i `piwo-cli`), `uuid`, `chrono`, `image` (**wyłącznie** dekodowanie PNG/JPEG do surowego RGB8), `directories`, `eframe`, `egui_extras`, `rfd`, `clap`.
- **Deweloperskie:** `proptest`, `criterion`, `tempfile`.

### Zasada nadrzędna: własna implementacja algorytmów

Wszystkie algorytmy biometryczne, morfologiczne i grafowe (konwersja barw, filtry, progowanie/Otsu, spójne składowe, `Thinning`, `AnchoredThinning`, `CrossingNumber`, `Descriptor`, `MapSimilarity`, BFS na szkielecie, `FloodFill`, `IoU`) implementujemy samodzielnie w czystym Rust i `std`.

- **Zakazane:** `imageproc`, `opencv`, `pathfinding`, `petgraph`, `ndarray`, `nalgebra` oraz `image::imageops::*` i metody przetwarzające `DynamicImage` (`grayscale`, `blur`, `filter3x3`, `resize` itd.).
- Dodanie jakiejkolwiek nowej zależności wymaga uzgodnienia z zespołem i zapisania decyzji jako ADR w `docs/adr/` (`PIWO38`).

---

## 4. Git: gałęzie, commity i Pull Requesty

### Nazwy gałęzi

Jedna gałąź odpowiada jednemu zadaniu (`User Story`). Format po angielsku w `kebab-case`:

```text
PIWOnn-short-description
```

- Poprawnie:
  - `PIWO12-new-document`
  - `PIWO06-occupied-terrain-analysis`
  - `PIWO40-project-conventions`
- Niepoprawnie:
  - `feature/nowy-dokument` (brak identyfikatora `PIWOnn`, język polski)
  - `ml-task-12` (brak formatu `PIWOnn-opis`)
  - `PIWO12` (brak krótkiego opisu)

### Format wiadomości commitów

Stosujemy **Conventional Commits** po angielsku, w trybie rozkazującym (*imperative mood*: `add`, `create`, `fix`, nie `added`/`fixed`), bez kropki na końcu, do 72 znaków w pierwszej linii:

```text
<type>(PIWOnn): <imperative summary>
```

Dozwolone wartości `<type>`:
- `feat` – nowa funkcjonalność z User Story
- `fix` – poprawka błędu
- `refactor` – przebudowa kodu bez zmiany zachowania
- `test` – dodanie lub rozbudowa testów
- `docs` – dokumentacja, ADR, opisy algorytmów
- `perf` – optymalizacja wydajności lub benchmarki
- `chore` – konfiguracja workspace, CI, narzędzia

> Dla zmian przekrojowych niedotyczących jednego zadania technicznego używamy identyfikatora zadania zespołowego (`PIWO38`, `PIWO39`, `PIWO40`) lub zakresu technicznego (`workspace`, `ci`).

Przykłady poprawne:
```text
feat(PIWO12): create empty level map with default terrain layer
feat(PIWO04): implement four-connected iterative flood fill
fix(PIWO34): drop stale analysis result from older map version
test(PIWO22): cover thinning idempotence and boundary objects
docs(PIWO38): add ADR for GUI framework selection
chore(PIWO40): configure GitHub Actions quality checks
```

Przykłady niepoprawne:
```text
dodano tworzenie nowej mapy          # brak typu, brak PIWOnn, po polsku
feat: added tile brush               # brak PIWOnn, czas przeszły, zakazane słowo "tile"
PIWO12 - new document.               # zły format, kropka na końcu
```

### Przepływ pracy (Pull Request)

1. Utwórz gałąź z aktualnego `master`: `git checkout -b PIWOnn-short-description`.
2. Zaimplementuj zadanie wraz z testami jednostkowymi/integracyjnymi (i opisem w `docs/algorithms/`, jeśli wprowadzasz algorytm lub parametr).
3. Uruchom lokalnie trzy bramki jakości (sekcja 5).
4. Otwórz Pull Request do `master`:
   - Tytuł PR w formacie commita, np. `feat(PIWO12): create empty level map`.
   - W opisie wypunktuj spełnienie kryteriów akceptacji zadania ze `specyfikacja.md`.
5. Merge do `master` po przejściu automatycznego CI oraz akceptacji (Code Review) przez min. 1 członka zespołu.
6. Nie commitujemy katalogu `target/` ani plików binarnych spoza `assets/`.

---

## 5. Standardy kodu i bramki jakości (QA)

Każdy kod trafiający do `master` musi spełniać poniższe wymagania:

1. **Bezpieczeństwo pamięci:** każdy crate posiada `#![forbid(unsafe_code)]`.
2. **Obsługa błędów bez paniki:** zakaz używania `unwrap()`, `expect()` i `panic!` na ścieżkach zależnych od danych użytkownika, plików lub wejścia zewnętrznego. Zwracamy `Result<T, E>`, a GUI prezentuje czytelny komunikat po polsku (`PIWO27`).
3. **Atomowość zmian w domenie:** walidacja całej operacji następuje przed modyfikacją `LevelMap`; błąd walidacji nie może zostawić częściowo zmienionego stanu.
4. **Determinizm:** nie używamy `HashMap`/`HashSet` tam, gdzie kolejność iteracji wpływa na wynik (eksport, `Descriptor`, grupowanie `MapSimilarity`). Stosujemy `BTreeMap`, `BTreeSet` lub posortowane `Vec`.
5. **Czytelne testy algorytmów:** maski binarne w testach zapisujemy wizualnie w ASCII (`#` = 1, `.` = 0) przy użyciu helpera `mask_from_ascii`. Poprawkę błędu zaczynamy od testu regresyjnego.

### Obowiązkowe komendy przed każdym PR

Wszystkie trzy poniższe komendy muszą zakończyć się sukcesem (są również uruchamiane automatycznie w CI przy każdym Pull Requeście):

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
