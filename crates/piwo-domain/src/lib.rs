//! Domain model: `LevelMap`, `Layer`, `Grid`, `Cell`, `PlacedElement`, `Structure`, `Tool`,
//! `FloodFill`, terrain variant lookup table, and undo/redo history.
//!
//! Does not depend on any other workspace crates.
//!
//! Every `LevelMap` change goes through its methods. Edits are atomic: the whole operation
//! is validated first and applied afterwards. A committed change increments `version` and
//! returns `MapChanged`; an error or an operation without effect changes nothing.

#![forbid(unsafe_code)]

mod catalog;
mod dimensions;
mod element;
mod error;
mod flood_fill;
mod grid;
mod layer;
mod level_map;
mod position;
mod selection;
mod structure;
mod tool;

pub use catalog::{ObjectType, TerrainType};
pub use dimensions::{Dimensions, MAX_DIMENSION};
pub use element::{GameplayObject, PlacedElement, TerrainElement};
pub use error::DomainError;
pub use grid::{Cell, Grid};
pub use layer::{Layer, LayerContent, LayerId, LayerKind};
pub use level_map::{
    DEFAULT_MAP_NAME, DEFAULT_OBJECT_LAYER_NAME, DEFAULT_TERRAIN_LAYER_NAME, LevelMap,
    LevelMapContent, MapChanged,
};
pub use position::Position;
pub use selection::Selection;
pub use structure::{Structure, StructureElement};
pub use tool::Tool;
/// Identifier type of `LevelMap` and `MapChanged`, re-exported for crates that store it.
pub use uuid::Uuid;
