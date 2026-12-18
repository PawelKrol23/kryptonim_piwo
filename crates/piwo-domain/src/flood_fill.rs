//! `FloodFill` region search (`PIWO04`): iterative four-connected search on one `Layer`.

use std::collections::VecDeque;

use crate::element::PlacedElement;
use crate::layer::Layer;

/// Contents of a `Cell` compared by `FloodFill`: empty, or terrain of one `TerrainType`
/// identifier. The graphical variant is ignored, because it only reflects the neighbours.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum FillKey<'a> {
    Empty,
    Terrain(&'a str),
    Other,
}

impl<'a> FillKey<'a> {
    /// Key of the element stored in a `Cell`.
    pub(crate) fn of(element: Option<&'a PlacedElement>) -> Self {
        match element {
            None => Self::Empty,
            Some(PlacedElement::Terrain(terrain)) => Self::Terrain(&terrain.terrain_type_id),
            Some(PlacedElement::GameplayObject(_)) => Self::Other,
        }
    }
}

/// Positions of the four-connected `Region` of `layer` that contains `(x, y)` and whose
/// cells match the original contents of `(x, y)`.
///
/// The search uses an explicit queue instead of recursion, so large regions cannot overflow
/// the stack. Each cell is visited at most once and the search never leaves `Dimensions`.
/// The start cell must lie inside `Dimensions`; positions are returned in visiting order.
pub(crate) fn connected_region(layer: &Layer, x: u32, y: u32) -> Vec<(u32, u32)> {
    let dimensions = layer.grid().dimensions();
    let (width, height) = (dimensions.width(), dimensions.height());
    if x >= width || y >= height {
        return Vec::new();
    }

    let target = FillKey::of(layer.element_at(x, y));
    let index = |x: u32, y: u32| y as usize * width as usize + x as usize;
    let mut visited = vec![false; width as usize * height as usize];
    let mut queue = VecDeque::from([(x, y)]);
    visited[index(x, y)] = true;
    let mut region = Vec::new();

    while let Some((cx, cy)) = queue.pop_front() {
        region.push((cx, cy));
        let neighbours = [
            cx.checked_sub(1).map(|nx| (nx, cy)),
            (cx + 1 < width).then_some((cx + 1, cy)),
            cy.checked_sub(1).map(|ny| (cx, ny)),
            (cy + 1 < height).then_some((cx, cy + 1)),
        ];
        for (nx, ny) in neighbours.into_iter().flatten() {
            let i = index(nx, ny);
            if !visited[i] && FillKey::of(layer.element_at(nx, ny)) == target {
                visited[i] = true;
                queue.push_back((nx, ny));
            }
        }
    }
    region
}

#[cfg(test)]
mod tests {
    use crate::catalog::{ObjectType, TerrainType};
    use crate::dimensions::Dimensions;
    use crate::element::PlacedElement;
    use crate::error::DomainError;
    use crate::layer::{LayerId, LayerKind};
    use crate::level_map::LevelMap;

    /// Builds a map from ASCII rows on its default terrain layer: `#` rock, `s` soil,
    /// `.` empty.
    fn map_from_ascii(rows: &[&str]) -> (LevelMap, LayerId) {
        let height = u32::try_from(rows.len()).unwrap();
        let width = u32::try_from(rows[0].len()).unwrap();
        let mut map = LevelMap::new(Dimensions::new(width, height).unwrap());
        let layer = map.layers()[0].id();
        for (y, row) in (0u32..).zip(rows) {
            for (x, ch) in (0u32..).zip(row.chars()) {
                let terrain_type = match ch {
                    '#' => TerrainType::Rock,
                    's' => TerrainType::Soil,
                    _ => continue,
                };
                map.place_terrain(layer, x, y, terrain_type).unwrap();
            }
        }
        (map, layer)
    }

    /// Renders the terrain layer back to ASCII: `#` rock, `s` soil, `.` empty.
    fn layer_to_ascii(map: &LevelMap, layer: LayerId) -> Vec<String> {
        let layer = map.layer(layer).unwrap();
        let dims = map.dimensions();
        (0..dims.height())
            .map(|y| {
                (0..dims.width())
                    .map(|x| match layer.element_at(x, y) {
                        None => '.',
                        Some(PlacedElement::Terrain(t)) => match t.terrain_type() {
                            Some(TerrainType::Rock) => '#',
                            Some(TerrainType::Soil) => 's',
                            _ => '?',
                        },
                        Some(PlacedElement::GameplayObject(_)) => 'o',
                    })
                    .collect()
            })
            .collect()
    }

    #[test]
    fn fills_only_the_four_connected_region_matching_the_start_cell() {
        let (mut map, layer) = map_from_ascii(&[
            "...#....", //
            "...#....", //
            "####....", //
            "........", //
        ]);
        let version = map.version();
        let changed = map.flood_fill(layer, 0, 0, TerrainType::Soil).unwrap();

        assert_eq!(changed.map(|event| event.version), Some(version + 1));
        assert_eq!(
            layer_to_ascii(&map, layer),
            ["sss#....", "sss#....", "####....", "........"]
        );
    }

    #[test]
    fn diagonal_neighbours_are_not_connected() {
        let (mut map, layer) = map_from_ascii(&[
            ".#.", //
            "#.#", //
            ".#.", //
        ]);
        map.flood_fill(layer, 1, 1, TerrainType::Soil).unwrap();
        assert_eq!(layer_to_ascii(&map, layer), [".#.", "#s#", ".#."]);
    }

    #[test]
    fn fill_does_not_touch_cells_with_different_contents() {
        let (mut map, layer) = map_from_ascii(&[
            "##s.", //
            "#ss.", //
            "##..", //
        ]);
        map.flood_fill(layer, 3, 0, TerrainType::Rock).unwrap();
        assert_eq!(layer_to_ascii(&map, layer), ["##s#", "#ss#", "####"]);
    }

    #[test]
    fn fill_stays_within_dimensions_and_reaches_every_border_cell() {
        let (mut map, layer) = map_from_ascii(&["....", "....", "...."]);
        map.flood_fill(layer, 3, 2, TerrainType::Soil).unwrap();
        assert_eq!(layer_to_ascii(&map, layer), ["ssss", "ssss", "ssss"]);
        assert_eq!(map.active_layer().elements().count(), 12);
    }

    #[test]
    fn replacement_equal_to_original_terminates_without_change() {
        let (mut map, layer) = map_from_ascii(&["##.", "#..", "..."]);
        let before = map.clone();
        assert_eq!(map.flood_fill(layer, 0, 0, TerrainType::Rock), Ok(None));
        assert_eq!(map, before);
    }

    #[test]
    fn other_layers_are_left_unchanged() {
        let (mut map, terrain) = map_from_ascii(&["....", "....", "...."]);
        let objects = map.layers()[1].id();
        map.place_object(objects, 1, 1, ObjectType::Start).unwrap();
        let (second, _) = map.add_layer("Teren 2", LayerKind::Terrain).unwrap();
        map.place_terrain(second, 2, 2, TerrainType::Rock).unwrap();
        let objects_before = map.layer(objects).unwrap().clone();
        let second_before = map.layer(second).unwrap().clone();

        map.flood_fill(terrain, 0, 0, TerrainType::Soil).unwrap();

        assert_eq!(map.layer(objects), Some(&objects_before));
        assert_eq!(map.layer(second), Some(&second_before));
        assert_eq!(map.marker(ObjectType::Start), Some((1, 1)));
    }

    #[test]
    fn invalid_start_or_layer_is_rejected_without_change() {
        let (mut map, terrain) = map_from_ascii(&["...", "..."]);
        let objects = map.layers()[1].id();
        let before = map.clone();

        assert!(matches!(
            map.flood_fill(terrain, 3, 0, TerrainType::Rock),
            Err(DomainError::OutOfBounds { .. })
        ));
        assert!(matches!(
            map.flood_fill(objects, 0, 0, TerrainType::Rock),
            Err(DomainError::IncompatibleLayerKind { .. })
        ));
        assert!(matches!(
            map.flood_fill(LayerId::new(), 0, 0, TerrainType::Rock),
            Err(DomainError::LayerNotFound(_))
        ));
        assert_eq!(map, before);
    }

    #[test]
    fn large_region_is_filled_without_recursion() {
        let mut map = LevelMap::new(Dimensions::new(1024, 1024).unwrap());
        let layer = map.layers()[0].id();
        map.flood_fill(layer, 512, 512, TerrainType::Rock).unwrap();
        assert_eq!(map.active_layer().elements().count(), 1024 * 1024);
    }
}
