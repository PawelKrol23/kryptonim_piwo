# PIWO02 — analiza wolnej przestrzeni

Wybierz warstwy terenu i opcjonalnie prostokąt, zatwierdź zaznaczenie i kliknij „Analizuj wolną przestrzeń”. Włącz nakładkę szkieletu i punktów. Przykład do prezentacji: na mapie 9 × 8 zaznacz prostokąt (2, 3) o wymiarach 5 × 3. Wypełnij teren w górnym i dolnym wierszu prostokąta. Przy wyłączonych filtrach końce korytarza to (2, 4) i (6, 4).

Jedynka oznacza brak terenu na wszystkich wybranych warstwach. Obiekty rozgrywki i widoczność warstw nie wpływają na zajętość. Analizujemy również składowe dochodzące do brzegu. Poza prostokątem przyjmujemy zero już po odwróceniu zajętości. Nie dodajemy zewnętrznego obszaru wolnego. Maska pełna oznacza całkowicie wolny obszar, pusta daje pusty szkielet.

Po [opcjonalnej filtracji](mask-preprocessing.md) stosujemy [Guo–Hall A1](thinning-guo-hall.md) (Z. Guo, R. W. Hall, 1989, *Parallel thinning with two-subiteration algorithms*) z 8-spójnością i [Crossing Number](crossing-number.md). Brak dodatkowych progów. Punkt na krawędzi otrzymuje oznaczenie „brzeg”, gdyż przycięcie może tworzyć pozorne zakończenia. Współrzędne lokalne wracają do dokumentu przez dodanie początku zaznaczenia przy skali 1. Szkielet nie gwarantuje trasy 4-spójnej.

Testy demonstracyjne uruchamia polecenie `cargo test -p piwo-app --test free_space`.
