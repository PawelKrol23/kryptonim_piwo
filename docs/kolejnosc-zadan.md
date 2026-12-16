# Kolejność zadań

Graf zależności między zadaniami `PIWOnn` na podstawie tabeli „Zależności” w `docs/sprinty.md`.

Jak czytać:

- Kolor to osoba: GMCH niebieski, PK pomarańczowy, GCZ zielony, ML fioletowy, MS czerwony.
- `D1`–`D3` to trudność, `★` oznacza zadanie Required.
- Strzałka `A → B`: B wymaga A. Kropkowana strzałka „albo”: wystarczy jedno z dwóch zadań.
- Szary owal to punkt zbiorczy: wszystkie wchodzące zadania muszą być gotowe.
- Graf pomija zależności, które wynikają z innych. Przykład: 12 → 13 wynika z 12 → 25 → 28 → 13.
- Położenie w pionie pokazuje zależności, nie termin. Terminy są w tabeli „Etapy”.

## Sprint 1

Zadania 01 i 21 zaczynamy pierwszego dnia: 01 idzie równolegle przez cały sprint, a 21 pozwala pisać
algorytmy i testy na macierzach 0/1 bez edytora.

```mermaid
flowchart TB
  classDef gmch fill:#a6cee3,stroke:#1f78b4,color:#000
  classDef pk fill:#fdbf6f,stroke:#ff7f00,color:#000
  classDef gcz fill:#b2df8a,stroke:#33a02c,color:#000
  classDef ml fill:#cab2d6,stroke:#6a3d9a,color:#000
  classDef ms fill:#fb9a99,stroke:#e31a1c,color:#000
  classDef hub fill:#eeeeee,stroke:#888888,stroke-dasharray:4 3,color:#333

  P21["21 Separating computation<br/>ML · D2"]:::ml
  P01["01 Image import<br/>GMCH · D3 ★"]:::gmch
  P12["12 New document<br/>ML · D1"]:::ml
  P29["29 Terrain catalogue<br/>MS · D1"]:::ms

  P25["25 Layers<br/>GCZ · D2"]:::gcz

  P17["17 Mask conversion<br/>ML · D2"]:::ml
  P28["28 Gameplay objects<br/>GMCH · D2 ★"]:::gmch
  M1(["warstwy + katalog"]):::hub

  P05["05 Preprocessing<br/>PK · D2 ★"]:::pk
  P02["02 Free-space analysis<br/>GCZ · D3 ★"]:::gcz
  P06["06 Occupied-terrain analysis<br/>ML · D2 ★"]:::ml
  P13["13 Saving and loading<br/>PK · D2"]:::pk
  P23["23 Terrain Brush<br/>GMCH · D1"]:::gmch
  P24["24 Eraser<br/>GMCH · D1"]:::gmch
  P04["04 Flood Fill<br/>MS · D2 ★"]:::ms

  M2(["Thinning + CN<br/>+ uruchamianie bez okna"]):::hub
  P08["08 Map Library<br/>MS · D2 ★"]:::ms
  P03["03 Terrain variants<br/>GCZ · D2 ★"]:::gcz

  P15["15 Two thinning methods<br/>MS · D3"]:::ms
  P22["22 Algorithm tests<br/>PK · D2"]:::pk

  P12 --> P25
  P01 ~~~ P25
  P29 ~~~ P25
  P25 --> P17
  P25 --> P28
  P25 --> M1
  P29 --> M1
  P01 -. albo .-> P05
  P17 -. albo .-> P05
  P17 --> P02
  P17 --> P06
  P28 --> P13
  M1 --> P23
  M1 --> P24
  M1 --> P04
  P21 --> M2
  P02 --> M2
  P06 --> M2
  P13 --> P08
  P23 --> P03
  P24 --> P03
  M2 --> P15
  M2 --> P22
```

## Sprint 2

Szare prostokąty po lewej to zadania ze Sprintu 1, z których korzystają zadania Sprintu 2.

```mermaid
flowchart LR
  classDef gmch fill:#a6cee3,stroke:#1f78b4,color:#000
  classDef pk fill:#fdbf6f,stroke:#ff7f00,color:#000
  classDef gcz fill:#b2df8a,stroke:#33a02c,color:#000
  classDef ml fill:#cab2d6,stroke:#6a3d9a,color:#000
  classDef ms fill:#fb9a99,stroke:#e31a1c,color:#000
  classDef done fill:#f4f4f4,stroke:#aaaaaa,color:#555

  D01["Sprint 1: Image import<br/>01"]:::done
  DED["Sprint 1: edytor<br/>23, 24, 25, 04"]:::done
  DZAP["Sprint 1: zapis i biblioteka<br/>13, 08 (z 28)"]:::done
  DAN["Sprint 1: analiza<br/>02, 06, 21"]:::done

  P07["07 Segmentation evaluation<br/>PK · D2 ★"]:::pk
  P14["14 Segmentation parameters<br/>MS · D1"]:::ms
  P16["16 Structure placement<br/>GMCH · D2"]:::gmch
  P27["27 Clear interaction<br/>MS · D1"]:::ms
  P32["32 Reading dimensions<br/>GMCH · D1"]:::gmch
  P18["18 Sample document<br/>GCZ · D1"]:::gcz
  P10["10 Route<br/>MS · D3 ★"]:::ms
  P26["26 Descriptor<br/>PK · D3 ★"]:::pk
  P30["30 Feature-point overlay<br/>PK · D1"]:::pk
  P34["34 Stale results<br/>GCZ · D2"]:::gcz

  P31["31 Undo and redo<br/>GCZ · D3"]:::gcz
  P11["11 Route through a Key<br/>ML · D2 ★"]:::ml
  P09["09 Map Similarity<br/>ML · D3 ★"]:::ml
  P33["33 Analysis export<br/>GCZ · D1"]:::gcz
  P35["35 Classification inspection<br/>PK · D1"]:::pk
  P19["19 Auto refresh<br/>ML · D2"]:::ml
  P20["20 Responsiveness<br/>GMCH · D3"]:::gmch

  D01 --> P07
  D01 --> P14
  D01 --> P16
  DED --> P16
  DED --> P27
  DZAP --> P32
  DZAP --> P18
  DZAP --> P10
  DZAP --> P09
  DAN --> P10
  DAN --> P26
  DAN --> P30
  DAN --> P34
  P16 --> P31
  P10 --> P11
  P26 --> P09
  P26 --> P33
  P30 --> P35
  P34 --> P19
  P34 --> P20
```

## Etapy

Kolejność w Sprincie 1 jest taka jak w `docs/sprinty.md`. W Sprincie 2 etap 1 to zadania, które
potrzebują tylko wyników Sprintu 1, a etap 2 to zadania czekające na inne zadania Sprintu 2.

| Etap | GMCH | PK | GCZ | ML | MS |
|---|---|---|---|---|---|
| S1, etap 1 | 01 (cały sprint) | — | 25 | 12, 21 | 29 |
| S1, etap 2 | 01, 23, 24, 28 | 13 | — | 17 | — |
| S1, etap 3 | 01 | 05 | 02, 03 | 06 | 04, 08 |
| S1, etap 4 | 01 | 22 | — | — | 15, 36 |
| S2, etap 1 | 16, 32 | 07, 26, 30 | 18, 34 | — | 10, 14, 27 |
| S2, etap 2 | 20 | 35 | 31, 33 | 09, 11, 19 | — |
| Koniec S2 | — | — | 37 | — | — |
| Cały projekt | 38 | 39 | — | 40 | — |

`—` oznacza, że w tym etapie dana osoba nie ma zadania, które może już zacząć. Ten czas warto
przeznaczyć na przygotowanie: testy, uzgodnienie interfejsów, pomoc przy zadaniach blokujących.

Zadania zespołowe: 36 (prezentacja Sprintu 1, MS), 37 (prezentacja końcowa, GCZ), 38 (ADR, GMCH),
39 (analiza i kryteria akceptacji, PK), 40 (konwencje i QA, ML).
