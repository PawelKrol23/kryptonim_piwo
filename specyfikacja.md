
# Wprowadzenie

1. Do czytania plików **Markdown** polecam Visual Studio Code z rozszerzeniem *(Shift+Ctrl+X)* **Markdown Preview Enhanced**. Domyślnym skrótem do włączenia podglądu pliku Markdown jest *Ctrl+K V*. W lewym dolnym rogu podglądu jest przycisk do konfiguracji, gdzie można zmienić wiele rzeczy takich jak ciemne/jasne tło.

1. Można użyć dowolnej technologii, języka i frameworków z tym, że algorytmy biometryczne powinny być zaimplementowane bez użycia dodatkowych bibliotek.

1. Początkowo każda osoba ma 8 zadań: 7 technicznych i 1 zespołowe. Sufiks MS, GCZ, GMCH, PK, ML wskazuje osobę odpowiedzialną za wykonanie i odbiór zadania. 

1. Możecie podział dowolnie zmieniać za zgodą zainteresowanych osób. Required oznacza zadanie wymaganie do uzyskania oceny; każdy student musi mieć chociaż jedno tego typu zadanie. Liczba zrealizowanych zadań w grupie musi równać się liczbie osób w grupie razy 8; jeśli jest 5 osób to trzeba zrealizować razem 40 zadań, jeśli 4 to 32. Każdy początkowo ma przypisane po równo 8 zadań z mniej więcej podobnym poziomem trudności ale możecie państwo to dowolnie zmieniać (także dając nierówną ich ilość, np. w grupie 5 osób, jeden student może robić 12 zadań a reszta po 7) pamiętając by liczba zadań na grupę się nie zmniejszyła.

1. Każdy student jest oceniany na podstawie procentu zrealizowanych zadań. Na przykład 5 z 5 i 8 z 8 dają po 100%. Oznaczenia D1–D3 opisują rosnącą trudność zadań technicznych i służą do planowania. Każde zadanie ma taką samą wagę w wyniku indywidualnym.

1. Zadania XXXX36–XXXX40 wymagają współpracy całego zespołu. Ich właściciele uzgadniają wcześniej z zespołem oczekiwany wkład poszczególnych osób i zapisują ustalenia. Jeżeli student nie wywiąże się z uzgodnionego wkładu, jego ocena końcowa może wynieść najwyżej 4,5, niezależnie od liczby przypisanych zadań.

Wytłumaczenia pojęć związanych ze specyfikacją projektu (jest to część **Ubiquitous Language** specyfikacji projektu):
1. **User Story** to krótki opis funkcjonalności widziany z kogoś perspektywy, zazwyczaj użytkownika. Opisuje **co** chcemy osiągnąć a nie w jaki sposób.
1. **Ubiquitous Language** to wspólny i jednoznaczny słownik pojęć
1. **Bounded Context** to tematycznie wydzielone fragmenty aplikacji
1. **Domain Aggregate** to grupa tematycznie powiązanych obiektów.
1. **Domain Entity** to unikatowy obiekt domenowy. Posiada Id. Przykładem takiego obiektu będzie użytkownik - dwóch użytkowników o tym samym imieniu i nazwisku to całkowicie niezależne od siebie obiekty.
1. **Value Object** to obiekty nieunikatowe które definiują wartości, na przykład punkt to Value Object, ponieważ jest definiowany poprzez współrzędne X i Y i tylko to nas interesuje w takim punkcie.
1. **Domain Event** to zdarzenia na które aplikacja powinna zareagować
1. **High-level Domain Flow** to jest przepływ działań od początku do końcowego wyniku

---

# Rzeczy do zrobienia na 1 zajęciach

1. Wymyślcie nazwę zespołu i jego łatwy do wypowiedzenia skrót
1. Zróbcie zamianę (CTRL+H) XXXX na swój skrót, jest to używane na dole do identyfikatorów zadań. Jeśli nie macie pomysłu, można na podstawie inicjałów uczestników stworzyć łatwo nazwę i skrót
1. Dodajcie każdego członka zespołu do składu zespołu i dla każdego członka zespołu zróbcie zamianę (CTRL+H) nazw MS..ML na inicjały lub inny krótki identyfikator. 
1. Rozszyfrujcie i ustalcie Ubiquitous Language na podstawie opisu, User Stories i reszty
1. Przeanalizujcie zadania i się nimi wymieńcie jeśli to wam ułatwi pracę. Zadania początkowo są rozprowadzone po równo 8 i z podobnym poziomem trudności.
1. Podzielcie zadania na **sprint 1** (co najmniej 3 na osobę) i **sprint 2**

# Informacje o zespole

**Nazwa zespołu:** Piwkodziarze

**Skrót zespołu:** PIWO

**Skład zespołu:** 
1. Gabriel Maksymilian Charkiewicz (GMCH)
1. Paweł Król (PK)
1. Gracjan Czyżewski (GCZ)
1. Mateusz Lengiewicz (ML)
1. Mateusz Strapczuk (MS)

---

# Ubiquitous Language

- **Level Designer**:  Osoba tworząca i edytująca **Level Map** za pomocą **Tool** oraz interpretująca **Analysis Result**.
- **Level Map**:  Dokument opisujący poziom gry: **Dimensions**, układ **Grid**, kolekcję **Layer**, rozmieszczenie **Placed Element** i metadane. Nie jest obrazem ekranowym.
- **Grid**:  Dyskretny układ współrzędnych 2D w **Level Map**, ograniczony przez **Dimensions**. Pozycja (x, y) wraz z **Layer** wskazuje **Cell**; x rośnie w prawo, a y w dół.
- **Cell**:  Miejsce o współrzędnych (x, y) w **Grid** na określonej **Layer**. W przyjętym modelu mieści najwyżej jeden **Placed Element**; na innej **Layer** ta sama pozycja może być zajęta niezależnie.
- **Placed Element**:  Element umieszczony w **Cell** należącej do **Level Map**: **Terrain Element** albo **Gameplay Object**. Rodzaj **Layer** określa, którą z tych kategorii można na niej umieszczać.
- **Terrain Element**:  **Placed Element** reprezentujący teren, określony przez **Terrain Type** i ewentualny wariant graficzny. Jego zajętość w **Grid**, a nie tekstura, służy do tworzenia **Binary Mask** zgodnie z **Mask Polarity**.
- **Gameplay Object**:  **Placed Element** reprezentujący element rozgrywki określony przez **Object Type**, np. start, metę lub przeciwnika. Jest umieszczany na przeznaczonej do tego **Layer** i domyślnie pomijany przy tworzeniu **Binary Mask** terenu.
- **Terrain Type**:  Definicja jednego rodzaju **Terrain Element**, np. skały, wraz z dostępnymi wariantami graficznymi. **Level Designer** wybiera ją dla **Terrain Brush** i **Flood Fill**; katalog zawiera wiele takich definicji.
- **Object Type**:  Definicja jednego rodzaju **Gameplay Object**, np. punktu startowego. **Level Designer** wybiera ją dla **Object Brush**; katalog zawiera wiele takich definicji.
- **Structure**:  Wielokrotnie używany wzorzec układu **Terrain Element** i/lub **Gameplay Object**, z pozycjami lokalnymi oraz przypisaniem do rodzajów **Layer**. Wstawienie do **Level Map** tworzy kopie **Placed Element** względem wskazanego początku; późniejsza zmiana wzorca nie zmienia tych kopii.
- **Layer**:  Logiczna grupa **Placed Element** w **Level Map**, z identyfikatorem, kolejnością, widocznością i rodzajem. Zawartość jest przypisana do **Cell**; wybór do analizy określają **Analysis Settings**, niezależnie od widoczności.
- **Tool**:  Operacja edytora dostępna dla **Level Designer**, służąca do zmiany **Level Map**, np. **Terrain Brush**, **Object Brush**, **Eraser** lub **Flood Fill**.
- **Active Tool**:  Aktualnie wybrany przez **Level Designer** **Tool**, stosowany do aktywnej **Layer** w **Level Map**. Jest stanem interfejsu, a nie osobnym rodzajem **Tool**.
- **Terrain Brush**:  **Tool** umieszczający **Terrain Element** wybranego **Terrain Type** we wskazanej **Cell** aktywnej **Layer**, z zachowaniem **Dimensions**.
- **Object Brush**:  **Tool** umieszczający **Gameplay Object** wybranego **Object Type** we wskazanej **Cell** aktywnej **Layer**, z zachowaniem **Dimensions**.
- **Eraser**:  **Tool** usuwający **Placed Element** ze wskazanej **Cell** aktywnej **Layer**. Nie zmienia zawartości pozostałych **Layer**.
- **Flood Fill**:  **Tool** zastępujący zawartość spójnego **Region** aktywnej **Layer** wybranym **Terrain Type**. Obszar wyznacza od początkowej **Cell**, według zgodności z jej pierwotną zawartością i sąsiedztwa czterokierunkowego, w granicach **Dimensions**.
- **Region**:  Zbiór pozycji w **Grid** należącym do **Level Map**. Może obejmować różne **Layer**, jeśli wskazuje to kontekst operacji. Spójność wymaga dodatkowego określenia sąsiedztwa; **Selection** i obszar działania **Flood Fill** są szczególnymi zastosowaniami tego pojęcia.
- **Selection**:  **Region** wskazany przez **Level Designer** do edycji lub analizy **Level Map**. W wersji podstawowej jest prostokątny, mieści się w **Dimensions** i nie musi być spójny pod względem zajętości przez **Terrain Element**.
- **Dimensions**:  Dodatnia szerokość i wysokość **Level Map**, ograniczające pozycje **Grid** oraz **Selection**: 0 <= x < width, 0 <= y < height. Są zapisywane niezależnie od rozmieszczenia **Placed Element**, także dla pustej **Level Map**.
- **Preprocessing**:  Przygotowanie obrazu przed **Segmentation** lub przygotowanie **Binary Mask** przed **Thinning**, np. konwersja barw albo filtracja. Kroki i ustawienia zapisuje się w **Analysis Settings**; mogą one zmieniać strukturę analizowanego obiektu.
- **Segmentation**:  Przypisanie pikselom obrazu klas zgodnie z metodą i ustawieniami z **Analysis Settings**, pozwalające odróżnić wybraną klasę od **Background** i utworzyć **Binary Mask**. Wyznaczanie **Component** jest osobnym krokiem po klasyfikacji.
- **Component**:  Spójna składowa wybranej klasy otrzymanej przez **Segmentation**, wyznaczona przy zadanym sąsiedztwie. Odpowiada spójnemu obszarowi wartości 1 w odpowiedniej **Binary Mask**; może służyć do utworzenia **Structure** po ustaleniu skali i początku.
- **Background**:  Dopełnienie wybranego obiektu analizy, reprezentowane przez 0 w **Binary Mask**, a przy **Segmentation**:  przez piksele spoza wybranej klasy. Gdy **Mask Polarity** wskazuje wolną przestrzeń, to ona ma wartość 1, a teren stanowi jej dopełnienie.
- **Binary Mask**:  Macierz 0/1 utworzona przez **Segmentation** obrazu albo konwersję **Level Map** zgodnie z **Mask Polarity**. Wartość 1 oznacza analizowany obiekt, a 0:  **Background**. Zawiera informację o źródle, skali i przesunięciu, aby **Analysis Result** można było odnieść do **Level Map**; stanowi wejście **Thinning**.
- **Mask Polarity**:  Wybór, czy przy konwersji **Level Map** do **Binary Mask** wartość 1 reprezentuje zajętość przez **Terrain Element**, czy wolną przestrzeń. Dotyczy **Selection** i zestawu **Layer** wskazanych w **Analysis Settings**.
- **Thinning**:  Przekształcenie obiektu oznaczonego przez 1 w **Binary Mask** w cienką reprezentację **Skeleton**. Metodę i konwencję brzegową określają **Analysis Settings**; operacja nie działa bezpośrednio na obrazie RGB.
- **Skeleton**:  Binarna reprezentacja struktury obiektu uzyskana przez **Thinning** z **Binary Mask**. Jest wejściem do obliczania **Crossing Number** i lokalizacji **Feature Point**; zachowuje odniesienie do współrzędnych źródła.
- **Crossing Number**:  Lokalna miara oparta na przejściach 0/1 w cyklicznym otoczeniu ośmiu sąsiadów piksela **Skeleton**. Służy do klasyfikacji kandydatów na **Feature Point**; sama nie wyznacza orientacji **Terrain Element** ani kierunku gałęzi.
- **Feature Point**:  Punkt **Skeleton** opisany przez współrzędne, kategorię i wartość **Crossing Number**, np. kandydat na zakończenie lub rozgałęzienie. Jest częścią **Analysis Result**; kierunek, jeśli występuje, wynika z osobnej analizy gałęzi.
- **Descriptor**:  Numeryczny opis struktury analizowanej **Level Map** lub obrazu, obliczony na podstawie **Skeleton** i **Feature Point**, o ustalonej długości oraz opisanych składowych i normalizacji. Może zawierać liczby zakończeń, rozgałęzień i składowych oraz znormalizowaną długość **Skeleton**. Jest częścią **Analysis Result**, a nie samą listą **Feature Point** ani potwierdzoną miarą trudności gry.
- **Analysis Settings**:  Niezmienny opis konfiguracji analizy: źródło, **Selection**, zestaw **Layer**, **Mask Polarity**, kroki **Preprocessing**, metoda **Segmentation** lub **Thinning**, ich ustawienia i konwencja brzegowa:  w zakresie właściwym dla danego źródła i przebiegu.
- **Analysis Result**:  Niezmienny wynik dla określonego źródła i jego wersji, obejmujący **Analysis Settings**, **Binary Mask**, **Skeleton**, kolekcję **Feature Point** oraz **Descriptor** w zakresie wykonanego przebiegu. **Map Changed** może uczynić go nieaktualnym; zakończenie obliczeń sygnalizuje **Analysis Completed**.
- **Map Changed**:  Fakt zmiany treści **Level Map**, zawierający jej identyfikator i nową wersję. Pozwala rozpoznać, które **Analysis Result** odnoszą się do wcześniejszego stanu **Level Map**.
- **Structure Changed**:  Fakt utworzenia lub zmiany definicji **Structure**. Nie oznacza wstawienia **Placed Element** do **Level Map** ani aktualizacji wcześniej wstawionych kopii.
- **Analysis Completed**:  Komunikat o zakończeniu obliczeń, przenoszący **Analysis Result** wraz z identyfikacją źródła, jego wersją i **Analysis Settings**. Dla źródła **Level Map** wersja pozwala wykryć zmiany opisane przez **Map Changed** i odrzucić nieaktualny wynik.
- **Map Library**: Widok zapisanych **Level Map**, pozwalający je otwierać, sortować, porządkować według nazwy lub daty ostatniego otwarcia oraz grupować według **Map Similarity**. Pokazuje też **Route Length**.
- **Map Similarity**: Zgodność geometrii wolnej przestrzeni dwóch **Level Map**, obliczana z **Descriptor** na podstawie liczby rozgałęzień **Skeleton** i zgodności ich położeń po normalizacji oraz dopasowaniu obrotu.
- **Start**: **Gameplay Object** wskazujący początkową **Cell** trasy w **Level Map**. Jest punktem chronionym przez **Anchored Thinning** w odcinku, z którego rozpoczyna się przejście.
- **Exit**: **Gameplay Object** wskazujący końcową **Cell** trasy w **Level Map**. Jeśli istnieje **Key**, dotarcie do **Exit** kończy przejście dopiero po zdobyciu **Key**.
- **Key**: Opcjonalny **Gameplay Object** wskazujący **Cell**, przez którą musi przejść **Route** przed dotarciem do **Exit**.
- **Anchored Thinning**: Odmiana **Thinning**, która zachowuje obie **Cell** będące końcami analizowanego odcinka **Route** w każdej iteracji i utrzymuje ich połączenie, jeśli istniało w wejściowej **Binary Mask**.
- **Route**: Najkrótsza ścieżka w **Skeleton** uzyskanym przez **Anchored Thinning** dla pary **Start**–**Exit** albo połączenie dwóch osobno wyznaczonych ścieżek **Start**–**Key** i **Key**–**Exit**.
- **Route Length**: Liczba przejść między sąsiednimi **Cell** w **Route**. Przy obecności **Key** jest sumą długości obu odcinków.
- **Time Estimate**: Czas szacowany na podstawie **Route Length** i przyjętego średniego czasu jednego kroku. Wynik zależy od przyjętego modelu ruchu.

## Processing contracts

1. The document has explicit dimensions, integer coordinates, and separate terrain and gameplay-object layers. Visible layers and layers selected for analysis may differ. A terrain cell is occupied if terrain is present on at least one selected terrain layer.
2. An RGB image is processed at its original resolution or at an explicitly stated scale. Before creating a reusable structure, the user specifies the pixel-to-cell mapping and anchor point. A terrain element's texture is not the input to occupancy analysis.
3. **Segmentation** produces classes and a **Binary Mask**. Connected components are extracted separately. **Flood Fill** uses a four-connected search for cells with matching contents; it does not require image-colour analysis.
4. **Mask Polarity** determines whether 1 in the mask represents terrain or free space. Free space is analysed only within a finite region; the treatment of components touching its boundary must be stated. The complement outside the image is not an additional level region.
5. **Thinning** operates on the mask, and **Crossing Number** operates on its skeleton. For a central pixel with value 1: CN(p) = 1/2 × Σ(i=1..8) |p_i − p_(i+1)|, where p_9 = p_1 and neighbours are ordered cyclically. CN=1 indicates an endpoint candidate, CN=2 an ordinary path point, and CN=3 a branch-point candidate. CN=0 and CN>=4 must be handled explicitly. This is a local classification: skeleton artefacts may require filtering or grouping.
6. For thinning and point classification, the team documents neighbourhood conventions and boundary handling. If zero padding is used, boundary points are marked to distinguish endpoints caused by cropping from endpoints within the image.
7. A terrain element's orientation or graphical variant follows a separately defined rule, such as a four-neighbour occupancy mask and a variant lookup table. CN may provide a point category but does not determine direction. If branch orientation is used, its computation is described separately.
8. **Analysis Result** identifies the source version and **Analysis Settings**. Editing a document invalidates results for the changed data. A late result must not replace a result for a newer version. A coordinate transformation allows results from a selected region to be overlaid correctly on the document.
9. **Map Similarity** uses the same whole-map free-space mask convention for all maps. Extract branch candidates using **Crossing Number** and apply the same filtering or grouping rules to every **Skeleton**. For each comparison, try relative rotations of 0°, 90°, 180° and 270°. Translate branch coordinates into a common frame using the full map bounds, scale both axes by the same factor within each map, and centre the result in a unit square. Encode the branch count and branch locations in a fixed-length **Descriptor** (for example, a count per bin on a fixed 2D grid plus the total count). Score both count and location agreement, retain the best score and report the corresponding rotation with a deterministic tie rule. Document the score, tolerance for positional differences, grouping threshold and the treatment of zero-branch maps. A pair with no branches has no branch-based evidence for grouping.
10. A **Level Map** may contain at most one **Start**, one **Exit** and one optional **Key**. The markers occupy distinct cells inside **Dimensions** on free terrain. Placement and moves onto occupied terrain, outside the bounds or onto another marker are rejected. If later terrain edits make an existing marker invalid, the previous route result becomes stale and the new analysis reports the invalid placement. Markers are saved with the map and do not change the free-space mask.
11. **Anchored Thinning** is run separately for each required pair on the free-space mask, with both endpoints protected throughout thinning. Use four-connected grid moves and preserve endpoint connectivity under that convention. Treat the locked **Exit** cell as blocked on the first leg when a **Key** exists. Find the shortest connected path on each resulting **Skeleton**. One edge equals one step. If any required marker is missing or invalid, or any required leg is unreachable, report the corresponding status and leave the numeric value unavailable. **Time Estimate** is the total number of steps multiplied by a documented mean time per step under the movement model. The result estimates traversal on the skeleton, without modelling jumping, gravity or actual player times.
12. **Map Library** derives analysis columns and similarity groups from results for the current saved geometry and analysis settings. An edited or replaced source invalidates affected results according to contract 8. Pending or unavailable results display their status and sort after numeric values in either direction.

## User Stories:

1. **(XXXX01)**/**GMCH** [D3] **Image import and structure extraction (Required)**: As a **Level Designer**, I want to convert a selected part of an RGB image into a **Structure**, so that I can reuse a level sketch.
    1. **Segmentation** produces a mask for the published sample images; the user can preview it before confirmation.
    1. A structure can be created from the mask with an explicit scale and origin; empty results and invalid files produce clear messages.

1. **(XXXX02)**/**GCZ** [D3] **Free-space analysis (Required)**: As a **Level Designer**, I want to obtain a **Skeleton** of free space, so that I can inspect corridor paths and branches.
    1. Thinning implementation operates on the free-space mask within the selected region and handles empty and full masks.
    1. The preview uses the correct document coordinates; the treatment of boundary-touching components is explicit.

1. **(XXXX03)**/**GCZ** [D2] **Terrain variant selection (Required)**: As a **Level Designer**, I want to select the variant and orientation of a **Terrain Element** automatically, so that terrain connections look consistent.
    1. An explicit rule table produces the expected variants for an endpoint, straight section, bend, branch, and crossing.
    1. Adding or removing an element also updates affected neighbours; the documentation separates CN classification from orientation estimation.

1. **(XXXX04)**/**MS** [D2] **Region filling (Required)**: As a **Level Designer**, I want to use **Flood Fill**, so that I can quickly modify a connected region of the active layer.
    - The team’s own four-connected search changes only cells connected to the starting cell and matching its original contents.
    - The operation respects document bounds, leaves other layers unchanged, and terminates correctly when the replacement value equals the original value.

1. **(XXXX05)**/**PK** [D2] **Data preparation (Required)**: As a **Level Designer**, I want to compare data before and after **Preprocessing**, so that I can make informed decisions about noise reduction.
    - The team implements and documents at least one filtering operation and its parameters; the operation can be disabled.
    - A noisy example and a thin connection demonstrate the effect, including any loss of meaningful structure.

1. **(XXXX06)**/**ML** [D2] **Occupied-terrain analysis (Required)**: As a **Level Designer**, I want to compute a **Skeleton** and **Feature Point** results for terrain, so that I can inspect its structure.
    - The occupancy mask of the selected layers passes through the team’s own thinning and CN classification according to the processing contract.
    - Endpoint, branch, and loop examples demonstrate the results and limitations; the processing engine may be shared with XXXX02.

1. **(XXXX07)**/**PK** [D2] **Segmentation evaluation (Required)**: As a **Level Designer**, I want to evaluate **Segmentation** on prepared examples, so that I can compare settings.
    - The dataset contains at least five images with manually prepared reference masks, including a challenging case.
    - The report gives IoU for each image and setting, defines how an empty union is handled, and discusses at least one error.

1. **(XXXX08)**/**MS** [D2] **Map Library and metadata (Required)**. As a **Level Designer**, I want to browse and open saved **Level Map** entries so that I can organise my levels.
    - Each row shows the name and last successful open time. The library supports sorting by both fields and grouping by name or by calendar date of last opening. Never-opened maps have a separate group.
    - Opening a saved map from the library updates its last-opened timestamp only on success. The timestamp persists across restarts.

1. **(XXXX09)**/**ML** [D3] **Similarity-based grouping (Required)**. As a **Level Designer**, I want to group maps by **Map Similarity** in the **Map Library** so that I can find related layouts.
    - Compare branch counts and normalised branch locations from XXXX26 across the permitted rotations. Show the best score and rotation for a comparison. Use a documented deterministic threshold and grouping rule that states how chains of pairwise matches are handled.
    - Demonstrate that a scaled and rotated copy with matching branch geometry is grouped with its source, while examples with matching counts but sufficiently different positions are separated. Pending results and maps without branch evidence are labelled separately.

1. **(XXXX10)**/**MS** [D3] **Route from start to exit (Required)**. As a **Level Designer**, I want to see and sort by **Route Length** so that I can compare how far the exit is from the start.
    - Use **Anchored Thinning** and extract the shortest four-connected path from **Start** to **Exit**. On a test map, show that both endpoints survive thinning and that the reported step count equals the number of edges in the extracted path.
    - Show the number of steps in a sortable column in **Map Library**. Verify missing and unreachable cases, and refresh the result after saving changes to terrain or marker positions.

1. **(XXXX11)**/**ML** [D2] **Route through a key (Required)**. As a **Level Designer**, I want the route estimate to account for a **Key** that unlocks the **Exit**.
    - With a **Key**, perform two independent runs of **Anchored Thinning** for **Start**–**Key** and **Key**–**Exit**. Verify that each run protects its own endpoints, that the step column shows the sum of both paths, and that removing the **Key** restores the direct route.
    - Show **Time Estimate** in the library using the route length and the documented mean time per step. Verify the estimate for both a direct route and a route through a key, and verify that an unreachable key or exit yields an unavailable estimate.

1. **(XXXX12)**/**ML** [D1] **New document**: As a **Level Designer**, I want to create a **Level Map**, so that I can start designing a level.
    - Positive dimensions can be entered to create an empty document with a terrain layer.
    - Invalid dimensions are rejected without losing the current work.

1. **(XXXX13)**/**PK** [D2] **Saving and loading**: As a **Level Designer**, I want to save and load a **Level Map**, so that I can continue editing later.
    - A save/load round trip preserves dimensions, layers, types, element positions and variants, and metadata. This includes **Start**, **Exit** and **Key** when present, as required by XXXX28.
    - The format is versioned; a corrupt or unsupported file does not overwrite the current document.

1. **(XXXX14)**/**MS** [D1] **Segmentation parameters**: As a **Level Designer**, I want to adjust **Segmentation** parameters, so that I can adapt the result to an image.
    - The interface exposes actual parameters of the implemented method and validates their ranges.
    - Results record the parameter values, and a sample demonstrates parameter changes without reimporting the image.

1. **(XXXX15)**/**MS** [D3] **Two thinning methods**: As a **Level Designer**, I want to compare two **Thinning** methods, so that I can assess their differences.
    - Two distinct methods implemented by the team operate on identical input; method names and sources are provided.
    - The comparison covers output, execution time in a documented environment, and connectivity on shared examples.

1. **(XXXX16)**/**GMCH** [D2] **Structure placement**: As a **Level Designer**, I want to place a **Structure**, so that I can reuse predefined arrangements.
    - Selecting an origin creates copies of the elements while preserving local positions and layer assignments.
    - A collision or an out-of-bounds element causes the entire operation to be rejected; partial placement does not occur.

1. **(XXXX17)**/**ML** [D2] **Mask conversion**: As a **Level Designer**, I want to select the source of a **Binary Mask**, so that I can control the analysis input.
    - Conversion supports terrain and free space, a selected region, and selected layers; gameplay objects are excluded.
    - The preview shows 0/1 values, dimensions, and offset; examples verify conversion independently of subsequent analysis.

1. **(XXXX18)**/**GCZ** [D1] **Sample document**: As a **Level Designer**, I want to open a sample **Level Map**, so that I can learn the application’s features.
    - The included example contains terrain, gameplay objects, and a layout suitable for demonstrating analysis.
    - The example opens with one action; launching or reopening it does not discard changes without the user’s decision.

1. **(XXXX19)**/**ML** [D2] **Automatically refreshed preview**: As a **Level Designer**, I want the analysis preview to refresh automatically after editing, so that I can assess changes.
    - Changing the source or parameters triggers recomputation; the update-frequency control is documented.
    - The interface indicates ongoing computation and result freshness; a current result appears without manually restarting analysis.

1. **(XXXX20)**/**GMCH** [D3] **Responsiveness** As a **Level Designer**, I want to operate the application during analysis, so that I can interrupt long computations.
    - On a specified large example, the interface responds to commands during computation; the team reports the input size and test environment.
    - Computations can be cancelled or safely superseded by a new request; no partially committed result remains.

1. **(XXXX21)**/**ML** [D2] **Separating computation from the interface**: As a development team, we want to run analysis without the graphical interface, so that we can reproduce experiments.
    - Algorithms can be invoked from a test or a separate command without creating an application window.
    - An analysis method can be replaced through an explicit contract; dependencies are documented. A DI container is not required.

1. **(XXXX22)**/**PK** [D2] **Algorithm tests**: As a development team, we want to check algorithms automatically, so that we can detect regressions.
    - Tests with explicit expected outcomes cover empty and full masks, a line, a branch, a loop, and an object at the boundary.
    - CN tests cover local neighbourhood categories; thinning tests cover at least connectivity and stability under repeated application. One documented command runs the tests.

1. **(XXXX23)**/**GMCH** [D1] **Manual terrain placement**: As a **Level Designer**, I want to use **Terrain Brush**, so that I can draw terrain.
    - The selected type is placed in the specified valid cell of the active layer.
    - Clicking outside the document does not change its data.

1. **(XXXX24)**/**GMCH** [D1] **Erasing**: As a **Level Designer**, I want to use **Eraser**, so that I can correct the level.
    - Erasing affects only the specified cell of the active layer.
    - Erasing an empty cell is a safe operation with no changes.

1. **(XXXX25)**/**GCZ** [D2] **Layers**: As a **Level Designer**, I want to switch between **Layer** instances, so that I can edit groups independently.
    - The active layer and layer visibility can be changed.
    - Editing does not affect inactive layers, including elements at overlapping positions.

1. **(XXXX26)**/**PK** [D3] **Numerical descriptor (Required)**: As a **Level Designer**, I want to inspect a **Descriptor**, so that I can compare level geometry.
    - The descriptor has a fixed length, defined components and normalisation, and handles empty input.
    - Descriptors from two documents can be compared; the application does not present them as a validated measure of game difficulty.
    - For map comparison, compute the branch count and normalised branch-location components from the whole-map free-space **Skeleton**, following contract 9. Verify the result on a map with branches and a map with none.

1. **(XXXX27)**/**MS** [D1] **Clear interaction**: As a **Level Designer**, I want to see the editor state, so that I can perform operations deliberately.
    - The interface identifies the **Active Tool**, active layer, and selected element type.
    - An invalid operation produces an understandable message rather than an unhandled exception.

1. **(XXXX28)**/**GMCH** [D2] **Gameplay objects (Required)**: As a **Level Designer**, I want to use **Object Brush**, so that I can add gameplay elements.
    - A **Start**, an **Exit**, an optional **Key** and an enemy can be placed on an appropriate **Layer**. Validate marker placement according to contract 10, and preserve the markers on save/load.
    - Adding markers or enemies does not change the terrain occupancy mask.

1. **(XXXX29)**/**MS** [D1] **Terrain catalogue**: As a **Level Designer**, I want to select a **Terrain Type**, so that I can use different kinds of terrain.
    - The catalogue contains at least two distinguishable types.
    - Changing the selection affects new elements without modifying existing ones.

1. **(XXXX30)**/**PK** [D1] **Feature-point overlay**: As a **Level Designer**, I want to display **Feature Point** results, so that I can locate endpoints and branches.
    - Categories are visually distinguishable and explained in a legend.
    - The overlay can be hidden without deleting results or modifying the document.

1. **(XXXX31)**/**GCZ** [D3] **Undo and redo**: As a **Level Designer**, I want to undo and redo edits, so that I can experiment safely.
    - Placement, erasing, and filling can be undone and redone while preserving the relevant data.
    - Structure placement is one history operation; a new edit after undo discards the obsolete redo branch.

1. **(XXXX32)**/**GMCH** [D1] **Reading dimensions**: As a **Level Designer**, I want to restore **Dimensions** automatically from a file, so that I do not need to enter them again.
    - Dimensions are read from metadata, including for an empty document.
    - Elements outside the declared dimensions cause a validation error rather than a silent resize.

1. **(XXXX33)**/**GCZ** [D1] **Analysis export**: As a **Level Designer**, I want to export an **Analysis Result**, so that I can document an experiment.
    - The export includes point coordinates and categories, the numerical descriptor, parameters, and source identification and version.
    - Exporting the same result again produces the same substantive data; the format is documented.

1. **(XXXX34)**/**GCZ** [D2] **Protection against stale results**: As a **Level Designer**, I want to recognise stale analysis, so that I do not interpret results for a different level version.
    - After editing, the previous result is marked as stale or hidden, including when analysis is started manually.
    - A test with two requests finishing in reverse order confirms that an older result cannot replace a newer one.

1. **(XXXX35)**/**PK** [D1] **Classification inspection**: As a **Level Designer**, I want to inspect local **Crossing Number** data, so that I can explain a point’s classification.
    - Selecting a point shows its 3×3 neighbourhood, CN value, and category.
    - The result can be checked against a manual calculation on an included example; inspection does not modify the analysis.

1. **(XXXX36)**/**MS** **Sprint 1 presentation and demo**. Agree on the Sprint 1 goals and demo scope with the team. Prepare the slides and demo script, then demonstrate the working increment. Show which stories met their acceptance criteria. Choose 5 user stories to refine during the Refinement.
    - Role: **Product Owner**. Present on your own or with the team. Each story is assessed against its own acceptance criteria and needs a demonstration or explanation sufficient to verify them.

1. **(XXXX37)**/**GCZ** **Final presentation and demo**. Prepare the slides and demo script, coordinate who presents each part, and demonstrate the integrated application to the class. Show each team member’s contribution and link it to the relevant stories or repository work.
    - Role: **Scrum Master**. Present on your own or with the team. Each story is assessed against its own acceptance criteria and needs a demonstration or explanation sufficient to verify them.

1. **(XXXX38)**/**GMCH** **Architecture decisions**. Identify significant architectural decisions, discuss alternatives and trade-offs with the team, and maintain the agreed decisions in the repository as Architecture Decision Records (ADRs). Record the context, options, decision and consequences. Link to a new ADR when it supersedes an earlier decision.
    - Role: **Architekt**. You need to be able to explain the decisions and the project architecture. The team follows the agreed decisions and discusses proposed exceptions.

1. **(XXXX39)**/**PK** **Project analysis and acceptance criteria**. Work with the team to clarify ambiguous requirements and check their consistency with the domain glossary. Agree on concrete acceptance scenarios for the main workflows, including map similarity and routing through a key, and track open questions through resolution. Evidence includes scenarios, decisions and knowledge of all of the definitions from Ubiquitous Language.
    - Role: **Analityk biznesowy**. You can aid every project member when explaining a task.

1. **(XXXX40)**/**ML** **Project conventions, technology choices and QA**. Agree with the team on commit message format, naming conventions, and consult the technologies and libraries to use with XXXX38. Publish on CEZ a short readme with examples and confirm that the team has applied it in the repository. Evidence includes the guide and examples of its use. Test the main workflows, record the outcomes and any defects found, and provide screenshots for the presentations.
    - Role: **Quality Assurance**. 
    

## Model and responsibility boundaries

This is just an example, you may use a different model. Microservices and separate processes are not required.

### Domain boundaries

- Level editing: **Level Map**, **Layer**, placed elements, and **Structure**. Structure definitions may form a separate bounded context if they have their own lifecycle and rules.
- Geometry analysis: **Binary Mask**, **Analysis Settings**, and **Analysis Result**. Analysis receives an input snapshot, not a mutable editor object. Integration transfers the source, its version, and the coordinate transformation.

- Map browsing: **Map Library** lists saved maps, tracks successful opens, consumes geometry and route results, and applies sorting and grouping without mutating the editor's map.

### Aggregates, entities, and value objects

- **Level Map** is the editing aggregate root. It enforces positive dimensions, valid coordinates, compatibility between element and layer types, and atomic editing operations. The application layer coordinates saving and loading through a file adapter.
- **Layer** is an entity within that aggregate.
- **Grid**, **Dimensions**, positions, and placed elements may be value objects or entities.
- **Structure** may be a separate aggregate if definitions are edited and stored independently. Placement copies its layout into the document; later definition changes do not update earlier copies.
- **Analysis Settings**, **Binary Mask**, **Skeleton**, **Feature Point**, **Descriptor**, and **Analysis Result** are immutable analysis data. The result may include a **Route**, **Route Length** and **Time Estimate** for the input snapshot. **Start**, **Exit** and **Key** are persisted **Gameplay Object** values or entities in **Level Map**.

### Events and messages

Example domain facts: **Map Changed**, **Structure Changed**. The **Analysis Completed** message carries a computation result together with source identification, version, and parameters. Tool selection, screen refresh, and point highlighting are interface events; file-save completion is an application message.

### High-level flows

1. Editing: create document → select layer → invoke tool → validate → commit change atomically → increment version → invalidate dependent analysis → optionally save.
1. Import: read image → prepare input → classify pixels → select region or component → specify scale and origin → create reusable structure → place element copies.
1. Analysis: snapshot source and parameters → generate terrain or free-space mask → optionally preprocess mask → thin → classify points locally → build numerical descriptor → check version → display or export.
1. Automatic graphics selection: change occupancy → inspect local neighbourhood → select variants from an explicit table → update the element and affected neighbours. This is a separate flow from skeleton analysis.
1. Map similarity: saved map snapshot → whole-map free-space mask → skeleton and branch points → normalised descriptor → rotation matching → group in the library.
1. Route measurement: snapshot terrain and markers → choose one leg or two → thin each leg independently with protected endpoints → find shortest paths on the resulting skeletons → sum steps → estimate time → publish the current result to the library.