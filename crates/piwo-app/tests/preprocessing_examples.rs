//! `Preprocessing` demonstration examples run through the whole editor analysis flow:
//! a noisy wall, a thin connection and a narrow passage, including the loss of meaningful
//! structure (`PIWO05`).

use piwo_app::{
    AnalysisResult, EditorSession, FeaturePointCategory, MaskFilter, MaskFilterKind,
    PreprocessingComparison, PreprocessingExample, count_connected_components_8,
    count_enclosed_holes_4,
};

fn filter(kind: MaskFilterKind) -> MaskFilter {
    MaskFilter::new(kind, 1).unwrap()
}

fn open_example(example: PreprocessingExample) -> EditorSession {
    let mut session = EditorSession::new();
    session.open_preprocessing_example(example).unwrap();
    session
}

/// Runs analysis with `steps` and returns the result with the before/after comparison.
fn analyze_with(
    session: &mut EditorSession,
    steps: Vec<MaskFilter>,
) -> (AnalysisResult, PreprocessingComparison) {
    session.set_preprocessing(steps);
    let comparison = session.refresh_preprocessing_comparison().unwrap().clone();
    let result = session.run_current_analysis().unwrap().clone();
    (result, comparison)
}

/// Feature points as sorted `"Category@(x,y)"` strings in mask coordinates.
fn feature_points(result: &AnalysisResult) -> Vec<String> {
    let mut points: Vec<String> = result
        .feature_points
        .iter()
        .map(|fp| format!("{:?}@({},{})", fp.category, fp.x, fp.y))
        .collect();
    points.sort();
    points
}

fn skeleton_components(result: &AnalysisResult) -> usize {
    count_connected_components_8(result.skeleton.mask())
}

fn trim_ascii(raw: &str) -> String {
    raw.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn noisy_wall_median_removes_false_feature_points() {
    let mut session = open_example(PreprocessingExample::NoisyWall);

    // Without Preprocessing: 5 noise cells give Isolated points and the pinhole gives a loop
    // with two Bifurcation points.
    let (raw, unchanged) = analyze_with(&mut session, Vec::new());
    assert!(unchanged.is_unchanged());
    assert_eq!(raw.settings.preprocessing_method, "none");
    assert_eq!(
        feature_points(&raw),
        [
            "Bifurcation@(6,5)",
            "Bifurcation@(8,5)",
            "Endpoint@(13,5)",
            "Endpoint@(4,5)",
            "Isolated@(1,1)",
            "Isolated@(16,1)",
            "Isolated@(17,10)",
            "Isolated@(18,4)",
            "Isolated@(4,9)",
        ]
    );
    assert_eq!(skeleton_components(&raw), 6);
    assert_eq!(count_enclosed_holes_4(raw.skeleton.mask()), 1);

    // Median r=1: noise and spur removed, pinhole filled; one straight axis remains.
    let (filtered, comparison) = analyze_with(&mut session, vec![filter(MaskFilterKind::Median)]);
    assert_eq!(comparison.removed_cells, 10);
    assert_eq!(comparison.added_cells, 1);
    assert_eq!(
        (comparison.components_before, comparison.components_after),
        (6, 1)
    );
    assert_eq!((comparison.holes_before, comparison.holes_after), (1, 0));
    assert_eq!(filtered.settings.preprocessing_method, "mask-filters");
    assert_eq!(
        feature_points(&filtered),
        ["Endpoint@(13,5)", "Endpoint@(4,5)"]
    );
    assert_eq!(
        filtered.skeleton.to_ascii(),
        trim_ascii(
            "
            ....................
            ....................
            ....................
            ....................
            ....................
            ....##########......
            ....................
            ....................
            ....................
            ....................
            ....................
            ....................
            "
        )
    );

    // Disabling Preprocessing restores the unfiltered result.
    let (restored, _) = analyze_with(&mut session, Vec::new());
    assert_eq!(restored.skeleton, raw.skeleton);
    assert_eq!(restored.feature_points, raw.feature_points);
}

#[test]
fn noisy_wall_opening_damages_wall_around_pinhole() {
    // Limitation: opening removes every cell whose window touches the pinhole, so the wall
    // splits and the skeleton loses its continuous axis.
    let mut session = open_example(PreprocessingExample::NoisyWall);
    let (result, _) = analyze_with(&mut session, vec![filter(MaskFilterKind::Opening)]);
    assert_eq!(skeleton_components(&result), 2);
    assert_eq!(
        feature_points(&result),
        ["Endpoint@(10,5)", "Endpoint@(13,5)", "Isolated@(4,5)"]
    );
}

#[test]
fn thin_connection_is_broken_by_opening_and_median() {
    let mut session = open_example(PreprocessingExample::ThinConnection);

    let (raw, _) = analyze_with(&mut session, Vec::new());
    assert_eq!(skeleton_components(&raw), 1);
    assert_eq!(feature_points(&raw), ["Endpoint@(15,5)", "Endpoint@(3,5)"]);

    // Opening r=1 removes the 6-cell bridge: one wall becomes two.
    let (opened, comparison) = analyze_with(&mut session, vec![filter(MaskFilterKind::Opening)]);
    assert_eq!(comparison.removed_cells, 6);
    assert_eq!(comparison.added_cells, 0);
    assert_eq!(
        (comparison.components_before, comparison.components_after),
        (1, 2)
    );
    assert!(!comparison.preserves_topology());
    assert_eq!(skeleton_components(&opened), 2);
    assert_eq!(
        opened.skeleton.to_ascii(),
        trim_ascii(
            "
            ....................
            ....................
            ....................
            ....................
            ...#...........#....
            ...#...........#....
            ....................
            ....................
            ....................
            "
        )
    );

    // The median also cuts the bridge.
    let (median, comparison) = analyze_with(&mut session, vec![filter(MaskFilterKind::Median)]);
    assert_eq!(comparison.components_after, 2);
    assert_eq!(skeleton_components(&median), 2);

    // Closing keeps the bridge: nothing narrower than the window is background here.
    let (_, comparison) = analyze_with(&mut session, vec![filter(MaskFilterKind::Closing)]);
    assert!(comparison.is_unchanged());
}

#[test]
fn narrow_passage_is_closed_by_closing() {
    let mut session = open_example(PreprocessingExample::NarrowPassage);

    let (raw, _) = analyze_with(&mut session, Vec::new());
    assert_eq!(skeleton_components(&raw), 2);
    assert_eq!(
        feature_points(&raw)
            .iter()
            .filter(|fp| fp.starts_with("Endpoint"))
            .count(),
        4
    );

    // Closing r=1 fills the 1-cell passage: the two walls merge and the passage disappears.
    let (closed, comparison) = analyze_with(&mut session, vec![filter(MaskFilterKind::Closing)]);
    assert_eq!(comparison.added_cells, 4);
    assert_eq!(comparison.removed_cells, 0);
    assert_eq!(
        (comparison.components_before, comparison.components_after),
        (2, 1)
    );
    assert_eq!(skeleton_components(&closed), 1);
    assert_eq!(
        feature_points(&closed),
        ["Endpoint@(15,3)", "Endpoint@(2,3)"]
    );
    assert!(
        closed
            .feature_points
            .iter()
            .all(|fp| fp.category == FeaturePointCategory::Endpoint)
    );

    // Opening keeps both 4-cell-thick walls unchanged.
    let (_, comparison) = analyze_with(&mut session, vec![filter(MaskFilterKind::Opening)]);
    assert!(comparison.is_unchanged());
}
