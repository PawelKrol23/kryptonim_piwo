//! Application use cases: `LevelMap` lifecycle, `LevelMap` to `BinaryMask` conversion,
//! background analysis worker, and `MapLibrary`.
//!
//! Serves as the single entry point for `piwo-gui` and `piwo-cli`.

#![forbid(unsafe_code)]

mod error;
mod session;

pub use error::AppError;
pub use piwo_domain::{
    Cell, DEFAULT_MAP_NAME, DEFAULT_TERRAIN_LAYER_NAME, Dimensions, GameplayObject, Grid, Layer,
    LayerId, LayerKind, LevelMap, MAX_DIMENSION, MapChanged, ObjectType, PlacedElement,
    TerrainElement,
};
pub use session::EditorSession;
