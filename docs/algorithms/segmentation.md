# Segmentation obrazu RGB do Binary Mask (PIWO01)

Implementacja: `crates/piwo-analysis/src/{segmentation,component}.rs`, import do **Structure**:
`crates/piwo-app/src/import.rs`. Kontrakty 2–3 ze specyfikacji: obraz jest przetwarzany w oryginalnej
rozdzielczości; **Component** wyznaczamy osobno po klasyfikacji pikseli.

## Segmentation

Wejście: obraz w skali szarości po **Preprocessing** obrazu (patrz `image-preprocessing.md`).

- **Próg stały** `Fixed(t)`: klasa niska to piksele `<= t`, klasa wysoka to `> t`.
- **Próg Otsu** `Otsu`: próg maksymalizujący wariancję międzyklasową histogramu 256 poziomów
  (`w0·w1·(m0 − m1)²`). Źródło: Otsu, N., *A Threshold Selection Method from Gray-Level Histograms*,
  IEEE Trans. Systems, Man, and Cybernetics, 9(1), 1979, s. 62–66.
  - Remis rozstrzyga **najmniejszy** próg (deterministycznie).
  - Obraz jednolity nie ma podziału na dwie niepuste klasy: Otsu zwraca „brak progu”, a
    **Binary Mask** jest pusta (żadna struktura nie jest wykrywalna).
- **Foreground** wskazuje, która klasa jest obiektem (wartość 1): `Dark` (`<= próg`, ciemny szkic na
  jasnym tle, domyślnie) albo `Light` (`> próg`).

### Parametry (`SegmentationSettings`)

| Parametr | Zakres | Domyślnie |
|---|---|---|
| `threshold` | `Fixed(0..=255)` albo `Otsu` | `Otsu` |
| `foreground` | `Dark` albo `Light` | `Dark` |

## Component

Spójne składowe jedynek, wyznaczane iteracyjnie (kolejka, bez rekurencji). Sąsiedztwo:
`Four` (N, E, S, W) albo `Eight`. Składowe są uporządkowane według pierwszego piksela w kolejności
wierszowej, a piksele wewnątrz składowej wierszowo. `Component::touches_boundary` mówi, czy składowa
dotyka krawędzi maski (kontrakt 4, traktowanie brzegu jest jawne).

## Binary Mask i brzeg

Maska ma wymiary obrazu (lub zaznaczonego fragmentu), układ wierszowy `y * width + x`, wartości 0/1.
Poza maską obowiązuje zero padding (`BinaryMask::get_zero_padded` zwraca 0). Maska zapamiętuje
przesunięcie fragmentu w obrazie (`CoordinateTransform`, skala 1), żeby wynik można było odnieść do
źródła.

## Structure z maski (import)

Użytkownik podaje jawnie:

- **skalę** `scale` — liczba pikseli maski na jedną komórkę (>= 1),
- **punkt zakotwiczenia** `anchor` — piksel maski; jego komórka dostaje pozycję lokalną (0, 0),
- **Terrain Type** tworzonych elementów.

Konwencje:

- Siatka komórek zaczyna się w lewym górnym rogu maski; komórka `(cx, cy)` obejmuje piksele
  `[cx·scale, (cx+1)·scale) × [cy·scale, (cy+1)·scale)`.
- Komórka jest zajęta, gdy co najmniej **połowa** jej pikseli (`jedynki · 2 >= liczba pikseli`) ma
  wartość 1. Niepełne bloki na prawej i dolnej krawędzi liczą tylko piksele leżące w masce.
- Pozycja lokalna = komórka − komórka zakotwiczenia (`anchor / scale`, dzielenie całkowite); może
  być ujemna.
- Błędy z czytelnym komunikatem: uszkodzony lub nieobsługiwany plik, zaznaczenie poza obrazem,
  skala 0, kotwica poza maską, wynik pusty (także po zmniejszeniu skali).

## Znane ograniczenia

- Pojedynczy globalny próg słabo radzi sobie z nierównomiernym oświetleniem (brak progu adaptacyjnego).
- Reguła połowy pikseli może usunąć cienkie linie przy dużej skali.
- Wstawienie **Structure** do **Level Map** (kolizje, atomowość) to osobne zadanie PIWO16.
