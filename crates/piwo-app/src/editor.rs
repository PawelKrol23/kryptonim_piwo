//! Stan edycji: **Level Map**, **Active Tool** i aktywna **Layer**.

use piwo_domain::{Dimensions, EditError, LayerId, LevelMap, MapChanged, Position, Tool};

/// Sesja edycji. Interfejs wywołuje tylko te metody i rysuje stan mapy.
#[derive(Debug, Clone)]
pub struct Editor {
    map: LevelMap,
    active_layer: LayerId,
    active_tool: Tool,
}

impl Editor {
    /// Pusta mapa; aktywna jest warstwa terenu, narzędziem **Terrain Brush** pierwszego
    /// rodzaju terenu z katalogu.
    pub fn new(dimensions: Dimensions) -> Self {
        Self {
            map: LevelMap::new(dimensions),
            active_layer: LevelMap::TERRAIN_LAYER,
            active_tool: Tool::TerrainBrush(piwo_domain::TerrainType::ALL[0]),
        }
    }

    pub fn map(&self) -> &LevelMap {
        &self.map
    }

    pub const fn active_layer(&self) -> LayerId {
        self.active_layer
    }

    pub const fn active_tool(&self) -> Tool {
        self.active_tool
    }

    pub fn set_active_layer(&mut self, layer: LayerId) {
        self.active_layer = layer;
    }

    /// Zmiana narzędzia wpływa tylko na nowe operacje; istniejące elementy zostają.
    pub fn set_active_tool(&mut self, tool: Tool) {
        self.active_tool = tool;
    }

    /// Stosuje **Active Tool** do **Cell** aktywnej warstwy. `Ok(None)` oznacza brak zmiany.
    pub fn apply_tool(&mut self, position: Position) -> Result<Option<MapChanged>, EditError> {
        self.active_tool
            .apply(&mut self.map, self.active_layer, position)
    }
}

#[cfg(test)]
mod tests {
    use piwo_domain::{ObjectType, TerrainType};

    use super::*;

    fn editor() -> Editor {
        Editor::new(Dimensions::new(4, 4).unwrap())
    }

    #[test]
    fn brush_changes_new_elements_only() {
        let mut e = editor();
        e.set_active_tool(Tool::TerrainBrush(TerrainType::Rock));
        e.apply_tool(Position::new(0, 0)).unwrap();
        e.set_active_tool(Tool::TerrainBrush(TerrainType::Soil));
        e.apply_tool(Position::new(1, 0)).unwrap();
        let layer = e.map().layer(LevelMap::TERRAIN_LAYER).unwrap();
        let kinds: Vec<_> = layer
            .elements()
            .map(|(_, el)| match el {
                piwo_domain::PlacedElement::Terrain(t) => t.terrain_type,
                piwo_domain::PlacedElement::Gameplay(_) => unreachable!("warstwa terenu"),
            })
            .collect();
        assert_eq!(kinds, vec![TerrainType::Rock, TerrainType::Soil]);
    }

    #[test]
    fn click_outside_document_is_error_and_does_not_change_map() {
        let mut e = editor();
        let before = e.map().clone();
        assert!(e.apply_tool(Position::new(10, 10)).is_err());
        assert_eq!(e.map(), &before);
    }

    #[test]
    fn object_brush_needs_object_layer() {
        let mut e = editor();
        e.set_active_tool(Tool::ObjectBrush(ObjectType::Start));
        assert!(e.apply_tool(Position::new(0, 0)).is_err());
        e.set_active_layer(LevelMap::OBJECT_LAYER);
        assert!(e.apply_tool(Position::new(0, 0)).unwrap().is_some());
        e.set_active_tool(Tool::Eraser);
        assert!(e.apply_tool(Position::new(0, 0)).unwrap().is_some());
        assert_eq!(e.map().marker(ObjectType::Start), None);
    }
}
