# Preprocessing obrazu (PIWO01)

Implementacja: `crates/piwo-analysis/src/image_preprocessing.rs`. Własny kod w czystym Rust, bez bibliotek
do przetwarzania obrazu; crate `image` dekoduje wyłącznie plik do bufora RGB8.

## Kroki

1. **Konwersja barw RGB → skala szarości.** Luminancja ITU-R BT.601:
   `Y = (299·R + 587·G + 114·B) / 1000`, arytmetyka całkowita z zaokrągleniem do najbliższej
   (`(suma + 500) / 1000`). Wynik mieści się w `0..=255`.
   Źródło: ITU-R Recommendation BT.601 (wagi luminancji).
2. **Filtr medianowy 3×3** (opcjonalny, domyślnie wyłączony). Każdy piksel zastępuje mediana
   jasności z okna 3×3.
   Źródło: Tukey, J. W., *Exploratory Data Analysis*, Addison-Wesley, 1977.

## Parametry (`ImagePreprocessingSettings`)

| Parametr | Zakres | Domyślnie | Znaczenie |
|---|---|---|---|
| `median_filter` | `true`/`false` | `false` | włącza filtr medianowy 3×3 po konwersji do szarości |

## Konwencje

- Współrzędne: x w prawo, y w dół; bufor wierszowy, indeks `y * width + x`.
- Brzeg: okno filtra obejmuje tylko piksele leżące w obrazie (brak paddingu wartościami).
  Na brzegu mediana liczona jest z 6 wartości, w rogu z 4. Dla parzystej liczby wartości
  wybierana jest dolna mediana (indeks `(n − 1) / 2`), więc wynik jest deterministyczny.
- Obraz o wymiarach 1×1 i obraz jednolity nie zmieniają się.

## Znane ograniczenia

- Filtr medianowy 3×3 usuwa pojedyncze piksele szumu, ale także **linie o grubości 1 px**
  i izolowane drobne szczegóły (pokazuje to test
  `median_removes_thin_line_which_documents_loss_of_structure`). Przy cienkich szkicach filtr
  należy wyłączyć.
- Kanał alfa jest odrzucany przy dekodowaniu; półprzezroczyste piksele zachowują swój kolor RGB.

Preprocessing maski przed **Thinning** (PIWO05) to osobny krok, opisany w `mask-preprocessing.md`.
