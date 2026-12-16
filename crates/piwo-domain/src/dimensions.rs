//! Positive width and height bounding a `LevelMap` `Grid`.

use serde::{Deserialize, Serialize};

use crate::error::DomainError;

/// Upper bound for single-axis `Dimensions` to prevent unbounded allocations.
pub const MAX_DIMENSION: u32 = 4096;

#[derive(Debug, Clone, Copy, Deserialize)]
struct RawDimensions {
    width: i64,
    height: i64,
}

/// Positive width and height of a `LevelMap`, bounding `Grid` coordinates
/// (`0 <= x < width`, `0 <= y < height`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "RawDimensions")]
pub struct Dimensions {
    width: u32,
    height: u32,
}

impl Dimensions {
    /// Creates validated positive `Dimensions` from unsigned values.
    pub fn new(width: u32, height: u32) -> Result<Self, DomainError> {
        Self::try_from_signed(i64::from(width), i64::from(height))
    }

    /// Creates validated positive `Dimensions` from signed integer input,
    /// rejecting zero, negative, and oversized values.
    pub fn try_from_signed(width: i64, height: i64) -> Result<Self, DomainError> {
        if width <= 0 || height <= 0 {
            return Err(DomainError::NonPositiveDimensions { width, height });
        }

        let width_u32 = u32::try_from(width).map_err(|_| DomainError::DimensionsTooLarge {
            width: u32::MAX,
            height: u32::try_from(height).unwrap_or(u32::MAX),
            max: MAX_DIMENSION,
        })?;
        let height_u32 = u32::try_from(height).map_err(|_| DomainError::DimensionsTooLarge {
            width: width_u32,
            height: u32::MAX,
            max: MAX_DIMENSION,
        })?;

        if width_u32 > MAX_DIMENSION || height_u32 > MAX_DIMENSION {
            return Err(DomainError::DimensionsTooLarge {
                width: width_u32,
                height: height_u32,
                max: MAX_DIMENSION,
            });
        }

        Ok(Self {
            width: width_u32,
            height: height_u32,
        })
    }

    /// Grid width in cells (`width > 0`).
    #[must_use]
    pub const fn width(self) -> u32 {
        self.width
    }

    /// Grid height in cells (`height > 0`).
    #[must_use]
    pub const fn height(self) -> u32 {
        self.height
    }

    /// Total number of cells (`width * height`).
    #[must_use]
    pub const fn cell_count(self) -> usize {
        (self.width as usize) * (self.height as usize)
    }

    /// Returns `true` if `(x, y)` lies inside `0 <= x < width` and `0 <= y < height`.
    #[must_use]
    pub const fn contains(self, x: u32, y: u32) -> bool {
        x < self.width && y < self.height
    }

    /// Converts `(x, y)` into the row-major flat index `y * width + x`,
    /// returning `DomainError::OutOfBounds` if outside `Dimensions`.
    pub const fn row_major_index(self, x: u32, y: u32) -> Result<usize, DomainError> {
        if !self.contains(x, y) {
            return Err(DomainError::OutOfBounds {
                x,
                y,
                width: self.width,
                height: self.height,
            });
        }
        Ok((y as usize) * (self.width as usize) + (x as usize))
    }
}

impl TryFrom<RawDimensions> for Dimensions {
    type Error = DomainError;

    fn try_from(raw: RawDimensions) -> Result<Self, Self::Error> {
        Self::try_from_signed(raw.width, raw.height)
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn accepts_positive_dimensions_within_bounds() {
        let dims = Dimensions::new(32, 20).unwrap();
        assert_eq!(dims.width(), 32);
        assert_eq!(dims.height(), 20);
        assert_eq!(dims.cell_count(), 640);
        assert!(dims.contains(0, 0));
        assert!(dims.contains(31, 19));
        assert!(!dims.contains(32, 19));
        assert!(!dims.contains(31, 20));
    }

    #[test]
    fn rejects_zero_and_negative_dimensions() {
        assert_eq!(
            Dimensions::new(0, 10),
            Err(DomainError::NonPositiveDimensions {
                width: 0,
                height: 10
            })
        );
        assert_eq!(
            Dimensions::new(10, 0),
            Err(DomainError::NonPositiveDimensions {
                width: 10,
                height: 0
            })
        );
        assert_eq!(
            Dimensions::try_from_signed(-5, 12),
            Err(DomainError::NonPositiveDimensions {
                width: -5,
                height: 12
            })
        );
        assert_eq!(
            Dimensions::try_from_signed(12, -1),
            Err(DomainError::NonPositiveDimensions {
                width: 12,
                height: -1
            })
        );
    }

    #[test]
    fn rejects_dimensions_above_maximum() {
        assert_eq!(
            Dimensions::new(MAX_DIMENSION + 1, 10),
            Err(DomainError::DimensionsTooLarge {
                width: MAX_DIMENSION + 1,
                height: 10,
                max: MAX_DIMENSION,
            })
        );
    }

    #[test]
    fn computes_row_major_index() {
        let dims = Dimensions::new(10, 5).unwrap();
        assert_eq!(dims.row_major_index(3, 2), Ok(23));
        assert_eq!(
            dims.row_major_index(10, 2),
            Err(DomainError::OutOfBounds {
                x: 10,
                y: 2,
                width: 10,
                height: 5,
            })
        );
    }

    proptest! {
        #[test]
        fn valid_dimensions_always_contain_interior_coordinates(
            w in 1u32..=128,
            h in 1u32..=128,
        ) {
            let dims = Dimensions::new(w, h).unwrap();
            prop_assert_eq!(dims.cell_count(), (w as usize) * (h as usize));
            prop_assert!(dims.contains(w - 1, h - 1));
            prop_assert!(!dims.contains(w, h - 1));
            prop_assert!(!dims.contains(w - 1, h));
        }

        #[test]
        fn non_positive_signed_dimensions_always_fail(
            bad in -10_000i64..=0,
            other in -10_000i64..=10_000,
        ) {
            prop_assert!(Dimensions::try_from_signed(bad, other).is_err());
            prop_assert!(Dimensions::try_from_signed(other, bad).is_err());
        }
    }
}
