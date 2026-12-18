# Testy algorytmów (PIWO22)

## Jedna komenda

Wszystkie testy całego workspace uruchamia:

```bash
cargo test --workspace
```

To samo polecenie wykonuje CI przy każdym Pull Requeście do `master` (razem z `cargo fmt --all --check`
i `cargo clippy --workspace --all-targets -- -D warnings`).

Węższe uruchomienia:

```bash
cargo test -p piwo-analysis                          # wszystkie testy algorytmów
cargo test -p piwo-analysis --test thinning_methods  # zestaw wspólny dla metod Thinning
cargo test -p piwo-analysis --test crossing_number   # Crossing Number i Feature Point
```

Testy własności (`proptest`) losują domyślnie 256 masek. Dokładniejsze sprawdzenie przed oddaniem
nowej metody: `PROPTEST_CASES=20000 cargo test -p piwo-analysis`.

## Gdzie są testy

| Plik | Co sprawdza |
|---|---|
| `crates/piwo-analysis/tests/thinning_methods.rs` | Zestaw regresyjny uruchamiany dla **każdej** metody Thinning z funkcji `thinning_methods()`. |
| `crates/piwo-analysis/tests/crossing_number.rs` | Crossing Number i klasyfikacja Feature Point niezależnie od metody Thinning. |
| `crates/piwo-analysis/src/*.rs` (`mod tests`) | Testy jednostkowe poszczególnych modułów, np. Guo–Hall, filtry Preprocessing, Component, Segmentation. |
| `crates/piwo-app/tests/*.rs` | Scenariusze całej aplikacji: konwersja Level Map do Binary Mask, analiza zajętości terenu i wolnej przestrzeni, zapis i odczyt. |

Maski w testach zapisujemy w ASCII (`#` = 1, `.` = 0) i wczytujemy helperem `mask_from_ascii`.

## Pokrycie kryteriów akceptacji

| Kryterium PIWO22 | Testy |
|---|---|
| Pusta i pełna maska | przypadek `empty mask` w `CASES`, `full_masks_of_any_parity_keep_one_component`, `full_mask_is_classified_pixel_by_pixel` |
| Linia | `thick line` w `CASES`, `already_thin_skeletons_are_left_unchanged`, `skeleton_shapes_give_expected_feature_points` |
| Rozgałęzienie | `thick branch` w `CASES`, kształty `branch` i `crossing` w `skeleton_shapes_give_expected_feature_points` |
| Pętla | `thick loop` i `loop touching all four boundaries` w `CASES`, `diamond loop` |
| Obiekt na brzegu | `thin wall touching the left boundary`, `corridor crossing the whole mask`, `wall_cut_by_the_mask_edge_has_one_boundary_endpoint`, `boundary_flags_match_the_mask_edge` |
| Kategorie CN z otoczenia 3×3 | `every_category_from_a_3x3_neighbourhood`, `all_256_neighbourhoods_follow_the_definition`, `neighbours_are_read_clockwise_from_north` |
| Thinning zachowuje spójność | `reference_masks_have_expected_topology_and_feature_points`, test własności `every_method_preserves_topology_and_is_idempotent` |
| Thinning jest stabilny przy powtórzeniu | `reference_masks_are_stable_under_repeated_thinning`, ten sam test własności |

Każdy przypadek w `CASES` ma jawnie zapisany oczekiwany wynik: liczbę składowych 8-spójnych, liczbę
otworów 4-spójnych i liczbę Feature Point w każdej kategorii. Szkielet przypadku referencyjnego nie może
zawierać bloku 2×2.

Oczekiwane wyniki nie zależą od metody Thinning. Dokładne położenie szkieletu grubego obiektu zależy od
metody, więc sprawdzamy topologię i liczbę punktów, a położenia tylko tam, gdzie obiekt jest już cienki.

## Dodanie nowej metody Thinning (PIWO15)

1. Zaimplementuj `ThinningMethod` w `piwo-analysis` i wyeksportuj typ z `lib.rs`.
2. Dopisz metodę w `thinning_methods()` w `crates/piwo-analysis/tests/thinning_methods.rs`.
   Obecnie są tam `GuoHallThinning` i `SequentialThinning` (PIWO15).
3. Uruchom `PROPTEST_CASES=20000 cargo test -p piwo-analysis --test thinning_methods`.

Nieprzechodzący test oznacza, że metoda nie spełnia kontraktu Thinning z `AGENTS.md`. Przykład: klasyczny
Zhang–Suen usuwa cały blok 2×2, więc zmienia liczbę składowych. Testy specyficzne dla jednej metody
(np. znane ograniczenia) piszemy osobno, poza pętlą po `thinning_methods()`.

## Znane ograniczenia testów

- Test własności nie wymaga szkieletu bez bloków 2×2, bo Guo–Hall zostawia taki blok, gdy każdy jego
  piksel łączy osobną gałąź (test `guo_hall_keeps_a_2x2_block_joining_four_branches`, ograniczenie 5
  w [thinning-guo-hall.md](algorithms/thinning-guo-hall.md)).
- Testy nie mierzą czasu działania. Porównanie czasu metod jest w
  [porownanie-thinning.md](algorithms/porownanie-thinning.md) (`piwo-cli compare-thinning`).
