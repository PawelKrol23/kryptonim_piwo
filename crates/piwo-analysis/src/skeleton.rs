//! `Skeleton` binary representation produced by `Thinning`.

use serde::{Deserialize, Serialize};

use crate::error::AnalysisError;
use crate::mask::{BinaryMask, CoordinateTransform};

/// Thin binary representation of an object obtained from a `BinaryMask` via `Thinning`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Skeleton {
    mask: BinaryMask,
}

impl Skeleton {
    /// Wraps a thinned `BinaryMask` into a `Skeleton`, preserving its `CoordinateTransform`.
    #[must_use]
    pub const fn from_mask(mask: BinaryMask) -> Self {
        Self { mask }
    }

    /// Underlying `BinaryMask` of the skeleton.
    #[must_use]
    pub const fn mask(&self) -> &BinaryMask {
        &self.mask
    }

    /// Skeleton width in pixels/cells.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.mask.width()
    }

    /// Skeleton height in pixels/cells.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.mask.height()
    }

    /// Coordinate transformation back to source document coordinates.
    #[must_use]
    pub const fn transform(&self) -> CoordinateTransform {
        self.mask.transform()
    }

    /// Number of foreground (`1`) pixels in the skeleton.
    #[must_use]
    pub fn pixel_count(&self) -> usize {
        self.mask.foreground_count()
    }

    /// Reads `(x, y)` inside bounds or returns `AnalysisError::OutOfBounds`.
    pub fn get(&self, x: u32, y: u32) -> Result<u8, AnalysisError> {
        self.mask.get(x, y)
    }

    /// Reads `(x, y)` with `ZeroPadding` outside bounds.
    #[must_use]
    pub fn get_zero_padded(&self, x: i32, y: i32) -> u8 {
        self.mask.get_zero_padded(x, y)
    }

    /// Formats the skeleton as multiline ASCII (`#` = `1`, `.` = `0`).
    #[must_use]
    pub fn to_ascii(&self) -> String {
        self.mask.to_ascii()
    }
}
