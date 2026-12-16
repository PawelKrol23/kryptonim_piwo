//! Elements placed in `Cell` slots: `TerrainElement` and `GameplayObject`.

use serde::{Deserialize, Serialize};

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
}

/// Kind of `GameplayObject` placed on a gameplay-object `Layer`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ObjectType {
    Start,
    Exit,
    Key,
    Enemy,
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
