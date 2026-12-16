//! `CrossingNumber` local measure and `FeaturePoint` classification on a `Skeleton`.

use serde::{Deserialize, Serialize};

use crate::error::AnalysisError;
use crate::mask::CoordinateTransform;
use crate::skeleton::Skeleton;

/// Clockwise 8-neighborhood offsets `(dx, dy)` starting from `P1 = N (0, -1)`:
/// `P1=N, P2=NE, P3=E, P4=SE, P5=S, P6=SW, P7=W, P8=NW`.
pub const CLOCKWISE_NEIGHBOR_OFFSETS: [(i32, i32); 8] = [
    (0, -1),  // P1: N
    (1, -1),  // P2: NE
    (1, 0),   // P3: E
    (1, 1),   // P4: SE
    (0, 1),   // P5: S
    (-1, 1),  // P6: SW
    (-1, 0),  // P7: W
    (-1, -1), // P8: NW
];

/// Structural category derived from a pixel's `CrossingNumber`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FeaturePointCategory {
    /// `CN = 0`: single isolated pixel with no foreground neighbors.
    Isolated,
    /// `CN = 1`: line termination / endpoint candidate.
    Endpoint,
    /// `CN = 2`: ordinary continuation pixel along a skeleton branch.
    PathPoint,
    /// `CN = 3`: three-way branch / bifurcation candidate.
    Bifurcation,
    /// `CN >= 4`: four-or-more-way intersection / crossing candidate.
    Crossing,
}

/// Local Rutovitz `CrossingNumber` value `CN(p) = 1/2 * sum_{i=1..8} |P_i - P_{i+1}|` (`P_9 = P_1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct CrossingNumber(u8);

impl CrossingNumber {
    /// Wraps a raw crossing number value.
    #[must_use]
    pub const fn new(value: u8) -> Self {
        Self(value)
    }

    /// Raw numeric crossing number (`0..=4` for binary 8-neighborhoods).
    #[must_use]
    pub const fn value(self) -> u8 {
        self.0
    }

    /// Maps `CrossingNumber` to its `FeaturePointCategory` via an explicit exhaustive match.
    #[must_use]
    pub const fn category(self) -> FeaturePointCategory {
        match self.0 {
            0 => FeaturePointCategory::Isolated,
            1 => FeaturePointCategory::Endpoint,
            2 => FeaturePointCategory::PathPoint,
            3 => FeaturePointCategory::Bifurcation,
            4..=u8::MAX => FeaturePointCategory::Crossing,
        }
    }
}

/// Classified `Skeleton` point included in an `AnalysisResult`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FeaturePoint {
    pub x: u32,
    pub y: u32,
    pub crossing_number: CrossingNumber,
    pub category: FeaturePointCategory,
    pub at_boundary: bool,
}

impl FeaturePoint {
    /// Maps `(x, y)` from mask space into source document coordinates using `transform`.
    #[must_use]
    pub const fn document_coords(self, transform: CoordinateTransform) -> (u32, u32) {
        transform.to_document_coords(self.x, self.y)
    }
}

/// Detailed local `CrossingNumber` inspection data for a single `Skeleton` pixel (`PIWO35`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalClassification {
    pub x: u32,
    pub y: u32,
    /// `[P1, P2, P3, P4, P5, P6, P7, P8]` ordered clockwise starting at `N`.
    pub neighbors_clockwise: [u8; 8],
    pub crossing_number: CrossingNumber,
    pub category: FeaturePointCategory,
    pub at_boundary: bool,
}

/// Computes `CN(p) = 1/2 * sum_{i=1..8} |P_i - P_{i+1}|` with `P_9 = P_1`
/// for binary neighbors `P1..P8` ordered clockwise from North.
#[must_use]
pub fn compute_crossing_number(neighbors_clockwise: [u8; 8]) -> CrossingNumber {
    let mut transitions: u8 = 0;
    for i in 0..8 {
        let current = u8::from(neighbors_clockwise[i] != 0);
        let next = u8::from(neighbors_clockwise[(i + 1) % 8] != 0);
        transitions += current.abs_diff(next);
    }
    CrossingNumber::new(transitions / 2)
}

/// Reads the zero-padded clockwise 8-neighborhood `[P1..P8]` around `(x, y)`.
#[must_use]
pub fn clockwise_neighbors(skeleton: &Skeleton, x: u32, y: u32) -> [u8; 8] {
    let cx = i32::try_from(x).unwrap_or(i32::MAX);
    let cy = i32::try_from(y).unwrap_or(i32::MAX);
    let mut ring = [0u8; 8];
    for (idx, (dx, dy)) in CLOCKWISE_NEIGHBOR_OFFSETS.iter().copied().enumerate() {
        ring[idx] = skeleton.get_zero_padded(cx.saturating_add(dx), cy.saturating_add(dy));
    }
    ring
}

/// Inspects a single `(x, y)` position on `skeleton`.
///
/// Returns `Ok(None)` if the pixel at `(x, y)` is `0` (`Background`), `Ok(Some(...))` if it is
/// a `1` (`Skeleton` pixel), or `Err(AnalysisError::OutOfBounds)` if `(x, y)` is outside bounds.
pub fn inspect_skeleton_point(
    skeleton: &Skeleton,
    x: u32,
    y: u32,
) -> Result<Option<LocalClassification>, AnalysisError> {
    if skeleton.get(x, y)? == 0 {
        return Ok(None);
    }
    let neighbors_clockwise = clockwise_neighbors(skeleton, x, y);
    let crossing_number = compute_crossing_number(neighbors_clockwise);
    let category = crossing_number.category();
    let at_boundary = skeleton.mask().is_at_boundary(x, y);

    Ok(Some(LocalClassification {
        x,
        y,
        neighbors_clockwise,
        crossing_number,
        category,
        at_boundary,
    }))
}

#[cfg(test)]
mod tests {
    use crate::mask::mask_from_ascii;

    use super::*;

    fn classify_center(ascii_3x3: &str) -> LocalClassification {
        let mask = mask_from_ascii(ascii_3x3).unwrap();
        let skeleton = Skeleton::from_mask(mask);
        inspect_skeleton_point(&skeleton, 1, 1).unwrap().unwrap()
    }

    #[test]
    fn classifies_all_five_crossing_number_categories_on_3x3() {
        // CN = 0: Isolated
        let isolated = classify_center(
            "
            ...
            .#.
            ...
            ",
        );
        assert_eq!(isolated.crossing_number.value(), 0);
        assert_eq!(isolated.category, FeaturePointCategory::Isolated);
        assert!(!isolated.at_boundary);

        // CN = 1: Endpoint
        let endpoint = classify_center(
            "
            .#.
            .#.
            ...
            ",
        );
        assert_eq!(endpoint.crossing_number.value(), 1);
        assert_eq!(endpoint.category, FeaturePointCategory::Endpoint);

        // CN = 2: PathPoint
        let path_point = classify_center(
            "
            .#.
            .#.
            .#.
            ",
        );
        assert_eq!(path_point.crossing_number.value(), 2);
        assert_eq!(path_point.category, FeaturePointCategory::PathPoint);

        // CN = 3: Bifurcation
        let bifurcation = classify_center(
            "
            #.#
            .#.
            .#.
            ",
        );
        assert_eq!(bifurcation.crossing_number.value(), 3);
        assert_eq!(bifurcation.category, FeaturePointCategory::Bifurcation);

        // CN = 4: Crossing
        let crossing = classify_center(
            "
            #.#
            .#.
            #.#
            ",
        );
        assert_eq!(crossing.crossing_number.value(), 4);
        assert_eq!(crossing.category, FeaturePointCategory::Crossing);
    }

    #[test]
    fn marks_boundary_feature_points_under_zero_padding() {
        let mask = mask_from_ascii(
            "
            .#.
            .#.
            .#.
            ",
        )
        .unwrap();
        let skeleton = Skeleton::from_mask(mask);

        let top = inspect_skeleton_point(&skeleton, 1, 0).unwrap().unwrap();
        assert_eq!(top.category, FeaturePointCategory::Endpoint);
        assert!(top.at_boundary);

        let middle = inspect_skeleton_point(&skeleton, 1, 1).unwrap().unwrap();
        assert_eq!(middle.category, FeaturePointCategory::PathPoint);
        assert!(!middle.at_boundary);
    }
}
