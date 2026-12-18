# PIWO04 — Flood Fill (wypełnianie regionu)

Własna implementacja w `crates/piwo-domain/src/flood_fill.rs`, bez bibliotek grafowych.

## Reguła

Narzędzie działa na aktywnej warstwie terenu. Po kliknięciu pola startowego wyznacza spójny **Region** i zastępuje jego zawartość wybranym **Terrain Type**.

- Sąsiedztwo jest czterokierunkowe: N, E, S, W. Pola stykające się tylko narożnikiem nie należą do regionu.
- Pole należy do regionu, gdy ma tę samą pierwotną zawartość co pole startowe: oba są puste albo oba mają teren tego samego typu. Wariant graficzny (PIWO03) nie jest porównywany, bo zależy tylko od sąsiadów.
- Przeszukiwanie nie wychodzi poza **Dimensions**. Pola poza mapą nie istnieją.
- Zmieniana jest tylko jedna warstwa. Inne warstwy terenu i warstwy obiektów rozgrywki zostają bez zmian.
- Jeśli pole startowe ma już wybrany typ terenu, operacja kończy się od razu bez zmian i bez zwiększenia wersji mapy.

## Algorytm

Przeszukiwanie wszerz (BFS) z jawną kolejką `VecDeque` i tablicą odwiedzonych pól o rozmiarze `width × height`:

1. Zapamiętaj zawartość pola startowego, oznacz je jako odwiedzone i wstaw do kolejki.
2. Dopóki kolejka nie jest pusta: zdejmij pole, dodaj je do regionu, sprawdź czterech sąsiadów w granicach mapy. Każdy nieodwiedzony sąsiad o tej samej zawartości jest oznaczany i trafia do kolejki.
3. Ustaw wybrany teren we wszystkich polach regionu, a następnie przelicz ich warianty graficzne.

Każde pole jest odwiedzane najwyżej raz, więc złożoność czasowa i pamięciowa to O(width × height). Brak rekurencji oznacza brak przepełnienia stosu także dla dużych map (test na mapie 1024 × 1024).

Walidacja (istnienie warstwy, rodzaj warstwy, pole startowe w granicach) odbywa się przed jakąkolwiek zmianą. Błąd nie zostawia częściowo wypełnionej mapy. Udane wypełnienie to jedna zmiana wersji.

## Pokaz

1. Utwórz nową mapę i narysuj Pędzlem terenu (skała) zamkniętą ramkę.
2. Wybierz „Wypełnianie (Flood Fill)”, typ „ziemia”, i kliknij wewnątrz ramki: wypełnia się tylko wnętrze.
3. Kliknij na zewnątrz ramki: wypełnia się tylko obszar zewnętrzny, aż do brzegów mapy.
4. Kliknij jeszcze raz w to samo miejsce tym samym typem: nic się nie zmienia, wersja mapy zostaje ta sama.
5. Postaw Start na warstwie obiektów i wypełnij teren pod nim: warstwa obiektów jest nietknięta.

Testy uruchamia polecenie `cargo test -p piwo-domain flood_fill`.
