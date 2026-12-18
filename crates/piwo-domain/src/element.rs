//! Elements placed in `Cell` slots: `TerrainElement` and `GameplayObject`.

use serde::{Deserialize, Serialize};

use crate::catalog::{ObjectType, TerrainType};
use crate::layer::LayerKind;

/// Terrain element placed on a terrain `Layer`, referencing a `TerrainType` identifier
/// and its graphical variant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TerrainElement {
    pub terrain_type_id: String,
    pub variant: u16,
}

impl TerrainElement {
    /// Creates a `TerrainElement` with the default variant `0`.
    #[must_use]
    pub fn new(terrain_type_id: impl Into<String>) -> Self {
        Self {
            terrain_type_id: terrain_type_id.into(),
            variant: 0,
        }
    }

    /// Creates a `TerrainElement` of a catalogue `TerrainType` with the default variant `0`.
    #[must_use]
    pub fn of(terrain_type: TerrainType) -> Self {
        Self::new(terrain_type.id())
    }

    /// Catalogue `TerrainType` of this element; `None` when the identifier is not in the
    /// built-in catalogue.
    #[must_use]
    pub fn terrain_type(&self) -> Option<TerrainType> {
        TerrainType::from_id(&self.terrain_type_id)
    }
}

/// Gameplay element placed on a gameplay-object `Layer` and excluded from terrain occupancy masks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameplayObject {
    pub object_type: ObjectType,
}

impl GameplayObject {
    /// Creates a `GameplayObject` of the given `ObjectType`.
    #[must_use]
    pub const fn new(object_type: ObjectType) -> Self {
        Self { object_type }
    }
}

/// Element occupying a single `Cell` on a `Layer`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlacedElement {
    Terrain(TerrainElement),
    GameplayObject(GameplayObject),
}

impl PlacedElement {
    /// Returns the `LayerKind` required to store this element.
    #[must_use]
    pub const fn required_layer_kind(&self) -> LayerKind {
        match self {
            Self::Terrain(_) => LayerKind::Terrain,
            Self::GameplayObject(_) => LayerKind::GameplayObject,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terrain_element_of_catalogue_type_stores_its_id() {
        let element = TerrainElement::of(TerrainType::Soil);
        assert_eq!(element.terrain_type_id, "soil");
        assert_eq!(element.variant, 0);
        assert_eq!(element.terrain_type(), Some(TerrainType::Soil));
        assert_eq!(TerrainElement::new("wall").terrain_type(), None);
    }
}
