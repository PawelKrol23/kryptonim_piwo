//! Domain errors for `LevelMap` editing and validation.

use thiserror::Error;

use crate::catalog::ObjectType;
use crate::layer::{LayerId, LayerKind};

/// Errors returned when validating or mutating domain aggregates.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DomainError {
    /// Width or height is zero or negative.
    #[error("dimensions must be positive, got width={width}, height={height}")]
    NonPositiveDimensions { width: i64, height: i64 },

    /// Width or height exceeds the supported grid limit.
    #[error("dimensions {width}x{height} exceed maximum supported size {max}x{max}")]
    DimensionsTooLarge { width: u32, height: u32, max: u32 },

    /// Document or layer name is empty or whitespace-only.
    #[error("name cannot be empty")]
    EmptyName,

    /// Coordinates fall outside `0 <= x < width` and `0 <= y < height`.
    #[error("cell ({x}, {y}) is outside dimensions {width}x{height}")]
    OutOfBounds {
        x: u32,
        y: u32,
        width: u32,
        height: u32,
    },

    /// Stored `LevelMap` content has no `Layer`.
    #[error("level map has no layers")]
    NoLayers,

    /// Two layers of stored `LevelMap` content share one `LayerId`.
    #[error("layer id {0:?} is used by more than one layer")]
    DuplicateLayerId(LayerId),

    /// Stored `Layer` content lists two elements for the same `Cell`.
    #[error("cell ({x}, {y}) is listed twice on one layer")]
    DuplicateCell { x: u32, y: u32 },

    /// Referenced layer does not exist in the `LevelMap`.
    #[error("layer {0:?} not found in level map")]
    LayerNotFound(LayerId),

    /// Attempted to place an element incompatible with the target `LayerKind`.
    #[error("element category is incompatible with layer kind {expected:?}")]
    IncompatibleLayerKind { expected: LayerKind },

    /// Target cell of a marker holds terrain on at least one terrain `Layer` (contract 10).
    #[error("cell ({x}, {y}) is occupied by terrain")]
    OccupiedByTerrain { x: u32, y: u32 },

    /// Target cell already holds another `GameplayObject`.
    #[error("cell ({x}, {y}) is occupied by another gameplay object")]
    CellOccupied { x: u32, y: u32 },

    /// A second `Start`, `Exit` or `Key` would be placed (contract 10).
    #[error("{0:?} is already placed in the level map")]
    DuplicateMarker(ObjectType),

    /// Marker operation requested for an `ObjectType` other than `Start`, `Exit` or `Key`.
    #[error("{0:?} is not a marker (Start, Exit, Key)")]
    NotAMarker(ObjectType),

    /// Marker to move is not placed in the level map.
    #[error("{0:?} is not placed in the level map")]
    MarkerNotPlaced(ObjectType),

    /// `Structure` would contain no elements.
    #[error("structure contains no elements")]
    EmptyStructure,

    /// Two `Structure` elements share a local position and `LayerKind`.
    #[error("structure has two elements for the same layer kind at local position ({x}, {y})")]
    DuplicateStructureCell { x: i32, y: i32 },

    /// Rectangular `Selection` extends outside `LevelMap` `Dimensions`.
    #[error(
        "selection (x={x}, y={y}, {width}x{height}) exceeds map dimensions {map_width}x{map_height}"
    )]
    SelectionOutOfBounds {
        x: i64,
        y: i64,
        width: u32,
        height: u32,
        map_width: u32,
        map_height: u32,
    },
}
