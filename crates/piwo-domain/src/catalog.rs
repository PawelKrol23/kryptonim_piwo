//! Minimalny katalog rodzajów terenu i obiektów rozgrywki.
//!
//! Katalog terenu (PIWO29) może dodać kolejne **Terrain Type** i warianty graficzne;
//! nowe warianty enumeracji nie zmieniają zasad edycji.

use serde::{Deserialize, Serialize};

/// Rodzaj **Terrain Element** wybierany dla **Terrain Brush** i **Flood Fill**.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum TerrainType {
    Rock,
    Soil,
}

impl TerrainType {
    /// Wszystkie rodzaje terenu w stałej kolejności.
    pub const ALL: [TerrainType; 2] = [TerrainType::Rock, TerrainType::Soil];
}

/// Rodzaj **Gameplay Object** wybierany dla **Object Brush**.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ObjectType {
    Start,
    Exit,
    Key,
    Enemy,
}

impl ObjectType {
    /// Wszystkie rodzaje obiektów w stałej kolejności.
    pub const ALL: [ObjectType; 4] = [
        ObjectType::Start,
        ObjectType::Exit,
        ObjectType::Key,
        ObjectType::Enemy,
    ];

    /// `true` dla **Start**, **Exit** i **Key**: w **Level Map** może być najwyżej po jednym
    /// (kontrakt 10).
    pub const fn is_marker(self) -> bool {
        matches!(self, ObjectType::Start | ObjectType::Exit | ObjectType::Key)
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
    fn only_start_exit_key_are_markers() {
        assert!(ObjectType::Start.is_marker());
        assert!(ObjectType::Exit.is_marker());
        assert!(ObjectType::Key.is_marker());
        assert!(!ObjectType::Enemy.is_marker());
    }
}
