//! Logical `Layer` grouping `PlacedElement` instances within a `LevelMap`.

mod terrain_variants;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::dimensions::Dimensions;
use crate::element::PlacedElement;
use crate::error::DomainError;
use crate::grid::{Cell, Grid};

/// Unique identifier of a `Layer` entity within a `LevelMap`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct LayerId(Uuid);

impl LayerId {
    /// Generates a new random v4 `LayerId`.
    #[must_use]
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    /// Returns the underlying `Uuid`.
    #[must_use]
    pub const fn as_uuid(self) -> Uuid {
        self.0
    }
}

impl Default for LayerId {
    fn default() -> Self {
        Self::new()
    }
}

/// Category of `PlacedElement` allowed on a `Layer`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LayerKind {
    Terrain,
    GameplayObject,
}

/// Stored content of one `Layer`, used to rebuild a `LevelMap` with
/// [`LevelMap::restore`](crate::LevelMap::restore).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerContent {
    pub id: LayerId,
    pub name: String,
    pub kind: LayerKind,
    pub order: u32,
    pub visible: bool,
    /// Occupied cells as `(x, y, element)`; every other cell is empty.
    pub elements: Vec<(u32, u32, PlacedElement)>,
}

/// Logical group of `PlacedElement` instances in a `LevelMap` with identifier, order,
/// visibility, and kind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Layer {
    id: LayerId,
    name: String,
    kind: LayerKind,
    order: u32,
    visible: bool,
    grid: Grid,
}

impl Layer {
    /// Creates an empty, visible `Layer` for the given `Dimensions`.
    pub fn new_empty(
        name: impl Into<String>,
        kind: LayerKind,
        order: u32,
        dimensions: Dimensions,
    ) -> Result<Self, DomainError> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(DomainError::EmptyName);
        }

        Ok(Self {
            id: LayerId::new(),
            name,
            kind,
            order,
            visible: true,
            grid: Grid::empty(dimensions),
        })
    }

    /// Rebuilds a `Layer` from stored content after validating its name, element positions
    /// inside `dimensions`, element categories and that no `Cell` is given twice.
    pub(crate) fn restore(
        content: LayerContent,
        dimensions: Dimensions,
    ) -> Result<Self, DomainError> {
        let mut layer = Self::new_empty(content.name, content.kind, content.order, dimensions)?;
        layer.id = content.id;
        layer.visible = content.visible;
        for (x, y, element) in content.elements {
            if layer.grid.cell(x, y)?.element().is_some() {
                return Err(DomainError::DuplicateCell { x, y });
            }
            layer.set_element(x, y, Some(element))?;
        }
        Ok(layer)
    }

    /// Unique identifier of the `Layer`.
    #[must_use]
    pub const fn id(&self) -> LayerId {
        self.id
    }

    /// Display name of the `Layer`.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Category of elements permitted on this `Layer`.
    #[must_use]
    pub const fn kind(&self) -> LayerKind {
        self.kind
    }

    /// Zero-based stacking order within the `LevelMap`.
    #[must_use]
    pub const fn order(&self) -> u32 {
        self.order
    }

    /// Whether the `Layer` is currently visible in the editor view.
    #[must_use]
    pub const fn is_visible(&self) -> bool {
        self.visible
    }

    /// Returns `true` if no `PlacedElement` exists on this `Layer`.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.grid.is_empty()
    }

    /// Underlying 2D `Grid` of `Cell` slots.
    #[must_use]
    pub const fn grid(&self) -> &Grid {
        &self.grid
    }

    /// Reads the `Cell` at `(x, y)`.
    pub fn cell(&self, x: u32, y: u32) -> Result<&Cell, DomainError> {
        self.grid.cell(x, y)
    }

    /// Element at `(x, y)`; `None` for an empty cell or a position outside `Dimensions`.
    #[must_use]
    pub fn element_at(&self, x: u32, y: u32) -> Option<&PlacedElement> {
        self.grid.cell(x, y).ok().and_then(Cell::element)
    }

    /// Occupied cells as `(x, y, element)` in row-major order.
    pub fn elements(&self) -> impl Iterator<Item = (u32, u32, &PlacedElement)> {
        self.grid.elements()
    }

    pub(crate) fn set_visible(&mut self, visible: bool) {
        self.visible = visible;
    }

    pub(crate) fn set_element(
        &mut self,
        x: u32,
        y: u32,
        element: Option<PlacedElement>,
    ) -> Result<(), DomainError> {
        if let Some(ref el) = element
            && el.required_layer_kind() != self.kind
        {
            return Err(DomainError::IncompatibleLayerKind {
                expected: self.kind,
            });
        }
        let cell = self.grid.cell_mut(x, y)?;
        cell.set_element(element);
        Ok(())
    }
}
