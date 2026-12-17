# Preprocessing Binary Mask (PIWO05)

Implementacja: `crates/piwo-analysis/src/mask_preprocessing.rs`. Własny kod w czystym Rust, bez bibliotek
do przetwarzania obrazu.

**Preprocessing** maski działa między konwersją **Level Map** do **Binary Mask** (PIWO17) a **Thinning**
(PIWO02, PIWO06). Służy do usuwania szumu: pojedynczych komórek, dziur i ostróg, które po ścienianiu dają
fałszywe **Feature Point**. Filtr zmienia strukturę analizowanego obiektu, dlatego zawsze można go wyłączyć,
a GUI pokazuje maskę przed i po filtracji.

---

## Metody i źródła

Wszystkie filtry używają kwadratowego okna `(2r + 1) × (2r + 1)` wokół komórki, gdzie `r` to promień.

| Filtr | Identyfikator | Reguła dla komórki | Skutek |
|---|---|---|---|
| Mediana binarna | `median` | `1`, gdy jedynki stanowią ścisłą większość okna: `2 · jedynki > (2r + 1)²` | usuwa pojedyncze komórki szumu i wypełnia pojedyncze dziury, zaokrągla wypukłe narożniki |
| Otwarcie | `opening` | erozja, potem dylatacja tym samym oknem | usuwa elementy terenu węższe niż okno: szum, ostrogi, cienkie połączenia |
| Domknięcie | `closing` | dylatacja, potem erozja tym samym oknem | wypełnia luki tła węższe niż okno: dziury, szczeliny, wąskie przejścia |

Erozja zostawia `1` tylko wtedy, gdy całe okno ma wartość `1`. Dylatacja daje `1`, gdy w oknie jest choć jedna
jedynka. Dla maski binarnej mediana okna sprowadza się do głosowania większościowego, bo okno ma nieparzystą
liczbę komórek i remis nie występuje.

Źródła:

- J. W. Tukey, *Exploratory Data Analysis*, Addison-Wesley, 1977 (wygładzanie medianą).
- J. Serra, *Image Analysis and Mathematical Morphology*, Academic Press, 1982 (erozja, dylatacja, otwarcie,
  domknięcie).
- R. C. Gonzalez, R. E. Woods, *Digital Image Processing*, 4th ed., Pearson, 2018: rozdz. 3 (filtry
  statystyczne porządkowe) i rozdz. 9 (morfologia binarna).

Liczba jedynek w oknie jest liczona dwoma przebiegami z oknem przesuwnym: najpierw w wierszach, potem
w kolumnach. Koszt to `O(width · height)` niezależnie od `r`.

---

## Parametry

| Parametr | Zakres | Domyślnie | Znaczenie |
|---|---|---|---|
| włączenie | tak / nie | nie | wyłączony **Preprocessing** przepuszcza maskę bez zmian |
| `kind` | `median`, `opening`, `closing` | `median` | rodzaj filtra |
| `radius` | `1..=3` | `1` | promień okna; `1` → `3 × 3`, `2` → `5 × 5`, `3` → `7 × 7` |

Kroki można łączyć w listę wykonywaną po kolei (CLI: powtórzona flaga `--filter`). Kolejność ma znaczenie,
np. `closing` przed `opening` usuwa oba rodzaje szumu bez niszczenia bloku z dziurą, a odwrotna kolejność
może ten blok całkowicie usunąć (test `applies_steps_in_order`).

Górna granica `r = 3` wynika z rozmiaru komórek **Level Map**: okno `7 × 7` usuwa już ściany o grubości
do 6 komórek. Promień poza zakresem daje błąd `InvalidFilterRadius`.

Zapis w **Analysis Settings** (`AnalysisResult.settings`):

- `preprocessing_method`: `"mask-filters"`, gdy jest co najmniej jeden krok, albo `"none"`, gdy
  **Preprocessing** jest wyłączony;
- `preprocessing_steps`: lista kroków z parametrami, np. `[{"kind": "median", "radius": 1}]`.

---

## Konwencje

- Współrzędne: `x` w prawo, `y` w dół; bufor wierszowy, indeks `y * width + x`.
- Brzeg: `ZeroPadding`, tak jak w **Thinning** i **Crossing Number**. Komórki poza maską lub **Selection**
  mają wartość `0` (tło na nieskończonej płaszczyźnie).
- Otwarcie i domknięcie są liczone na masce powiększonej o margines `r` komórek tła. Dzięki temu dylatacja
  w domknięciu nie jest obcinana na krawędzi i zachodzi `opening(A) ⊆ A ⊆ closing(A)`. Bez marginesu
  domknięcie usuwałoby ściany leżące przy krawędzi mapy.
- Wynik ma te same wymiary i ten sam `CoordinateTransform` co wejście, więc nakładki rysują się
  we współrzędnych dokumentu.
- Token anulowania jest sprawdzany raz na wiersz każdego przebiegu. Anulowanie zwraca `Err(Cancelled)` bez
  częściowego wyniku.

---

## Porównanie przed i po

`PreprocessingComparison` zestawia maskę przed i po filtracji:

- liczba komórek usuniętych (`1 → 0`) i dodanych (`0 → 1`);
- liczba składowych 8-spójnych terenu przed i po;
- liczba zamkniętych dziur tła (4-spójnych) przed i po.

Zmiana liczby składowych lub dziur oznacza, że filtr zmienił topologię, czyli mógł usunąć znaczącą
strukturę. Diff ASCII używa znaków: `#` komórka `1` bez zmian, `.` komórka `0` bez zmian, `-` usunięta,
`+` dodana.

---

## Uruchamianie bez okna

Porównanie maski przed i po filtracji (liczniki, składowe, dziury i diff ASCII):

```bash
printf ".###...###.\n.#########.\n.###...###.\n" | cargo run -p piwo-cli -- preprocess --input - --filter opening:1
```

Analiza z filtrem przed **Thinning**; kroki wykonują się w kolejności flag:

```bash
cargo run -p piwo-cli -- analyze --input maska.txt --filter closing:1 --filter opening:1 --format json
```

Bez flagi `--filter` **Preprocessing** jest wyłączony.

---

## Przykłady

Wszystkie przykłady mają testy w `crates/piwo-analysis/src/mask_preprocessing.rs`.

### Zaszumiona ściana: mediana `r = 1`

```text
wejście          wynik
...........      ...........
.#.........      ...........
...#####...      ....###....
...#####...      ...#####...
...##.##...      ...#####...
...#####...      ...#####...
...#####..#      ....###....
...........      ...........
#..........      ...........
```

Trzy pojedyncze komórki szumu znikają, a dziura w środku bloku zostaje wypełniona. Narożniki bloku
mają w oknie 4 jedynki na 9, więc też znikają.

### Cienkie połączenie dwóch pomieszczeń: otwarcie `r = 1`

```text
wejście          wynik            diff
...........      ...........      ...........
.###...###.      .###...###.      .###...###.
.#########.      .###...###.      .###---###.
.###...###.      .###...###.      .###...###.
...........      ...........      ...........
```

Mostek o szerokości 1 komórki jest węższy niż okno `3 × 3`, więc otwarcie go usuwa. Liczba składowych
rośnie z 1 do 2. To utrata znaczącej struktury: dwie ściany przestają być połączone. Mediana `r = 1`
też przerywa mostek.

### Wąska szczelina między ścianami: domknięcie `r = 1`

```text
wejście          wynik
.........        .........
.###.###.        .#######.
.###.###.        .#######.
.###.###.        .#######.
.........        .........
```

Domknięcie zamyka szczelinę o szerokości 1 komórki. Dla maski terenu oznacza to zniknięcie przejścia
między ścianami. Dla maski wolnej przestrzeni (`MaskPolarity::FreeSpace`) ten sam filtr usuwa ściany
cieńsze niż okno.

---

## Przykłady w edytorze

Menu **Przykłady Preprocessing** (oraz ekran startowy) otwiera gotowe mapy. W panelu bocznym sekcja
**Preprocessing maski** włącza filtr, wybiera jego rodzaj i promień. Panel po prawej pokazuje porównanie
przed i po, a nakładka na siatce zaznacza komórki usunięte (czerwony krzyżyk) i dodane (zielone pole).
Wynik analizy liczony z innymi ustawieniami **Preprocessing** jest oznaczany jako nieaktualny.

Scenariusze mają testy w `crates/piwo-app/tests/preprocessing_examples.rs` (maska terenu, ścienianie
Guo–Hall):

| Przykład | Bez filtra | Z filtrem | Wniosek |
|---|---|---|---|
| Zaszumiona ściana | 5 punktów `Isolated`, pętla wokół dziury z 2 punktami `Bifurcation`, 2 `Endpoint` | mediana `r = 1`: tylko 2 `Endpoint` na osi ściany | mediana usuwa fałszywe **Feature Point** |
| Zaszumiona ściana | jak wyżej | otwarcie `r = 1`: ściana rozpada się na 2 części | otwarcie niszczy ścianę z dziurą; tu lepsza jest mediana albo `closing` → `opening` |
| Cienkie połączenie | jeden szkielet łączący obie ściany | otwarcie lub mediana `r = 1`: 2 osobne szkielety | utrata połączenia między ścianami |
| Wąskie przejście | 2 osobne szkielety, 4 `Endpoint` | domknięcie `r = 1`: 1 szkielet, 2 `Endpoint` | przejście szerokości 1 komórki znika |

---

## Znane ograniczenia

1. Każdy filtr usuwa lub dokleja struktury węższe niż okno, niezależnie od tego, czy to szum, czy celowo
   narysowana cienka ściana lub przejście. Linie o grubości 1 komórki otwarcie usuwa całkowicie, a mediana
   usuwa je albo zostawia z nich kilka przesuniętych komórek (testy `line`, `branch`, `loop`).
2. Mediana zaokrągla wypukłe narożniki. Przy `ZeroPadding` narożniki mapy też są wypukłe, więc pełna maska
   traci 4 narożne komórki.
3. Filtry działają tylko na **Binary Mask**. Nie zmieniają **Level Map**.
4. Filtry obrazu przed **Segmentation** (konwersja barw, filtr na obrazie RGB) należą do PIWO01 i nie są
   częścią tego modułu.
