#![forbid(unsafe_code)]
use piwo_app::{EditorSession, LayerKind, TerrainType, Tool};
#[test]
fn overlapping_layers_keep_independent_contents_visibility_and_mask_selection() {
    let mut editor = EditorSession::new();
    editor.create_new_map(4, 4).unwrap();
    let first = editor.current_map().unwrap().active_layer_id();
    let (second, _) = editor.add_layer("B", LayerKind::Terrain).unwrap();
    editor.set_active_tool(Tool::TerrainBrush(TerrainType::Rock));
    editor.apply_active_tool(1, 1).unwrap();
    editor.set_active_layer(second).unwrap();
    editor.apply_active_tool(1, 1).unwrap();
    let source = editor.mask_source().clone();
    assert!(editor.set_layer_visibility(first, false).unwrap().is_some());
    assert!(editor.set_layer_visibility(first, false).unwrap().is_none());
    assert_eq!(editor.mask_source(), &source);
    editor.set_active_tool(Tool::Eraser);
    editor.apply_active_tool(1, 1).unwrap();
    let map = editor.current_map().unwrap();
    assert_eq!(map.active_layer_id(), second);
    assert!(map.active_layer().element_at(1, 1).is_none());
    let hidden = map.layer(first).unwrap();
    assert!(!hidden.is_visible());
    assert!(hidden.element_at(1, 1).is_some());
    editor.set_layer_visibility(first, true).unwrap();
    assert!(
        editor
            .current_map()
            .unwrap()
            .layer(first)
            .unwrap()
            .is_visible()
    );
}
