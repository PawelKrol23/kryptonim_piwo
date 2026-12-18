//! **Tool**: operacje edytora stosowane do aktywnej **Layer**.

use crate::catalog::{ObjectType, TerrainType};
use crate::dimensions::Position;
use crate::events::MapChanged;
use crate::layer::LayerId;
use crate::level_map::{EditError, LevelMap};

/// Narzędzie edytora. **Flood Fill** (PIWO04) i wstawianie **Structure** (PIWO16)
/// dołączają jako kolejne warianty.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    TerrainBrush(TerrainType),
    ObjectBrush(ObjectType),
    Eraser,
}

impl Tool {
    /// Stosuje narzędzie do **Cell** aktywnej warstwy. `Ok(None)` oznacza brak zmiany.
    pub fn apply(
        &self,
        map: &mut LevelMap,
        active_layer: LayerId,
        position: Position,
    ) -> Result<Option<MapChanged>, EditError> {
        match *self {
            Tool::TerrainBrush(terrain_type) => {
                map.place_terrain(active_layer, position, terrain_type)
            }
            Tool::ObjectBrush(object_type) => map.place_object(active_layer, position, object_type),
            Tool::Eraser => map.erase(active_layer, position),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dimensions::Dimensions;

    #[test]
    fn tools_apply_to_active_layer() {
        let mut m = LevelMap::new(Dimensions::new(3, 3).unwrap());
        let pos = Position::new(1, 1);
        let t = LevelMap::TERRAIN_LAYER;
        let o = LevelMap::OBJECT_LAYER;

        assert!(
            Tool::TerrainBrush(TerrainType::Rock)
                .apply(&mut m, t, pos)
                .unwrap()
                .is_some()
        );
        assert!(Tool::Eraser.apply(&mut m, t, pos).unwrap().is_some());
        assert_eq!(Tool::Eraser.apply(&mut m, t, pos), Ok(None));
        assert!(
            Tool::ObjectBrush(ObjectType::Start)
                .apply(&mut m, o, pos)
                .unwrap()
                .is_some()
        );
        assert_eq!(m.marker(ObjectType::Start), Some(pos));
    }
}
