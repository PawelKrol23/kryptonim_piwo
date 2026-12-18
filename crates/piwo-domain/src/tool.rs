//! `Tool`: editor operations applied to a `Cell` of the active `Layer`.

use crate::catalog::{ObjectType, TerrainType};
use crate::error::DomainError;
use crate::layer::LayerId;
use crate::level_map::{LevelMap, MapChanged};

/// Editor tool. `Structure` placement (`PIWO16`) joins as a further variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    /// Terrain Brush placing a `TerrainElement` of the given `TerrainType`.
    TerrainBrush(TerrainType),
    /// Object Brush placing a `GameplayObject` of the given `ObjectType`.
    ObjectBrush(ObjectType),
    /// Eraser removing the `PlacedElement` from the cell.
    Eraser,
    /// Flood Fill replacing the connected `Region` of the cell with the given `TerrainType`.
    FloodFill(TerrainType),
}

impl Default for Tool {
    /// Terrain Brush with the first catalogue `TerrainType`.
    fn default() -> Self {
        Self::TerrainBrush(TerrainType::ALL[0])
    }
}

impl Tool {
    /// Applies the tool to `(x, y)` on `layer_id`. `Ok(None)` means that nothing changed.
    pub fn apply(
        self,
        map: &mut LevelMap,
        layer_id: LayerId,
        x: u32,
        y: u32,
    ) -> Result<Option<MapChanged>, DomainError> {
        match self {
            Self::TerrainBrush(terrain_type) => map.place_terrain(layer_id, x, y, terrain_type),
            Self::ObjectBrush(object_type) => map.place_object(layer_id, x, y, object_type),
            Self::Eraser => map.erase(layer_id, x, y),
            Self::FloodFill(terrain_type) => map.flood_fill(layer_id, x, y, terrain_type),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dimensions::Dimensions;

    #[test]
    fn tools_apply_to_given_layer() {
        let mut m = LevelMap::new(Dimensions::new(3, 3).unwrap());
        let t = m.layers()[0].id();
        let o = m.layers()[1].id();

        assert!(
            Tool::TerrainBrush(TerrainType::Rock)
                .apply(&mut m, t, 1, 1)
                .unwrap()
                .is_some()
        );
        assert!(Tool::Eraser.apply(&mut m, t, 1, 1).unwrap().is_some());
        assert_eq!(Tool::Eraser.apply(&mut m, t, 1, 1), Ok(None));
        assert!(
            Tool::ObjectBrush(ObjectType::Start)
                .apply(&mut m, o, 1, 1)
                .unwrap()
                .is_some()
        );
        assert_eq!(m.marker(ObjectType::Start), Some((1, 1)));
    }

    #[test]
    fn default_tool_is_terrain_brush() {
        assert_eq!(Tool::default(), Tool::TerrainBrush(TerrainType::Rock));
    }
}
