//! Mask `Preprocessing` configuration and before/after comparison use cases (`PIWO05`).

use std::fmt::Write as _;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use piwo_analysis::{
    BinaryMask, MAX_FILTER_RADIUS, MIN_FILTER_RADIUS, MaskFilter, MaskFilterKind,
    MaskFilterPreprocessor, PreprocessingComparison, mask_from_ascii,
};
use piwo_io::read_ascii_mask_file;

use crate::error::AppError;

/// Demonstration terrain for comparing `Preprocessing` results in the editor (`PIWO05`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PreprocessingExample {
    /// Thick wall with isolated noise cells, a pinhole and a one-cell spur.
    NoisyWall,
    /// Two thick walls joined by a bridge one cell wide.
    ThinConnection,
    /// Two thick walls separated by a free-space passage one cell wide.
    NarrowPassage,
}

impl PreprocessingExample {
    /// All examples in a fixed order.
    pub const ALL: [Self; 3] = [Self::NoisyWall, Self::ThinConnection, Self::NarrowPassage];

    /// Polish name used as the `LevelMap` name and in the GUI.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::NoisyWall => "Przykład: zaszumiona ściana",
            Self::ThinConnection => "Przykład: cienkie połączenie",
            Self::NarrowPassage => "Przykład: wąskie przejście",
        }
    }

    /// Terrain layout as ASCII (`#` = terrain, `.` = empty cell).
    #[must_use]
    pub const fn terrain_ascii(self) -> &'static str {
        match self {
            Self::NoisyWall => {
                "
                ....................
                .#..............#...
                ....................
                ..##############....
                ..##############..#.
                ..#####.########....
                ..##############....
                ..##############....
                ...........#........
                ....#...............
                .................#..
                ....................
                "
            }
            Self::ThinConnection => {
                "
                ....................
                .######......######.
                .######......######.
                .######......######.
                .##################.
                .######......######.
                .######......######.
                .######......######.
                ....................
                "
            }
            Self::NarrowPassage => {
                "
                ...................
                .########.########.
                .########.########.
                .########.########.
                .########.########.
                ...................
                "
            }
        }
    }
}

/// Parses a filter specification `kind[:radius]`, e.g. `median`, `opening:2`.
///
/// The radius defaults to `MIN_FILTER_RADIUS` when omitted.
pub fn parse_mask_filter(spec: &str) -> Result<MaskFilter, AppError> {
    let trimmed = spec.trim();
    let invalid = || AppError::InvalidMaskFilter(trimmed.to_owned());
    let (kind_text, radius_text) = match trimmed.split_once(':') {
        Some((kind, radius)) => (kind.trim(), Some(radius.trim())),
        None => (trimmed, None),
    };
    let kind = MaskFilterKind::from_name(kind_text).ok_or_else(invalid)?;
    let radius = match radius_text {
        Some(text) => text.parse::<u32>().map_err(|_| invalid())?,
        None => MIN_FILTER_RADIUS,
    };
    MaskFilter::new(kind, radius).map_err(|_| AppError::MaskFilterRadiusOutOfRange {
        radius,
        min: MIN_FILTER_RADIUS,
        max: MAX_FILTER_RADIUS,
    })
}

/// Polish name of a filter kind for GUI and CLI output.
#[must_use]
pub const fn mask_filter_kind_label(kind: MaskFilterKind) -> &'static str {
    match kind {
        MaskFilterKind::Median => "mediana",
        MaskFilterKind::Opening => "otwarcie",
        MaskFilterKind::Closing => "domknięcie",
    }
}

/// Polish description of one filter step, e.g. `mediana r=1 (okno 3×3)`.
#[must_use]
pub fn describe_mask_filter(filter: MaskFilter) -> String {
    let size = filter.window_size();
    format!(
        "{} r={} (okno {size}×{size})",
        mask_filter_kind_label(filter.kind()),
        filter.radius()
    )
}

/// Polish description of ordered steps, or `wyłączony` when the list is empty.
#[must_use]
pub fn describe_preprocessing(steps: &[MaskFilter]) -> String {
    if steps.is_empty() {
        return "wyłączony".to_owned();
    }
    steps
        .iter()
        .map(|&filter| describe_mask_filter(filter))
        .collect::<Vec<_>>()
        .join(" → ")
}

/// Applies `steps` to `mask` and compares the result with the input.
pub fn compare_mask_preprocessing(
    mask: &BinaryMask,
    steps: &[MaskFilter],
    cancel: &AtomicBool,
) -> Result<PreprocessingComparison, AppError> {
    let preprocessor = MaskFilterPreprocessor::new(steps.to_vec());
    Ok(PreprocessingComparison::compute(
        mask,
        &preprocessor,
        cancel,
    )?)
}

/// Parses an ASCII `#`/`.` mask and compares it before and after `steps`.
pub fn compare_ascii_mask_preprocessing(
    ascii_mask: &str,
    steps: &[MaskFilter],
) -> Result<PreprocessingComparison, AppError> {
    let mask = mask_from_ascii(ascii_mask)?;
    compare_mask_preprocessing(&mask, steps, &AtomicBool::new(false))
}

/// Loads an ASCII `#`/`.` mask file and compares it before and after `steps`.
pub fn compare_file_mask_preprocessing(
    path: &Path,
    steps: &[MaskFilter],
) -> Result<PreprocessingComparison, AppError> {
    let mask = read_ascii_mask_file(path)?;
    compare_mask_preprocessing(&mask, steps, &AtomicBool::new(false))
}

/// Formats a before/after comparison as a Polish text report for CLI output.
#[must_use]
pub fn format_preprocessing_comparison_text(
    comparison: &PreprocessingComparison,
    steps: &[MaskFilter],
) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "Preprocessing: {}", describe_preprocessing(steps));
    let _ = writeln!(
        out,
        "Wymiary maski: {} × {}",
        comparison.before.width(),
        comparison.before.height()
    );
    let _ = writeln!(
        out,
        "Komórki 1 przed / po: {} / {}",
        comparison.before.foreground_count(),
        comparison.after.foreground_count()
    );
    let _ = writeln!(
        out,
        "Usunięte komórki (1 → 0): {}",
        comparison.removed_cells
    );
    let _ = writeln!(out, "Dodane komórki (0 → 1): {}", comparison.added_cells);
    let _ = writeln!(
        out,
        "Składowe 8-spójne przed / po: {} / {}",
        comparison.components_before, comparison.components_after
    );
    let _ = writeln!(
        out,
        "Zamknięte dziury tła przed / po: {} / {}",
        comparison.holes_before, comparison.holes_after
    );
    if !comparison.preserves_topology() {
        out.push_str(
            "Uwaga: filtr zmienił liczbę składowych lub dziur – mógł usunąć znaczącą strukturę.\n",
        );
    }
    out.push_str("Różnice (# bez zmian 1, . bez zmian 0, - usunięta, + dodana):\n");
    out.push_str(&comparison.to_diff_ascii());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_filter_specifications() {
        assert_eq!(
            parse_mask_filter("median"),
            Ok(MaskFilter::new(MaskFilterKind::Median, 1).unwrap())
        );
        assert_eq!(
            parse_mask_filter(" opening : 2 "),
            Ok(MaskFilter::new(MaskFilterKind::Opening, 2).unwrap())
        );
        assert_eq!(
            parse_mask_filter("closing:3"),
            Ok(MaskFilter::new(MaskFilterKind::Closing, 3).unwrap())
        );
        assert_eq!(
            parse_mask_filter("blur:1"),
            Err(AppError::InvalidMaskFilter("blur:1".to_owned()))
        );
        assert_eq!(
            parse_mask_filter("median:x"),
            Err(AppError::InvalidMaskFilter("median:x".to_owned()))
        );
        assert_eq!(
            parse_mask_filter("median:4"),
            Err(AppError::MaskFilterRadiusOutOfRange {
                radius: 4,
                min: 1,
                max: 3
            })
        );
    }

    #[test]
    fn describes_steps_in_polish() {
        assert_eq!(describe_preprocessing(&[]), "wyłączony");
        let steps = [
            MaskFilter::new(MaskFilterKind::Closing, 1).unwrap(),
            MaskFilter::new(MaskFilterKind::Opening, 2).unwrap(),
        ];
        assert_eq!(
            describe_preprocessing(&steps),
            "domknięcie r=1 (okno 3×3) → otwarcie r=2 (okno 5×5)"
        );
    }

    #[test]
    fn reports_broken_thin_connection_in_text() {
        let steps = [MaskFilter::new(MaskFilterKind::Opening, 1).unwrap()];
        let comparison = compare_ascii_mask_preprocessing(
            "
            ...........
            .###...###.
            .#########.
            .###...###.
            ...........
            ",
            &steps,
        )
        .unwrap();
        let text = format_preprocessing_comparison_text(&comparison, &steps);
        assert!(text.contains("Preprocessing: otwarcie r=1 (okno 3×3)"));
        assert!(text.contains("Usunięte komórki (1 → 0): 3"));
        assert!(text.contains("Składowe 8-spójne przed / po: 1 / 2"));
        assert!(text.contains("Uwaga: filtr zmienił liczbę składowych"));
        assert!(text.ends_with(".###---###.\n.###...###.\n..........."));
    }

    #[test]
    fn disabled_preprocessing_leaves_mask_unchanged() {
        let comparison = compare_ascii_mask_preprocessing("#.#\n.#.\n#.#", &[]).unwrap();
        assert!(comparison.is_unchanged());
        assert!(comparison.preserves_topology());
        assert_eq!(comparison.before, comparison.after);
    }
}
