//! Four-neighbour terrain connections on one layer (PIWO03).
use super::{Layer, LayerKind, PlacedElement};

const N: (i32, i32) = (0, -1);
const E: (i32, i32) = (1, 0);
const S: (i32, i32) = (0, 1);
const W: (i32, i32) = (-1, 0);
const DIRECTIONS: [(i32, i32); 4] = [N, E, S, W];

// Indexed by the occupancy mask N=1, E=2, S=4, W=8.
const CONNECTIONS: [&[(i32, i32)]; 16] = [
    &[],
    &[N],
    &[E],
    &[N, E],
    &[S],
    &[N, S],
    &[E, S],
    &[N, E, S],
    &[W],
    &[N, W],
    &[E, W],
    &[N, E, W],
    &[S, W],
    &[N, S, W],
    &[E, S, W],
    &[N, E, S, W],
];

fn neighbors(x: u32, y: u32) -> impl Iterator<Item = (u16, u32, u32)> {
    DIRECTIONS
        .into_iter()
        .enumerate()
        .filter_map(move |(bit, (dx, dy))| {
            Some((
                1 << bit,
                x.checked_add_signed(dx)?,
                y.checked_add_signed(dy)?,
            ))
        })
}

impl Layer {
    /// Read connections from occupancy, even when a legacy map stores unrelated variant IDs.
    #[must_use]
    pub fn terrain_connections(&self, x: u32, y: u32) -> &'static [(i32, i32)] {
        if !matches!(self.element_at(x, y), Some(PlacedElement::Terrain(_))) {
            return &[];
        }
        CONNECTIONS[usize::from(self.terrain_variant(x, y))]
    }

    /// Four-bit neighbour mask for a terrain element at this position.
    #[must_use]
    pub fn terrain_variant(&self, x: u32, y: u32) -> u16 {
        neighbors(x, y)
            .filter(|&(_, nx, ny)| self.element_at(nx, ny).is_some())
            .fold(0, |mask, (bit, _, _)| mask | bit)
    }

    pub(crate) fn update_terrain_variants(&mut self, x: u32, y: u32) {
        if self.kind != LayerKind::Terrain {
            return;
        }
        // Preserve explicit IDs supplied via set_cell. The brush already computed its center.
        let center =
            matches!(self.element_at(x, y), Some(PlacedElement::Terrain(t)) if t.variant == 0)
                .then_some((x, y));
        for (cx, cy) in center
            .into_iter()
            .chain(neighbors(x, y).map(|(_, x, y)| (x, y)))
        {
            let Some(PlacedElement::Terrain(terrain)) = self.element_at(cx, cy) else {
                continue;
            };
            let variant = self.terrain_variant(cx, cy);
            if terrain.variant != variant {
                let mut updated = terrain.clone();
                updated.variant = variant;
                if let Ok(cell) = self.grid.cell_mut(cx, cy) {
                    cell.set_element(Some(PlacedElement::Terrain(updated)));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Dimensions, LevelMap, TerrainType};
    fn variant(layer: &Layer, x: u32, y: u32) -> u16 {
        let Some(PlacedElement::Terrain(t)) = layer.element_at(x, y) else {
            panic!("expected terrain")
        };
        t.variant
    }
    #[test]
    fn all_orientations_and_neighbor_updates() {
        for mask in 0..16u16 {
            let mut map = LevelMap::new(Dimensions::new(3, 3).unwrap());
            let id = map.active_layer_id();
            for (bit, x, y) in neighbors(1, 1) {
                if mask & bit != 0 {
                    map.place_terrain(id, x, y, TerrainType::Rock).unwrap();
                }
            }
            let version = map.version();
            map.place_terrain(id, 1, 1, TerrainType::Soil).unwrap();
            assert_eq!(map.version(), version + 1);
            assert_eq!(variant(map.active_layer(), 1, 1), mask);
            assert!(
                map.place_terrain(id, 1, 1, TerrainType::Soil)
                    .unwrap()
                    .is_none()
            );
            for (i, (dx, dy)) in DIRECTIONS.into_iter().enumerate() {
                assert_eq!(
                    map.active_layer()
                        .terrain_connections(1, 1)
                        .contains(&(dx, dy)),
                    mask & (1 << i) != 0
                );
                if mask & (1 << i) != 0 {
                    assert_eq!(
                        variant(
                            map.active_layer(),
                            1u32.checked_add_signed(dx).unwrap(),
                            1u32.checked_add_signed(dy).unwrap()
                        ),
                        1 << ((i + 2) % 4)
                    );
                }
            }
            map.erase(id, 1, 1).unwrap();
            for (bit, x, y) in neighbors(1, 1) {
                if mask & bit != 0 {
                    assert_eq!(variant(map.active_layer(), x, y), 0);
                }
            }
        }
    }
    #[test]
    fn corners_ignore_diagonals_and_other_layers() {
        let mut map = LevelMap::new(Dimensions::new(2, 2).unwrap());
        let id = map.active_layer_id();
        let (other, _) = map.add_layer("B", LayerKind::Terrain).unwrap();
        map.place_terrain(id, 0, 0, TerrainType::Rock).unwrap();
        map.place_terrain(id, 1, 1, TerrainType::Rock).unwrap();
        map.place_terrain(other, 0, 1, TerrainType::Rock).unwrap();
        assert_eq!(variant(map.active_layer(), 0, 0), 0);
        map.place_terrain(id, 1, 0, TerrainType::Rock).unwrap();
        assert_eq!(variant(map.active_layer(), 0, 0), 2);
        assert_eq!(variant(map.active_layer(), 1, 0), 12);
        assert_eq!(variant(map.layer(other).unwrap(), 0, 1), 0);
    }
}
