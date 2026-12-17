//! **Layer** i **Placed Element**.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::catalog::{ObjectType, TerrainType};
use crate::dimensions::Position;

/// Identyfikator **Layer**.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct LayerId(pub u32);

impl std::fmt::Display for LayerId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Rodzaj **Layer** określa, którą kategorię **Placed Element** można na niej umieszczać.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LayerKind {
    Terrain,
    GameplayObject,
}

/// **Terrain Element**: teren określony przez **Terrain Type**.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TerrainElement {
    pub terrain_type: TerrainType,
}

/// **Gameplay Object**: element rozgrywki określony przez **Object Type**.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct GameplayObject {
    pub object_type: ObjectType,
}

/// Element umieszczony w **Cell**.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PlacedElement {
    Terrain(TerrainElement),
    Gameplay(GameplayObject),
}

impl PlacedElement {
    /// Rodzaj **Layer**, na którym ten element może leżeć.
    pub const fn layer_kind(&self) -> LayerKind {
        match self {
            PlacedElement::Terrain(_) => LayerKind::Terrain,
            PlacedElement::Gameplay(_) => LayerKind::GameplayObject,
        }
    }
}

/// Logiczna grupa **Placed Element**; każda **Cell** mieści najwyżej jeden element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layer {
    id: LayerId,
    kind: LayerKind,
    order: u32,
    visible: bool,
    elements: BTreeMap<Position, PlacedElement>,
}

impl Layer {
    pub(crate) fn new(id: LayerId, kind: LayerKind, order: u32) -> Self {
        Self {
            id,
            kind,
            order,
            visible: true,
            elements: BTreeMap::new(),
        }
    }

    pub const fn id(&self) -> LayerId {
        self.id
    }

    pub const fn kind(&self) -> LayerKind {
        self.kind
    }

    pub const fn order(&self) -> u32 {
        self.order
    }

    pub const fn is_visible(&self) -> bool {
        self.visible
    }

    pub fn get(&self, position: Position) -> Option<&PlacedElement> {
        self.elements.get(&position)
    }

    /// Elementy w stałej kolejności wierszowej.
    pub fn elements(&self) -> impl Iterator<Item = (Position, &PlacedElement)> {
        self.elements.iter().map(|(p, e)| (*p, e))
    }

    pub(crate) fn insert(&mut self, position: Position, element: PlacedElement) {
        self.elements.insert(position, element);
    }

    pub(crate) fn remove(&mut self, position: Position) -> Option<PlacedElement> {
        self.elements.remove(&position)
    }
}
