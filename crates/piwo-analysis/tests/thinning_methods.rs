//! Regression suite shared by every `ThinningMethod` (`PIWO22`).
//!
//! Each test runs on all methods returned by `thinning_methods()`, so a new method gets the
//! whole suite by adding one line there. Expected outcomes are method-independent: topology
//! (8-connected components, 4-connected holes), `FeaturePoint` counts per category, boundary
//! flags, stability under repeated application and cancellation.

use std::sync::atomic::AtomicBool;

use piwo_analysis::{
    AnalysisError, AnalysisPipeline, BinaryMask, CoordinateTransform, CrossingNumberClassifier,
    FeaturePoint, FeaturePointCategory, FeaturePointClassifier, GuoHallThinning, MaskPolarity,
    NoOpPreprocessor, Skeleton, ThinningMethod, count_connected_components_8,
    count_enclosed_holes_4, mask_from_ascii,
};
use proptest::prelude::*;

/// Every `ThinningMethod` that must pass this suite.
fn thinning_methods() -> Vec<Box<dyn ThinningMethod>> {
    vec![
        Box::new(GuoHallThinning::new()),
        // TODO(PIWO15): add the second thinning method here (e.g. `Box::new(K3mThinning::new())`),
        // so every test in this file checks it. A method that fails a test here does not meet
        // the `Thinning` contract from AGENTS.md (8-connected skeleton, preserved connectivity,
        // `thin(thin(x)) == thin(x)`).
    ]
}

fn mask(ascii: &str) -> BinaryMask {
    mask_from_ascii(ascii).expect("test mask must be valid ASCII")
}

fn thin(method: &dyn ThinningMethod, mask: &BinaryMask) -> Skeleton {
    method
        .thin(mask, &AtomicBool::new(false))
        .unwrap_or_else(|err| panic!("{} failed: {err}", method.name()))
}

fn feature_points(skeleton: &Skeleton) -> Vec<FeaturePoint> {
    CrossingNumberClassifier::new()
        .classify(skeleton, &AtomicBool::new(false))
        .expect("classification without cancellation must succeed")
}

/// Number of `FeaturePoint` items per category, in `[Isolated, Endpoint, Bifurcation, Crossing]`
/// order. `PathPoint` is never emitted by `CrossingNumberClassifier::new()`.
fn category_counts(points: &[FeaturePoint]) -> [usize; 4] {
    let mut counts = [0; 4];
    for point in points {
        let slot = match point.category {
            FeaturePointCategory::Isolated => 0,
            FeaturePointCategory::Endpoint => 1,
            FeaturePointCategory::Bifurcation => 2,
            FeaturePointCategory::Crossing => 3,
            FeaturePointCategory::PathPoint => {
                panic!("PathPoint must not be emitted: {point:?}")
            }
        };
        counts[slot] += 1;
    }
    counts
}

/// Top-left corner of the first `2x2` block of foreground, if any. A one-pixel-wide
/// 8-connected skeleton never contains such a block.
fn first_2x2_block(mask: &BinaryMask) -> Option<(u32, u32)> {
    let is_set = |x: u32, y: u32| mask.get(x, y) == Ok(1);
    for y in 0..mask.height().saturating_sub(1) {
        for x in 0..mask.width().saturating_sub(1) {
            if is_set(x, y) && is_set(x + 1, y) && is_set(x, y + 1) && is_set(x + 1, y + 1) {
                return Some((x, y));
            }
        }
    }
    None
}

/// Expected outcome of thinning one reference mask.
struct Case {
    name: &'static str,
    ascii: &'static str,
    components: usize,
    holes: usize,
    /// `[Isolated, Endpoint, Bifurcation, Crossing]`.
    categories: [usize; 4],
}

/// Reference masks from the `PIWO22` acceptance criteria: empty and full masks, a line,
/// a branch, a loop and objects touching the boundary.
const CASES: &[Case] = &[
    Case {
        name: "empty mask",
        ascii: "
            ......
            ......
            ......
            ......
            ",
        components: 0,
        holes: 0,
        categories: [0, 0, 0, 0],
    },
    Case {
        name: "thick line",
        ascii: "
            ...........
            .#########.
            .#########.
            .#########.
            ...........
            ",
        components: 1,
        holes: 0,
        categories: [0, 2, 0, 0],
    },
    Case {
        name: "thick branch",
        ascii: "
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
        components: 1,
        holes: 0,
        categories: [0, 3, 1, 0],
    },
    Case {
        name: "thick loop",
        ascii: "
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
        components: 1,
        holes: 1,
        categories: [0, 0, 0, 0],
    },
    Case {
        name: "two separate objects",
        ascii: "
            ..........
            .###..###.
            .###..###.
            .###..###.
            .###..###.
            .###..###.
            ..........
            ",
        components: 2,
        holes: 0,
        categories: [0, 4, 0, 0],
    },
    Case {
        name: "thin wall touching the left boundary",
        ascii: "
            .........
            ########.
            .........
            ",
        components: 1,
        holes: 0,
        categories: [0, 2, 0, 0],
    },
    Case {
        name: "corridor crossing the whole mask",
        ascii: "
            ..........
            ##########
            ..........
            ",
        components: 1,
        holes: 0,
        categories: [0, 2, 0, 0],
    },
    Case {
        name: "loop touching all four boundaries",
        ascii: "
            #######
            #.....#
            #.....#
            #.....#
            #######
            ",
        components: 1,
        holes: 1,
        categories: [0, 0, 0, 0],
    },
];

#[test]
fn reference_masks_have_expected_topology_and_feature_points() {
    for method in thinning_methods() {
        for case in CASES {
            let input = mask(case.ascii);
            let skeleton = thin(method.as_ref(), &input);
            let context = format!(
                "{} on {}:\n{}",
                method.name(),
                case.name,
                skeleton.to_ascii()
            );

            assert_eq!(
                count_connected_components_8(&input),
                case.components,
                "{context}"
            );
            assert_eq!(
                count_connected_components_8(skeleton.mask()),
                case.components,
                "{context}"
            );
            assert_eq!(count_enclosed_holes_4(&input), case.holes, "{context}");
            assert_eq!(
                count_enclosed_holes_4(skeleton.mask()),
                case.holes,
                "{context}"
            );
            assert_eq!(
                category_counts(&feature_points(&skeleton)),
                case.categories,
                "{context}"
            );
            assert_eq!(first_2x2_block(skeleton.mask()), None, "{context}");
        }
    }
}

#[test]
fn reference_masks_are_stable_under_repeated_thinning() {
    for method in thinning_methods() {
        for case in CASES {
            let once = thin(method.as_ref(), &mask(case.ascii));
            let twice = thin(method.as_ref(), once.mask());
            assert_eq!(
                twice,
                once,
                "{} on {} is not idempotent",
                method.name(),
                case.name
            );
        }
    }
}

#[test]
fn skeleton_keeps_dimensions_transform_and_stays_inside_the_object() {
    let transform = CoordinateTransform::new(5, 7, 1).expect("scale 1 is valid");
    for method in thinning_methods() {
        for case in CASES {
            let input = mask(case.ascii).with_transform(transform);
            let skeleton = thin(method.as_ref(), &input);
            let context = format!("{} on {}", method.name(), case.name);

            assert_eq!(skeleton.width(), input.width(), "{context}");
            assert_eq!(skeleton.height(), input.height(), "{context}");
            assert_eq!(skeleton.transform(), transform, "{context}");
            for (&s, &m) in skeleton.mask().values().iter().zip(input.values()) {
                assert!(s <= m, "{context}: skeleton pixel outside the object");
            }
        }
    }
}

#[test]
fn full_masks_of_any_parity_keep_one_component() {
    for method in thinning_methods() {
        for (width, height) in [(1, 1), (2, 2), (3, 3), (4, 4), (5, 5), (7, 4), (2, 9)] {
            let full = BinaryMask::ones(width, height).expect("positive dimensions");
            let skeleton = thin(method.as_ref(), &full);
            let context = format!("{} on full {width}x{height}", method.name());

            assert!(skeleton.pixel_count() > 0, "{context}: skeleton vanished");
            assert_eq!(first_2x2_block(skeleton.mask()), None, "{context}");
            assert_eq!(
                count_connected_components_8(skeleton.mask()),
                1,
                "{context}"
            );
            assert_eq!(count_enclosed_holes_4(skeleton.mask()), 0, "{context}");
            assert_eq!(
                thin(method.as_ref(), skeleton.mask()),
                skeleton,
                "{context}"
            );
        }
    }
}

/// One-pixel-wide 8-connected skeletons are already thin, so no method may change them.
#[test]
fn already_thin_skeletons_are_left_unchanged() {
    let thin_shapes = [
        (
            "horizontal line",
            "
            .......
            .#####.
            .......
            ",
        ),
        (
            "diagonal line",
            "
            ......
            .#....
            ..#...
            ...#..
            ....#.
            ......
            ",
        ),
        (
            "8-connected staircase",
            "
            ........
            .##.....
            ...##...
            .....##.
            ........
            ",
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
        ),
        (
            "diagonal crossing",
            "
            .......
            .#...#.
            ..#.#..
            ...#...
            ..#.#..
            .#...#.
            .......
            ",
        ),
        (
            "diamond loop",
            "
            .......
            ...#...
            ..#.#..
            .#...#.
            ..#.#..
            ...#...
            .......
            ",
        ),
        (
            "isolated pixel",
            "
            ...
            .#.
            ...
            ",
        ),
        (
            "line touching the boundary",
            "
            .#...
            .#...
            .#...
            ",
        ),
    ];

    for method in thinning_methods() {
        for (name, ascii) in thin_shapes {
            let input = mask(ascii);
            let skeleton = thin(method.as_ref(), &input);
            assert_eq!(
                skeleton.mask(),
                &input,
                "{} changed the already thin {name}:\n{}",
                method.name(),
                skeleton.to_ascii()
            );
        }
    }
}

#[test]
fn boundary_flags_match_the_mask_edge() {
    for method in thinning_methods() {
        for case in CASES {
            let skeleton = thin(method.as_ref(), &mask(case.ascii));
            for point in feature_points(&skeleton) {
                let on_edge = point.x == 0
                    || point.y == 0
                    || point.x + 1 == skeleton.width()
                    || point.y + 1 == skeleton.height();
                assert_eq!(
                    point.at_boundary,
                    on_edge,
                    "{} on {}: {point:?}",
                    method.name(),
                    case.name
                );
            }
        }
    }
}

#[test]
fn wall_cut_by_the_mask_edge_has_one_boundary_endpoint() {
    let wall = mask(
        "
        .........
        ########.
        .........
        ",
    );
    for method in thinning_methods() {
        let points = feature_points(&thin(method.as_ref(), &wall));
        let endpoints: Vec<(u32, u32, bool)> =
            points.iter().map(|p| (p.x, p.y, p.at_boundary)).collect();
        assert_eq!(
            endpoints,
            vec![(0, 1, true), (7, 1, false)],
            "{}",
            method.name()
        );
    }
}

#[test]
fn pipeline_records_method_and_maps_points_to_document_coordinates() {
    let input = mask(
        "
        .......
        .#####.
        .......
        ",
    )
    .with_transform(CoordinateTransform::new(10, 20, 1).expect("scale 1 is valid"));
    let preprocessor = NoOpPreprocessor;
    let classifier = CrossingNumberClassifier::new();

    for method in thinning_methods() {
        let result = AnalysisPipeline::new(&preprocessor, method.as_ref(), &classifier)
            .run(
                "line",
                3,
                MaskPolarity::Terrain,
                &input,
                &AtomicBool::new(false),
            )
            .expect("analysis without cancellation must succeed");

        assert_eq!(result.settings.thinning_method, method.name());
        assert_eq!(result.source_version, 3);
        let document: Vec<(u32, u32)> = result
            .feature_points
            .iter()
            .map(|p| p.document_coords(result.transform))
            .collect();
        assert_eq!(document, vec![(11, 21), (15, 21)], "{}", method.name());
    }
}

#[test]
fn cancelled_token_gives_error_without_result() {
    let input = mask(CASES[2].ascii);
    for method in thinning_methods() {
        assert_eq!(
            method.thin(&input, &AtomicBool::new(true)),
            Err(AnalysisError::Cancelled),
            "{}",
            method.name()
        );
    }
}

#[test]
fn method_names_are_unique_and_not_empty() {
    let mut names: Vec<&'static str> = thinning_methods().iter().map(|m| m.name()).collect();
    assert!(names.iter().all(|name| !name.is_empty()));
    names.sort_unstable();
    let before = names.len();
    names.dedup();
    assert_eq!(names.len(), before, "duplicate thinning method name");
}

/// Known limitation of Guo-Hall A1, documented in `docs/algorithms/thinning-guo-hall.md`:
/// a 2x2 block whose four pixels each join a separate branch meets none of the deletion
/// conditions, so it stays in the `Skeleton`. Every block pixel has `CN = 2`, so the junction
/// of four branches yields only four `Endpoint` items.
#[test]
fn guo_hall_keeps_a_2x2_block_joining_four_branches() {
    let input = mask(
        "
        #..#
        .##.
        ###.
        ...#
        ",
    );
    let skeleton = thin(&GuoHallThinning::new(), &input);
    assert_eq!(skeleton.mask(), &input);
    assert_eq!(first_2x2_block(skeleton.mask()), Some((1, 1)));
    assert_eq!(category_counts(&feature_points(&skeleton)), [0, 4, 0, 0]);
}

fn arbitrary_mask() -> impl Strategy<Value = BinaryMask> {
    (1u32..=12, 1u32..=12).prop_flat_map(|(width, height)| {
        let len = (width * height) as usize;
        prop::collection::vec(0u8..=1, len).prop_map(move |values| {
            BinaryMask::new(width, height, values).expect("generated mask is valid")
        })
    })
}

proptest! {
    #[test]
    fn every_method_preserves_topology_and_is_idempotent(input in arbitrary_mask()) {
        for method in thinning_methods() {
            let skeleton = thin(method.as_ref(), &input);

            prop_assert_eq!(
                &thin(method.as_ref(), skeleton.mask()),
                &skeleton,
                "{} is not idempotent",
                method.name()
            );
            prop_assert_eq!(
                count_connected_components_8(skeleton.mask()),
                count_connected_components_8(&input),
                "{} changed the number of components",
                method.name()
            );
            prop_assert_eq!(
                count_enclosed_holes_4(skeleton.mask()),
                count_enclosed_holes_4(&input),
                "{} changed the number of holes",
                method.name()
            );
            for (&s, &m) in skeleton.mask().values().iter().zip(input.values()) {
                prop_assert!(s <= m, "{} added a pixel", method.name());
            }
            // No `first_2x2_block` check here: on random masks Guo-Hall can keep a 2x2 block
            // (see `guo_hall_keeps_a_2x2_block_joining_four_branches`).
        }
    }
}
