//! `Component`: connected components of foreground (`1`) cells in a `BinaryMask`.

use std::collections::VecDeque;

use crate::mask::BinaryMask;

/// Neighbourhood used when labelling components.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Connectivity {
    /// N, E, S, W.
    Four,
    /// The four main directions and the four diagonals.
    Eight,
}

const FOUR: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
const EIGHT: [(i32, i32); 8] = [
    (0, -1),
    (1, -1),
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
];

impl Connectivity {
    const fn offsets(self) -> &'static [(i32, i32)] {
        match self {
            Self::Four => &FOUR,
            Self::Eight => &EIGHT,
        }
    }
}

/// Connected region of foreground cells; pixels `(x, y)` in row-major order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Component {
    pixels: Vec<(u32, u32)>,
}

impl Component {
    /// Pixels `(x, y)` of the component in row-major order.
    #[must_use]
    pub fn pixels(&self) -> &[(u32, u32)] {
        &self.pixels
    }

    /// Number of pixels in the component.
    #[must_use]
    pub fn len(&self) -> usize {
        self.pixels.len()
    }

    /// Returns `true` for a component without pixels.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.pixels.is_empty()
    }

    /// Inclusive bounding box `(min_x, min_y, max_x, max_y)`; `None` for an empty component.
    #[must_use]
    pub fn bounding_box(&self) -> Option<(u32, u32, u32, u32)> {
        let first = self.pixels.first()?;
        let init = (first.0, first.1, first.0, first.1);
        Some(self.pixels.iter().fold(init, |(x0, y0, x1, y1), &(x, y)| {
            (x0.min(x), y0.min(y), x1.max(x), y1.max(y))
        }))
    }

    /// Whether the component touches the border of a mask with the given dimensions.
    #[must_use]
    pub fn touches_boundary(&self, width: u32, height: u32) -> bool {
        self.pixels
            .iter()
            .any(|&(x, y)| x == 0 || y == 0 || x + 1 == width || y + 1 == height)
    }
}

/// Labels all foreground components iteratively (queue, no recursion).
///
/// Components are ordered by their first pixel in row-major order.
#[must_use]
pub fn label_components(mask: &BinaryMask, connectivity: Connectivity) -> Vec<Component> {
    let (width, height) = (mask.width(), mask.height());
    let row = width as usize;
    let values = mask.values();
    let mut visited = vec![false; values.len()];
    let mut components = Vec::new();
    let mut queue = VecDeque::new();

    for start_y in 0..height {
        for start_x in 0..width {
            let start = start_y as usize * row + start_x as usize;
            if visited[start] || values[start] == 0 {
                continue;
            }
            visited[start] = true;
            queue.push_back((start_x, start_y));
            let mut pixels = Vec::new();
            while let Some((x, y)) = queue.pop_front() {
                pixels.push((x, y));
                for &(dx, dy) in connectivity.offsets() {
                    // Zero padding: neighbours outside the mask are background.
                    let (Some(nx), Some(ny)) = (x.checked_add_signed(dx), y.checked_add_signed(dy))
                    else {
                        continue;
                    };
                    if nx >= width || ny >= height {
                        continue;
                    }
                    let index = ny as usize * row + nx as usize;
                    if values[index] == 1 && !visited[index] {
                        visited[index] = true;
                        queue.push_back((nx, ny));
                    }
                }
            }
            pixels.sort_by_key(|&(x, y)| (y, x));
            components.push(Component { pixels });
        }
    }
    components
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::mask::mask_from_ascii;

    fn mask(ascii: &str) -> BinaryMask {
        mask_from_ascii(ascii).unwrap()
    }

    #[test]
    fn empty_mask_has_no_components() {
        assert!(label_components(&mask("...\n..."), Connectivity::Four).is_empty());
    }

    #[test]
    fn full_mask_is_one_component() {
        let c = label_components(&mask("###\n###"), Connectivity::Four);
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].len(), 6);
        assert!(c[0].touches_boundary(3, 2));
    }

    #[test]
    fn line_and_branch_are_single_components() {
        let line = label_components(&mask(".....\n.###.\n....."), Connectivity::Four);
        assert_eq!(line.len(), 1);
        assert_eq!(line[0].bounding_box(), Some((1, 1, 3, 1)));
        assert!(!line[0].touches_boundary(5, 3));

        let branch = label_components(&mask(".#.\n###\n.#."), Connectivity::Four);
        assert_eq!(branch.len(), 1);
        assert_eq!(branch[0].len(), 5);
    }

    #[test]
    fn loop_is_one_component() {
        let c = label_components(&mask("###\n#.#\n###"), Connectivity::Four);
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].len(), 8);
    }

    #[test]
    fn diagonal_pixels_depend_on_connectivity() {
        let m = mask("#.\n.#");
        assert_eq!(label_components(&m, Connectivity::Four).len(), 2);
        assert_eq!(label_components(&m, Connectivity::Eight).len(), 1);
    }

    #[test]
    fn components_are_ordered_by_first_pixel_row_major() {
        let c = label_components(&mask("..#\n...\n#.#"), Connectivity::Four);
        assert_eq!(c.len(), 3);
        assert_eq!(c[0].pixels(), &[(2, 0)]);
        assert_eq!(c[1].pixels(), &[(0, 2)]);
        assert_eq!(c[2].pixels(), &[(2, 2)]);
    }

    #[test]
    fn boundary_touch_is_reported_per_component() {
        let c = label_components(&mask("#....\n.....\n..#..\n....."), Connectivity::Four);
        assert!(c[0].touches_boundary(5, 4));
        assert!(!c[1].touches_boundary(5, 4));
    }

    proptest! {
        #[test]
        fn components_partition_the_ones_and_are_separated(
            bits in proptest::collection::vec(any::<bool>(), 36)
        ) {
            let data: Vec<u8> = bits.iter().map(|&b| u8::from(b)).collect();
            let mask = BinaryMask::new(6, 6, data).unwrap();
            let comps = label_components(&mask, Connectivity::Four);

            let total: usize = comps.iter().map(Component::len).sum();
            prop_assert_eq!(total, mask.foreground_count());

            let mut owner = [[usize::MAX; 6]; 6];
            for (i, c) in comps.iter().enumerate() {
                for &(x, y) in c.pixels() {
                    prop_assert_eq!(owner[y as usize][x as usize], usize::MAX);
                    owner[y as usize][x as usize] = i;
                }
            }

            // 4-adjacent foreground cells must belong to the same component.
            let columns: Vec<[usize; 6]> = (0..6)
                .map(|x| std::array::from_fn(|y| owner[y][x]))
                .collect();
            for line in owner.iter().chain(columns.iter()) {
                for pair in line.windows(2) {
                    if pair[0] != usize::MAX && pair[1] != usize::MAX {
                        prop_assert_eq!(pair[0], pair[1]);
                    }
                }
            }
        }
    }
}
