//! `Structure`: reusable pattern of `PlacedElement` instances.

use std::collections::BTreeSet;

use crate::element::PlacedElement;
use crate::error::DomainError;
use crate::layer::LayerKind;
use crate::position::Position;

/// Pattern element: local position relative to the origin and target `LayerKind`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructureElement {
    pub offset: Position,
    pub layer_kind: LayerKind,
    pub element: PlacedElement,
}

/// Non-empty pattern with unique local positions per `LayerKind`.
///
/// Elements are kept in deterministic row-major order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Structure {
    elements: Vec<StructureElement>,
}

impl Structure {
    /// Validates and creates a `Structure`: it must be non-empty, every element must match
    /// its `LayerKind`, and no two elements may share a local position on the same kind.
    pub fn new(mut elements: Vec<StructureElement>) -> Result<Self, DomainError> {
        if elements.is_empty() {
            return Err(DomainError::EmptyStructure);
        }
        if let Some(mismatch) = elements
            .iter()
            .find(|e| e.element.required_layer_kind() != e.layer_kind)
        {
            return Err(DomainError::IncompatibleLayerKind {
                expected: mismatch.layer_kind,
            });
        }
        elements.sort_by_key(|e| (e.offset, kind_order(e.layer_kind)));
        let mut seen = BTreeSet::new();
        for e in &elements {
            if !seen.insert((e.offset, kind_order(e.layer_kind))) {
                return Err(DomainError::DuplicateStructureCell {
                    x: e.offset.x,
                    y: e.offset.y,
                });
            }
        }
        Ok(Self { elements })
    }

    /// Elements in row-major order of their local positions.
    #[must_use]
    pub fn elements(&self) -> &[StructureElement] {
        &self.elements
    }
}

/// Deterministic tie-break between kinds at the same local position: terrain first.
const fn kind_order(kind: LayerKind) -> u8 {
    match kind {
        LayerKind::Terrain => 0,
        LayerKind::GameplayObject => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::TerrainType;
    use crate::element::TerrainElement;

    fn rock(x: i32, y: i32) -> StructureElement {
        StructureElement {
            offset: Position::new(x, y),
            layer_kind: LayerKind::Terrain,
            element: PlacedElement::Terrain(TerrainElement::of(TerrainType::Rock)),
        }
    }

    #[test]
    fn empty_structure_is_rejected() {
        assert_eq!(Structure::new(vec![]), Err(DomainError::EmptyStructure));
    }

    #[test]
    fn duplicate_offset_is_rejected() {
        assert_eq!(
            Structure::new(vec![rock(0, 0), rock(0, 0)]),
            Err(DomainError::DuplicateStructureCell { x: 0, y: 0 })
        );
    }

    #[test]
    fn kind_mismatch_is_rejected() {
        let mut e = rock(0, 0);
        e.layer_kind = LayerKind::GameplayObject;
        assert_eq!(
            Structure::new(vec![e]),
            Err(DomainError::IncompatibleLayerKind {
                expected: LayerKind::GameplayObject
            })
        );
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
