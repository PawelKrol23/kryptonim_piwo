//! `LevelMap` to `BinaryMask` conversion and `0`/`1` preview formatting (`PIWO17`).

use std::collections::BTreeSet;
use std::fmt::Write as _;

use piwo_analysis::{BinaryMask, CoordinateTransform, MaskPolarity};
use piwo_domain::{DomainError, Layer, LayerId, LayerKind, LevelMap, PlacedElement, Selection};

use crate::error::AppError;

/// Source specification controlling how a `LevelMap` is converted into a `BinaryMask` (`PIWO17`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaskConversionSource {
    /// Optional rectangular sub-region (`None` selects the full `LevelMap` `Dimensions`).
    pub selection: Option<Selection>,
    /// Deterministic set of `LayerId`s selected for occupancy analysis (independent of visibility).
    pub selected_layers: BTreeSet<LayerId>,
    /// Polarity determining whether `1` represents occupied `Terrain` or `FreeSpace`.
    pub polarity: MaskPolarity,
}

impl Default for MaskConversionSource {
    fn default() -> Self {
        Self {
            selection: None,
            selected_layers: BTreeSet::new(),
            polarity: MaskPolarity::Terrain,
        }
    }
}

impl MaskConversionSource {
    /// Creates a default `MaskConversionSource` selecting all `LayerKind::Terrain` layers in `map`.
    #[must_use]
    pub fn for_map(map: &LevelMap, polarity: MaskPolarity) -> Self {
        let selected_layers = map
            .layers()
            .iter()
            .filter(|layer| layer.kind() == LayerKind::Terrain)
            .map(Layer::id)
            .collect();

        Self {
            selection: None,
            selected_layers,
            polarity,
        }
    }
}

/// Converts a `LevelMap` snapshot into a `BinaryMask` according to `source` (`Contract 1`, `4`, `8`, `10`).
///
/// - Evaluates only within `source.selection` (or full `map.dimensions()` when `None`),
///   recording `(offset_x, offset_y)` and `scale = 1` in `BinaryMask::transform()`.
/// - Marks a cell as terrain-occupied iff at least one selected `LayerKind::Terrain` layer
///   holds a `PlacedElement::Terrain(_)` at that coordinate, regardless of layer visibility.
/// - Always excludes `LayerKind::GameplayObject` layers and `PlacedElement::GameplayObject(_)`
///   instances from occupancy.
pub fn convert_level_map_to_mask(
    map: &LevelMap,
    source: &MaskConversionSource,
) -> Result<BinaryMask, AppError> {
    let region = match source.selection {
        Some(sel) => sel.validate_within(map.dimensions())?,
        None => Selection::full(map.dimensions()),
    };

    let mut selected_terrain_layers: Vec<&Layer> = Vec::new();
    for &layer_id in &source.selected_layers {
        let layer = map
            .layer(layer_id)
            .ok_or(DomainError::LayerNotFound(layer_id))?;
        if layer.kind() == LayerKind::Terrain {
            selected_terrain_layers.push(layer);
        }
    }

    let width = region.width();
    let height = region.height();
    let mut values = Vec::with_capacity(region.dimensions().cell_count());

    for local_y in 0..height {
        let doc_y = region.y() + local_y;
        for local_x in 0..width {
            let doc_x = region.x() + local_x;
            let mut is_terrain_occupied = false;
            for layer in &selected_terrain_layers {
                if matches!(
                    layer.cell(doc_x, doc_y)?.element(),
                    Some(PlacedElement::Terrain(_))
                ) {
                    is_terrain_occupied = true;
                    break;
                }
            }

            let mask_bit = match source.polarity {
                MaskPolarity::Terrain => u8::from(is_terrain_occupied),
                MaskPolarity::FreeSpace => u8::from(!is_terrain_occupied),
            };
            values.push(mask_bit);
        }
    }

    let transform = CoordinateTransform::new(region.x(), region.y(), 1)?;
    Ok(BinaryMask::new(width, height, values)?.with_transform(transform))
}

/// Formats a `BinaryMask` as a `0`/`1` matrix string (`1` and `0` separated by spaces per row).
#[must_use]
pub fn format_mask_zero_one_matrix(mask: &BinaryMask) -> String {
    let w = mask.width() as usize;
    let h = mask.height() as usize;
    let values = mask.values();
    let mut out = String::with_capacity(h * w * 2);

    for row in 0..h {
        if row > 0 {
            out.push('\n');
        }
        let row_slice = &values[row * w..(row + 1) * w];
        for (col, &bit) in row_slice.iter().enumerate() {
            if col > 0 {
                out.push(' ');
            }
            out.push(if bit == 1 { '1' } else { '0' });
        }
    }

    out
}

/// Formats a full Polish preview summary of `mask` showing dimensions, offset, and `0`/`1` values (`PIWO17`).
#[must_use]
pub fn format_binary_mask_preview(mask: &BinaryMask) -> String {
    let mut out = String::new();
    let transform = mask.transform();
    let _ = writeln!(out, "Wymiary: {} × {}", mask.width(), mask.height());
    let _ = writeln!(
        out,
        "Przesunięcie (offset): ({}, {})",
        transform.offset_x(),
        transform.offset_y()
    );
    out.push_str("Wartości 0/1:\n");
    out.push_str(&format_mask_zero_one_matrix(mask));
    out
}
