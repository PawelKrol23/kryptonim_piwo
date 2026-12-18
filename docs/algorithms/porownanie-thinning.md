# Porównanie metod Thinning (PIWO15)

Porównujemy dwie własne implementacje `ThinningMethod` na **identycznym wejściu**:

| Metoda | Identyfikator | Rodzaj | Źródło | Opis |
|---|---|---|---|---|
| Guo–Hall | `guo-hall` | równoległa, 2 poditeracje | Z. Guo, R. W. Hall, CACM 32(3), 1989 | [thinning-guo-hall.md](thinning-guo-hall.md) |
| Sekwencyjna (punkty proste) | `sequential` | sekwencyjna, 4 przejścia kierunkowe | A. Rosenfeld, A. C. Kak, *Digital Picture Processing* t. 2, rozdz. 11, 1982; S. Yokoi i in., CGIP 4(1), 1975 | [thinning-sequential.md](thinning-sequential.md) |

Obie metody dostają tę samą `BinaryMask` (ten sam obiekt w pamięci). Kod porównania: `crates/piwo-app/src/thinning_comparison.rs`.

## Jak uruchomić

```bash
cargo run --release -p piwo-cli -- compare-thinning                       # wspólne przykłady
cargo run --release -p piwo-cli -- compare-thinning --benchmark 256 --benchmark 512
cargo run --release -p piwo-cli -- compare-thinning --input moja_maska.txt
```

W edytorze: sekcja „Analiza struktury” → „Porównaj metody Thinning…”. Porównanie działa na bieżącej masce (Binary Mask przed Preprocessing), pokazuje tabelę wyników i oba szkielety obok siebie. Wynik jest oznaczany jako nieaktualny po zmianie mapy.

Dla każdej metody raportujemy:
- **wynik**: liczbę pikseli szkieletu, liczbę Feature Point (końce, rozwidlenia, skrzyżowania) i liczbę komórek, w których szkielety się różnią,
- **spójność**: liczbę składowych 8-spójnych i dziur 4-spójnych szkieletu w porównaniu z wejściem,
- **czas**: medianę z N uruchomień samej metody Thinning, bez klasyfikacji.

## Środowisko pomiaru

| | |
|---|---|
| Procesor | 11th Gen Intel Core i7-11800H @ 2.30 GHz (laptop, zasilanie sieciowe) |
| Pamięć | 16 GB |
| System | Microsoft Windows 11 Education |
| Kompilator | rustc 1.100.1 (2026-11-25), profil `release` |
| Wątki | jeden (obie metody są jednowątkowe) |
| Data | 2026-12-18 |

Pomiary to mediana z 21 uruchomień (duże maski) albo 101 uruchomień (małe przykłady), polecenie `compare-thinning` z `--release`. Czasy w milisekundach. Na innym komputerze wartości bezwzględne będą inne, a proporcje powinny być podobne.

## Wyniki na wspólnych przykładach

| Przykład | Wejście (piksele / składowe / dziury) | Guo–Hall: piksele, końce/rozw./skrzyż. | Sekwencyjna: piksele, końce/rozw./skrzyż. | Różne komórki | Topologia |
|---|---|---|---|---|---|
| gruba linia 13 × 5 | 33 / 1 / 0 | 9, 2/0/0 | 11, 2/0/0 | 2 | obie zachowane |
| rozgałęzienie 13 × 9 | 45 / 1 / 0 | 12, 3/1/0 | 15, 3/1/0 | 5 | obie zachowane |
| pętla 11 × 9 | 48 / 1 / 1 | 19, 0/0/0 | 24, 0/0/0 | 5 | obie zachowane |
| krzyż 11 × 9 | 39 / 1 / 0 | 7, **2**/0/0 | 13, **4/0/1** | 6 | obie zachowane |
| pełny prostokąt 6 × 4 | 24 / 1 / 0 | 3, 2/0/0 | 4, 2/0/0 | 1 | obie zachowane |

Czas na tych małych maskach to 0,001–0,002 ms dla obu metod, czyli poniżej rozdzielczości pomiaru.

## Czas na dużych maskach

Syntetyczna maska `ROZMIAR × ROZMIAR`: gruba ramka z krzyżem w środku, grubość pasa = ROZMIAR/10. Jedna składowa, 4 dziury.

| Rozmiar | Pikseli 1 | Guo–Hall: czas | Sekwencyjna: czas | Guo–Hall: piksele szkieletu | Sekwencyjna: piksele szkieletu | Różne komórki |
|---|---|---|---|---|---|---|
| 64 × 64 | 2 415 | 0,140 ms | 0,140 ms | 323 | 353 | 104 |
| 256 × 256 | 40 887 | 8,228 ms | 5,607 ms | 1 297 | 1 429 | 610 |
| 512 × 512 | 166 663 | 63,349 ms | 39,620 ms | 2 591 | 2 861 | 1 304 |

W obu metodach szkielet ma 1 składową, 4 dziury, 4 rozwidlenia i 1 skrzyżowanie, czyli topologia jest zachowana.

## Wnioski

- **Spójność.** Obie metody zachowują liczbę składowych 8-spójnych i dziur 4-spójnych na wszystkich przykładach. Przechodzą też wspólny zestaw testów PIWO22, w tym testy własności na losowych maskach.
- **Wynik.** Metoda sekwencyjna zostawia dłuższe gałęzie: zakończenia dochodzą do brzegu obiektu, np. na grubej linii 11 pikseli zamiast 9. Guo–Hall skraca końce o około połowę grubości obiektu. Na „krzyżu” o krótkich, grubych ramionach Guo–Hall zostawia tylko poziomy odcinek (2 końce), a metoda sekwencyjna zachowuje skrzyżowanie z czterema końcami. Dla Feature Point i późniejszego **Descriptor** ma to znaczenie, bo krótkie, grube odnogi mogą zniknąć w Guo–Hallu.
- **Kształt.** Guo–Hall daje szkielet bliższy osi symetrii obiektu. Metoda sekwencyjna zależy od kolejności przejść, więc jej szkielet bywa przesunięty o 1 piksel względem środka (np. narożniki pętli).
- **Czas.** Na małych mapach obie metody są natychmiastowe. Na dużych maskach metoda sekwencyjna była o około 30–40% szybsza, bo w jednej iteracji usuwa więcej pikseli (od razu korzysta z wcześniejszych usunięć) i potrzebuje mniej iteracji. Guo–Hall przegląda w każdej poditeracji całą maskę.
- **Wybór domyślny.** Guo–Hall pozostaje metodą domyślną analizy (PIWO02/PIWO06), bo daje szkielet bliższy osi obiektu i nie zależy od kolejności przetwarzania. Metodę sekwencyjną można wybrać w CLI (`analyze --thinning sequential`) i w porównaniu w edytorze.
