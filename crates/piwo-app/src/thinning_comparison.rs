//! Comparison of the two `Thinning` methods on identical input (`PIWO15`): output, execution
//! time and connectivity.

use std::fmt::Write as _;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use piwo_analysis::{
    BinaryMask, CrossingNumberClassifier, FeaturePointCategory, FeaturePointClassifier, Skeleton,
    count_connected_components_8, count_enclosed_holes_4, mask_from_ascii,
};

use crate::analysis::BuiltinThinning;
use crate::error::AppError;

/// The compared methods, in display order.
pub const COMPARED_THINNING_METHODS: [BuiltinThinning; 2] =
    [BuiltinThinning::GuoHall, BuiltinThinning::Sequential];

/// Polish display name of a compared method.
#[must_use]
pub const fn thinning_method_label(method: BuiltinThinning) -> &'static str {
    match method {
        BuiltinThinning::GuoHall => "Guo–Hall (równoległe)",
        BuiltinThinning::Sequential => "Sekwencyjne (punkty proste)",
        BuiltinThinning::PassThrough => "Bez ścieniania",
    }
}

/// Literature source of a compared method.
#[must_use]
pub const fn thinning_method_source(method: BuiltinThinning) -> &'static str {
    match method {
        BuiltinThinning::GuoHall => {
            "Z. Guo, R. W. Hall, Parallel thinning with two-subiteration algorithms, CACM 32(3), 1989"
        }
        BuiltinThinning::Sequential => {
            "A. Rosenfeld, A. C. Kak, Digital Picture Processing, t. 2, rozdz. 11, 1982; S. Yokoi i in., CGIP 4(1), 1975"
        }
        BuiltinThinning::PassThrough => "brak (adapter testowy)",
    }
}

/// Result of one method on the compared mask.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThinningRun {
    pub method: BuiltinThinning,
    pub skeleton: Skeleton,
    /// 8-connected foreground components of the skeleton.
    pub components: usize,
    /// 4-connected background holes of the skeleton.
    pub holes: usize,
    /// `FeaturePoint` counts: `[Isolated, Endpoint, Bifurcation, Crossing]`.
    pub categories: [usize; 4],
    /// Median execution time of the method alone over the measured repetitions.
    pub median_time: Duration,
}

impl ThinningRun {
    /// Whether the skeleton has the same components and holes as the input.
    #[must_use]
    pub const fn preserves_topology(&self, comparison: &ThinningComparison) -> bool {
        self.components == comparison.input_components && self.holes == comparison.input_holes
    }
}

/// Both methods run on one identical `BinaryMask`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThinningComparison {
    pub width: u32,
    pub height: u32,
    pub input_pixels: usize,
    pub input_components: usize,
    pub input_holes: usize,
    pub repetitions: u32,
    pub runs: Vec<ThinningRun>,
    /// Number of cells where the two skeletons differ.
    pub differing_cells: usize,
}

/// Runs both compared methods on `mask`. Each method is timed `repetitions` times (at least
/// once) and the median time is reported; topology and `FeaturePoint` counts come from the
/// first run.
pub fn compare_thinning_methods(
    mask: &BinaryMask,
    repetitions: u32,
    cancel: &AtomicBool,
) -> Result<ThinningComparison, AppError> {
    let repetitions = repetitions.max(1);
    let classifier = CrossingNumberClassifier::new();
    let mut runs = Vec::with_capacity(COMPARED_THINNING_METHODS.len());
    for method in COMPARED_THINNING_METHODS {
        let thinning = method.method();
        let start = Instant::now();
        let skeleton = thinning.thin(mask, cancel)?;
        let mut times = vec![start.elapsed()];
        for _ in 1..repetitions {
            let start = Instant::now();
            thinning.thin(mask, cancel)?;
            times.push(start.elapsed());
        }
        times.sort_unstable();
        let mut categories = [0; 4];
        for point in classifier.classify(&skeleton, cancel)? {
            let slot = match point.category {
                FeaturePointCategory::Isolated => 0,
                FeaturePointCategory::Endpoint => 1,
                FeaturePointCategory::Bifurcation => 2,
                FeaturePointCategory::Crossing => 3,
                FeaturePointCategory::PathPoint => continue,
            };
            categories[slot] += 1;
        }
        runs.push(ThinningRun {
            method,
            components: count_connected_components_8(skeleton.mask()),
            holes: count_enclosed_holes_4(skeleton.mask()),
            categories,
            median_time: times[times.len() / 2],
            skeleton,
        });
    }
    let differing_cells = runs[0]
        .skeleton
        .mask()
        .values()
        .iter()
        .zip(runs[1].skeleton.mask().values())
        .filter(|(a, b)| a != b)
        .count();
    Ok(ThinningComparison {
        width: mask.width(),
        height: mask.height(),
        input_pixels: mask.foreground_count(),
        input_components: count_connected_components_8(mask),
        input_holes: count_enclosed_holes_4(mask),
        repetitions,
        runs,
        differing_cells,
    })
}

/// Shared example masks of the comparison: a thick line, a branch, a loop, a cross and a
/// noisy blob.
#[must_use]
pub fn thinning_comparison_examples() -> Vec<(&'static str, BinaryMask)> {
    const EXAMPLES: [(&str, &str); 5] = [
        (
            "gruba linia",
            "
            .............
            .###########.
            .###########.
            .###########.
            .............
            ",
        ),
        (
            "rozgałęzienie",
            "
            .............
            .###########.
            .###########.
            .###########.
            .....###.....
            .....###.....
            .....###.....
            .....###.....
            .............
            ",
        ),
        (
            "pętla",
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
        ),
        (
            "krzyż",
            "
            ...........
            ....###....
            ....###....
            .#########.
            .#########.
            .#########.
            ....###....
            ....###....
            ...........
            ",
        ),
        (
            "pełny prostokąt 6 × 4",
            "
            ######
            ######
            ######
            ######
            ",
        ),
    ];
    EXAMPLES
        .into_iter()
        .filter_map(|(name, ascii)| mask_from_ascii(ascii).ok().map(|mask| (name, mask)))
        .collect()
}

/// Square synthetic mask for timing: a thick frame with a cross, `size × size` cells.
pub fn thinning_benchmark_mask(size: u32) -> Result<BinaryMask, AppError> {
    let size = size.max(8);
    let band = (size / 10).max(2);
    let mut values = vec![0u8; size as usize * size as usize];
    for y in 0..size {
        for x in 0..size {
            let in_frame = x < band || y < band || x >= size - band || y >= size - band;
            let mid = size / 2;
            let in_cross = x.abs_diff(mid) < band || y.abs_diff(mid) < band;
            if in_frame || in_cross {
                values[(y * size + x) as usize] = 1;
            }
        }
    }
    Ok(BinaryMask::new(size, size, values)?)
}

/// Text report of a comparison: methods and sources, per-method results and the output
/// difference.
#[must_use]
pub fn format_thinning_comparison_text(name: &str, comparison: &ThinningComparison) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "== {name}: {} × {}, pikseli 1: {}, składowe 8-spójne: {}, dziury: {} ==",
        comparison.width,
        comparison.height,
        comparison.input_pixels,
        comparison.input_components,
        comparison.input_holes
    );
    for run in &comparison.runs {
        let [isolated, endpoints, bifurcations, crossings] = run.categories;
        let _ = writeln!(
            out,
            "{:<28} pikseli: {:>6}  składowe: {}  dziury: {}  topologia: {}  izol./końce/rozw./skrzyż.: {}/{}/{}/{}  czas (mediana z {}): {:.3} ms",
            thinning_method_label(run.method),
            run.skeleton.pixel_count(),
            run.components,
            run.holes,
            if run.preserves_topology(comparison) {
                "zachowana"
            } else {
                "ZMIENIONA"
            },
            isolated,
            endpoints,
            bifurcations,
            crossings,
            comparison.repetitions,
            run.median_time.as_secs_f64() * 1000.0
        );
    }
    let _ = writeln!(
        out,
        "Różniące się komórki szkieletów: {}",
        comparison.differing_cells
    );
    if comparison.width <= 40 && comparison.height <= 40 {
        let skeletons: Vec<Vec<String>> = comparison
            .runs
            .iter()
            .map(|run| run.skeleton.to_ascii().lines().map(str::to_owned).collect())
            .collect();
        let _ = writeln!(
            out,
            "{:<w$}   {}",
            thinning_method_label(comparison.runs[0].method),
            thinning_method_label(comparison.runs[1].method),
            w = comparison.width as usize
        );
        for (left, right) in skeletons[0].iter().zip(&skeletons[1]) {
            let _ = writeln!(out, "{left}   {right}");
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_methods_preserve_topology_on_all_shared_examples() {
        for (name, mask) in thinning_comparison_examples() {
            let comparison = compare_thinning_methods(&mask, 1, &AtomicBool::new(false)).unwrap();
            assert_eq!(comparison.runs.len(), 2);
            for run in &comparison.runs {
                assert!(
                    run.preserves_topology(&comparison),
                    "{name}: {:?}\n{}",
                    run.method,
                    run.skeleton.to_ascii()
                );
                assert!(run.skeleton.pixel_count() > 0, "{name}");
            }
        }
    }

    #[test]
    fn methods_receive_identical_input_and_report_differences() {
        let (_, mask) = thinning_comparison_examples().remove(1);
        let comparison = compare_thinning_methods(&mask, 3, &AtomicBool::new(false)).unwrap();
        assert_eq!(comparison.repetitions, 3);
        assert_eq!(
            comparison.runs.iter().map(|r| r.method).collect::<Vec<_>>(),
            COMPARED_THINNING_METHODS
        );
        let expected = comparison.runs[0]
            .skeleton
            .mask()
            .values()
            .iter()
            .zip(comparison.runs[1].skeleton.mask().values())
            .filter(|(a, b)| a != b)
            .count();
        assert_eq!(comparison.differing_cells, expected);
        let text = format_thinning_comparison_text("rozgałęzienie", &comparison);
        assert!(text.contains("Guo–Hall"));
        assert!(text.contains("Sekwencyjne"));
    }

    #[test]
    fn benchmark_mask_is_one_component_with_four_holes() {
        let mask = thinning_benchmark_mask(100).unwrap();
        assert_eq!(count_connected_components_8(&mask), 1);
        assert_eq!(count_enclosed_holes_4(&mask), 4);
    }

    #[test]
    fn cancelled_comparison_returns_error() {
        let (_, mask) = thinning_comparison_examples().remove(0);
        let result = compare_thinning_methods(&mask, 1, &AtomicBool::new(true));
        assert!(result.is_err());
    }
}
