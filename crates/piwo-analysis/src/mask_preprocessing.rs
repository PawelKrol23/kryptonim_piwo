//! `Preprocessing` filters applied to a `BinaryMask` before `Thinning` (`PIWO05`).
//!
//! Every filter reads a square `(2r + 1) x (2r + 1)` window and follows
//! `BoundaryConvention::ZeroPadding`: the mask lies on an infinite plane of `0` background.
//! Opening and closing are evaluated on a canvas extended by `r` cells, so the intermediate
//! dilation is not clipped at the mask edge and `opening(A) <= A <= closing(A)` holds.

use std::sync::atomic::AtomicBool;

use serde::{Deserialize, Serialize};

use crate::error::AnalysisError;
use crate::mask::BinaryMask;
use crate::pipeline::{MaskPreprocessor, check_cancelled};
use crate::thinning::{count_connected_components_8, count_enclosed_holes_4};

/// Smallest supported `MaskFilter` radius (`3 x 3` window).
pub const MIN_FILTER_RADIUS: u32 = 1;

/// Largest supported `MaskFilter` radius (`7 x 7` window).
pub const MAX_FILTER_RADIUS: u32 = 3;

/// Binary filtering operation available in mask `Preprocessing`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MaskFilterKind {
    /// Binary median: a cell becomes `1` when `1` cells form a strict majority of its window.
    Median,
    /// Morphological opening (erosion, then dilation): removes foreground narrower than the window.
    Opening,
    /// Morphological closing (dilation, then erosion): fills background narrower than the window.
    Closing,
}

impl MaskFilterKind {
    /// All filter kinds in a fixed order.
    pub const ALL: [Self; 3] = [Self::Median, Self::Opening, Self::Closing];

    /// Stable identifier used in `AnalysisSettings`, CLI arguments and documentation.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Median => "median",
            Self::Opening => "opening",
            Self::Closing => "closing",
        }
    }

    /// Parses a stable identifier produced by [`MaskFilterKind::name`].
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.name() == name)
    }
}

#[derive(Debug, Clone, Copy, Deserialize)]
struct RawMaskFilter {
    kind: MaskFilterKind,
    radius: u32,
}

/// One validated `Preprocessing` step: a filter kind with a square window radius.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "RawMaskFilter")]
pub struct MaskFilter {
    kind: MaskFilterKind,
    radius: u32,
}

impl MaskFilter {
    /// Creates a filter with `MIN_FILTER_RADIUS <= radius <= MAX_FILTER_RADIUS`.
    pub const fn new(kind: MaskFilterKind, radius: u32) -> Result<Self, AnalysisError> {
        if radius < MIN_FILTER_RADIUS || radius > MAX_FILTER_RADIUS {
            return Err(AnalysisError::InvalidFilterRadius {
                radius,
                min: MIN_FILTER_RADIUS,
                max: MAX_FILTER_RADIUS,
            });
        }
        Ok(Self { kind, radius })
    }

    /// Filter operation.
    #[must_use]
    pub const fn kind(self) -> MaskFilterKind {
        self.kind
    }

    /// Window radius `r`; the window covers `(2r + 1) x (2r + 1)` cells.
    #[must_use]
    pub const fn radius(self) -> u32 {
        self.radius
    }

    /// Side length `2r + 1` of the square window.
    #[must_use]
    pub const fn window_size(self) -> u32 {
        2 * self.radius + 1
    }

    /// Applies the filter to `mask`, keeping its dimensions and `CoordinateTransform`.
    ///
    /// Checks `cancel` once per row of every pass and returns `Err(AnalysisError::Cancelled)`
    /// without a partial result.
    pub fn apply(
        self,
        mask: &BinaryMask,
        cancel: &AtomicBool,
    ) -> Result<BinaryMask, AnalysisError> {
        check_cancelled(cancel)?;
        let radius = self.radius as usize;
        let values = match self.kind {
            MaskFilterKind::Median => {
                let window_cells = self.window_size() * self.window_size();
                Plane::from_mask(mask, 0)
                    .filter_by_count(radius, cancel, |ones| 2 * u32::from(ones) > window_cells)?
                    .values
            }
            MaskFilterKind::Opening => Plane::from_mask(mask, radius)
                .erode(radius, cancel)?
                .dilate(radius, cancel)?
                .crop(radius),
            MaskFilterKind::Closing => Plane::from_mask(mask, radius)
                .dilate(radius, cancel)?
                .erode(radius, cancel)?
                .crop(radius),
        };
        Ok(BinaryMask::new(mask.width(), mask.height(), values)?.with_transform(mask.transform()))
    }
}

impl TryFrom<RawMaskFilter> for MaskFilter {
    type Error = AnalysisError;

    fn try_from(raw: RawMaskFilter) -> Result<Self, Self::Error> {
        Self::new(raw.kind, raw.radius)
    }
}

/// `MaskPreprocessor` applying an ordered list of `MaskFilter` steps (`PIWO05`).
///
/// An empty list disables `Preprocessing`: the mask passes through unchanged and the method
/// is recorded as `"none"`, the same as `NoOpPreprocessor`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MaskFilterPreprocessor {
    steps: Vec<MaskFilter>,
}

impl MaskFilterPreprocessor {
    /// Method identifier recorded in `AnalysisSettings` when at least one step is enabled.
    pub const METHOD_NAME: &'static str = "mask-filters";

    /// Creates a preprocessor applying `steps` in the given order.
    #[must_use]
    pub const fn new(steps: Vec<MaskFilter>) -> Self {
        Self { steps }
    }

    /// Creates a preprocessor with `Preprocessing` disabled.
    #[must_use]
    pub const fn disabled() -> Self {
        Self { steps: Vec::new() }
    }

    /// Ordered filter steps.
    #[must_use]
    pub fn filters(&self) -> &[MaskFilter] {
        &self.steps
    }

    /// Returns `true` when at least one filter step is applied.
    #[must_use]
    pub fn is_enabled(&self) -> bool {
        !self.steps.is_empty()
    }
}

impl MaskPreprocessor for MaskFilterPreprocessor {
    fn name(&self) -> &'static str {
        if self.is_enabled() {
            Self::METHOD_NAME
        } else {
            "none"
        }
    }

    fn steps(&self) -> Vec<MaskFilter> {
        self.steps.clone()
    }

    fn preprocess(
        &self,
        mask: &BinaryMask,
        cancel: &AtomicBool,
    ) -> Result<BinaryMask, AnalysisError> {
        check_cancelled(cancel)?;
        let mut current = mask.clone();
        for step in &self.steps {
            current = step.apply(&current, cancel)?;
        }
        Ok(current)
    }
}

/// Change of a single cell between the mask before and after `Preprocessing`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CellChange {
    /// `1` before, `0` after.
    Removed,
    /// `0` before, `1` after.
    Added,
}

/// Cell-by-cell and topological comparison of a `BinaryMask` before and after `Preprocessing`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreprocessingComparison {
    pub before: BinaryMask,
    pub after: BinaryMask,
    /// Cells changed from `1` to `0`.
    pub removed_cells: usize,
    /// Cells changed from `0` to `1`.
    pub added_cells: usize,
    /// 8-connected foreground components before filtering.
    pub components_before: usize,
    /// 8-connected foreground components after filtering.
    pub components_after: usize,
    /// 4-connected enclosed background holes before filtering.
    pub holes_before: usize,
    /// 4-connected enclosed background holes after filtering.
    pub holes_after: usize,
}

impl PreprocessingComparison {
    /// Compares two masks of equal dimensions.
    pub fn new(before: BinaryMask, after: BinaryMask) -> Result<Self, AnalysisError> {
        if before.width() != after.width() || before.height() != after.height() {
            return Err(AnalysisError::MaskDimensionMismatch {
                expected_width: before.width(),
                expected_height: before.height(),
                actual_width: after.width(),
                actual_height: after.height(),
            });
        }
        let mut removed_cells = 0;
        let mut added_cells = 0;
        for (&old, &new) in before.values().iter().zip(after.values()) {
            match (old, new) {
                (1, 0) => removed_cells += 1,
                (0, 1) => added_cells += 1,
                _ => {}
            }
        }
        Ok(Self {
            removed_cells,
            added_cells,
            components_before: count_connected_components_8(&before),
            components_after: count_connected_components_8(&after),
            holes_before: count_enclosed_holes_4(&before),
            holes_after: count_enclosed_holes_4(&after),
            before,
            after,
        })
    }

    /// Runs `preprocessor` on `before` and compares the result with the input.
    pub fn compute(
        before: &BinaryMask,
        preprocessor: &dyn MaskPreprocessor,
        cancel: &AtomicBool,
    ) -> Result<Self, AnalysisError> {
        let after = preprocessor
            .preprocess(before, cancel)?
            .with_transform(before.transform());
        Self::new(before.clone(), after)
    }

    /// Returns `true` if filtering did not change any cell.
    #[must_use]
    pub const fn is_unchanged(&self) -> bool {
        self.removed_cells == 0 && self.added_cells == 0
    }

    /// Returns `true` if the number of components and enclosed holes did not change.
    ///
    /// A `false` value signals a possible loss of meaningful structure, e.g. a broken
    /// thin connection or a closed narrow gap.
    #[must_use]
    pub const fn preserves_topology(&self) -> bool {
        self.components_before == self.components_after && self.holes_before == self.holes_after
    }

    /// Changed cells as `(x, y, change)` in row-major order, in mask coordinates.
    #[must_use]
    pub fn changed_cells(&self) -> Vec<(u32, u32, CellChange)> {
        let width = self.before.width() as usize;
        self.before
            .values()
            .iter()
            .zip(self.after.values())
            .enumerate()
            .filter_map(|(idx, (&old, &new))| {
                let change = match (old, new) {
                    (1, 0) => CellChange::Removed,
                    (0, 1) => CellChange::Added,
                    _ => return None,
                };
                let x = u32::try_from(idx % width).ok()?;
                let y = u32::try_from(idx / width).ok()?;
                Some((x, y, change))
            })
            .collect()
    }

    /// Formats the difference as ASCII: `#` kept `1`, `.` kept `0`, `-` removed, `+` added.
    #[must_use]
    pub fn to_diff_ascii(&self) -> String {
        let width = self.before.width() as usize;
        let mut out =
            String::with_capacity(self.before.values().len() + self.before.height() as usize);
        for (idx, (&old, &new)) in self
            .before
            .values()
            .iter()
            .zip(self.after.values())
            .enumerate()
        {
            if idx > 0 && idx % width == 0 {
                out.push('\n');
            }
            out.push(match (old, new) {
                (1, 1) => '#',
                (1, _) => '-',
                (_, 1) => '+',
                _ => '.',
            });
        }
        out
    }
}

/// Row-major `0`/`1` buffer with an outer margin of background cells.
struct Plane {
    width: usize,
    height: usize,
    values: Vec<u8>,
}

impl Plane {
    /// Copies `mask` into a plane extended by `margin` background cells on every side.
    fn from_mask(mask: &BinaryMask, margin: usize) -> Self {
        let inner_width = mask.width() as usize;
        let width = inner_width + 2 * margin;
        let height = mask.height() as usize + 2 * margin;
        let mut values = vec![0; width * height];
        for (row_idx, row) in mask.values().chunks(inner_width).enumerate() {
            let start = (row_idx + margin) * width + margin;
            values[start..start + inner_width].copy_from_slice(row);
        }
        Self {
            width,
            height,
            values,
        }
    }

    /// Erosion with a square window: a cell stays `1` only if its whole window is `1`.
    fn erode(self, radius: usize, cancel: &AtomicBool) -> Result<Self, AnalysisError> {
        let window_cells = (2 * radius + 1) * (2 * radius + 1);
        self.filter_by_count(radius, cancel, |ones| usize::from(ones) == window_cells)
    }

    /// Dilation with a square window: a cell becomes `1` if any cell of its window is `1`.
    fn dilate(self, radius: usize, cancel: &AtomicBool) -> Result<Self, AnalysisError> {
        self.filter_by_count(radius, cancel, |ones| ones > 0)
    }

    /// Replaces every cell with `keep(ones)`, where `ones` counts `1` cells in its window.
    /// Cells outside the plane count as `0`.
    fn filter_by_count(
        &self,
        radius: usize,
        cancel: &AtomicBool,
        keep: impl Fn(u8) -> bool,
    ) -> Result<Self, AnalysisError> {
        let counts = self.window_counts(radius, cancel)?;
        Ok(Self {
            width: self.width,
            height: self.height,
            values: counts
                .into_iter()
                .map(|ones| u8::from(keep(ones)))
                .collect(),
        })
    }

    /// Counts `1` cells in every `(2r + 1) x (2r + 1)` window with two separable sliding passes.
    /// The largest count is `(2 * MAX_FILTER_RADIUS + 1)^2 = 49`, so it fits in `u8`.
    fn window_counts(&self, radius: usize, cancel: &AtomicBool) -> Result<Vec<u8>, AnalysisError> {
        let (w, h) = (self.width, self.height);

        let mut horizontal = vec![0u8; w * h];
        for y in 0..h {
            check_cancelled(cancel)?;
            let row = &self.values[y * w..(y + 1) * w];
            let mut sum: u8 = row[..=radius.min(w - 1)].iter().sum();
            for x in 0..w {
                horizontal[y * w + x] = sum;
                if x >= radius {
                    sum -= row[x - radius];
                }
                if x + radius + 1 < w {
                    sum += row[x + radius + 1];
                }
            }
        }

        let mut counts = vec![0u8; w * h];
        let mut column_sums = vec![0u8; w];
        for row in horizontal.chunks(w).take(radius.min(h - 1) + 1) {
            for (sum, &value) in column_sums.iter_mut().zip(row) {
                *sum += value;
            }
        }
        for y in 0..h {
            check_cancelled(cancel)?;
            counts[y * w..(y + 1) * w].copy_from_slice(&column_sums);
            if y >= radius {
                let leaving = &horizontal[(y - radius) * w..(y - radius + 1) * w];
                for (sum, &value) in column_sums.iter_mut().zip(leaving) {
                    *sum -= value;
                }
            }
            if y + radius + 1 < h {
                let entering = &horizontal[(y + radius + 1) * w..(y + radius + 2) * w];
                for (sum, &value) in column_sums.iter_mut().zip(entering) {
                    *sum += value;
                }
            }
        }
        Ok(counts)
    }

    /// Removes the outer `margin` and returns the inner row-major values.
    fn crop(self, margin: usize) -> Vec<u8> {
        let inner_width = self.width - 2 * margin;
        let inner_height = self.height - 2 * margin;
        let mut values = Vec::with_capacity(inner_width * inner_height);
        for y in margin..margin + inner_height {
            let start = y * self.width + margin;
            values.extend_from_slice(&self.values[start..start + inner_width]);
        }
        values
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicBool;

    use proptest::prelude::*;

    use super::*;
    use crate::mask::mask_from_ascii;

    fn filter(kind: MaskFilterKind, radius: u32) -> MaskFilter {
        MaskFilter::new(kind, radius).unwrap()
    }

    fn apply_ascii(kind: MaskFilterKind, radius: u32, ascii: &str) -> String {
        let mask = mask_from_ascii(ascii).unwrap();
        filter(kind, radius)
            .apply(&mask, &AtomicBool::new(false))
            .unwrap()
            .to_ascii()
    }

    fn ascii(raw: &str) -> String {
        mask_from_ascii(raw).unwrap().to_ascii()
    }

    /// Expected `r = 1` results of median, opening and closing for one input mask.
    struct Case {
        name: &'static str,
        input: &'static str,
        median: &'static str,
        opening: &'static str,
        closing: &'static str,
    }

    const EMPTY: &str = "
        .....
        .....
        .....
    ";

    const FULL: &str = "
        #####
        #####
        #####
        #####
    ";

    const LINE: &str = "
        .......
        .......
        .#####.
        .......
        .......
    ";

    const BRANCH: &str = "
        .......
        .#####.
        ...#...
        ...#...
        .......
    ";

    const LOOP: &str = "
        .......
        .#####.
        .#...#.
        .#...#.
        .#...#.
        .#####.
        .......
    ";

    const WALL_AT_TOP_EDGE: &str = "
        #######
        #######
        #######
        .......
        .......
    ";

    fn cases() -> [Case; 6] {
        [
            Case {
                name: "empty",
                input: EMPTY,
                median: EMPTY,
                opening: EMPTY,
                closing: EMPTY,
            },
            Case {
                // ZeroPadding: the mask corners are convex corners, so the median cuts them.
                name: "full",
                input: FULL,
                median: "
                    .###.
                    #####
                    #####
                    .###.
                ",
                opening: FULL,
                closing: FULL,
            },
            Case {
                name: "line",
                input: LINE,
                median: EMPTY_7X5,
                opening: EMPTY_7X5,
                closing: LINE,
            },
            Case {
                // The median keeps the three cells under the junction that have 5 of 9 `1`s.
                name: "branch",
                input: BRANCH,
                median: "
                    .......
                    .......
                    ..###..
                    .......
                    .......
                ",
                opening: EMPTY_7X5,
                closing: BRANCH,
            },
            Case {
                // Only the inner corners of the room see 5 of 9 `1`s; the 1px loop disappears.
                name: "loop",
                input: LOOP,
                median: "
                    .......
                    .......
                    ..#.#..
                    .......
                    ..#.#..
                    .......
                    .......
                ",
                opening: "
                    .......
                    .......
                    .......
                    .......
                    .......
                    .......
                    .......
                ",
                closing: LOOP,
            },
            Case {
                // Opening and closing restore a 3-cell wall touching the edge exactly; the
                // median cuts its two convex corners at the edge (ZeroPadding).
                name: "wall at top edge",
                input: WALL_AT_TOP_EDGE,
                median: "
                    .#####.
                    #######
                    .#####.
                    .......
                    .......
                ",
                opening: WALL_AT_TOP_EDGE,
                closing: WALL_AT_TOP_EDGE,
            },
        ]
    }

    const EMPTY_7X5: &str = "
        .......
        .......
        .......
        .......
        .......
    ";

    #[test]
    fn filters_reference_masks_with_explicit_expected_results() {
        for case in cases() {
            for (kind, expected) in [
                (MaskFilterKind::Median, case.median),
                (MaskFilterKind::Opening, case.opening),
                (MaskFilterKind::Closing, case.closing),
            ] {
                assert_eq!(
                    apply_ascii(kind, 1, case.input),
                    ascii(expected),
                    "case '{}', filter {}",
                    case.name,
                    kind.name()
                );
            }
        }
    }

    #[test]
    fn median_removes_salt_and_pepper_noise_and_rounds_corners() {
        let noisy = "
            ...........
            .#.........
            ...#####...
            ...#####...
            ...##.##...
            ...#####...
            ...#####..#
            ...........
            #..........
        ";
        let expected = "
            ...........
            ...........
            ....###....
            ...#####...
            ...#####...
            ...#####...
            ....###....
            ...........
            ...........
        ";
        assert_eq!(
            apply_ascii(MaskFilterKind::Median, 1, noisy),
            ascii(expected)
        );
    }

    #[test]
    fn opening_removes_spur_of_thick_wall() {
        let with_spur = "
            ..........
            .#######..
            .########.
            .#######..
            ..........
        ";
        let expected = "
            ..........
            .#######..
            .#######..
            .#######..
            ..........
        ";
        assert_eq!(
            apply_ascii(MaskFilterKind::Opening, 1, with_spur),
            ascii(expected)
        );
    }

    #[test]
    fn median_and_opening_break_thin_connection_between_rooms() {
        let connected = "
            ...........
            .###...###.
            .#########.
            .###...###.
            ...........
        ";
        assert_eq!(
            apply_ascii(MaskFilterKind::Opening, 1, connected),
            ascii(
                "
                ...........
                .###...###.
                .###...###.
                .###...###.
                ...........
                "
            )
        );
        assert_eq!(
            apply_ascii(MaskFilterKind::Median, 1, connected),
            ascii(
                "
                ...........
                ..##...##..
                .####.####.
                ..##...##..
                ...........
                "
            )
        );
        assert_eq!(
            apply_ascii(MaskFilterKind::Closing, 1, connected),
            ascii(connected)
        );
    }

    #[test]
    fn closing_merges_walls_separated_by_one_cell_gap() {
        let separated = "
            .........
            .###.###.
            .###.###.
            .###.###.
            .........
        ";
        let expected = "
            .........
            .#######.
            .#######.
            .#######.
            .........
        ";
        assert_eq!(
            apply_ascii(MaskFilterKind::Closing, 1, separated),
            ascii(expected)
        );
    }

    #[test]
    fn closing_with_radius_two_fills_three_cell_room() {
        let expected = "
            .......
            .#####.
            .#####.
            .#####.
            .#####.
            .#####.
            .......
        ";
        assert_eq!(
            apply_ascii(MaskFilterKind::Closing, 2, LOOP),
            ascii(expected)
        );
    }

    #[test]
    fn validates_radius_range() {
        for kind in MaskFilterKind::ALL {
            assert_eq!(
                MaskFilter::new(kind, 0),
                Err(AnalysisError::InvalidFilterRadius {
                    radius: 0,
                    min: 1,
                    max: 3
                })
            );
            assert!(MaskFilter::new(kind, 4).is_err());
            assert_eq!(filter(kind, 3).window_size(), 7);
        }
    }

    #[test]
    fn kind_names_round_trip() {
        for kind in MaskFilterKind::ALL {
            assert_eq!(MaskFilterKind::from_name(kind.name()), Some(kind));
        }
        assert_eq!(MaskFilterKind::from_name("blur"), None);
    }

    #[test]
    fn filter_keeps_transform_and_dimensions_on_masks_smaller_than_window() {
        let transform = crate::mask::CoordinateTransform::new(4, 2, 1).unwrap();
        let mask = mask_from_ascii("#").unwrap().with_transform(transform);
        for kind in MaskFilterKind::ALL {
            let out = filter(kind, 3)
                .apply(&mask, &AtomicBool::new(false))
                .unwrap();
            assert_eq!((out.width(), out.height()), (1, 1));
            assert_eq!(out.transform(), transform);
        }
    }

    #[test]
    fn disabled_preprocessor_is_identity_named_none() {
        let mask = mask_from_ascii(LOOP).unwrap();
        let disabled = MaskFilterPreprocessor::disabled();
        assert!(!disabled.is_enabled());
        assert_eq!(disabled.name(), "none");
        assert!(disabled.steps().is_empty());
        assert_eq!(
            disabled.preprocess(&mask, &AtomicBool::new(false)).unwrap(),
            mask
        );
    }

    #[test]
    fn applies_steps_in_order() {
        // Closing first fills the pinhole, so the following opening keeps the block and only
        // removes the isolated cell. Opening first erodes the punctured block away entirely.
        let noisy = "
            .........
            .#.......
            ...#####.
            ...#####.
            ...##.##.
            ...#####.
            ...#####.
            .........
        ";
        let clean_block = "
            .........
            .........
            ...#####.
            ...#####.
            ...#####.
            ...#####.
            ...#####.
            .........
        ";
        let mask = mask_from_ascii(noisy).unwrap();
        let cancel = AtomicBool::new(false);
        let close_open = MaskFilterPreprocessor::new(vec![
            filter(MaskFilterKind::Closing, 1),
            filter(MaskFilterKind::Opening, 1),
        ]);
        assert_eq!(close_open.name(), MaskFilterPreprocessor::METHOD_NAME);
        assert_eq!(
            close_open.preprocess(&mask, &cancel).unwrap().to_ascii(),
            ascii(clean_block)
        );

        let open_close = MaskFilterPreprocessor::new(vec![
            filter(MaskFilterKind::Opening, 1),
            filter(MaskFilterKind::Closing, 1),
        ]);
        assert!(
            open_close
                .preprocess(&mask, &cancel)
                .unwrap()
                .is_empty_foreground()
        );
    }

    #[test]
    fn respects_cancellation_without_partial_result() {
        let mask = mask_from_ascii(FULL).unwrap();
        let cancel = AtomicBool::new(true);
        for kind in MaskFilterKind::ALL {
            assert_eq!(
                filter(kind, 1).apply(&mask, &cancel),
                Err(AnalysisError::Cancelled)
            );
        }
        let preprocessor = MaskFilterPreprocessor::new(vec![filter(MaskFilterKind::Median, 1)]);
        assert_eq!(
            preprocessor.preprocess(&mask, &cancel),
            Err(AnalysisError::Cancelled)
        );
    }

    #[test]
    fn comparison_reports_broken_connection() {
        let connected = mask_from_ascii(
            "
            ...........
            .###...###.
            .#########.
            .###...###.
            ...........
            ",
        )
        .unwrap();
        let preprocessor = MaskFilterPreprocessor::new(vec![filter(MaskFilterKind::Opening, 1)]);
        let comparison =
            PreprocessingComparison::compute(&connected, &preprocessor, &AtomicBool::new(false))
                .unwrap();

        assert_eq!(comparison.removed_cells, 3);
        assert_eq!(comparison.added_cells, 0);
        assert_eq!(comparison.components_before, 1);
        assert_eq!(comparison.components_after, 2);
        assert!(!comparison.preserves_topology());
        assert!(!comparison.is_unchanged());
        assert_eq!(
            comparison.changed_cells(),
            vec![
                (4, 2, CellChange::Removed),
                (5, 2, CellChange::Removed),
                (6, 2, CellChange::Removed),
            ]
        );
        assert_eq!(
            comparison.to_diff_ascii(),
            "...........\n.###...###.\n.###---###.\n.###...###.\n..........."
        );
    }

    #[test]
    fn comparison_reports_filled_hole_and_rejects_dimension_mismatch() {
        let room = mask_from_ascii(LOOP).unwrap();
        let preprocessor = MaskFilterPreprocessor::new(vec![filter(MaskFilterKind::Closing, 2)]);
        let comparison =
            PreprocessingComparison::compute(&room, &preprocessor, &AtomicBool::new(false))
                .unwrap();
        assert_eq!(comparison.added_cells, 9);
        assert_eq!((comparison.holes_before, comparison.holes_after), (1, 0));
        assert!(!comparison.preserves_topology());

        assert_eq!(
            PreprocessingComparison::new(room, BinaryMask::zeros(3, 3).unwrap()),
            Err(AnalysisError::MaskDimensionMismatch {
                expected_width: 7,
                expected_height: 7,
                actual_width: 3,
                actual_height: 3,
            })
        );
    }

    fn arbitrary_mask() -> impl Strategy<Value = BinaryMask> {
        (1u32..=10, 1u32..=10).prop_flat_map(|(width, height)| {
            proptest::collection::vec(0u8..=1, (width * height) as usize)
                .prop_map(move |values| BinaryMask::new(width, height, values).unwrap())
        })
    }

    fn is_subset(inner: &BinaryMask, outer: &BinaryMask) -> bool {
        inner
            .values()
            .iter()
            .zip(outer.values())
            .all(|(&a, &b)| a <= b)
    }

    proptest! {
        #[test]
        fn opening_and_closing_bound_the_mask_and_are_idempotent(
            mask in arbitrary_mask(),
            radius in MIN_FILTER_RADIUS..=MAX_FILTER_RADIUS,
        ) {
            let cancel = AtomicBool::new(false);
            let opening = filter(MaskFilterKind::Opening, radius);
            let closing = filter(MaskFilterKind::Closing, radius);
            let opened = opening.apply(&mask, &cancel).unwrap();
            let closed = closing.apply(&mask, &cancel).unwrap();

            prop_assert!(is_subset(&opened, &mask));
            prop_assert!(is_subset(&mask, &closed));
            prop_assert_eq!(opening.apply(&opened, &cancel).unwrap(), opened);
            prop_assert_eq!(closing.apply(&closed, &cancel).unwrap(), closed);
        }

        #[test]
        fn median_matches_direct_window_count(
            mask in arbitrary_mask(),
            radius in MIN_FILTER_RADIUS..=MAX_FILTER_RADIUS,
        ) {
            let out = filter(MaskFilterKind::Median, radius)
                .apply(&mask, &AtomicBool::new(false))
                .unwrap();
            let r = i32::try_from(radius).unwrap();
            let window_cells = (2 * r + 1) * (2 * r + 1);
            for y in 0..mask.height() {
                for x in 0..mask.width() {
                    let (cx, cy) = (i32::try_from(x).unwrap(), i32::try_from(y).unwrap());
                    let mut ones = 0;
                    for dy in -r..=r {
                        for dx in -r..=r {
                            ones += i32::from(mask.get_zero_padded(cx + dx, cy + dy));
                        }
                    }
                    prop_assert_eq!(out.get(x, y).unwrap(), u8::from(2 * ones > window_cells));
                }
            }
        }
    }
}
