//! PIWO03 must preserve PIWO13 storage and display legacy terrain by occupancy.
#![forbid(unsafe_code)]
use piwo_app::{EditorSession, Layer, PlacedElement, TerrainType, Tool};
use std::path::Path;

fn stored(layer: &Layer) -> [u16; 2] {
    [0, 1].map(|x| match layer.element_at(x, 0).unwrap() {
        PlacedElement::Terrain(t) => t.variant,
        _ => panic!("expected terrain"),
    })
}

#[test]
fn legacy_pair_is_connected_before_edit_and_repaired_by_one_brush_stroke() {
    let mut session = EditorSession::new();
    let fixture =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../piwo-io/tests/fixtures/level_map_v1.json");
    session.open_map_file(&fixture).unwrap();
    let layer = &session.current_map().unwrap().layers()[0];
    assert_eq!(layer.terrain_connections(0, 0), &[(1, 0)]);
    assert_eq!(layer.terrain_connections(1, 0), &[(-1, 0)]);
    assert!(layer.terrain_connections(2, 0).is_empty());
    assert_eq!(stored(layer), [0, 2]);
    session.set_active_layer(layer.id()).unwrap();
    session.set_active_tool(Tool::TerrainBrush(TerrainType::Rock));
    let before = session.current_map().unwrap().version();
    assert!(session.apply_active_tool(0, 0).unwrap().is_some());
    let map = session.current_map().unwrap();
    assert_eq!(stored(map.active_layer()), [2, 8]);
    assert_eq!(map.version(), before + 1);
    assert!(session.apply_active_tool(0, 0).unwrap().is_none());
}
