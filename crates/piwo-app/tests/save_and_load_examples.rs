//! Saving and opening `LevelMap` files through `EditorSession` (`PIWO13`).

use std::collections::BTreeSet;
use std::path::Path;

use piwo_app::{AppError, EditorSession, LayerKind, ObjectType, TerrainType, Tool};

/// Session with a map holding terrain on two terrain layers, all markers and an enemy.
fn session_with_edited_map() -> EditorSession {
    let mut session = EditorSession::new();
    session
        .create_new_map_from_text("Wieża", "10", "8")
        .unwrap();
    session.set_active_tool(Tool::TerrainBrush(TerrainType::Rock));
    for x in 0..10 {
        session.apply_active_tool(x, 7).unwrap();
    }
    let (upper, _) = session.add_layer("Teren 2", LayerKind::Terrain).unwrap();
    session.set_active_layer(upper).unwrap();
    session.set_active_tool(Tool::TerrainBrush(TerrainType::Soil));
    session.apply_active_tool(4, 4).unwrap();

    let objects = session.current_map().unwrap().layers()[1].id();
    session.set_active_layer(objects).unwrap();
    for (object_type, x, y) in [
        (ObjectType::Start, 0, 6),
        (ObjectType::Exit, 9, 0),
        (ObjectType::Key, 5, 2),
        (ObjectType::Enemy, 7, 6),
    ] {
        session.set_active_tool(Tool::ObjectBrush(object_type));
        session.apply_active_tool(x, y).unwrap();
    }
    session
}

fn write(path: &Path, text: &str) {
    std::fs::write(path, text).unwrap();
}

#[test]
fn saved_map_opens_identical_in_a_new_session() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("wieza.json");
    let mut session = session_with_edited_map();
    let version = session.current_map().unwrap().version();

    session.save_current_map(&path).unwrap();
    assert_eq!(session.current_file(), Some(path.as_path()));
    assert_eq!(
        session.current_map().unwrap().version(),
        version,
        "saving does not change the map"
    );

    let mut reopened = EditorSession::new();
    let event = reopened.open_map_file(&path).unwrap();
    let map = reopened.current_map().unwrap();

    assert_eq!(map, session.current_map().unwrap());
    assert_eq!((event.map_id, event.version), (map.id(), version));
    assert_eq!(map.marker(ObjectType::Start), Some((0, 6)));
    assert_eq!(map.marker(ObjectType::Exit), Some((9, 0)));
    assert_eq!(map.marker(ObjectType::Key), Some((5, 2)));
    assert_eq!(reopened.current_file(), Some(path.as_path()));
    assert!(reopened.last_analysis().is_none());

    let terrain_layers: BTreeSet<_> = map
        .layers()
        .iter()
        .filter(|layer| layer.kind() == LayerKind::Terrain)
        .map(|layer| layer.id())
        .collect();
    assert_eq!(reopened.mask_source().selected_layers, terrain_layers);
}

#[test]
fn failed_open_keeps_the_current_document_and_analysis() {
    let dir = tempfile::tempdir().unwrap();
    let saved = dir.path().join("wieza.json");
    let mut session = session_with_edited_map();
    session.save_current_map(&saved).unwrap();
    session.run_current_analysis().unwrap();
    let before = session.current_map().unwrap().clone();
    let analysis_before = session.last_analysis().cloned();

    let valid = std::fs::read_to_string(&saved).unwrap();
    let corrupt = dir.path().join("uszkodzony.json");
    write(&corrupt, &valid[..valid.find("\"layers\"").unwrap()]);
    let newer = dir.path().join("nowszy.json");
    write(
        &newer,
        &valid.replacen("\"format_version\": 1", "\"format_version\": 2", 1),
    );
    let too_small = dir.path().join("za-maly.json");
    write(
        &too_small,
        &valid.replacen("\"width\": 10", "\"width\": 3", 1),
    );
    let missing = dir.path().join("brak.json");

    for path in [&corrupt, &newer, &too_small, &missing] {
        let err = session.open_map_file(path).unwrap_err();
        assert_eq!(session.current_map(), Some(&before), "{path:?}: {err}");
        assert_eq!(session.current_file(), Some(saved.as_path()));
        assert_eq!(session.last_analysis().cloned(), analysis_before);
        assert!(session.is_last_analysis_current());
    }
}

#[test]
fn open_errors_have_polish_messages() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = EditorSession::new();

    let not_json = dir.path().join("tekst.json");
    write(&not_json, "to nie jest mapa");
    let err = session.open_map_file(&not_json).unwrap_err();
    assert!(matches!(err, AppError::CorruptMapFile { .. }));
    assert!(err.to_string().starts_with("Plik jest uszkodzony"), "{err}");
    assert!(err.to_string().contains("wiersz 1"), "{err}");

    let newer = dir.path().join("nowszy.json");
    write(&newer, r#"{"format_version": 7}"#);
    assert_eq!(
        session.open_map_file(&newer),
        Err(AppError::UnsupportedMapFileVersion {
            found: "7".to_owned(),
            supported: 1
        })
    );

    let saved = dir.path().join("wieza.json");
    session_with_edited_map().save_current_map(&saved).unwrap();
    let valid = std::fs::read_to_string(&saved).unwrap();
    let too_small = dir.path().join("za-maly.json");
    write(
        &too_small,
        &valid.replacen("\"height\": 8", "\"height\": 5", 1),
    );
    let err = session.open_map_file(&too_small).unwrap_err();
    assert!(matches!(err, AppError::InvalidMapFile { .. }));
    assert!(
        err.to_string().contains("poza wymiarami mapy (10 × 5)"),
        "{err}"
    );

    let missing = dir.path().join("brak.json");
    let err = session.open_map_file(&missing).unwrap_err();
    assert!(
        err.to_string().starts_with("Nie udało się odczytać pliku"),
        "{err}"
    );
    assert!(session.current_map().is_none());
}

#[test]
fn saving_without_document_or_to_missing_folder_is_reported() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("mapa.json");
    assert_eq!(
        EditorSession::new().save_current_map(&path),
        Err(AppError::NoOpenDocument)
    );

    let mut session = session_with_edited_map();
    let unwritable = dir.path().join("brak-katalogu").join("mapa.json");
    let err = session.save_current_map(&unwritable).unwrap_err();
    assert!(
        err.to_string().starts_with("Nie udało się zapisać pliku"),
        "{err}"
    );
    assert_eq!(session.current_file(), None);
}

#[test]
fn new_document_forgets_the_previous_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("wieza.json");
    let mut session = session_with_edited_map();
    session.save_current_map(&path).unwrap();

    session.create_new_map(4, 4).unwrap();
    assert_eq!(session.current_file(), None);
}
