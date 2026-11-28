# Podział zadań na sprinty

Zespół: Piwkodziarze (`PIWO`). Identyfikatory `PIWOnn` odpowiadają `XXXXnn` w `specyfikacja.md`.

Wymagania ze specyfikacji:

- Zespół 5-osobowy realizuje razem 40 zadań.
- W Sprincie 1 każda osoba ma co najmniej 3 zadania.
- Każda osoba ma co najmniej jedno zadanie Required.

Właściciele zadań są tacy jak w specyfikacji. Podział zmienia tylko przypisanie do sprintów.

## Dlaczego nie bierzemy po prostu pierwszych 20 zadań

Pierwsze 20 zadań formalnie daje każdej osobie co najmniej 3 zadania w Sprincie 1, ale łamie zależności:

- PIWO09 (Map Similarity) w kryteriach akceptacji korzysta wprost z PIWO26 (Descriptor), które jest w drugiej
  dwudziestce.
- PIWO10 i PIWO11 (Route) potrzebują **Start**, **Exit** i **Key** z PIWO28. PIWO13 (zapis i odczyt) także
  musi zapisywać markery z PIWO28.
- W Sprincie 1 brakowałoby podstaw edytora: PIWO23 (Terrain Brush), PIWO24 (Eraser), PIWO25 (Layers)
  i PIWO29 (katalog terenu). Bez nich PIWO03, PIWO04, PIWO16 i PIWO17 nie mają na czym działać, a na demo
  Sprintu 1 nie da się narysować mapy.
- PIWO36 (prezentacja Sprintu 1) musi być w Sprincie 1, a ma numer 36.
- PIWO21 (oddzielenie obliczeń od interfejsu) to decyzja architektoniczna. Odłożona do Sprintu 2 wymusi
  przepisanie PIWO02 i PIWO06.
- PIWO19 i PIWO20 potrzebują PIWO34 (ochrona przed nieaktualnymi wynikami), które jest w drugiej dwudziestce.
- Rozkład pracy byłby zły: 6 z 8 zadań D3 trafiłoby do Sprintu 1. ML dostałby 6 zadań, a MS 5, w tym
  dwa D3.

## Podział

| Osoba | Sprint 1 | Sprint 2 |
|---|---|---|
| GMCH | 23, 24, 28, 01 | 16, 32, 20, 38 |
| PK | 13, 05, 22 | 26, 30, 35, 07, 39 |
| GCZ | 25, 02, 03 | 34, 18, 33, 31, 37 |
| ML | 12, 21, 17, 06 | 09, 11, 19, 40 |
| MS | 29, 04, 08, 15, 36 | 10, 14, 27 |
| **Suma** | **19** | **21** |

Właściwości podziału:

- Każda osoba ma co najmniej 3 zadania w Sprincie 1.
- Każda osoba ma dokładnie jedno zadanie D3 w Sprincie 2: PIWO20, PIWO26, PIWO31, PIWO09, PIWO10.
- Zadania D3 w Sprincie 1: PIWO01, PIWO02, PIWO15.
- Zadania Required w Sprincie 1: PIWO01, PIWO02, PIWO03, PIWO04, PIWO05, PIWO06, PIWO08, PIWO28.
- Zadania Required w Sprincie 2: PIWO07, PIWO09, PIWO10, PIWO11, PIWO26.
- PIWO38, PIWO39 i PIWO40 trwają przez cały projekt. Zaczynają się w Sprincie 1, a odbiór jest
  w Sprincie 2. Konwencje z PIWO40 trzeba ustalić przed pierwszym commitem.

### Sprint 1

| Zadanie | Osoba | Trudność | Nazwa |
|---|---|---|---|
| PIWO01 | GMCH | D3, Required | Image import and structure extraction |
| PIWO02 | GCZ | D3, Required | Free-space analysis |
| PIWO03 | GCZ | D2, Required | Terrain variant selection |
| PIWO04 | MS | D2, Required | Region filling |
| PIWO05 | PK | D2, Required | Data preparation |
| PIWO06 | ML | D2, Required | Occupied-terrain analysis |
| PIWO08 | MS | D2, Required | Map Library and metadata |
| PIWO12 | ML | D1 | New document |
| PIWO13 | PK | D2 | Saving and loading |
| PIWO15 | MS | D3 | Two thinning methods |
| PIWO17 | ML | D2 | Mask conversion |
| PIWO21 | ML | D2 | Separating computation from the interface |
| PIWO22 | PK | D2 | Algorithm tests |
| PIWO23 | GMCH | D1 | Manual terrain placement |
| PIWO24 | GMCH | D1 | Erasing |
| PIWO25 | GCZ | D2 | Layers |
| PIWO28 | GMCH | D2, Required | Gameplay objects |
| PIWO29 | MS | D1 | Terrain catalogue |
| PIWO36 | MS | zespołowe | Sprint 1 presentation and demo |

### Sprint 2

| Zadanie | Osoba | Trudność | Nazwa |
|---|---|---|---|
| PIWO07 | PK | D2, Required | Segmentation evaluation |
| PIWO09 | ML | D3, Required | Similarity-based grouping |
| PIWO10 | MS | D3, Required | Route from start to exit |
| PIWO11 | ML | D2, Required | Route through a key |
| PIWO14 | MS | D1 | Segmentation parameters |
| PIWO16 | GMCH | D2 | Structure placement |
| PIWO18 | GCZ | D1 | Sample document |
| PIWO19 | ML | D2 | Automatically refreshed preview |
| PIWO20 | GMCH | D3 | Responsiveness |
| PIWO26 | PK | D3, Required | Numerical descriptor |
| PIWO27 | MS | D1 | Clear interaction |
| PIWO30 | PK | D1 | Feature-point overlay |
| PIWO31 | GCZ | D3 | Undo and redo |
| PIWO32 | GMCH | D1 | Reading dimensions |
| PIWO33 | GCZ | D1 | Analysis export |
| PIWO34 | GCZ | D2 | Protection against stale results |
| PIWO35 | PK | D1 | Classification inspection |
| PIWO37 | GCZ | zespołowe | Final presentation and demo |
| PIWO38 | GMCH | zespołowe | Architecture decisions |
| PIWO39 | PK | zespołowe | Project analysis and acceptance criteria |
| PIWO40 | ML | zespołowe | Project conventions, technology choices and QA |

## Zależności

| Zadanie | Wymaga |
|---|---|
| PIWO12, PIWO21, PIWO29 | nic (fundament) |
| PIWO25 Layers | PIWO12 |
| PIWO23 Terrain Brush, PIWO24 Eraser | PIWO12, PIWO25, PIWO29 |
| PIWO28 Gameplay objects | PIWO25 |
| PIWO13 Saving and loading | PIWO12, PIWO28 (markery) |
| PIWO04 Flood Fill | PIWO25, PIWO29 |
| PIWO03 Terrain variants | PIWO23, PIWO24 |
| PIWO17 Mask conversion | PIWO12, PIWO25 |
| PIWO02, PIWO06 Thinning i Crossing Number | PIWO17 (sam algorytm potrzebuje tylko macierzy 0/1) |
| PIWO05 Preprocessing | PIWO17 albo PIWO01 |
| PIWO15 Two thinning methods, PIWO22 Algorithm tests | PIWO02, PIWO06 |
| PIWO08 Map Library, PIWO32 Reading dimensions | PIWO13 |
| PIWO18 Sample document | PIWO13, PIWO28 |
| PIWO27 Clear interaction | PIWO23, PIWO24, PIWO04 |
| PIWO07 Segmentation evaluation, PIWO14 Segmentation parameters | PIWO01 |
| PIWO16 Structure placement | PIWO01 (albo ręcznie zdefiniowana **Structure**), PIWO25 |
| PIWO26 Descriptor | PIWO02, PIWO06 |
| PIWO30 Feature-point overlay | PIWO06 |
| PIWO35 Classification inspection | PIWO06, PIWO30 |
| PIWO33 Analysis export | PIWO26 |
| PIWO34 Stale results | PIWO02 lub PIWO06 oraz wersja **Level Map** z PIWO12 |
| PIWO19 Auto refresh | PIWO34 |
| PIWO20 Responsiveness | PIWO21, PIWO34 |
| PIWO31 Undo and redo | PIWO23, PIWO24, PIWO04, PIWO16 |
| PIWO10 Route | PIWO02 (**Anchored Thinning**), PIWO28, PIWO08 |
| PIWO11 Route through a key | PIWO10 |
| PIWO09 Map Similarity | PIWO26, PIWO08 |

## Kolejność w Sprincie 1

1. Pierwszy tydzień: PIWO12, PIWO21, PIWO29, PIWO25 oraz pierwsze ustalenia do PIWO38, PIWO39 i PIWO40.
2. Następnie: PIWO23, PIWO24, PIWO28, PIWO13, PIWO17.
3. Następnie: PIWO03, PIWO04, PIWO08, PIWO02, PIWO06, PIWO05.
4. Na koniec: PIWO22, PIWO15, PIWO36.
5. PIWO01 (import obrazu) to osobna gałąź. GMCH robi ją równolegle od początku sprintu.

Główne ryzyko Sprintu 1 to łańcuch PIWO12, PIWO25, PIWO17, PIWO02/PIWO06, PIWO22. Żeby go skrócić,
PIWO02, PIWO06, PIWO15 i PIWO22 piszemy na zwykłych macierzach 0/1 od pierwszego dnia. Umożliwia to
PIWO21. Podłączenie algorytmów do edytora robimy dopiero na końcu sprintu.

## Kolejność w Sprincie 2

Najpierw zadania, które blokują inne:

- PIWO26 blokuje PIWO09 i PIWO33.
- PIWO10 blokuje PIWO11.
- PIWO34 blokuje PIWO19 i PIWO20.
- PIWO16 blokuje PIWO31.
- PIWO30 blokuje PIWO35.

Interfejs **Descriptor** (wejście: lista **Feature Point** i **Dimensions**) warto uzgodnić już w Sprincie 1,
żeby PIWO26 ruszyło pierwszego dnia Sprintu 2.

## Warianty

- Jeśli MS będzie miał za dużo pracy w Sprincie 1, zamieniamy PIWO15 z PIWO27.
