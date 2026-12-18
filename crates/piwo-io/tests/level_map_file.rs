//! Scenarios for the versioned `LevelMap` file format (`PIWO13`).

use std::path::Path;

use piwo_domain::{
    Dimensions, DomainError, LayerKind, LevelMap, ObjectType, PlacedElement, TerrainElement,
    TerrainType,
};
use piwo_io::{
    LEVEL_MAP_FORMAT_VERSION, LevelMapFileError, level_map_from_json, level_map_to_json,
    load_level_map, save_level_map,
};
use serde_json::{Value, json};

const FIXTURE: &str = include_str!("fixtures/level_map_v1.json");

/// Fixture text with `\n` line endings, whatever the checkout converted them to.
fn fixture_text() -> String {
    FIXTURE.replace("\r\n", "\n")
}

fn fixture_value() -> Value {
    serde_json::from_str(FIXTURE).unwrap()
}

fn load_value(value: &Value) -> Result<LevelMap, LevelMapFileError> {
    level_map_from_json(&value.to_string())
}

fn terrain_at(map: &LevelMap, layer: usize, x: u32, y: u32) -> Option<(String, u16)> {
    match map.layers()[layer].element_at(x, y)? {
        PlacedElement::Terrain(terrain) => Some((terrain.terrain_type_id.clone(), terrain.variant)),
        PlacedElement::GameplayObject(_) => None,
    }
}

/// Map with every kind of stored data: several layers, a hidden layer, terrain variants,
/// all markers, an enemy, a non-default active layer and name, and a non-zero version.
fn edited_map() -> LevelMap {
    let mut map = LevelMap::with_name("Labirynt", Dimensions::new(8, 6).unwrap()).unwrap();
    let terrain = map.layers()[0].id();
    let objects = map.layers()[1].id();
    let (upper, _) = map.add_layer("Teren 2", LayerKind::Terrain).unwrap();
    for x in 0..8 {
        map.place_terrain(terrain, x, 5, TerrainType::Rock).unwrap();
    }
    map.set_cell(
        upper,
        6,
        2,
        Some(PlacedElement::Terrain(TerrainElement {
            terrain_type_id: "soil".to_owned(),
            variant: 3,
        })),
    )
    .unwrap();
    map.place_object(objects, 0, 4, ObjectType::Start).unwrap();
    map.place_object(objects, 7, 0, ObjectType::Exit).unwrap();
    map.place_object(objects, 3, 1, ObjectType::Key).unwrap();
    map.place_object(objects, 5, 4, ObjectType::Enemy).unwrap();
    map.set_layer_visibility(upper, false).unwrap();
    map.set_active_layer(objects).unwrap();
    map
}

#[test]
fn fixture_loads_dimensions_layers_elements_and_metadata() {
    let map = level_map_from_json(FIXTURE).unwrap();

    assert_eq!(map.id().to_string(), "4f9c2d1e-8a7b-4c3d-9e2f-1a2b3c4d5e6f");
    assert_eq!(map.name(), "Przykładowa jaskinia");
    assert_eq!(map.version(), 9);
    assert_eq!(map.dimensions(), Dimensions::new(5, 4).unwrap());

    let layers: Vec<_> = map
        .layers()
        .iter()
        .map(|layer| {
            (
                layer.name(),
                layer.kind(),
                layer.order(),
                layer.is_visible(),
            )
        })
        .collect();
    assert_eq!(
        layers,
        vec![
            ("Teren 1", LayerKind::Terrain, 0, true),
            ("Obiekty 1", LayerKind::GameplayObject, 1, true),
            ("Teren 2", LayerKind::Terrain, 2, false),
        ]
    );
    assert_eq!(map.active_layer().name(), "Obiekty 1");

    assert_eq!(terrain_at(&map, 0, 0, 0), Some(("rock".to_owned(), 0)));
    assert_eq!(terrain_at(&map, 0, 1, 0), Some(("rock".to_owned(), 2)));
    assert_eq!(terrain_at(&map, 2, 4, 3), Some(("soil".to_owned(), 1)));
    assert_eq!(map.marker(ObjectType::Start), Some((1, 2)));
    assert_eq!(map.marker(ObjectType::Exit), Some((4, 0)));
    assert_eq!(map.marker(ObjectType::Key), Some((2, 3)));
    assert!(map.layers()[1].element_at(3, 1).is_some());
}

#[test]
fn fixture_is_written_back_byte_for_byte() {
    let map = level_map_from_json(FIXTURE).unwrap();
    assert_eq!(level_map_to_json(&map).unwrap(), fixture_text());
}

#[test]
fn save_and_load_round_trip_preserves_the_whole_map() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("labirynt.json");
    let original = edited_map();

    save_level_map(&original, &path).unwrap();
    let loaded = load_level_map(&path).unwrap();

    assert_eq!(loaded, original);
    assert_eq!(loaded.marker(ObjectType::Key), Some((3, 1)));
    assert_eq!(terrain_at(&loaded, 2, 6, 2), Some(("soil".to_owned(), 3)));
}

#[test]
fn empty_map_keeps_its_dimensions() {
    let original = LevelMap::new(Dimensions::new(31, 7).unwrap());
    let loaded = level_map_from_json(&level_map_to_json(&original).unwrap()).unwrap();
    assert!(loaded.is_empty());
    assert_eq!(loaded.dimensions(), Dimensions::new(31, 7).unwrap());
    assert_eq!(loaded, original);
}

#[test]
fn saving_is_deterministic_and_replaces_previous_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("mapa.json");
    let map = edited_map();

    save_level_map(&LevelMap::new(Dimensions::new(2, 2).unwrap()), &path).unwrap();
    save_level_map(&map, &path).unwrap();
    let first = std::fs::read(&path).unwrap();
    save_level_map(&map, &path).unwrap();
    let second = std::fs::read(&path).unwrap();

    assert_eq!(first, second);
    assert_eq!(load_level_map(&path).unwrap(), map);
    let names: Vec<_> = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(names, vec!["mapa.json"], "no temporary file is left behind");
}

#[test]
fn written_file_declares_the_format_version() {
    let value: Value = serde_json::from_str(&level_map_to_json(&edited_map()).unwrap()).unwrap();
    assert_eq!(value["format_version"], json!(LEVEL_MAP_FORMAT_VERSION));
}

#[test]
fn corrupt_files_are_rejected_as_malformed() {
    // Cut at an ASCII position, so the slice stays valid UTF-8.
    let truncated = &FIXTURE[..FIXTURE.find("\"layers\"").unwrap()];
    let mut no_layers = fixture_value();
    no_layers.as_object_mut().unwrap().remove("layers");
    let mut bad_kind = fixture_value();
    bad_kind["layers"][0]["kind"] = json!("lava");

    for text in [
        "",
        "to nie jest JSON",
        "[1, 2, 3]",
        truncated,
        &no_layers.to_string(),
        &bad_kind.to_string(),
    ] {
        let err = level_map_from_json(text).unwrap_err();
        assert!(
            matches!(err, LevelMapFileError::Malformed { .. }),
            "expected Malformed for {text:?}, got {err:?}"
        );
    }
}

#[test]
fn unknown_or_missing_format_version_is_rejected() {
    let mut newer = fixture_value();
    newer["format_version"] = json!(2);
    assert!(matches!(
        load_value(&newer),
        Err(LevelMapFileError::UnsupportedVersion { ref found, supported: 1 }) if found == "2"
    ));

    let mut missing = fixture_value();
    missing.as_object_mut().unwrap().remove("format_version");
    assert!(matches!(
        load_value(&missing),
        Err(LevelMapFileError::MissingFormatVersion)
    ));
}

#[test]
fn element_outside_dimensions_is_a_validation_error_not_a_resize() {
    for (x, y) in [(5, 0), (0, 4), (-1, 2)] {
        let mut value = fixture_value();
        value["layers"][2]["elements"][0]["x"] = json!(x);
        value["layers"][2]["elements"][0]["y"] = json!(y);
        let err = load_value(&value).unwrap_err();
        assert!(
            matches!(
                err,
                LevelMapFileError::ElementOutOfBounds {
                    ref layer,
                    x: ex,
                    y: ey,
                    width: 5,
                    height: 4,
                } if layer == "Teren 2" && (ex, ey) == (x, y)
            ),
            "unexpected error for ({x}, {y}): {err:?}"
        );
    }
}

#[test]
fn rule_violations_are_reported_as_invalid_content() {
    let mut zero_width = fixture_value();
    zero_width["dimensions"]["width"] = json!(0);
    assert!(matches!(
        load_value(&zero_width),
        Err(LevelMapFileError::Invalid(
            DomainError::NonPositiveDimensions {
                width: 0,
                height: 4
            }
        ))
    ));

    let mut two_exits = fixture_value();
    two_exits["layers"][1]["elements"][1]["object_type"] = json!("exit");
    assert!(matches!(
        load_value(&two_exits),
        Err(LevelMapFileError::Invalid(DomainError::DuplicateMarker(
            ObjectType::Exit
        )))
    ));

    let mut object_on_terrain_layer = fixture_value();
    object_on_terrain_layer["layers"][0]["elements"][0] =
        json!({"category": "gameplay_object", "x": 3, "y": 3, "object_type": "enemy"});
    assert!(matches!(
        load_value(&object_on_terrain_layer),
        Err(LevelMapFileError::Invalid(
            DomainError::IncompatibleLayerKind {
                expected: LayerKind::Terrain
            }
        ))
    ));
}

#[test]
fn missing_file_and_unwritable_path_report_file_errors() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("brak.json");
    assert!(matches!(
        load_level_map(&missing),
        Err(LevelMapFileError::Read { ref path, .. }) if path == &missing
    ));

    let unwritable = dir.path().join("brak-katalogu").join("mapa.json");
    assert!(matches!(
        save_level_map(&edited_map(), &unwritable),
        Err(LevelMapFileError::Write { ref path, .. }) if path == &unwritable
    ));
    assert!(!Path::new(&unwritable).exists());
}
