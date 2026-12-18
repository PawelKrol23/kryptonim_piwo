//! Signed `Grid` position used for local `Structure` coordinates.

use std::cmp::Ordering;

use serde::{Deserialize, Serialize};

/// Position in `Grid` coordinates: x grows to the right, y grows downwards. Negative values
/// are allowed because `Structure` positions are relative to an anchor cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

impl Position {
    /// Creates a `Position` from signed coordinates.
    #[must_use]
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

/// Row-major order `(y, x)`, consistent with the `y * width + x` layout.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positions_order_row_major() {
        assert!(Position::new(5, 0) < Position::new(0, 1));
        assert!(Position::new(0, 1) < Position::new(1, 1));
        assert!(Position::new(-1, -1) < Position::new(0, -1));
    }
}
