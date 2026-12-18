//! Discrete 2D `Grid` of `Cell` slots bounded by `Dimensions`.

use serde::{Deserialize, Serialize};

use crate::dimensions::Dimensions;
use crate::element::PlacedElement;
use crate::error::DomainError;

/// Single `(x, y)` slot in a `Layer`'s `Grid`, holding at most one `PlacedElement`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cell {
    element: Option<PlacedElement>,
}

impl Cell {
    /// Creates an empty `Cell`.
    #[must_use]
    pub const fn empty() -> Self {
        Self { element: None }
    }

    /// Returns `true` when no `PlacedElement` occupies this `Cell`.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.element.is_none()
    }

    /// Returns a reference to the occupying `PlacedElement`, if any.
    #[must_use]
    pub const fn element(&self) -> Option<&PlacedElement> {
        self.element.as_ref()
    }

    pub(crate) fn set_element(&mut self, element: Option<PlacedElement>) {
        self.element = element;
    }
}

/// Discrete 2D grid stored in row-major order (`y * width + x`) and bounded by `Dimensions`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Grid {
    dimensions: Dimensions,
    cells: Vec<Cell>,
}

impl Grid {
    /// Creates an empty `Grid` where every `Cell` within `dimensions` is unoccupied.
    #[must_use]
    pub fn empty(dimensions: Dimensions) -> Self {
        Self {
            dimensions,
            cells: vec![Cell::empty(); dimensions.cell_count()],
        }
    }

    /// Returns the `Dimensions` bounding this `Grid`.
    #[must_use]
    pub const fn dimensions(&self) -> Dimensions {
        self.dimensions
    }

    /// Returns `true` if every `Cell` in the `Grid` is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.cells.iter().all(Cell::is_empty)
    }

    /// Returns the `Cell` at `(x, y)`, or `DomainError::OutOfBounds` if outside `Dimensions`.
    pub fn cell(&self, x: u32, y: u32) -> Result<&Cell, DomainError> {
        let index = self.dimensions.row_major_index(x, y)?;
        Ok(&self.cells[index])
    }

    /// Returns all cells in row-major order (`y * width + x`).
    #[must_use]
    pub fn cells(&self) -> &[Cell] {
        &self.cells
    }

    /// Occupied cells as `(x, y, element)` in row-major order (`y * width + x`).
    pub fn elements(&self) -> impl Iterator<Item = (u32, u32, &PlacedElement)> {
        let width = self.dimensions.width() as usize;
        self.cells
            .iter()
            .enumerate()
            .filter_map(move |(index, cell)| {
                let element = cell.element()?;
                // `index < width * height` and both axes are bounded by `MAX_DIMENSION`.
                Some(((index % width) as u32, (index / width) as u32, element))
            })
    }

    pub(crate) fn cell_mut(&mut self, x: u32, y: u32) -> Result<&mut Cell, DomainError> {
        let index = self.dimensions.row_major_index(x, y)?;
        Ok(&mut self.cells[index])
    }
}
