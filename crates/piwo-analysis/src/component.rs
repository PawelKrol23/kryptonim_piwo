//! **Component**: spójne składowe wartości 1 w **Binary Mask**.

use std::collections::VecDeque;

use crate::mask::BinaryMask;

/// Sąsiedztwo używane przy wyznaczaniu składowych.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Connectivity {
    /// N, E, S, W.
    Four,
    /// Cztery kierunki główne i cztery przekątne.
    Eight,
}

const FOUR: [(i64, i64); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
const EIGHT: [(i64, i64); 8] = [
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
    fn offsets(self) -> &'static [(i64, i64)] {
        match self {
            Connectivity::Four => &FOUR,
            Connectivity::Eight => &EIGHT,
        }
    }
}

/// Spójny obszar jedynek; piksele `(x, y)` w kolejności wierszowej.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Component {
    pixels: Vec<(u32, u32)>,
}

impl Component {
    pub fn pixels(&self) -> &[(u32, u32)] {
        &self.pixels
    }

    pub fn len(&self) -> usize {
        self.pixels.len()
    }

    pub fn is_empty(&self) -> bool {
        self.pixels.is_empty()
    }

    /// Prostokąt otaczający `(min_x, min_y, max_x, max_y)` włącznie; `None` dla pustej.
    pub fn bounding_box(&self) -> Option<(u32, u32, u32, u32)> {
        let first = self.pixels.first()?;
        let init = (first.0, first.1, first.0, first.1);
        Some(self.pixels.iter().fold(init, |(x0, y0, x1, y1), &(x, y)| {
            (x0.min(x), y0.min(y), x1.max(x), y1.max(y))
        }))
    }

    /// Czy składowa dotyka krawędzi maski o podanych wymiarach.
    pub fn touches_boundary(&self, width: u32, height: u32) -> bool {
        self.pixels
            .iter()
            .any(|&(x, y)| x == 0 || y == 0 || x + 1 == width || y + 1 == height)
    }
}

/// Wyznacza wszystkie składowe jedynek, iteracyjnie (kolejka, bez rekurencji).
/// Składowe są uporządkowane według pierwszego piksela w kolejności wierszowej.
pub fn label_components(mask: &BinaryMask, connectivity: Connectivity) -> Vec<Component> {
    let (w, h) = (i64::from(mask.width()), i64::from(mask.height()));
    let mut visited = vec![false; mask.data().len()];
    let mut components = Vec::new();
    let mut queue = VecDeque::new();

    for sy in 0..h {
        for sx in 0..w {
            let start = (sy * w + sx) as usize;
            if visited[start] || !mask.get(sx, sy) {
                continue;
            }
            visited[start] = true;
            queue.push_back((sx, sy));
            let mut pixels = Vec::new();
            while let Some((x, y)) = queue.pop_front() {
                pixels.push((x as u32, y as u32));
                for &(dx, dy) in connectivity.offsets() {
                    let (nx, ny) = (x + dx, y + dy);
                    if !mask.get(nx, ny) {
                        continue;
                    }
                    let index = (ny * w + nx) as usize;
                    if !visited[index] {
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
    use super::*;
    use crate::testing::mask_from_ascii;
    use proptest::prelude::*;

    #[test]
    fn empty_mask_has_no_components() {
        assert!(label_components(&mask_from_ascii("...\n..."), Connectivity::Four).is_empty());
    }

    #[test]
    fn full_mask_is_one_component() {
        let c = label_components(&mask_from_ascii("###\n###"), Connectivity::Four);
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].len(), 6);
        assert!(c[0].touches_boundary(3, 2));
    }

    #[test]
    fn line_and_branch_are_single_components() {
        let line = label_components(&mask_from_ascii(".....\n.###.\n....."), Connectivity::Four);
        assert_eq!(line.len(), 1);
        assert_eq!(line[0].bounding_box(), Some((1, 1, 3, 1)));
        assert!(!line[0].touches_boundary(5, 3));

        let branch = label_components(&mask_from_ascii(".#.\n###\n.#."), Connectivity::Four);
        assert_eq!(branch.len(), 1);
        assert_eq!(branch[0].len(), 5);
    }

    #[test]
    fn loop_is_one_component() {
        let c = label_components(&mask_from_ascii("###\n#.#\n###"), Connectivity::Four);
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].len(), 8);
    }

    #[test]
    fn diagonal_pixels_depend_on_connectivity() {
        let m = mask_from_ascii("#.\n.#");
        assert_eq!(label_components(&m, Connectivity::Four).len(), 2);
        assert_eq!(label_components(&m, Connectivity::Eight).len(), 1);
    }

    #[test]
    fn components_are_ordered_by_first_pixel_row_major() {
        let m = mask_from_ascii("..#\n...\n#.#");
        let c = label_components(&m, Connectivity::Four);
        assert_eq!(c.len(), 3);
        assert_eq!(c[0].pixels(), &[(2, 0)]);
        assert_eq!(c[1].pixels(), &[(0, 2)]);
        assert_eq!(c[2].pixels(), &[(2, 2)]);
    }

    #[test]
    fn boundary_touch_is_reported_per_component() {
        let m = mask_from_ascii("#....\n.....\n..#..\n.....");
        let c = label_components(&m, Connectivity::Four);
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
            prop_assert_eq!(total, mask.count_ones());

            let mut owner = [[usize::MAX; 6]; 6];
            for (i, c) in comps.iter().enumerate() {
                for &(x, y) in c.pixels() {
                    prop_assert_eq!(owner[y as usize][x as usize], usize::MAX);
                    owner[y as usize][x as usize] = i;
                }
            }
            for y in 0..6usize {
                for x in 0..5usize {
                    let (a, b) = (owner[y][x], owner[y][x + 1]);
                    if a != usize::MAX && b != usize::MAX {
                        prop_assert_eq!(a, b);
                    }
                    let (a, b) = (owner[x][y], owner[x + 1][y]);
                    if a != usize::MAX && b != usize::MAX {
                        prop_assert_eq!(a, b);
                    }
                }
            }
        }
    }
}
