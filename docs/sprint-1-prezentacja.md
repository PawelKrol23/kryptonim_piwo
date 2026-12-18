# Sprint 1 — prezentacja i demo (PIWO36)

Właściciel: MS (Product Owner). Dokument zawiera cel i zakres dema do potwierdzenia z zespołem, scenariusz pokazu, status każdej historii względem jej kryteriów akceptacji oraz 5 historii do Refinementu.

## Cel Sprintu 1 (do potwierdzenia z zespołem)

> Level Designer tworzy mapę od zera albo ze szkicu, rysuje teren i obiekty na warstwach, zapisuje ją i odnajduje w bibliotece. Analizuje strukturę terenu i wolnej przestrzeni własnym ścienianiem i klasyfikacją Crossing Number, z oknem albo bez niego.

Zakres dema: edytor (PIWO12, 23, 24, 25, 28, 29, 03, 04), zapis i biblioteka (PIWO13, 08), import obrazu (PIWO01), analiza (PIWO17, 05, 02, 06, 15), jakość i architektura (PIWO21, 22).

## Ustalenia zespołu

| Ustalenie | Status |
|---|---|
| Cel i zakres dema jak wyżej | do potwierdzenia na spotkaniu |
| Kto pokazuje którą część | domyślnie autor historii pokazuje swoją część; PO prowadzi i ocenia kryteria |
| Build do dema | `cargo run --release -p piwo-gui` z gałęzi `master` po zmergowaniu PR-ów Sprintu 1 |
| Przykładowe obrazy do PIWO01 | **brak** w `assets/samples/` – GMCH dodaje przed demem |

## Przygotowanie przed demem

1. `git pull` na `master`, potem `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
2. Zbudować `cargo build --release -p piwo-gui -p piwo-cli`.
3. Przygotować folder demo z plikami: przykładowy obraz (PIWO01), uszkodzony plik mapy (`{ broken`), maska ASCII do CLI.
4. Wyczyścić bibliotekę map przed pokazem (usunąć wpisy w oknie „Biblioteka map…”), żeby pokazać stan „nigdy”.

## Scenariusz dema

Kolejność idzie za przepływem pracy Level Designera. Przy każdym kroku podano, co pokazać, żeby sprawdzić kryteria akceptacji.

### 1. Nowa mapa i edycja (PIWO12, 29, 23, 24, 25, 28, 03, 04)

| Krok | Pokaz | Historia i kryterium |
|---|---|---|
| 1 | „Nowa mapa…” z wymiarami 0 × 5 → komunikat; bieżąca mapa zostaje. Potem 24 × 16 → pusta mapa z warstwą terenu | PIWO12: dodatnie wymiary; złe wymiary odrzucone bez utraty pracy |
| 2 | Paleta „Pędzel terenu (katalog terenu)”: skała, ziemia, piasek, lód z kolorami. Postawić każdy typ, wrócić do skały – poprzednie komórki bez zmian | PIWO29: ≥ 2 rozróżnialne typy; zmiana wyboru nie zmienia istniejących |
| 3 | Malowanie pędzlem; klik poza mapą → komunikat, wersja bez zmian | PIWO23 |
| 4 | Gumka na pełnej i pustej komórce (wersja nie rośnie na pustej) | PIWO24 |
| 5 | Druga warstwa terenu, przełączenie aktywnej, ukrycie warstwy; edycja nie rusza nieaktywnej w tych samych pozycjach | PIWO25 |
| 6 | Pędzel obiektów: Start, Wyjście, Klucz, Wróg na warstwie obiektów; drugi Start → komunikat; marker na terenie → komunikat; podgląd maski bez zmian | PIWO28 |
| 7 | „Pokaż połączenia terenu”: rysować koniec, prostą, zakręt, rozgałęzienie, skrzyżowanie; wymazać środek – sąsiedzi się aktualizują | PIWO03 |
| 8 | Ramka ze skały, „Wypełnianie (Flood Fill)” wewnątrz → tylko wnętrze; na zewnątrz → do brzegów; ponowny klik tym samym typem → wersja bez zmian; Start na warstwie obiektów nietknięty | PIWO04 |

### 2. Zapis, odczyt i biblioteka (PIWO13, 08)

| Krok | Pokaz | Historia i kryterium |
|---|---|---|
| 9 | „Zapisz jako…” mapę z markerami → otworzyć ponownie: wymiary, warstwy, typy, warianty, markery zachowane | PIWO13: round trip |
| 10 | „Otwórz…” uszkodzony plik → komunikat, bieżący dokument bez zmian | PIWO13: wersjonowany format, błędny plik nie nadpisuje |
| 11 | Zapisać drugą mapę. „Biblioteka map…”: obie „nigdy”. Otworzyć jedną → pojawia się czas | PIWO08: nazwa i czas ostatniego udanego otwarcia |
| 12 | Kliknąć nagłówki „Nazwa” i „Ostatnie otwarcie”; grupowanie według nazwy i daty; grupa „Nigdy nieotwierane” | PIWO08: sortowanie, grupowanie, osobna grupa |
| 13 | Uszkodzić plik z biblioteki i otworzyć → błąd, czas bez zmian. Zrestartować aplikację → czasy zachowane | PIWO08: czas tylko przy sukcesie, trwały po restarcie |

### 3. Import obrazu (PIWO01)

| Krok | Pokaz | Historia i kryterium |
|---|---|---|
| 14 | „Import obrazu…” na przykładowym obrazie → podgląd maski przed potwierdzeniem | PIWO01: segmentacja i podgląd |
| 15 | Utworzenie struktury ze skalą i początkiem; pusty wynik i zły plik → czytelne komunikaty | PIWO01: skala, początek, komunikaty |

### 4. Analiza (PIWO17, 05, 06, 02, 15)

| Krok | Pokaz | Historia i kryterium |
|---|---|---|
| 16 | Panel „Źródło Binary Mask”: teren / wolna przestrzeń, region, wybór warstw; podgląd 0/1 z wymiarami i przesunięciem; obiekty pominięte | PIWO17 |
| 17 | „Przykłady Preprocessing”: zaszumiona ściana i cienkie połączenie, filtr włączony/wyłączony, porównanie przed/po (także utrata struktury) | PIWO05 |
| 18 | „Analizuj zajętość terenu” na przykładzie z końcem, rozgałęzieniem i pętlą; nakładki Skeleton i Feature Point | PIWO06 |
| 19 | „Analizuj wolną przestrzeń” w zaznaczonym regionie; pusta i pełna maska; współrzędne w dokumencie; komponenty przy brzegu | PIWO02 |
| 20 | „Porównaj metody Thinning…”: tabela (piksele, składowe/dziury, Feature Point, czas) i dwa szkielety; potem `piwo-cli compare-thinning` i tabela czasów z `docs/algorithms/porownanie-thinning.md` | PIWO15: dwie metody, nazwy i źródła; wynik, czas w opisanym środowisku, spójność |

### 5. Jakość i architektura (PIWO21, 22)

| Krok | Pokaz | Historia i kryterium |
|---|---|---|
| 21 | `piwo-cli analyze -i maska.txt --thinning guo-hall` i `--thinning sequential` – analiza bez okna, podmiana metody przez kontrakt `ThinningMethod` | PIWO21 |
| 22 | `cargo test --workspace` (jedna komenda); `crates/piwo-analysis/tests/thinning_methods.rs` – pusty, pełny, linia, gałąź, pętla, brzeg; test na obu metodach | PIWO22 |

## Status historii Sprintu 1

Status według repozytorium na 2026-12-18. „Do pokazania” oznacza, że PO ocenia kryteria na demie na podstawie kroku ze scenariusza.

| Historia | Osoba | Required | Stan w repo | Krok dema |
|---|---|---|---|---|
| PIWO01 Image import | GMCH | tak | zmergowane (#7) | 14–15 (brak przykładowych obrazów – ryzyko) |
| PIWO02 Free-space analysis | GCZ | tak | zmergowane (#9) | 19 |
| PIWO03 Terrain variants | GCZ | tak | zmergowane (#10) | 7 |
| PIWO04 Flood Fill | MS | tak | PR #13 do review | 8 |
| PIWO05 Data preparation | PK | tak | zmergowane (#6, #15) | 17 |
| PIWO06 Occupied-terrain analysis | ML | tak | zmergowane (#5) | 18 |
| PIWO08 Map Library | MS | tak | PR #16 do review | 11–13 |
| PIWO12 New document | ML | | zmergowane (#2) | 1 |
| PIWO13 Saving and loading | PK | | zmergowane (#8) | 9–10 |
| PIWO15 Two thinning methods | MS | | PR #17 do review | 20 |
| PIWO17 Mask conversion | ML | | zmergowane (#4) | 16 |
| PIWO21 Separating computation | ML | | zmergowane (#3) | 21 |
| PIWO22 Algorithm tests | PK | | zmergowane (#14) | 22 |
| PIWO23 Terrain Brush | GMCH | | zmergowane (#7) | 3 |
| PIWO24 Eraser | GMCH | | zmergowane (#7) | 4 |
| PIWO25 Layers | GCZ | | zmergowane (#11) | 5 |
| PIWO28 Gameplay objects | GMCH | tak | zmergowane (#7) | 6 |
| PIWO29 Terrain catalogue | MS | | PR #12 do review | 2 |
| PIWO36 Sprint 1 presentation | MS | | ten dokument | — |

Zadania ciągłe PIWO38 (ADR), PIWO39 (analiza i kryteria) i PIWO40 (konwencje i QA) mają odbiór w Sprincie 2. Uwaga: `docs/adr/` jest jeszcze pusty.

## 5 historii do Refinementu

Wybrane historie Sprintu 2, które są najbardziej ryzykowne albo niejednoznaczne. Przy każdej pytania do doprecyzowania.

1. **PIWO26 Numerical descriptor (Required, D3)**: blokuje PIWO09 i PIWO33.
   - Ustalić stałą długość wektora, składowe i normalizację (kontrakt 9): ile pól lokalizacji rozgałęzień, jaka siatka.
   - Ustalić, z której metody Thinning liczymy deskryptor. Po PIWO15 widać, że Guo–Hall i metoda sekwencyjna dają różną liczbę rozgałęzień na krótkich, grubych ramionach.
2. **PIWO10 Route from start to exit (Required, D3)**
   - Zdefiniować **Anchored Thinning**: jak chronimy Start i Wyjście (piksele kotwiczące w metodzie sekwencyjnej z PIWO15?).
   - Ustalić, czy „krok” to krawędź w ścieżce 4-spójnej po szkielecie, czy po masce, oraz jak pokazujemy „brak” i „nieosiągalne” w kolumnie Map Library (PIWO08).
3. **PIWO09 Similarity-based grouping (Required, D3)**
   - Ustalić dozwolone obroty (0/90/180/270?), próg podobieństwa i regułę dla łańcuchów dopasowań (A~B, B~C, a A≁C).
   - Ustalić przykłady testowe: przeskalowana i obrócona kopia oraz mapa z tą samą liczbą gałęzi, ale innym położeniem.
4. **PIWO20 Responsiveness (D3)**
   - Wskazać „duży przykład” (rozmiar maski) i środowisko pomiaru. Można użyć masek syntetycznych z `compare-thinning --benchmark`.
   - Ustalić, co znaczy „bezpiecznie zastąpione”: anulowanie czy nowe żądanie, oraz powiązanie z PIWO34.
5. **PIWO31 Undo and redo (D3)**
   - Ustalić granularność: czy jedno przeciągnięcie pędzlem to jedna operacja; Flood Fill (PIWO04) jest już jedną zmianą wersji.
   - Ustalić, czy historia obejmuje zmiany warstw i widoczności (PIWO25), oraz limit historii.
