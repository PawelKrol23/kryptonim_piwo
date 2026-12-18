# PIWO03 — automatyczny dobór wariantu terenu

Reguła własna według kontraktu 7 w specyfikacji projektu. Pędzel i gumka zmieniają połączenia na jednej warstwie. Przyjęta reguła zajętości łączy także skałę z ziemią. Poza mapą jest pusto. Przekątne, obiekty rozgrywki i inne warstwy nie mają wpływu.

Każdy zajęty sąsiad wnosi jeden bit. N = 1, E = 2, S = 4, W = 8. Suma jest numerem wariantu w tabeli CONNECTIONS. Kierunki w każdym wierszu odpowiadają kolejnym numerom.

| Kształt | Numery | Kierunki |
|---|---|---|
| Izolowany | 0 | brak |
| Zakończenie | 1, 2, 4, 8 | N, E, S, W |
| Prosta | 5, 10 | NS, EW |
| Zakręt | 3, 6, 12, 9 | NE, ES, SW, NW |
| Rozgałęzienie | 7, 11, 13, 14 | NES, NEW, NSW, ESW |
| Skrzyżowanie | 15 | NESW |

Edycja przelicza maksymalnie pięć pól w ramach jednej zmiany wersji. Odczyt pliku zachowuje zapisane numery, także starsze. Bezpośrednie przekazanie niezerowego wariantu do set_cell zachowuje go w polu środkowym. Podgląd wyznacza kierunki z bieżącego sąsiedztwa. Starsze numery wariantów nie powodują fałszywych połączeń. Sam podgląd nie zmienia zapisanej mapy. Pędzel porównuje typ i wyliczony wariant, więc może poprawić stary numer przy ponownym malowaniu tego samego materiału. Przy szerokości pola poniżej 7 punktów interfejs pokazuje tylko kolor.

Crossing Number klasyfikuje punkt szkieletu według ośmiu sąsiadów. Orientację grafiki wyznacza wyłącznie powyższa tabela na podstawie zajętości terenu przed ścienianiem.

Opcja „Pokaż szczegóły wariantu” jest domyślnie wyłączona i działa niezależnie od linii. Po najechaniu na teren pokazuje materiał, numer wariantu, rodzaj połączenia, kierunki i obliczenie dla najwyższej widocznej warstwy z terenem w danym polu.

## Pokaz

W sekcji „Edycja” zaznacz „Pokaż połączenia terenu”. Domyślnie linie i punkty są ukryte. Przełącznik zmienia tylko widok, a warianty są aktualizowane przy każdej edycji.

Na mapie 8 × 8 narysuj trzy pola w poziomie. Dodaj pole nad środkiem, potem pod środkiem. Obserwuj zmianę prostej w rozgałęzienie i skrzyżowanie. Wymaż środek, aby uzyskać cztery izolowane punkty.

Testy uruchamia polecenie `cargo test -p piwo-domain terrain_variants`.
