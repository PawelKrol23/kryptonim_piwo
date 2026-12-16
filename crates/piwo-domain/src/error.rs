//! Domain errors for `LevelMap` editing and validation.

use thiserror::Error;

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

    /// Referenced layer does not exist in the `LevelMap`.
    #[error("layer {0:?} not found in level map")]
    LayerNotFound(LayerId),

    /// Attempted to place an element incompatible with the target `LayerKind`.
    #[error("element category is incompatible with layer kind {expected:?}")]
    IncompatibleLayerKind { expected: LayerKind },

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
