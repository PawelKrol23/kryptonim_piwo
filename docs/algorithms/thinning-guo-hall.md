# Ścienianie równoległe Guo–Hall (PIWO06)

## Metoda i źródło

Równoległy, dwupoditeracyjny algorytm ścieniania binarnego dający 1-pikselowy szkielet 8-spójny (**Algorithm A1**):

- Z. Guo, R. W. Hall, *„Parallel thinning with two-subiteration algorithms”*, Communications of the ACM, Vol. 32, No. 3, s. 359–373, marzec 1989.
- L. Lam, S.-W. Lee, C. Y. Suen, *„Thinning Methodologies — A Comprehensive Survey”*, IEEE Transactions on Pattern Analysis and Machine Intelligence, 14(9), s. 869–885, 1992.

W porównaniu z klasycznym algorytmem Zhanga–Suena (1984), metoda Guo–Halla eliminuje nadmiarowe dwupikselowe schodki na liniach ukośnych oraz zachowuje spójność izolowanych bloków `2 × 2` i pełnych masek o wymiarach parzystych.

---

## Konwencja sąsiedztwa i warunki usuwania

Układ współrzędnych: `x` rośnie w prawo (`0 <= x < width`), `y` rośnie w dół (`0 <= y < height`).
Sąsiedzi piksela centralnego `p = (x, y)` o wartości `1` są indeksowani zgodnie z ruchem wskazówek zegara od północy:

- `P1 = N (x, y - 1)`, `P2 = NE (x + 1, y - 1)`, `P3 = E (x + 1, y)`, `P4 = SE (x + 1, y + 1)`,
- `P5 = S (x, y + 1)`, `P6 = SW (x - 1, y + 1)`, `P7 = W (x - 1, y)`, `P8 = NW (x - 1, y - 1)`.

Dla każdego piksela `p = 1` wyznaczane są wielkości lokalne (w logice Boole'a `0`/`1`):

1. **Liczba 8-spójności otoczenia $C(p)$:**
   $$
   C(p) = (\neg P_1 \land (P_2 \lor P_3)) + (\neg P_3 \land (P_4 \lor P_5)) + (\neg P_5 \land (P_6 \lor P_7)) + (\neg P_7 \land (P_8 \lor P_1))
   $$
2. **Liczba łuków sąsiedztwa $N(p)$:**
   $$
   N_1(p) = (P_8 \lor P_1) + (P_2 \lor P_3) + (P_4 \lor P_5) + (P_6 \lor P_7)
   $$
   $$
   N_2(p) = (P_1 \lor P_2) + (P_3 \lor P_4) + (P_5 \lor P_6) + (P_7 \lor P_8)
   $$
   $$
   N(p) = \min(N_1(p), N_2(p))
   $$

Piksel `p = 1` zostaje oznaczony do równoległego usunięcia w danej poditeracji wtedy i tylko wtedy, gdy spełnione są łącznie trzy warunki:

1. $C(p) = 1$ (usunięcie nie rozspaja 8-sąsiadów w oknie 3×3),
2. $2 \le N(p) \le 3$ (ochrona zakończeń linii dla $N(p) \le 1$ oraz pikseli wewnętrznych dla $N(p) = 4$),
3. Warunek kierunkowy zależny od poditeracji:
   - **Poditeracja nieparzysta (1):** $((P_1 \lor P_2 \lor \neg P_4) \land P_3) = 0$
   - **Poditeracja parzysta (2):** $((P_5 \lor P_6 \lor \neg P_8) \land P_7) = 0$

Algorytm działa iteracyjnie: w każdej iteracji wykonuje poditerację 1, a następnie poditerację 2 (usuwając oznaczone piksele równocześnie na końcu każdej poditeracji), aż pełna iteracja nie usunie żadnego piksela. Zatrzymanie po zerowej zmianie gwarantuje ścisłą idempotencję `thin(thin(x)) == thin(x)`.

---

## Parametry i konwencja brzegowa

- **Identyfikator w `AnalysisSettings::thinning_method`:** `"guo-hall"`.
- **Parametry numeryczne:** brak dodatkowych progów (algorytm jest bezparametrowy na wejściowej `BinaryMask`).
- **Token anulowania:** flaga `&AtomicBool` jest sprawdzana przed każdą poditeracją; ustawienie flagi przerywa pętlę i zwraca `Err(AnalysisError::Cancelled)` bez częściowego wyniku.
- **Konwencja brzegowa (`BoundaryConvention::ZeroPadding`):** piksele poza zakresem `0 <= x < width`, `0 <= y < height` mają wartość `0`. Punkty szkieletu leżące na granicy maski otrzymują w klasyfikacji `Crossing Number` znacznik `at_boundary = true` (Kontrakt 6).
- **Współdzielenie silnika (`PIWO02` i `PIWO06`):** `GuoHallThinning` działa na dowolnej `BinaryMask` niezależnie od `MaskPolarity` (`Terrain` w `PIWO06` oraz `FreeSpace` w `PIWO02`).

---

## Przykłady analizy zajętości terenu (PIWO06)

Wszystkie poniższe scenariusze posiadają automatyczne testy weryfikacyjne w `crates/piwo-analysis/src/thinning.rs` oraz `crates/piwo-app/tests/occupied_terrain_analysis_examples.rs`. Zestaw wspólny dla wszystkich metod Thinning opisuje [testy-algorytmow.md](../testy-algorytmow.md).

### 1. Zakończenie (Endpoint)

Gruba ściana terenu o szerokości 3 komórek (`9 × 3` wewnątrz mapy `13 × 7`) redukuje się do pojedynczej osi środkowej z dwoma punktami `Endpoint` (`CN = 1`, `at_boundary = false`). Flagę `at_boundary = true` dostaje zakończenie powstałe przez przycięcie **cienkiej** (1-komórkowej) ściany regionem `Selection`: koniec przy krawędzi maski jest oznaczony jako brzegowy, a prawdziwy koniec ściany wewnątrz regionu nie (test `thin_wall_cut_by_selection_yields_boundary_endpoint`). Gruba ściana przycięta regionem cofa się od krawędzi, patrz ograniczenie 2.

### 2. Rozgałęzienie (Bifurcation)

Układ ścian terenu w kształcie litery **T** (złożony z dwóch wybranych warstw terenu, z pominięciem warstw niewybranych i obiektów rozgrywki) redukuje się do trzech jednopikselowych ramion spotykających się w punkcie `Bifurcation` (`CN = 3`) oraz kończących się trzema punktami `Endpoint` (`CN = 1`).

### 3. Pętla (Loop)

Zamknięty prostokątny mur terenu o grubości 2 komórek otaczający puste pomieszczenie redukuje się do pojedynczej, zamkniętej pętli 8-spójnej (`1` składowa spójna pierwszoplanowa, `1` zamknięty otwór 4-spójny tła). Każdy piksel wynikowej pętli ma dokładnie dwóch niesąsiadujących sąsiadów (`CN = 2`, `PathPoint`), co daje `0` zakończeń i `0` rozgałęzień.

---

## Znane ograniczenia

1. **Wrażliwość na wypustki brzegowe (ostrogi / spurs):** wyraźne ząbki lub pojedyncze wystające bloki na krawędzi grubego muru terenu mogą zostać potraktowane jako osobne odgałęzienie i pozostawić krótką ostrogę zakończoną dodatkową parą `Endpoint` (`CN = 1`) + `Bifurcation` (`CN = 3`). Redukcji tego efektu służy filtracja morfologiczna w etapie `Preprocessing` (`PIWO05`).
2. **Erozja obiektów przylegających wzdłuż brzegu przy `ZeroPadding`:** ponieważ obszar poza maską jest traktowany jak `0`, mur biegnący bezpośrednio wzdłuż krawędzi mapy widzi od zewnątrz tło `0` i jego oś środkowa odsuwa się od brzegu tak samo jak od wolnej przestrzeni wewnątrz mapy. Zakończenie `at_boundary = true` pojawia się na krawędzi tylko wtedy, gdy obiekt dochodzący do niej jest już cienki (1 piksel). W konsekwencji przycięcie grubej ściany regionem `Selection` nie daje punktu brzegowego, więc wyniku na krawędzi regionu nie należy interpretować jako dokładnego końca obiektu.
3. **Pełne bloki bez wewnętrznego otworu tła:** lity filar terenu (np. `5 × 5` samych jedynek bez ani jednej wewnętrznej komórki `0`) nie posiada otworu topologicznego, dlatego ścienia się do krótkiego odcinka lub pojedynczego punktu, a nie do pętli.
4. **Szkielet 8-spójny nie służy bezpośrednio do wyznaczania kroków 4-kierunkowych `Route`:** na skosach szkielet ma połączenia diagonalne (`NE`, `SE`, `SW`, `NW`); dla wyznaczania trasy `Start`–`Exit` wymagany jest osobny wariant 4-spójny `Anchored Thinning` (Kontrakt 11, `PIWO10`/`PIWO11`).
5. **Blok `2 × 2` łączący cztery gałęzie:** gdy każdy z czterech pikseli bloku `2 × 2` łączy osobną gałąź, żaden z nich nie spełnia warunków usuwania i blok zostaje w szkielecie. Przykład (test `guo_hall_keeps_a_2x2_block_joining_four_branches` w `crates/piwo-analysis/tests/thinning_methods.rs`):

   ```
   #..#
   .##.
   ###.
   ...#
   ```

   Każdy piksel bloku ma wtedy `CN = 2` (`PathPoint`), więc `Crossing Number` widzi tylko cztery punkty `Endpoint` i nie wskazuje miejsca, w którym spotykają się gałęzie (ograniczenie 1 w [crossing-number.md](crossing-number.md)).
