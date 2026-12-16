//! Rectangular `Selection` (`Region`) bounded by `LevelMap` `Dimensions` (`PIWO17`).

use serde::{Deserialize, Serialize};

use crate::dimensions::Dimensions;
use crate::error::DomainError;

/// Rectangular `Region` within a `LevelMap` chosen for editing or `BinaryMask` conversion.
///
/// Always satisfies `width > 0`, `height > 0`, `x + width <= map_width`, and
/// `y + height <= map_height`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Selection {
    x: u32,
    y: u32,
    dimensions: Dimensions,
}

impl Selection {
    /// Creates a rectangular `Selection` validated against `map_dimensions`.
    pub fn new(
        x: u32,
        y: u32,
        width: u32,
        height: u32,
        map_dimensions: Dimensions,
    ) -> Result<Self, DomainError> {
        Self::try_from_signed(
            i64::from(x),
            i64::from(y),
            i64::from(width),
            i64::from(height),
            map_dimensions,
        )
    }

    /// Creates a rectangular `Selection` from signed integer coordinates and sizes,
    /// rejecting negative offsets, non-positive sizes, and rectangles exceeding `map_dimensions`.
    pub fn try_from_signed(
        x: i64,
        y: i64,
        width: i64,
        height: i64,
        map_dimensions: Dimensions,
    ) -> Result<Self, DomainError> {
        let dimensions = Dimensions::try_from_signed(width, height)?;

        if x < 0 || y < 0 {
            return Err(DomainError::SelectionOutOfBounds {
                x,
                y,
                width: dimensions.width(),
                height: dimensions.height(),
                map_width: map_dimensions.width(),
                map_height: map_dimensions.height(),
            });
        }

        let Ok(ux) = u32::try_from(x) else {
            return Err(DomainError::SelectionOutOfBounds {
                x,
                y,
                width: dimensions.width(),
                height: dimensions.height(),
                map_width: map_dimensions.width(),
                map_height: map_dimensions.height(),
            });
        };
        let Ok(uy) = u32::try_from(y) else {
            return Err(DomainError::SelectionOutOfBounds {
                x,
                y,
                width: dimensions.width(),
                height: dimensions.height(),
                map_width: map_dimensions.width(),
                map_height: map_dimensions.height(),
            });
        };

        let end_x = ux.checked_add(dimensions.width());
        let end_y = uy.checked_add(dimensions.height());
        if end_x.is_none_or(|ex| ex > map_dimensions.width())
            || end_y.is_none_or(|ey| ey > map_dimensions.height())
        {
            return Err(DomainError::SelectionOutOfBounds {
                x,
                y,
                width: dimensions.width(),
                height: dimensions.height(),
                map_width: map_dimensions.width(),
                map_height: map_dimensions.height(),
            });
        }

        Ok(Self {
            x: ux,
            y: uy,
            dimensions,
        })
    }

    /// Creates a `Selection` spanning the entire `map_dimensions` (`offset = (0, 0)`).
    #[must_use]
    pub const fn full(map_dimensions: Dimensions) -> Self {
        Self {
            x: 0,
            y: 0,
            dimensions: map_dimensions,
        }
    }

    /// Validates that an existing `Selection` still fits inside `map_dimensions`.
    pub fn validate_within(self, map_dimensions: Dimensions) -> Result<Self, DomainError> {
        Self::new(self.x, self.y, self.width(), self.height(), map_dimensions)
    }

    /// Horizontal origin (`offset_x`) in document `Grid` coordinates.
    #[must_use]
    pub const fn x(self) -> u32 {
        self.x
    }

    /// Vertical origin (`offset_y`) in document `Grid` coordinates.
    #[must_use]
    pub const fn y(self) -> u32 {
        self.y
    }

    /// Width of the selected rectangle (`> 0`).
    #[must_use]
    pub const fn width(self) -> u32 {
        self.dimensions.width()
    }

    /// Height of the selected rectangle (`> 0`).
    #[must_use]
    pub const fn height(self) -> u32 {
        self.dimensions.height()
    }

    /// `Dimensions` of the selected rectangle.
    #[must_use]
    pub const fn dimensions(self) -> Dimensions {
        self.dimensions
    }

    /// Returns `true` if document cell `(gx, gy)` lies inside this `Selection`.
    #[must_use]
    pub const fn contains(self, gx: u32, gy: u32) -> bool {
        gx >= self.x
            && gy >= self.y
            && (gx - self.x) < self.dimensions.width()
            && (gy - self.y) < self.dimensions.height()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_selection_bounds_against_map_dimensions() {
        let map_dims = Dimensions::new(20, 15).unwrap();

        let sel = Selection::new(5, 3, 15, 12, map_dims).unwrap();
        assert_eq!(sel.x(), 5);
        assert_eq!(sel.y(), 3);
        assert_eq!(sel.width(), 15);
        assert_eq!(sel.height(), 12);
        assert!(sel.contains(5, 3));
        assert!(sel.contains(19, 14));
        assert!(!sel.contains(4, 3));
        assert!(!sel.contains(20, 14));

        // Exceeds right edge (5 + 16 = 21 > 20)
        assert!(matches!(
            Selection::new(5, 3, 16, 10, map_dims),
            Err(DomainError::SelectionOutOfBounds { .. })
        ));

        // Negative origin
        assert!(matches!(
            Selection::try_from_signed(-1, 0, 5, 5, map_dims),
            Err(DomainError::SelectionOutOfBounds { .. })
        ));

        // Zero width
        assert!(matches!(
            Selection::new(0, 0, 0, 5, map_dims),
            Err(DomainError::NonPositiveDimensions { .. })
        ));
    }
}
