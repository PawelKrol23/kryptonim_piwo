//! **Dimensions** i pozycje w **Grid**.

use std::cmp::Ordering;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Pozycja w **Grid**: x rośnie w prawo, y w dół. Wartości ujemne są dopuszczone,
/// żeby kliknięcie poza dokumentem dało błąd walidacji, a nie panikę.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

impl Position {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

/// Porządek wierszowy `(y, x)`, zgodny z układem `y * width + x`.
impl Ord for Position {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.y, self.x).cmp(&(other.y, other.x))
    }
}

impl PartialOrd for Position {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Błąd tworzenia **Dimensions**.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum DimensionsError {
    #[error("wymiary muszą być dodatnie (podano {width}×{height})")]
    NotPositive { width: u32, height: u32 },
}

/// Dodatnia szerokość i wysokość **Level Map**: `0 <= x < width`, `0 <= y < height`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub struct Dimensions {
    width: u32,
    height: u32,
}

impl Dimensions {
    /// Tworzy wymiary; zero w którejkolwiek osi jest błędem.
    pub fn new(width: u32, height: u32) -> Result<Self, DimensionsError> {
        if width == 0 || height == 0 {
            return Err(DimensionsError::NotPositive { width, height });
        }
        Ok(Self { width, height })
    }

    pub const fn width(&self) -> u32 {
        self.width
    }

    pub const fn height(&self) -> u32 {
        self.height
    }

    /// Czy pozycja leży w granicach **Grid**.
    pub fn contains(&self, position: Position) -> bool {
        position.x >= 0
            && position.y >= 0
            && i64::from(position.x) < i64::from(self.width)
            && i64::from(position.y) < i64::from(self.height)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_dimensions_are_rejected() {
        assert!(Dimensions::new(0, 5).is_err());
        assert!(Dimensions::new(5, 0).is_err());
        assert!(Dimensions::new(1, 1).is_ok());
    }

    #[test]
    fn contains_respects_all_four_edges() {
        let d = Dimensions::new(3, 2).unwrap();
        assert!(d.contains(Position::new(0, 0)));
        assert!(d.contains(Position::new(2, 1)));
        assert!(!d.contains(Position::new(3, 0)));
        assert!(!d.contains(Position::new(0, 2)));
        assert!(!d.contains(Position::new(-1, 0)));
        assert!(!d.contains(Position::new(0, -1)));
        assert!(!d.contains(Position::new(i32::MAX, i32::MIN)));
    }

    #[test]
    fn positions_order_row_major() {
        assert!(Position::new(5, 0) < Position::new(0, 1));
        assert!(Position::new(0, 1) < Position::new(1, 1));
    }
}
