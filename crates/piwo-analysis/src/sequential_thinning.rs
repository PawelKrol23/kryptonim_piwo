//! Sequential simple-point `Thinning` (`SequentialThinning`, `PIWO15`).
//!
//! The second thinning method next to the parallel `GuoHallThinning`: border pixels are
//! removed one at a time, each time on the current mask, as long as they are simple points
//! that are not endpoints.

use std::sync::atomic::AtomicBool;

use crate::error::AnalysisError;
use crate::mask::BinaryMask;
use crate::pipeline::{ThinningMethod, check_cancelled};
use crate::skeleton::Skeleton;

/// Sequential directional thinning by deleting simple points.
///
/// Each iteration runs four directional passes (north, south, east, west border). A pass
/// first collects the foreground pixels whose 4-neighbour in that direction is background
/// and then visits them in row-major order. A visited pixel is deleted at once, on the
/// current mask, when it is a simple point for both 8- and 4-connectivity (Yokoi et al.
/// connectivity numbers `N8 == 1` and `N4 == 1`) and has at least two 8-neighbours. The
/// 4-connectivity check keeps corners and junction centres of lines that are already one
/// pixel wide. Iterations stop when a full iteration deletes
/// nothing, so `thin(thin(x)) == thin(x)`.
///
/// Deleting only simple points one at a time preserves the number of 8-connected foreground
/// components and 4-connected background holes; keeping pixels with a single neighbour
/// keeps branch ends. Sources: A. Rosenfeld, A. C. Kak, *Digital Picture Processing*, vol. 2,
/// 2nd ed., Academic Press, 1982, ch. 11 (sequential thinning); S. Yokoi, J. Toriwaki,
/// T. Fukumura, "An analysis of topological properties of digitized binary pictures using
/// local features", *Computer Graphics and Image Processing* 4(1), 1975, pp. 63–73.
#[derive(Debug, Clone, Copy, Default)]
pub struct SequentialThinning;

impl SequentialThinning {
    /// Identifier recorded in `AnalysisSettings::thinning_method`.
    pub const METHOD_NAME: &'static str = "sequential";

    /// Creates a new `SequentialThinning` instance.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

/// Border direction of one pass: the 4-neighbour that must be background.
#[derive(Debug, Clone, Copy)]
enum Border {
    North,
    South,
    East,
    West,
}

impl Border {
    const ALL: [Self; 4] = [Self::North, Self::South, Self::East, Self::West];

    const fn offset(self) -> (i64, i64) {
        match self {
            Self::North => (0, -1),
            Self::South => (0, 1),
            Self::East => (1, 0),
            Self::West => (-1, 0),
        }
    }
}

impl ThinningMethod for SequentialThinning {
    fn name(&self) -> &'static str {
        Self::METHOD_NAME
    }

    fn thin(&self, mask: &BinaryMask, cancel: &AtomicBool) -> Result<Skeleton, AnalysisError> {
        check_cancelled(cancel)?;
        let width = mask.width();
        let height = mask.height();
        let mut grid = Grid {
            width,
            height,
            values: mask.values().iter().map(|&v| v != 0).collect(),
        };

        let mut candidates = Vec::new();
        loop {
            let mut removed_any = false;
            for border in Border::ALL {
                check_cancelled(cancel)?;
                let (dx, dy) = border.offset();
                candidates.clear();
                for y in 0..height {
                    for x in 0..width {
                        let (cx, cy) = (i64::from(x), i64::from(y));
                        if grid.at(cx, cy) && !grid.at(cx + dx, cy + dy) {
                            candidates.push((cx, cy));
                        }
                    }
                }
                for &(cx, cy) in &candidates {
                    if grid.is_deletable(cx, cy) {
                        grid.clear(cx, cy);
                        removed_any = true;
                    }
                }
            }
            if !removed_any {
                break;
            }
        }

        let values = grid.values.iter().map(|&v| u8::from(v)).collect();
        let thinned = BinaryMask::new(width, height, values)?.with_transform(mask.transform());
        Ok(Skeleton::from_mask(thinned))
    }
}

/// Working copy of the mask with zero padding outside its bounds.
struct Grid {
    width: u32,
    height: u32,
    values: Vec<bool>,
}

impl Grid {
    fn index(&self, x: i64, y: i64) -> Option<usize> {
        (x >= 0 && y >= 0 && x < i64::from(self.width) && y < i64::from(self.height))
            .then(|| y as usize * self.width as usize + x as usize)
    }

    fn at(&self, x: i64, y: i64) -> bool {
        self.index(x, y).is_some_and(|i| self.values[i])
    }

    fn clear(&mut self, x: i64, y: i64) {
        if let Some(i) = self.index(x, y) {
            self.values[i] = false;
        }
    }

    /// Clockwise 8-neighbours starting from east: `x1 = E, x2 = NE, x3 = N, …, x8 = SE`.
    fn neighbours(&self, x: i64, y: i64) -> [bool; 8] {
        [
            self.at(x + 1, y),
            self.at(x + 1, y - 1),
            self.at(x, y - 1),
            self.at(x - 1, y - 1),
            self.at(x - 1, y),
            self.at(x - 1, y + 1),
            self.at(x, y + 1),
            self.at(x + 1, y + 1),
        ]
    }

    /// A pixel may go when it is simple for both 8- and 4-connectivity and is not an
    /// endpoint or isolated pixel. The 4-connectivity check keeps corners and junctions of
    /// lines that are already one pixel wide.
    fn is_deletable(&self, x: i64, y: i64) -> bool {
        if !self.at(x, y) {
            return false;
        }
        let n = self.neighbours(x, y);
        let count = n.iter().filter(|&&v| v).count();
        count >= 2 && yokoi_connectivity_8(&n) == 1 && yokoi_connectivity_4(&n) == 1
    }
}

/// Yokoi 8-connectivity number of the centre pixel:
/// `sum over k in {1, 3, 5, 7} of (x̄k − x̄k · x̄k+1 · x̄k+2)` with `x̄ = 1 − x`, indices
/// modulo 8. The pixel is a simple point for 8-connected foreground iff the number is `1`.
fn yokoi_connectivity_8(n: &[bool; 8]) -> u8 {
    let inv = |k: usize| u8::from(!n[k % 8]);
    [0usize, 2, 4, 6]
        .into_iter()
        .map(|k| inv(k) - inv(k) * inv(k + 1) * inv(k + 2))
        .sum()
}

/// Yokoi 4-connectivity number of the centre pixel:
/// `sum over k in {1, 3, 5, 7} of (xk − xk · xk+1 · xk+2)`, indices modulo 8.
fn yokoi_connectivity_4(n: &[bool; 8]) -> u8 {
    let x = |k: usize| u8::from(n[k % 8]);
    [0usize, 2, 4, 6]
        .into_iter()
        .map(|k| x(k) - x(k) * x(k + 1) * x(k + 2))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mask::mask_from_ascii;

    fn thin_ascii(ascii: &str) -> String {
        let mask = mask_from_ascii(ascii).unwrap();
        SequentialThinning::new()
            .thin(&mask, &AtomicBool::new(false))
            .unwrap()
            .to_ascii()
    }

    #[test]
    fn yokoi_number_identifies_simple_points() {
        // Endpoint: one neighbour to the east.
        assert_eq!(
            yokoi_connectivity_8(&[true, false, false, false, false, false, false, false]),
            1
        );
        // Bridge between east and west neighbours.
        assert_eq!(
            yokoi_connectivity_8(&[true, false, false, false, true, false, false, false]),
            2
        );
        // Interior pixel.
        assert_eq!(yokoi_connectivity_8(&[true; 8]), 0);
        // Isolated pixel.
        assert_eq!(yokoi_connectivity_8(&[false; 8]), 0);
    }

    #[test]
    fn thick_line_becomes_its_middle_row() {
        let out = thin_ascii(
            "
            .......
            .#####.
            .#####.
            .#####.
            .......
            ",
        );
        assert_eq!(out.lines().filter(|l| l.contains('#')).count(), 1, "{out}");
    }

    #[test]
    fn cancellation_returns_error() {
        let mask = BinaryMask::ones(4, 4).unwrap();
        let cancel = AtomicBool::new(true);
        assert_eq!(
            SequentialThinning::new().thin(&mask, &cancel),
            Err(AnalysisError::Cancelled)
        );
    }
}
