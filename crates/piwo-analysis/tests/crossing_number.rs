//! Regression suite for `CrossingNumber` and `FeaturePoint` classification (`PIWO22`).
//!
//! Covers every category from a 3x3 neighbourhood, all 256 neighbourhoods, the clockwise
//! neighbour order from AGENTS.md and the zero-padding boundary convention.

use std::sync::atomic::AtomicBool;

use piwo_analysis::{
    AnalysisError, CLOCKWISE_NEIGHBOR_OFFSETS, CrossingNumber, CrossingNumberClassifier,
    FeaturePoint, FeaturePointCategory, FeaturePointClassifier, Skeleton, clockwise_neighbors,
    compute_crossing_number, inspect_skeleton_point, mask_from_ascii,
};

fn skeleton(ascii: &str) -> Skeleton {
    Skeleton::from_mask(mask_from_ascii(ascii).expect("test mask must be valid ASCII"))
}

fn classify(skeleton: &Skeleton, include_path_points: bool) -> Vec<FeaturePoint> {
    CrossingNumberClassifier::with_include_path_points(include_path_points)
        .classify(skeleton, &AtomicBool::new(false))
        .expect("classification without cancellation must succeed")
}

/// Category expected for a raw `CrossingNumber`, written independently of the crate.
fn expected_category(cn: u8) -> FeaturePointCategory {
    match cn {
        0 => FeaturePointCategory::Isolated,
        1 => FeaturePointCategory::Endpoint,
        2 => FeaturePointCategory::PathPoint,
        3 => FeaturePointCategory::Bifurcation,
        4..=u8::MAX => FeaturePointCategory::Crossing,
    }
}

/// Builds the ring `[P1..P8]` from the low 8 bits of `bits` (bit `i` is `P(i+1)`).
fn ring(bits: u8) -> [u8; 8] {
    std::array::from_fn(|i| (bits >> i) & 1)
}

/// Number of `0 -> 1` steps going clockwise around the ring: the number of separate
/// foreground runs, which equals `CN` for any non-full ring.
fn foreground_runs(ring: [u8; 8]) -> u8 {
    let mut runs = 0;
    for i in 0..8 {
        if ring[i] == 0 && ring[(i + 1) % 8] == 1 {
            runs += 1;
        }
    }
    runs
}

#[test]
fn every_category_from_a_3x3_neighbourhood() {
    let cases: &[(&str, &str, u8, FeaturePointCategory)] = &[
        (
            "single pixel",
            "
            ...
            .#.
            ...
            ",
            0,
            FeaturePointCategory::Isolated,
        ),
        (
            "neighbour to the north",
            "
            .#.
            .#.
            ...
            ",
            1,
            FeaturePointCategory::Endpoint,
        ),
        (
            "neighbour to the south-west",
            "
            ...
            .#.
            #..
            ",
            1,
            FeaturePointCategory::Endpoint,
        ),
        (
            "two adjacent neighbours form one run",
            "
            .##
            .#.
            ...
            ",
            1,
            FeaturePointCategory::Endpoint,
        ),
        (
            "straight line",
            "
            .#.
            .#.
            .#.
            ",
            2,
            FeaturePointCategory::PathPoint,
        ),
        (
            "diagonal line",
            "
            #..
            .#.
            ..#
            ",
            2,
            FeaturePointCategory::PathPoint,
        ),
        (
            "bend",
            "
            .#.
            .##
            ...
            ",
            2,
            FeaturePointCategory::PathPoint,
        ),
        (
            "T junction",
            "
            ...
            ###
            .#.
            ",
            3,
            FeaturePointCategory::Bifurcation,
        ),
        (
            "Y junction",
            "
            .#.
            .#.
            #.#
            ",
            3,
            FeaturePointCategory::Bifurcation,
        ),
        (
            "plus crossing",
            "
            .#.
            ###
            .#.
            ",
            4,
            FeaturePointCategory::Crossing,
        ),
        (
            "diagonal crossing",
            "
            #.#
            .#.
            #.#
            ",
            4,
            FeaturePointCategory::Crossing,
        ),
        (
            "interior pixel has no transitions",
            "
            ###
            ###
            ###
            ",
            0,
            FeaturePointCategory::Isolated,
        ),
    ];

    for (name, ascii, cn, category) in cases {
        let local = inspect_skeleton_point(&skeleton(ascii), 1, 1)
            .expect("centre is inside the mask")
            .unwrap_or_else(|| panic!("{name}: centre must be a skeleton pixel"));
        assert_eq!(local.crossing_number.value(), *cn, "{name}");
        assert_eq!(local.category, *category, "{name}");
        assert!(!local.at_boundary, "{name}");
    }
}

#[test]
fn all_256_neighbourhoods_follow_the_definition() {
    for bits in 0..=u8::MAX {
        let ring = ring(bits);
        let cn = compute_crossing_number(ring).value();

        assert!(cn <= 4, "{ring:?}: CN {cn} above 4");
        let runs = if bits == u8::MAX {
            0
        } else {
            foreground_runs(ring)
        };
        assert_eq!(cn, runs, "{ring:?}");
        assert_eq!(
            CrossingNumber::new(cn).category(),
            expected_category(cn),
            "{ring:?}"
        );

        // Rotating the neighbourhood by 90 degrees shifts the ring by two positions.
        let mut rotated = ring;
        rotated.rotate_right(2);
        assert_eq!(compute_crossing_number(rotated).value(), cn, "{ring:?}");

        // A mirror image visits the same runs in the opposite direction.
        let mut mirrored = ring;
        mirrored.reverse();
        assert_eq!(compute_crossing_number(mirrored).value(), cn, "{ring:?}");
    }
}

#[test]
fn non_binary_values_count_as_foreground() {
    assert_eq!(
        compute_crossing_number([255, 0, 0, 0, 7, 0, 0, 0]),
        compute_crossing_number([1, 0, 0, 0, 1, 0, 0, 0])
    );
}

#[test]
fn neighbours_are_read_clockwise_from_north() {
    let expected = [
        ("P1 = N", (0, -1)),
        ("P2 = NE", (1, -1)),
        ("P3 = E", (1, 0)),
        ("P4 = SE", (1, 1)),
        ("P5 = S", (0, 1)),
        ("P6 = SW", (-1, 1)),
        ("P7 = W", (-1, 0)),
        ("P8 = NW", (-1, -1)),
    ];
    for (index, (name, offset)) in expected.iter().enumerate() {
        assert_eq!(CLOCKWISE_NEIGHBOR_OFFSETS[index], *offset, "{name}");
    }

    // One foreground neighbour at a time, placed at P1..P8 around the centre (1, 1).
    for (index, (dx, dy)) in CLOCKWISE_NEIGHBOR_OFFSETS.iter().enumerate() {
        let mut rows = [['.'; 3]; 3];
        rows[1][1] = '#';
        rows[(1 + dy) as usize][(1 + dx) as usize] = '#';
        let ascii: String = rows
            .iter()
            .map(|row| row.iter().collect::<String>() + "\n")
            .collect();
        let neighbours = clockwise_neighbors(&skeleton(&ascii), 1, 1);

        let mut expected = [0; 8];
        expected[index] = 1;
        assert_eq!(neighbours, expected, "neighbour P{}", index + 1);
    }
}

#[test]
fn outside_the_mask_counts_as_background() {
    let corner = skeleton(
        "
        ##.
        #..
        ...
        ",
    );
    let top_left = inspect_skeleton_point(&corner, 0, 0)
        .expect("inside the mask")
        .expect("skeleton pixel");
    assert_eq!(top_left.neighbors_clockwise, [0, 0, 1, 0, 1, 0, 0, 0]);
    assert_eq!(top_left.category, FeaturePointCategory::PathPoint);
    assert!(top_left.at_boundary);

    let single = skeleton("#");
    let only = inspect_skeleton_point(&single, 0, 0)
        .expect("inside the mask")
        .expect("skeleton pixel");
    assert_eq!(only.category, FeaturePointCategory::Isolated);
    assert!(only.at_boundary);
}

#[test]
fn background_and_out_of_bounds_positions() {
    let line = skeleton(
        "
        ...
        ###
        ...
        ",
    );
    assert_eq!(inspect_skeleton_point(&line, 1, 0), Ok(None));
    assert_eq!(
        inspect_skeleton_point(&line, 3, 1),
        Err(AnalysisError::OutOfBounds {
            x: 3,
            y: 1,
            width: 3,
            height: 3,
        })
    );
}

/// Expected `FeaturePoint` as `(x, y, category, at_boundary)`.
type ExpectedPoint = (u32, u32, FeaturePointCategory, bool);

/// Skeleton shapes from the `PIWO22` acceptance criteria with every expected `FeaturePoint`.
#[test]
fn skeleton_shapes_give_expected_feature_points() {
    use FeaturePointCategory::{Bifurcation, Crossing, Endpoint, Isolated};

    let cases: &[(&str, &str, &[ExpectedPoint])] = &[
        (
            "empty",
            "
            ....
            ....
            ",
            &[],
        ),
        (
            "line",
            "
            .......
            .#####.
            .......
            ",
            &[(1, 1, Endpoint, false), (5, 1, Endpoint, false)],
        ),
        (
            "branch",
            "
            .......
            .#####.
            ...#...
            ...#...
            .......
            ",
            &[
                (1, 1, Endpoint, false),
                (3, 1, Bifurcation, false),
                (5, 1, Endpoint, false),
                (3, 3, Endpoint, false),
            ],
        ),
        (
            "crossing",
            "
            .......
            ...#...
            ...#...
            .#####.
            ...#...
            ...#...
            .......
            ",
            &[
                (3, 1, Endpoint, false),
                (1, 3, Endpoint, false),
                (3, 3, Crossing, false),
                (5, 3, Endpoint, false),
                (3, 5, Endpoint, false),
            ],
        ),
        (
            "loop",
            "
            .......
            ...#...
            ..#.#..
            .#...#.
            ..#.#..
            ...#...
            .......
            ",
            &[],
        ),
        (
            "isolated pixel and line touching the boundary",
            "
            #....
            .....
            ..###
            ",
            &[
                (0, 0, Isolated, true),
                (2, 2, Endpoint, true),
                (4, 2, Endpoint, true),
            ],
        ),
        (
            "line cut by the left boundary",
            "
            .....
            ####.
            .....
            ",
            &[(0, 1, Endpoint, true), (3, 1, Endpoint, false)],
        ),
    ];

    for (name, ascii, expected) in cases {
        let actual: Vec<ExpectedPoint> = classify(&skeleton(ascii), false)
            .iter()
            .map(|p| (p.x, p.y, p.category, p.at_boundary))
            .collect();
        assert_eq!(actual, expected.to_vec(), "{name}");
    }
}

/// A full mask is not a skeleton: this documents the raw classification, which is why
/// `Thinning` always runs before `CrossingNumber` in the pipeline.
#[test]
fn full_mask_is_classified_pixel_by_pixel() {
    let full = skeleton(
        "
        #####
        #####
        #####
        #####
        ",
    );
    let points = classify(&full, false);

    // Interior pixels have no 0 -> 1 transition, so CN = 0 like an isolated pixel.
    let interior: Vec<&FeaturePoint> = points.iter().filter(|p| !p.at_boundary).collect();
    assert_eq!(interior.len(), 6);
    assert!(
        interior
            .iter()
            .all(|p| p.category == FeaturePointCategory::Isolated)
    );

    // Edge pixels see one run of foreground next to the zero padding, so CN = 1.
    let edge: Vec<&FeaturePoint> = points.iter().filter(|p| p.at_boundary).collect();
    assert_eq!(edge.len(), 14);
    assert!(
        edge.iter()
            .all(|p| p.category == FeaturePointCategory::Endpoint)
    );
}

#[test]
fn path_points_are_listed_only_on_request_in_row_major_order() {
    let line = skeleton(
        "
        ....
        ###.
        ....
        ",
    );
    let structural = classify(&line, false);
    assert_eq!(structural.len(), 2);

    let all = classify(&line, true);
    let positions: Vec<(u32, u32, FeaturePointCategory)> =
        all.iter().map(|p| (p.x, p.y, p.category)).collect();
    assert_eq!(
        positions,
        vec![
            (0, 1, FeaturePointCategory::Endpoint),
            (1, 1, FeaturePointCategory::PathPoint),
            (2, 1, FeaturePointCategory::Endpoint),
        ]
    );
}

#[test]
fn classification_respects_cancellation() {
    let line = skeleton(
        "
        ###
        ",
    );
    assert_eq!(
        CrossingNumberClassifier::new().classify(&line, &AtomicBool::new(true)),
        Err(AnalysisError::Cancelled)
    );
}
