# Oddzielenie obliczeń od interfejsu użytkownika (PIWO21)

Dokument opisuje granice zależności między crate'ami workspace'u, jawne kontrakty podmiany metod analizy oraz sposób uruchamiania obliczeń bez tworzenia okna graficznego.

---

## 1. Zależności między crate'ami

Obliczenia geometryczne i biometryczne są całkowicie odseparowane od biblioteki GUI (`eframe`/`egui`). Żaden crate poza `piwo-gui` nie linkuje bibliotek okienkowych.

```mermaid
flowchart TD
  GUI["piwo-gui<br/>(eframe, egui_extras, rfd, anyhow)"] --> APP["piwo-app<br/>(serde, thiserror, chrono, directories)"]
  CLI["piwo-cli<br/>(clap, anyhow)"] --> APP
  APP --> DOMAIN["piwo-domain<br/>(serde, thiserror, uuid)"]
  APP --> ANALYSIS["piwo-analysis<br/>(serde, thiserror)"]
  APP --> IO["piwo-io<br/>(serde, serde_json, thiserror, chrono, image)"]
  IO --> DOMAIN
  IO --> ANALYSIS
```

### Reguły izolacji

| Crate | Rola | Zależności wewnętrzne | Zależności zewnętrzne |
|---|---|---|---|
| `piwo-domain` | Agregat `LevelMap`, `Dimensions`, `Grid`, `Cell`, `Layer`, `PlacedElement` | brak | `serde`, `thiserror`, `uuid` |
| `piwo-analysis` | `BinaryMask`, `Skeleton`, `CrossingNumber`, `FeaturePoint`, `Descriptor`, algorytmy i kontrakty analizy | **brak** (nie zna `LevelMap` ani GUI) | **wyłącznie** `serde`, `thiserror` |
| `piwo-io` | Odczyt/zapis plików, serializacja JSON `AnalysisResult`, dekodowanie obrazów RGB8 | `piwo-domain`, `piwo-analysis` | `serde`, `serde_json`, `thiserror`, `chrono`, `image` |
| `piwo-app` | Przypadki użycia, bezokienkowe uruchamianie `AnalysisPipeline`, sesja edytora | `piwo-domain`, `piwo-analysis`, `piwo-io` | `serde`, `thiserror`, `chrono`, `directories` |
| `piwo-cli` | Narzędzie wiersza poleceń uruchamiające analizę bez okna | `piwo-app` | `clap`, `anyhow` |
| `piwo-gui` | Interfejs okienkowy edytora | `piwo-app` | `eframe`, `egui_extras`, `rfd`, `anyhow` |

---

## 2. Jawne kontrakty podmiany metod analizy (bez kontenera DI)

W `piwo-analysis` zdefiniowano trzy traity stanowiące jawny kontrakt dla etapów przetwarzania:

1. **`MaskPreprocessor`** – przygotowanie lub filtracja `BinaryMask` przed ścienianiem (`PIWO05`):
   - `fn name(&self) -> &'static str`
   - `fn preprocess(&self, mask: &BinaryMask, cancel: &AtomicBool) -> Result<BinaryMask, AnalysisError>`
   - `fn steps(&self) -> Vec<MaskFilter>` (domyślnie pusta lista): kroki z parametrami zapisywane w `AnalysisSettings::preprocessing_steps`
   - Implementacja bazowa: `NoOpPreprocessor` (`"none"`).
   - Implementacja produkcyjna: `MaskFilterPreprocessor` (`"mask-filters"`, `docs/algorithms/mask-preprocessing.md`): lista filtrów mediana / otwarcie / domknięcie; pusta lista oznacza wyłączony **Preprocessing** (`"none"`).
2. **`ThinningMethod`** – przekształcenie `BinaryMask` w `Skeleton` (`PIWO02`, `PIWO06`, `PIWO15`):
   - `fn name(&self) -> &'static str`
   - `fn thin(&self, mask: &BinaryMask, cancel: &AtomicBool) -> Result<Skeleton, AnalysisError>`
   - Implementacja produkcyjna: `GuoHallThinning` (`"guo-hall"`, `docs/algorithms/thinning-guo-hall.md`). Dostępny jest także adapter tożsamościowy `PassThroughThinning` (`"pass-through"`) dla wstępnie ścienionych masek 1 px. Druga metoda `SequentialThinning` (`"sequential"`, `docs/algorithms/thinning-sequential.md`, `PIWO15`) implementuje ten sam trait; porównanie obu: `docs/algorithms/porownanie-thinning.md`.
3. **`FeaturePointClassifier`** – ekstrakcja `FeaturePoint` ze `Skeleton` (`PIWO06`, `PIWO35`):
   - `fn name(&self) -> &'static str`
   - `fn classify(&self, skeleton: &Skeleton, cancel: &AtomicBool) -> Result<Vec<FeaturePoint>, AnalysisError>`
   - Implementacja produkcyjna: `CrossingNumberClassifier` (`"crossing-number"` / `"crossing-number-all"`).

### Składanie potoku i podmiana metody

Potok `AnalysisPipeline<'a>` przyjmuje referencje do traitów (`&dyn MaskPreprocessor`, `&dyn ThinningMethod`, `&dyn FeaturePointClassifier`) bezpośrednio w konstruktorze `AnalysisPipeline::new(...)` (oraz przez funkcję fasady `piwo_app::run_mask_analysis_with(...)`).

- Nie jest używany żaden kontener Dependency Injection ani globalny rejestr.
- Podmiana metody (np. porównanie dwóch metod `Thinning` w `PIWO15` lub podstawienie własnej implementacji w teście eksperymentalnym) polega na przekazaniu innej struktury implementującej dany trait.
- Nazwy użytych implementacji (`name()`) są automatycznie utrwalane w `AnalysisSettings` wewnątrz `AnalysisResult`.
- Każdy etap przyjmuje `&AtomicBool` i w razie ustawienia flagi zwraca `Err(AnalysisError::Cancelled)`, nie pozostawiając częściowego wyniku (`PIWO20`).

---

## 3. Uruchamianie analizy bez interfejsu graficznego

### Z poziomu testów automatycznych

```bash
cargo test --workspace
```

Testy w `piwo-analysis`, `piwo-io`, `piwo-app` oraz `piwo-cli/tests/headless_cli.rs` wywołują algorytmy bezpośrednio na maskach ASCII (`mask_from_ascii`) oraz w osobnym procesie z usuniętymi zmiennymi środowiskowymi `DISPLAY` i `WAYLAND_DISPLAY`.

### Z poziomu osobnej komendy CLI (`piwo-cli`)

Analiza maski przekazanej na standardowe wejście (raport tekstowy):

```bash
printf "#.#\n.#.\n.#.\n" | cargo run -p piwo-cli -- analyze --input - --source-id rozgalezienie
```

Analiza pliku maski z wyjściem w deterministycznym formacie JSON:

```bash
cargo run -p piwo-cli -- analyze --input sciezka/do/maski.txt --polarity terrain --format json
```
