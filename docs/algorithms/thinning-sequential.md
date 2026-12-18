# Ścienianie sekwencyjne przez usuwanie punktów prostych (PIWO15)

Druga metoda **Thinning** obok równoległego Guo–Halla ([thinning-guo-hall.md](thinning-guo-hall.md)). Kod: `crates/piwo-analysis/src/sequential_thinning.rs`, typ `SequentialThinning`, identyfikator `"sequential"`.

## Metoda i źródła

Ścienianie sekwencyjne usuwa piksele brzegowe pojedynczo i każdą decyzję podejmuje na bieżącej, już zmienionej masce. W metodach równoległych (Guo–Hall) wszystkie piksele oznaczone w poditeracji są usuwane naraz.

- A. Rosenfeld, A. C. Kak, *Digital Picture Processing*, t. 2, wyd. 2, Academic Press, 1982, rozdz. 11 (ścienianie sekwencyjne, punkty proste).
- S. Yokoi, J. Toriwaki, T. Fukumura, *„An analysis of topological properties of digitized binary pictures using local features”*, Computer Graphics and Image Processing 4(1), 1975, s. 63–73 (liczby spójności).
- L. Lam, S.-W. Lee, C. Y. Suen, *„Thinning Methodologies — A Comprehensive Survey”*, IEEE TPAMI 14(9), 1992 (porównanie podejść sekwencyjnych i równoległych).

## Reguła

Sąsiedzi piksela `p` w kolejności zgodnej z literaturą Yokoi: `x1 = E`, `x2 = NE`, `x3 = N`, `x4 = NW`, `x5 = W`, `x6 = SW`, `x7 = S`, `x8 = SE`. Indeksy liczymy modulo 8, a `x̄ = 1 − x`. Poza maską jest `0` (`BoundaryConvention::ZeroPadding`).

- Liczba spójności dla 8-spójnego obiektu: `N8(p) = Σ_{k∈{1,3,5,7}} (x̄k − x̄k·x̄k+1·x̄k+2)`.
- Liczba spójności dla 4-spójnego obiektu: `N4(p) = Σ_{k∈{1,3,5,7}} (xk − xk·xk+1·xk+2)`.

Piksel `p = 1` jest usuwany, gdy łącznie:

1. `N8(p) = 1`: jest punktem prostym, więc usunięcie nie zmienia liczby składowych 8-spójnych ani dziur 4-spójnych.
2. `N4(p) = 1`: jest prosty także dla 4-spójności. Ten warunek chroni narożniki i środki rozgałęzień linii, które mają już 1 piksel szerokości. Bez niego środek litery „T” zostałby usunięty, bo jego ramiona pozostają 8-spójne przez przekątne.
3. Ma co najmniej dwóch 8-sąsiadów: zakończenia gałęzi i piksele izolowane zostają.

## Przebieg

Każda iteracja to cztery przejścia kierunkowe: brzeg północny, południowy, wschodni, zachodni. Przejście najpierw zbiera piksele `1`, których 4-sąsiad w danym kierunku jest `0`. Potem odwiedza je wierszami i usuwa od razu każdy, który spełnia regułę na bieżącej masce. Zebranie kandydatów przed przejściem sprawia, że jedno przejście zdejmuje najwyżej jedną warstwę brzegu.

Algorytm kończy się, gdy pełna iteracja niczego nie usunie, więc `thin(thin(x)) == thin(x)`. Token anulowania jest sprawdzany przed każdym przejściem. Złożoność iteracji to O(width × height), a liczba iteracji rośnie z grubością obiektu.

## Parametry

Metoda jest bezparametrowa. Wynik zależy od kolejności przejść (N, S, E, W) i kolejności wierszowej, bo usuwanie jest sekwencyjne. Kolejność jest stała, więc wynik jest deterministyczny.

## Testy

Metoda przechodzi cały wspólny zestaw z `crates/piwo-analysis/tests/thinning_methods.rs` (PIWO22), łącznie z testami własności (`PROPTEST_CASES=20000`): topologia przypadków referencyjnych, brak bloków 2×2, idempotencja, niezmienność już cienkich szkieletów, pełne maski dowolnej parzystości, anulowanie. Testy jednostkowe w module sprawdzają liczbę Yokoi i grubą linię.

Porównanie z Guo–Hallem: [porownanie-thinning.md](porownanie-thinning.md).
