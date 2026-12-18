//! **Structure**: wielokrotnie używany wzorzec układu elementów.

use std::collections::BTreeSet;

use thiserror::Error;

use crate::dimensions::Position;
use crate::layer::{LayerKind, PlacedElement};

/// Błąd tworzenia **Structure**.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum StructureError {
    #[error("struktura nie zawiera żadnych elementów")]
    Empty,
    #[error("dwa elementy tego samego rodzaju warstwy w pozycji lokalnej ({x}, {y})", x = .0.x, y = .0.y)]
    DuplicateCell(Position),
    #[error("element nie pasuje do rodzaju warstwy przypisanego w strukturze")]
    KindMismatch,
}

/// Element wzorca: pozycja lokalna względem początku i rodzaj **Layer**.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StructureElement {
    pub offset: Position,
    pub layer_kind: LayerKind,
    pub element: PlacedElement,
}

/// Niepusty wzorzec z unikalnymi pozycjami lokalnymi w obrębie rodzaju warstwy.
/// Elementy są trzymane w kolejności wierszowej (deterministycznie).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Structure {
    elements: Vec<StructureElement>,
}

impl Structure {
    pub fn new(mut elements: Vec<StructureElement>) -> Result<Self, StructureError> {
        if elements.is_empty() {
            return Err(StructureError::Empty);
        }
        if elements
            .iter()
            .any(|e| e.element.layer_kind() != e.layer_kind)
        {
            return Err(StructureError::KindMismatch);
        }
        elements.sort_by_key(|e| (e.offset, matches!(e.layer_kind, LayerKind::GameplayObject)));
        let mut seen = BTreeSet::new();
        for e in &elements {
            let key = (e.offset, matches!(e.layer_kind, LayerKind::GameplayObject));
            if !seen.insert(key) {
                return Err(StructureError::DuplicateCell(e.offset));
            }
        }
        Ok(Self { elements })
    }

    pub fn elements(&self) -> &[StructureElement] {
        &self.elements
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::TerrainType;
    use crate::layer::TerrainElement;

    fn rock(x: i32, y: i32) -> StructureElement {
        StructureElement {
            offset: Position::new(x, y),
            layer_kind: LayerKind::Terrain,
            element: PlacedElement::Terrain(TerrainElement {
                terrain_type: TerrainType::Rock,
            }),
        }
    }

    #[test]
    fn empty_structure_is_rejected() {
        assert_eq!(Structure::new(vec![]), Err(StructureError::Empty));
    }

    #[test]
    fn duplicate_offset_is_rejected() {
        assert_eq!(
            Structure::new(vec![rock(0, 0), rock(0, 0)]),
            Err(StructureError::DuplicateCell(Position::new(0, 0)))
        );
    }

    #[test]
    fn kind_mismatch_is_rejected() {
        let mut e = rock(0, 0);
        e.layer_kind = LayerKind::GameplayObject;
        assert_eq!(Structure::new(vec![e]), Err(StructureError::KindMismatch));
    }

    #[test]
    fn elements_are_sorted_row_major() {
        let s = Structure::new(vec![rock(1, 1), rock(0, 0), rock(2, 0)]).unwrap();
        let offsets: Vec<_> = s
            .elements()
            .iter()
            .map(|e| (e.offset.x, e.offset.y))
            .collect();
        assert_eq!(offsets, vec![(0, 0), (2, 0), (1, 1)]);
    }
}
