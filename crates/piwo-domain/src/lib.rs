//! Model domeny: Level Map, Layer, Grid, Cell, Placed Element, Structure, Tool,
//! Flood Fill, tabela wariantów terenu, historia undo/redo.
//!
//! Nie zależy od innych crate'ów workspace.
//!
//! Każda zmiana **Level Map** przechodzi przez jej metody. Edycje są atomowe: najpierw
//! walidacja całości, potem zmiana. Zatwierdzona zmiana zwiększa `version` i zwraca
//! [`MapChanged`]; błąd lub operacja bez efektu nie zmieniają niczego.

#![forbid(unsafe_code)]

mod catalog;
mod dimensions;
mod events;
mod layer;
mod level_map;
mod structure;
mod tool;

pub use catalog::{ObjectType, TerrainType};
pub use dimensions::{Dimensions, DimensionsError, Position};
pub use events::MapChanged;
pub use layer::{GameplayObject, Layer, LayerId, LayerKind, PlacedElement, TerrainElement};
pub use level_map::{EditError, LevelMap};
pub use structure::{Structure, StructureElement, StructureError};
pub use tool::Tool;
