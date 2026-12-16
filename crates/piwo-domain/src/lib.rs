//! Domain model: `LevelMap`, `Layer`, `Grid`, `Cell`, `PlacedElement`, `Structure`, `Tool`,
//! `FloodFill`, terrain variant lookup table, and undo/redo history.
//!
//! Does not depend on any other workspace crates.

#![forbid(unsafe_code)]

mod dimensions;
mod element;
mod error;
mod grid;
mod layer;
mod level_map;
mod selection;

pub use dimensions::{Dimensions, MAX_DIMENSION};
pub use element::{GameplayObject, ObjectType, PlacedElement, TerrainElement};
pub use error::DomainError;
pub use grid::{Cell, Grid};
pub use layer::{Layer, LayerId, LayerKind};
pub use level_map::{DEFAULT_MAP_NAME, DEFAULT_TERRAIN_LAYER_NAME, LevelMap, MapChanged};
pub use selection::Selection;
