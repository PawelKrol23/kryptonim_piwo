//! Parallel 8-connected `Thinning` (`GuoHallThinning`) and topological component counting (`PIWO06`).

use std::sync::atomic::AtomicBool;

use crate::error::AnalysisError;
use crate::mask::BinaryMask;
use crate::pipeline::{ThinningMethod, check_cancelled};
use crate::skeleton::Skeleton;

/// Parallel two-subiteration 8-connected thinning method by Z. Guo and R. W. Hall (1989),
/// Algorithm A1 (*Communications of the ACM*, 32(3), 359–373).
///
/// Produces a 1-pixel-wide 8-connected `Skeleton` under `BoundaryConvention::ZeroPadding`,
/// preserving 8-connected foreground components (including `2x2` blocks) and 4-connected
/// background holes.
#[derive(Debug, Clone, Copy, Default)]
pub struct GuoHallThinning;

impl GuoHallThinning {
    /// Identifier recorded in `AnalysisSettings::thinning_method`.
    pub const METHOD_NAME: &'static str = "guo-hall";

    /// Creates a new `GuoHallThinning` instance.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SubIteration {
    Odd,
    Even,
}

impl ThinningMethod for GuoHallThinning {
    fn name(&self) -> &'static str {
        Self::METHOD_NAME
    }

    fn thin(&self, mask: &BinaryMask, cancel: &AtomicBool) -> Result<Skeleton, AnalysisError> {
        check_cancelled(cancel)?;

        let width = mask.width();
        let height = mask.height();
        let mut current = mask.values().to_vec();
        let mut to_clear: Vec<usize> = Vec::new();

        // Fast exit for empty masks (all 0s)
        if current.iter().all(|&v| v == 0) {
            let out = BinaryMask::new(width, height, current)?.with_transform(mask.transform());
            return Ok(Skeleton::from_mask(out));
        }

        loop {
            check_cancelled(cancel)?;
            let removed_odd = run_sub_iteration(
                &mut current,
                width,
                height,
                SubIteration::Odd,
                &mut to_clear,
            );

            check_cancelled(cancel)?;
            let removed_even = run_sub_iteration(
                &mut current,
                width,
                height,
                SubIteration::Even,
                &mut to_clear,
            );

            if !removed_odd && !removed_even {
                break;
            }
        }

        let thinned_mask =
            BinaryMask::new(width, height, current)?.with_transform(mask.transform());
        Ok(Skeleton::from_mask(thinned_mask))
    }
}

fn run_sub_iteration(
    buffer: &mut [u8],
    width: u32,
    height: u32,
    phase: SubIteration,
    to_clear: &mut Vec<usize>,
) -> bool {
    to_clear.clear();
    let w = width as usize;

    for y in 0..height {
        let row_offset = (y as usize) * w;
        for x in 0..width {
            let idx = row_offset + (x as usize);
            if buffer[idx] == 0 {
                continue;
            }
            if is_deletable_guo_hall(buffer, width, height, x, y, phase) {
                to_clear.push(idx);
            }
        }
    }

    if to_clear.is_empty() {
        return false;
    }

    for &idx in to_clear.iter() {
        buffer[idx] = 0;
    }
    true
}

fn is_deletable_guo_hall(
    buffer: &[u8],
    width: u32,
    height: u32,
    x: u32,
    y: u32,
    phase: SubIteration,
) -> bool {
    let cx = x as i64;
    let cy = y as i64;

    // Clockwise 8-neighbors starting from North (P1..P8), zero-padded outside mask bounds.
    let p1 = read_padded_bool(buffer, width, height, cx, cy - 1); // N
    let p2 = read_padded_bool(buffer, width, height, cx + 1, cy - 1); // NE
    let p3 = read_padded_bool(buffer, width, height, cx + 1, cy); // E
    let p4 = read_padded_bool(buffer, width, height, cx + 1, cy + 1); // SE
    let p5 = read_padded_bool(buffer, width, height, cx, cy + 1); // S
    let p6 = read_padded_bool(buffer, width, height, cx - 1, cy + 1); // SW
    let p7 = read_padded_bool(buffer, width, height, cx - 1, cy); // W
    let p8 = read_padded_bool(buffer, width, height, cx - 1, cy - 1); // NW

    // Condition 1: 8-connectivity count C(p) == 1
    let c = u8::from(!p1 && (p2 || p3))
        + u8::from(!p3 && (p4 || p5))
        + u8::from(!p5 && (p6 || p7))
        + u8::from(!p7 && (p8 || p1));
    if c != 1 {
        return false;
    }

    // Condition 2: 2 <= min(N1(p), N2(p)) <= 3 (protects endpoints and interior pixels)
    let n1 = u8::from(p8 || p1) + u8::from(p2 || p3) + u8::from(p4 || p5) + u8::from(p6 || p7);
    let n2 = u8::from(p1 || p2) + u8::from(p3 || p4) + u8::from(p5 || p6) + u8::from(p7 || p8);
    let n = n1.min(n2);
    if !(2..=3).contains(&n) {
        return false;
    }

    // Condition 3: directional contour condition per sub-iteration
    match phase {
        SubIteration::Odd => !((p1 || p2 || !p4) && p3),
        SubIteration::Even => !((p5 || p6 || !p8) && p7),
    }
}

#[inline]
fn read_padded_bool(buffer: &[u8], width: u32, height: u32, x: i64, y: i64) -> bool {
    if x < 0 || y < 0 || x >= i64::from(width) || y >= i64::from(height) {
        return false;
    }
    let idx = (y as usize) * (width as usize) + (x as usize);
    buffer[idx] != 0
}

/// Counts 8-connected foreground (`1`) components in `mask` iteratively without recursion.
#[must_use]
pub fn count_connected_components_8(mask: &BinaryMask) -> usize {
    let w = mask.width() as usize;
    let h = mask.height() as usize;
    let values = mask.values();
    let mut visited = vec![false; values.len()];
    let mut stack: Vec<(usize, usize)> = Vec::new();
    let mut components = 0usize;

    for start_y in 0..h {
        for start_x in 0..w {
            let start_idx = start_y * w + start_x;
            if values[start_idx] == 0 || visited[start_idx] {
                continue;
            }

            components += 1;
            visited[start_idx] = true;
            stack.push((start_x, start_y));

            while let Some((cx, cy)) = stack.pop() {
                let min_y = cy.saturating_sub(1);
                let max_y = (cy + 1).min(h - 1);
                let min_x = cx.saturating_sub(1);
                let max_x = (cx + 1).min(w - 1);

                for ny in min_y..=max_y {
                    for nx in min_x..=max_x {
                        let nidx = ny * w + nx;
                        if values[nidx] != 0 && !visited[nidx] {
                            visited[nidx] = true;
                            stack.push((nx, ny));
                        }
                    }
                }
            }
        }
    }

    components
}

/// Counts 4-connected background (`0`) holes enclosed by foreground (`1`) pixels under `ZeroPadding`.
///
/// Uses a 1-cell zero-padded outer frame so the exterior background always forms exactly one
/// component; any additional 4-connected `0` component is an enclosed hole.
#[must_use]
pub fn count_enclosed_holes_4(mask: &BinaryMask) -> usize {
    let inner_w = mask.width() as usize;
    let inner_h = mask.height() as usize;
    let padded_w = inner_w + 2;
    let padded_h = inner_h + 2;
    let total = padded_w * padded_h;

    let mut is_foreground = vec![false; total];
    let values = mask.values();
    for y in 0..inner_h {
        for x in 0..inner_w {
            if values[y * inner_w + x] != 0 {
                is_foreground[(y + 1) * padded_w + (x + 1)] = true;
            }
        }
    }

    let mut visited = vec![false; total];
    let mut stack: Vec<(usize, usize)> = Vec::new();
    let mut bg_components = 0usize;

    for sy in 0..padded_h {
        for sx in 0..padded_w {
            let sidx = sy * padded_w + sx;
            if is_foreground[sidx] || visited[sidx] {
                continue;
            }

            bg_components += 1;
            visited[sidx] = true;
            stack.push((sx, sy));

            while let Some((cx, cy)) = stack.pop() {
                let neighbors = [
                    (cx, cy.wrapping_sub(1)),
                    (cx + 1, cy),
                    (cx, cy + 1),
                    (cx.wrapping_sub(1), cy),
                ];
                for (nx, ny) in neighbors {
                    if nx < padded_w && ny < padded_h {
                        let nidx = ny * padded_w + nx;
                        if !is_foreground[nidx] && !visited[nidx] {
                            visited[nidx] = true;
                            stack.push((nx, ny));
                        }
                    }
                }
            }
        }
    }

    // Subtract the 1 exterior zero-padded background component.
    bg_components.saturating_sub(1)
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use crate::feature_point::FeaturePointCategory;
    use crate::mask::mask_from_ascii;
    use crate::pipeline::{CrossingNumberClassifier, FeaturePointClassifier};

    use super::*;

    fn thin_mask(mask: &BinaryMask) -> Skeleton {
        let cancel = AtomicBool::new(false);
        GuoHallThinning.thin(mask, &cancel).unwrap()
    }

    #[test]
    fn handles_empty_and_full_masks_including_even_dimensions() {
        let empty = BinaryMask::zeros(6, 5).unwrap();
        let empty_skel = thin_mask(&empty);
        assert_eq!(empty_skel.pixel_count(), 0);
        assert_eq!(thin_mask(empty_skel.mask()), empty_skel);

        // Even 2x2 and 4x4 full masks must retain 1 connected component (never vanish to 0)
        let full_2x2 = BinaryMask::ones(2, 2).unwrap();
        let skel_2x2 = thin_mask(&full_2x2);
        assert_eq!(count_connected_components_8(skel_2x2.mask()), 1);
        assert_eq!(thin_mask(skel_2x2.mask()), skel_2x2);

        let full_4x4 = BinaryMask::ones(4, 4).unwrap();
        let skel_4x4 = thin_mask(&full_4x4);
        assert_eq!(count_connected_components_8(skel_4x4.mask()), 1);
        assert_eq!(count_enclosed_holes_4(skel_4x4.mask()), 0);
        assert_eq!(thin_mask(skel_4x4.mask()), skel_4x4);

        let full_5x5 = BinaryMask::ones(5, 5).unwrap();
        let skel_5x5 = thin_mask(&full_5x5);
        assert_eq!(count_connected_components_8(skel_5x5.mask()), 1);
        assert_eq!(thin_mask(skel_5x5.mask()), skel_5x5);
    }

    #[test]
    fn thins_thick_line_into_two_interior_endpoints() {
        let line = mask_from_ascii(
            "
            ...........
            .#########.
            .#########.
            .#########.
            ...........
            ",
        )
        .unwrap();

        let skel = thin_mask(&line);
        assert_eq!(count_connected_components_8(skel.mask()), 1);
        assert_eq!(thin_mask(skel.mask()), skel);

        let cancel = AtomicBool::new(false);
        let points = CrossingNumberClassifier::new()
            .classify(&skel, &cancel)
            .unwrap();
        assert_eq!(points.len(), 2);
        assert!(
            points
                .iter()
                .all(|p| p.category == FeaturePointCategory::Endpoint && !p.at_boundary)
        );
    }

    #[test]
    fn thins_thick_branch_into_bifurcation_and_three_endpoints() {
        let branch = mask_from_ascii(
            "
            ...........
            .#########.
            .#########.
            .#########.
            ....###....
            ....###....
            ....###....
            ....###....
            ...........
            ",
        )
        .unwrap();

        let skel = thin_mask(&branch);
        assert_eq!(count_connected_components_8(skel.mask()), 1);
        assert_eq!(thin_mask(skel.mask()), skel);

        let cancel = AtomicBool::new(false);
        let points = CrossingNumberClassifier::new()
            .classify(&skel, &cancel)
            .unwrap();

        let endpoints = points
            .iter()
            .filter(|p| p.category == FeaturePointCategory::Endpoint)
            .count();
        let bifurcations = points
            .iter()
            .filter(|p| p.category == FeaturePointCategory::Bifurcation)
            .count();

        assert_eq!(endpoints, 3);
        assert_eq!(bifurcations, 1);
    }

    #[test]
    fn thins_thick_hollow_loop_preserving_hole_with_no_endpoints() {
        let loop_mask = mask_from_ascii(
            "
            ...........
            .#########.
            .#########.
            .##.....##.
            .##.....##.
            .##.....##.
            .#########.
            .#########.
            ...........
            ",
        )
        .unwrap();

        assert_eq!(count_connected_components_8(&loop_mask), 1);
        assert_eq!(count_enclosed_holes_4(&loop_mask), 1);

        let skel = thin_mask(&loop_mask);
        assert_eq!(count_connected_components_8(skel.mask()), 1);
        assert_eq!(count_enclosed_holes_4(skel.mask()), 1);
        assert_eq!(thin_mask(skel.mask()), skel);

        let cancel = AtomicBool::new(false);
        let points = CrossingNumberClassifier::new()
            .classify(&skel, &cancel)
            .unwrap();
        assert!(
            points.is_empty(),
            "a clean closed loop should contain only PathPoint (CN=2) pixels, got {points:?}"
        );
    }

    #[test]
    fn handles_object_touching_boundary_and_cancelled_token() {
        // Horizontal 1px-to-3px wall starting flush at x=0 boundary and ending inside at x=7
        let boundary_wall = mask_from_ascii(
            "
            .........
            ########.
            .........
            ",
        )
        .unwrap();

        let skel = thin_mask(&boundary_wall);
        let cancel = AtomicBool::new(false);
        let points = CrossingNumberClassifier::new()
            .classify(&skel, &cancel)
            .unwrap();

        assert_eq!(points.len(), 2);
        assert!(points.iter().any(|p| p.x == 0 && p.at_boundary));
        assert!(points.iter().any(|p| p.x == 7 && !p.at_boundary));

        let aborted = AtomicBool::new(true);
        assert_eq!(
            GuoHallThinning.thin(&boundary_wall, &aborted),
            Err(AnalysisError::Cancelled)
        );
    }

    proptest! {
        #[test]
        fn guo_hall_is_idempotent_subset_and_preserves_topology(
            width in 1u32..=10,
            height in 1u32..=10,
            bits in prop::collection::vec(prop::bool::ANY, 100),
        ) {
            let len = (width as usize) * (height as usize);
            let values: Vec<u8> = bits.into_iter().take(len).map(u8::from).collect();
            let mask = BinaryMask::new(width, height, values).unwrap();

            let skel = thin_mask(&mask);
            let skel_twice = thin_mask(skel.mask());

            // 1. Idempotence: thin(thin(x)) == thin(x)
            prop_assert_eq!(&skel_twice, &skel);

            // 2. Subset: skeleton never introduces foreground pixels outside original mask
            for (&s, &m) in skel.mask().values().iter().zip(mask.values().iter()) {
                prop_assert!(s <= m);
            }

            // 3. Exact preservation of 8-connected foreground components
            prop_assert_eq!(
                count_connected_components_8(skel.mask()),
                count_connected_components_8(&mask)
            );

            // 4. Exact preservation of 4-connected enclosed background holes
            prop_assert_eq!(
                count_enclosed_holes_4(skel.mask()),
                count_enclosed_holes_4(&mask)
            );
        }
    }
}
