//! Built-in catalogue of `TerrainType` (`PIWO29`) and `ObjectType` definitions.
//!
//! The selected `TerrainType` only affects newly placed `TerrainElement` values: elements
//! store the type identifier, so changing the selection never rewrites existing cells.

use serde::{Deserialize, Serialize};

/// Kind of `TerrainElement` selected for the Terrain Brush and `FloodFill`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum TerrainType {
    Rock,
    Soil,
    Sand,
    Ice,
}

impl TerrainType {
    /// All terrain types in a fixed order.
    pub const ALL: [Self; 4] = [Self::Rock, Self::Soil, Self::Sand, Self::Ice];

    /// Stable identifier stored in `TerrainElement::terrain_type_id`.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Rock => "rock",
            Self::Soil => "soil",
            Self::Sand => "sand",
            Self::Ice => "ice",
        }
    }

    /// Looks up the catalogue entry stored under `id`; `None` for identifiers outside the
    /// built-in catalogue.
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|terrain_type| terrain_type.id() == id)
    }
}

/// Kind of `GameplayObject` selected for the Object Brush.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ObjectType {
    Start,
    Exit,
    Key,
    Enemy,
}

impl ObjectType {
    /// All object types in a fixed order.
    pub const ALL: [Self; 4] = [Self::Start, Self::Exit, Self::Key, Self::Enemy];

    /// `true` for `Start`, `Exit` and `Key`: a `LevelMap` holds at most one of each
    /// (contract 10).
    #[must_use]
    pub const fn is_marker(self) -> bool {
        matches!(self, Self::Start | Self::Exit | Self::Key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_has_at_least_two_terrain_types() {
        assert!(TerrainType::ALL.len() >= 2);
    }

    #[test]
    fn terrain_type_ids_are_unique() {
        let ids: std::collections::BTreeSet<_> = TerrainType::ALL
            .iter()
            .map(|terrain_type| terrain_type.id())
            .collect();
        assert_eq!(ids.len(), TerrainType::ALL.len());
    }

    #[test]
    fn terrain_type_ids_round_trip_and_unknown_ids_are_rejected() {
        for terrain_type in TerrainType::ALL {
            assert_eq!(TerrainType::from_id(terrain_type.id()), Some(terrain_type));
        }
        assert_eq!(TerrainType::from_id("lava"), None);
    }

    #[test]
    fn only_start_exit_key_are_markers() {
        assert!(ObjectType::Start.is_marker());
        assert!(ObjectType::Exit.is_marker());
        assert!(ObjectType::Key.is_marker());
        assert!(!ObjectType::Enemy.is_marker());
    }
}
