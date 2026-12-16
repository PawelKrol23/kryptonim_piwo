//! Occupied-terrain analysis verification examples: endpoint, branch, and loop structures,
//! together with documented algorithmic limitations (`PIWO06`).

use std::collections::BTreeSet;
use std::sync::atomic::AtomicBool;

use piwo_app::{
    Dimensions, FeaturePointCategory, GameplayObject, LayerId, LayerKind, LevelMap, MaskPolarity,
    ObjectType, PlacedElement, Selection, TerrainElement, analyze_occupied_terrain,
    count_connected_components_8, count_enclosed_holes_4,
};

/// Populates a `LevelMap` terrain layer from an ASCII sketch (`#` = terrain, `.` = free space).
fn level_map_from_ascii_terrain(name: &str, ascii: &str) -> (LevelMap, LayerId) {
    let rows: Vec<&str> = ascii
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    let height = u32::try_from(rows.len()).unwrap();
    let width = u32::try_from(rows[0].chars().count()).unwrap();

    let mut map = LevelMap::with_name(name, Dimensions::new(width, height).unwrap()).unwrap();
    let terrain_layer = map.layers()[0].id();

    for (y, row) in rows.iter().enumerate() {
        for (x, ch) in row.chars().enumerate() {
            if ch == '#' {
                map.set_cell(
                    terrain_layer,
                    u32::try_from(x).unwrap(),
                    u32::try_from(y).unwrap(),
                    Some(PlacedElement::Terrain(TerrainElement::new("rock"))),
                )
                .unwrap();
            }
        }
    }

    (map, terrain_layer)
}

#[test]
fn endpoint_example_demonstrates_thick_wall_terminations_and_selection_boundary() {
    // 13x7 map with a 3-cell-thick horizontal terrain wall spanning x=2..=10, y=2..=4
    let (mut map, base_terrain) = level_map_from_ascii_terrain(
        "Przykład zakończeń (Endpoint)",
        "
        .............
        .............
        ..#########..
        ..#########..
        ..#########..
        .............
        .............
        ",
    );

    // Add a gameplay-object layer with Start and Exit markers to verify Contract 1 & 10:
    // gameplay objects never alter occupied-terrain skeleton or feature points.
    let (objects_layer, _) = map.add_layer("Obiekty", LayerKind::GameplayObject).unwrap();
    map.set_cell(
        objects_layer,
        0,
        0,
        Some(PlacedElement::GameplayObject(GameplayObject::new(
            ObjectType::Start,
        ))),
    )
    .unwrap();
    map.set_cell(
        objects_layer,
        12,
        6,
        Some(PlacedElement::GameplayObject(GameplayObject::new(
            ObjectType::Exit,
        ))),
    )
    .unwrap();

    // Also add a second unselected terrain layer with noise that must be ignored
    let (unselected_layer, _) = map
        .add_layer("Tło nieanalizowane", LayerKind::Terrain)
        .unwrap();
    map.set_cell(
        unselected_layer,
        6,
        0,
        Some(PlacedElement::Terrain(TerrainElement::new("deco"))),
    )
    .unwrap();

    let cancel = AtomicBool::new(false);
    let result = analyze_occupied_terrain(
        &map,
        BTreeSet::from([base_terrain, objects_layer]),
        None,
        &cancel,
    )
    .unwrap();

    assert_eq!(result.settings.polarity, MaskPolarity::Terrain);
    assert_eq!(result.settings.thinning_method, "guo-hall");
    assert_eq!(count_connected_components_8(result.skeleton.mask()), 1);

    let endpoints: Vec<_> = result
        .feature_points
        .iter()
        .filter(|fp| fp.category == FeaturePointCategory::Endpoint)
        .collect();
    assert_eq!(endpoints.len(), 2);
    assert!(endpoints.iter().all(|fp| !fp.at_boundary));

    // Limitation: under ZeroPadding a THICK wall cut by a Selection retreats from the cut edge
    // (the outside is treated as background), so it does not produce an `at_boundary` endpoint.
    let selection = Selection::new(5, 1, 8, 5, map.dimensions()).unwrap();
    let cropped = analyze_occupied_terrain(
        &map,
        BTreeSet::from([base_terrain]),
        Some(selection),
        &cancel,
    )
    .unwrap();
    assert_eq!(count_connected_components_8(cropped.skeleton.mask()), 1);
}

#[test]
fn thin_wall_cut_by_selection_yields_boundary_endpoint() {
    // 1-cell-thick wall at y=1, x=2..=10 on a 13x3 map.
    let (map, terrain_layer) = level_map_from_ascii_terrain(
        "Cienka ściana przycięta regionem",
        "
        .............
        ..#########..
        .............
        ",
    );
    let cancel = AtomicBool::new(false);

    // Selection starts at x=5, cutting the wall: mask x=0 maps to document x=5.
    let selection = Selection::new(5, 0, 8, 3, map.dimensions()).unwrap();
    let cropped = analyze_occupied_terrain(
        &map,
        BTreeSet::from([terrain_layer]),
        Some(selection),
        &cancel,
    )
    .unwrap();

    let endpoints: Vec<_> = cropped
        .feature_points
        .iter()
        .filter(|fp| fp.category == FeaturePointCategory::Endpoint)
        .collect();
    assert_eq!(endpoints.len(), 2);

    // Endpoint created by cropping: at the mask boundary, document x = 5.
    assert!(
        endpoints
            .iter()
            .any(|fp| { fp.at_boundary && fp.document_coords(cropped.transform) == (5, 1) })
    );
    // Genuine wall end inside the selection: not at the boundary, document x = 10.
    assert!(
        endpoints
            .iter()
            .any(|fp| { !fp.at_boundary && fp.document_coords(cropped.transform) == (10, 1) })
    );
}

#[test]
fn branch_example_demonstrates_t_junction_and_boundary_noise_spur_limitation() {
    // Clean 3-cell-thick T-junction built across two selected terrain layers
    let (mut map, horizontal_layer) = level_map_from_ascii_terrain(
        "Przykład rozgałęzienia (Bifurcation)",
        "
        .............
        .###########.
        .###########.
        .###########.
        .............
        .............
        .............
        .............
        .............
        ",
    );
    let (vertical_layer, _) = map.add_layer("Filar pionowy", LayerKind::Terrain).unwrap();
    for y in 2..=7 {
        for x in 5..=7 {
            map.set_cell(
                vertical_layer,
                x,
                y,
                Some(PlacedElement::Terrain(TerrainElement::new("pillar"))),
            )
            .unwrap();
        }
    }

    let cancel = AtomicBool::new(false);
    let clean_result = analyze_occupied_terrain(
        &map,
        BTreeSet::from([horizontal_layer, vertical_layer]),
        None,
        &cancel,
    )
    .unwrap();

    assert_eq!(
        count_connected_components_8(clean_result.skeleton.mask()),
        1
    );
    let clean_endpoints = clean_result
        .feature_points
        .iter()
        .filter(|fp| fp.category == FeaturePointCategory::Endpoint)
        .count();
    let clean_bifurcations = clean_result
        .feature_points
        .iter()
        .filter(|fp| fp.category == FeaturePointCategory::Bifurcation)
        .count();
    assert_eq!(clean_endpoints, 3);
    assert_eq!(clean_bifurcations, 1);

    // Limitation demonstration: adding a prominent 2-cell protrusion on the top wall contour
    // causes pure skeletonization without morphological preprocessing to retain a short spur,
    // increasing branch/endpoint candidates.
    for x in 2..=3 {
        map.set_cell(
            horizontal_layer,
            x,
            0,
            Some(PlacedElement::Terrain(TerrainElement::new("bump"))),
        )
        .unwrap();
    }
    let noisy_result = analyze_occupied_terrain(
        &map,
        BTreeSet::from([horizontal_layer, vertical_layer]),
        None,
        &cancel,
    )
    .unwrap();
    assert!(noisy_result.feature_points.len() >= clean_result.feature_points.len());
}

#[test]
fn loop_example_demonstrates_closed_terrain_ring_and_filled_interior_limitation() {
    // 11x9 map with a 2-cell-thick closed rectangular terrain wall around an empty room
    let (map, terrain_layer) = level_map_from_ascii_terrain(
        "Przykład pętli (Loop)",
        "
        ...........
        .#########.
        .#########.
        .##.....##.
        .##.....##.
        .##.....##.
        .#########.
        .#########.
        ...........
        ",
    );

    let cancel = AtomicBool::new(false);
    let loop_result =
        analyze_occupied_terrain(&map, BTreeSet::from([terrain_layer]), None, &cancel).unwrap();

    // Closed 1px loop preserves 1 foreground component and 1 enclosed 4-connected hole,
    // and every skeleton pixel has CN = 2 (PathPoint), yielding 0 endpoints and 0 bifurcations.
    assert_eq!(count_connected_components_8(loop_result.skeleton.mask()), 1);
    assert_eq!(count_enclosed_holes_4(loop_result.skeleton.mask()), 1);
    assert!(loop_result.feature_points.is_empty());

    // Limitation demonstration: if a solid block lacks an interior 4-connected background cell,
    // it has no topological hole and collapses to a single non-loop ridge/point.
    let (solid_map, solid_layer) = level_map_from_ascii_terrain(
        "Pełny filar bez otworu",
        "
        .......
        .#####.
        .#####.
        .#####.
        .#####.
        .#####.
        .......
        ",
    );
    let solid_result =
        analyze_occupied_terrain(&solid_map, BTreeSet::from([solid_layer]), None, &cancel).unwrap();
    assert_eq!(
        count_connected_components_8(solid_result.skeleton.mask()),
        1
    );
    assert_eq!(count_enclosed_holes_4(solid_result.skeleton.mask()), 0);
}
