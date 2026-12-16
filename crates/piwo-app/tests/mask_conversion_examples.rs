//! Standalone `LevelMap` -> `BinaryMask` verification examples independent of subsequent
//! thinning or feature-point analysis (`PIWO17`).

use std::collections::BTreeSet;

use piwo_app::{
    Dimensions, GameplayObject, LayerKind, LevelMap, MaskConversionSource, MaskPolarity,
    ObjectType, PlacedElement, Selection, TerrainElement, convert_level_map_to_mask,
    format_binary_mask_preview, format_mask_zero_one_matrix,
};

fn build_multi_layer_fixture() -> (
    LevelMap,
    piwo_app::LayerId,
    piwo_app::LayerId,
    piwo_app::LayerId,
) {
    let dims = Dimensions::new(5, 4).unwrap();
    let mut map = LevelMap::with_name("Przykład konwersji", dims).unwrap();
    let walls_layer = map.layers()[0].id();

    let (bridges_layer, _) = map.add_layer("Mosty (ukryta)", LayerKind::Terrain).unwrap();
    // Hide the second terrain layer in the editor to verify Contract 1:
    // visibility is independent of analysis layer selection.
    map.set_layer_visibility(bridges_layer, false).unwrap();

    let (objects_layer, _) = map
        .add_layer("Obiekty rozgrywki", LayerKind::GameplayObject)
        .unwrap();

    // Place horizontal wall on layer 1: (1, 1), (2, 1), (3, 1)
    for x in 1..=3 {
        map.set_cell(
            walls_layer,
            x,
            1,
            Some(PlacedElement::Terrain(TerrainElement::new("wall"))),
        )
        .unwrap();
    }

    // Place vertical bridge segment on hidden terrain layer 2: (2, 1) [overlaps], (2, 2)
    for y in 1..=2 {
        map.set_cell(
            bridges_layer,
            2,
            y,
            Some(PlacedElement::Terrain(TerrainElement::new("bridge"))),
        )
        .unwrap();
    }

    // Place Start, Key, Exit, and Enemy on gameplay-object layer across free and occupied cells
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
        4,
        3,
        Some(PlacedElement::GameplayObject(GameplayObject::new(
            ObjectType::Exit,
        ))),
    )
    .unwrap();
    map.set_cell(
        objects_layer,
        0,
        3,
        Some(PlacedElement::GameplayObject(GameplayObject::new(
            ObjectType::Key,
        ))),
    )
    .unwrap();
    map.set_cell(
        objects_layer,
        4,
        0,
        Some(PlacedElement::GameplayObject(GameplayObject::new(
            ObjectType::Enemy,
        ))),
    )
    .unwrap();

    (map, walls_layer, bridges_layer, objects_layer)
}

#[test]
fn converts_terrain_and_free_space_polarity_while_excluding_gameplay_objects() {
    let (map, walls_layer, bridges_layer, objects_layer) = build_multi_layer_fixture();

    // Even when gameplay-object layer ID is explicitly included, gameplay objects never
    // enter the terrain or free-space mask (Contract 1 & Contract 10).
    let mut selected = BTreeSet::new();
    selected.insert(walls_layer);
    selected.insert(bridges_layer);
    selected.insert(objects_layer);

    let terrain_mask = convert_level_map_to_mask(
        &map,
        &MaskConversionSource {
            selection: None,
            selected_layers: selected.clone(),
            polarity: MaskPolarity::Terrain,
        },
    )
    .unwrap();

    assert_eq!(terrain_mask.width(), 5);
    assert_eq!(terrain_mask.height(), 4);
    assert_eq!(terrain_mask.transform().offset_x(), 0);
    assert_eq!(terrain_mask.transform().offset_y(), 0);
    assert_eq!(
        format_mask_zero_one_matrix(&terrain_mask),
        "\
0 0 0 0 0
0 1 1 1 0
0 0 1 0 0
0 0 0 0 0"
    );

    let free_space_mask = convert_level_map_to_mask(
        &map,
        &MaskConversionSource {
            selection: None,
            selected_layers: selected,
            polarity: MaskPolarity::FreeSpace,
        },
    )
    .unwrap();

    assert_eq!(
        format_mask_zero_one_matrix(&free_space_mask),
        "\
1 1 1 1 1
1 0 0 0 1
1 1 0 1 1
1 1 1 1 1"
    );
}

#[test]
fn respects_selected_layer_subset_independently_of_visibility() {
    let (map, walls_layer, bridges_layer, _) = build_multi_layer_fixture();

    // Only walls_layer selected
    let walls_only = convert_level_map_to_mask(
        &map,
        &MaskConversionSource {
            selection: None,
            selected_layers: BTreeSet::from([walls_layer]),
            polarity: MaskPolarity::Terrain,
        },
    )
    .unwrap();
    assert_eq!(
        format_mask_zero_one_matrix(&walls_only),
        "\
0 0 0 0 0
0 1 1 1 0
0 0 0 0 0
0 0 0 0 0"
    );

    // Only hidden bridges_layer selected (still included because analysis selection != visibility)
    let hidden_bridges_only = convert_level_map_to_mask(
        &map,
        &MaskConversionSource {
            selection: None,
            selected_layers: BTreeSet::from([bridges_layer]),
            polarity: MaskPolarity::Terrain,
        },
    )
    .unwrap();
    assert_eq!(
        format_mask_zero_one_matrix(&hidden_bridges_only),
        "\
0 0 0 0 0
0 0 1 0 0
0 0 1 0 0
0 0 0 0 0"
    );
}

#[test]
fn crops_selected_region_and_formats_preview_with_dimensions_and_offset() {
    let (map, walls_layer, bridges_layer, _) = build_multi_layer_fixture();
    let selection = Selection::new(1, 1, 3, 2, map.dimensions()).unwrap();

    let sub_mask = convert_level_map_to_mask(
        &map,
        &MaskConversionSource {
            selection: Some(selection),
            selected_layers: BTreeSet::from([walls_layer, bridges_layer]),
            polarity: MaskPolarity::Terrain,
        },
    )
    .unwrap();

    assert_eq!(sub_mask.width(), 3);
    assert_eq!(sub_mask.height(), 2);
    assert_eq!(sub_mask.transform().offset_x(), 1);
    assert_eq!(sub_mask.transform().offset_y(), 1);
    // Local (1, 1) in sub_mask maps back to document (2, 2)
    assert_eq!(sub_mask.transform().to_document_coords(1, 1), (2, 2));

    let preview = format_binary_mask_preview(&sub_mask);
    assert_eq!(
        preview,
        "\
Wymiary: 3 × 2
Przesunięcie (offset): (1, 1)
Wartości 0/1:
1 1 1
0 1 0"
    );
}
