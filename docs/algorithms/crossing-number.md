# Crossing Number i klasyfikacja Feature Point

## Metoda i źródło

Lokalna klasyfikacja punktów szkieletu binarnego (`Skeleton`) za pomocą miary **Rutovitz Crossing Number**:

- D. Rutovitz, *„Pattern recognition”*, Journal of the Royal Statistical Society, Series A (General), 129(4), s. 504–530, 1966.
- L. Lam, S.-W. Lee, C. Y. Suen, *„Thinning Methodologies — A Comprehensive Survey”*, IEEE Transactions on Pattern Analysis and Machine Intelligence, 14(9), s. 869–885, 1992.

---

## Definicja i konwencja sąsiedztwa

Układ współrzędnych: `x` rośnie w prawo (`0 <= x < width`), `y` rośnie w dół (`0 <= y < height`).

Miara jest obliczana wyłącznie dla pikseli należących do szkieletu (`p = 1`). Ośmiu sąsiadów punktu centralnego `(x, y)` indeksujemy cyklicznie zgodnie z ruchem wskazówek zegara, zaczynając od północy (`P1 = N`):

| Indeks | Kierunek | Współrzędne |
|---|---|---|
| `P1` | N | `(x, y - 1)` |
| `P2` | NE | `(x + 1, y - 1)` |
| `P3` | E | `(x + 1, y)` |
| `P4` | SE | `(x + 1, y + 1)` |
| `P5` | S | `(x, y + 1)` |
| `P6` | SW | `(x - 1, y + 1)` |
| `P7` | W | `(x - 1, y)` |
| `P8` | NW | `(x - 1, y - 1)` |
| `P9` | N | `P1` |

Wzór:

$$
\text{CN}(p) = \frac{1}{2} \sum_{i=1}^{8} |P_i - P_{i+1}|, \quad P_9 = P_1
$$

Ponieważ ciąg `P1..P9` jest zamkniętym cyklem wartości binarnych `{0, 1}`, liczba zmian `0 <-> 1` jest zawsze parzysta, więc `CN(p)` przyjmuje wartości całkowite z zakresu `0..=4`.

---

## Kategorie Feature Point

Mapowanie wartości `CrossingNumber` na `FeaturePointCategory` jest realizowane wyczerpującym wyrażeniem `match`:

| Wartość `CN` | Kategoria (`FeaturePointCategory`) | Interpretacja lokalna |
|---|---|---|
| `0` | `Isolated` | Pojedynczy piksel bez sąsiadów należących do szkieletu |
| `1` | `Endpoint` | Kandydat na zakończenie gałęzi szkieletu |
| `2` | `PathPoint` | Zwykły punkt wewnętrzny gałęzi szkieletu |
| `3` | `Bifurcation` | Kandydat na rozgałęzienie trójramienne |
| `>= 4` | `Crossing` | Kandydat na skrzyżowanie czteroramienne |

---

## Konwencja brzegowa

- **Zero padding (`BoundaryConvention::ZeroPadding`):** wszystkie pozycje sąsiadów wykraczające poza obszar `0 <= x < width`, `0 <= y < height` przyjmują wartość `0`.
- **Oznaczenie brzegu (`at_boundary`):** każdy piksel szkieletu leżący na zewnętrznej ramce analizowanej maski (`x == 0`, `y == 0`, `x == width - 1` lub `y == height - 1`) otrzymuje `at_boundary = true` (Kontrakt 6). Pozwala to odróżnić rzeczywiste zakończenia korytarza/terenu od zakończeń powstałych wskutek przycięcia maski lub `Selection`.

---

## Parametry

- `include_path_points: bool` (domyślnie `false` w `CrossingNumberClassifier`):
  - `false` (`"crossing-number"`) – do wektora `AnalysisResult::feature_points` trafiają wyłącznie punkty strukturalne (`Isolated`, `Endpoint`, `Bifurcation`, `Crossing`).
  - `true` (`"crossing-number-all"`) – do wyniku dołączane są również punkty kontynuacji `PathPoint` (`CN = 2`).
- Skanowanie maski odbywa się zawsze deterministycznie wiersz po wierszu (`y` rosnąco, wewnątrz `x` rosnąco).

---

## Znane ograniczenia

1. **Lokalność okna 3×3:** `Crossing Number` ocenia wyłącznie bezpośrednie otoczenie 8 sąsiadów. Na szkieletach zawierających ukośne schodki lub bloki 2×2 pojedyncze rozgałęzienie geometryczne może wytworzyć dwa sąsiadujące piksele z `CN = 3` albo fałszywą krótką ostrogę z `CN = 1`.
2. **Brak kierunku gałęzi:** sama wartość `CN` określa wyłącznie kategorię punktu i nie wyznacza orientacji kątowej odchodzących gałęzi ani wariantu graficznego `TerrainElement` (Kontrakt 5 i Kontrakt 7).
