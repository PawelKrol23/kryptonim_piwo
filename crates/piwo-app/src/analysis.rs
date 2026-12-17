//! Headless analysis execution and `LevelMap` terrain/free-space analysis
//! (`PIWO05`, `PIWO06`, `PIWO21`).

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use piwo_analysis::{
    AnalysisPipeline, AnalysisResult, BinaryMask, CrossingNumberClassifier, FeaturePointCategory,
    GuoHallThinning, MaskFilter, MaskFilterPreprocessor, MaskPolarity, PassThroughThinning,
    mask_from_ascii,
};
use piwo_domain::{LayerId, LevelMap, Selection};
use piwo_io::{read_ascii_mask_file, serialize_analysis_result_json};

use crate::error::AppError;
use crate::mask_conversion::{MaskConversionSource, convert_level_map_to_mask};
use crate::preprocessing::describe_preprocessing;

/// Built-in selectable `ThinningMethod` identifiers for headless and editor runs.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum BuiltinThinning {
    /// Parallel two-subiteration 8-connected Guo–Hall (1989) thinning (`PIWO06`).
    #[default]
    GuoHall,
    /// Identity adapter wrapping an already-thin 1px mask as a `Skeleton` (`PIWO21`).
    PassThrough,
}

impl BuiltinThinning {
    /// Parses a method name (`"guo-hall"` or `"pass-through"`).
    pub fn from_name(name: &str) -> Result<Self, AppError> {
        match name.trim() {
            GuoHallThinning::METHOD_NAME => Ok(Self::GuoHall),
            "pass-through" => Ok(Self::PassThrough),
            other => Err(AppError::UnknownAnalysisMethod(other.to_owned())),
        }
    }
}

/// Configuration for a headless mask analysis invocation (`PIWO21`).
#[derive(Debug, Clone)]
pub struct HeadlessAnalysisOptions {
    pub source_id: String,
    pub source_version: u64,
    pub polarity: MaskPolarity,
    pub thinning: BuiltinThinning,
    pub include_path_points: bool,
    /// `Preprocessing` steps applied before `Thinning`; empty disables filtering (`PIWO05`).
    pub preprocessing: Vec<MaskFilter>,
}

impl Default for HeadlessAnalysisOptions {
    fn default() -> Self {
        Self {
            source_id: "headless-mask".to_owned(),
            source_version: 0,
            polarity: MaskPolarity::Terrain,
            thinning: BuiltinThinning::GuoHall,
            include_path_points: false,
            preprocessing: Vec::new(),
        }
    }
}

/// Runs analysis on a `BinaryMask` using an `AnalysisPipeline` composed from explicit
/// trait contracts. Requires no windowing context and no dependency-injection container.
pub fn run_mask_analysis_with(
    source_id: impl Into<String>,
    source_version: u64,
    polarity: MaskPolarity,
    mask: &BinaryMask,
    pipeline: &AnalysisPipeline<'_>,
    cancel: &AtomicBool,
) -> Result<AnalysisResult, AppError> {
    Ok(pipeline.run(source_id, source_version, polarity, mask, cancel)?)
}

/// Runs headless analysis on an in-memory `BinaryMask` using `HeadlessAnalysisOptions`.
pub fn run_headless_mask_analysis(
    mask: &BinaryMask,
    options: &HeadlessAnalysisOptions,
    cancel: &AtomicBool,
) -> Result<AnalysisResult, AppError> {
    let preprocessor = MaskFilterPreprocessor::new(options.preprocessing.clone());
    let classifier =
        CrossingNumberClassifier::with_include_path_points(options.include_path_points);

    match options.thinning {
        BuiltinThinning::GuoHall => {
            let thinning = GuoHallThinning;
            let pipeline = AnalysisPipeline::new(&preprocessor, &thinning, &classifier);
            run_mask_analysis_with(
                options.source_id.clone(),
                options.source_version,
                options.polarity,
                mask,
                &pipeline,
                cancel,
            )
        }
        BuiltinThinning::PassThrough => {
            let thinning = PassThroughThinning;
            let pipeline = AnalysisPipeline::new(&preprocessor, &thinning, &classifier);
            run_mask_analysis_with(
                options.source_id.clone(),
                options.source_version,
                options.polarity,
                mask,
                &pipeline,
                cancel,
            )
        }
    }
}

/// Converts a `LevelMap` snapshot into a `BinaryMask` according to `source`, applies
/// `preprocessing` steps and executes thinning and `CrossingNumber` classification
/// (`PIWO02` / `PIWO06` shared engine).
pub fn analyze_level_map(
    map: &LevelMap,
    source: &MaskConversionSource,
    thinning: BuiltinThinning,
    preprocessing: &[MaskFilter],
    cancel: &AtomicBool,
) -> Result<AnalysisResult, AppError> {
    let mask = convert_level_map_to_mask(map, source)?;
    let options = HeadlessAnalysisOptions {
        source_id: map.id().to_string(),
        source_version: map.version(),
        polarity: source.polarity,
        thinning,
        include_path_points: false,
        preprocessing: preprocessing.to_vec(),
    };
    run_headless_mask_analysis(&mask, &options, cancel)
}

/// Computes `Skeleton` and `FeaturePoint` results for the occupied-terrain mask of the
/// selected `Layer`s in `map` (`PIWO06`).
pub fn analyze_occupied_terrain(
    map: &LevelMap,
    selected_layers: BTreeSet<LayerId>,
    selection: Option<Selection>,
    cancel: &AtomicBool,
) -> Result<AnalysisResult, AppError> {
    let source = MaskConversionSource {
        selection,
        selected_layers,
        polarity: MaskPolarity::Terrain,
    };
    analyze_level_map(map, &source, BuiltinThinning::GuoHall, &[], cancel)
}

/// Parses an ASCII `#`/`.` mask string and runs headless analysis without creating a window.
pub fn run_headless_ascii_analysis(
    ascii_mask: &str,
    options: &HeadlessAnalysisOptions,
) -> Result<AnalysisResult, AppError> {
    let mask = mask_from_ascii(ascii_mask)?;
    let cancel = AtomicBool::new(false);
    run_headless_mask_analysis(&mask, options, &cancel)
}

/// Loads an ASCII `#`/`.` mask file from disk and runs headless analysis.
pub fn run_headless_file_analysis(
    path: &Path,
    options: &HeadlessAnalysisOptions,
) -> Result<AnalysisResult, AppError> {
    let mask = read_ascii_mask_file(path)?;
    let cancel = AtomicBool::new(false);
    run_headless_mask_analysis(&mask, options, &cancel)
}

/// Formats an `AnalysisResult` as pretty JSON via `piwo-io`.
pub fn format_analysis_result_json(result: &AnalysisResult) -> Result<String, AppError> {
    Ok(serialize_analysis_result_json(result)?)
}

/// Formats an `AnalysisResult` as a human-readable Polish text report for CLI output.
#[must_use]
pub fn format_analysis_result_text(result: &AnalysisResult) -> String {
    let mut out = String::new();
    let polarity_pl = match result.settings.polarity {
        MaskPolarity::Terrain => "Teren (Terrain)",
        MaskPolarity::FreeSpace => "Wolna przestrzeń (FreeSpace)",
    };

    let _ = writeln!(
        out,
        "Źródło: {} (wersja v{})",
        result.source_id, result.source_version
    );
    let _ = writeln!(
        out,
        "Wymiary maski: {} × {} (przesunięcie: ({}, {}), skala: {})",
        result.mask.width(),
        result.mask.height(),
        result.transform.offset_x(),
        result.transform.offset_y(),
        result.transform.scale()
    );
    let _ = writeln!(out, "Polaryzacja: {polarity_pl}");
    let _ = writeln!(
        out,
        "Metody: preprocessing={}, thinning={}, klasyfikacja={}",
        result.settings.preprocessing_method,
        result.settings.thinning_method,
        result.settings.classifier_method
    );
    let _ = writeln!(
        out,
        "Preprocessing: {}",
        describe_preprocessing(&result.settings.preprocessing_steps)
    );
    let _ = writeln!(out, "Piksele szkieletu: {}", result.skeleton.pixel_count());
    let _ = writeln!(
        out,
        "Punkty charakterystyczne ({}):",
        result.feature_points.len()
    );

    for fp in &result.feature_points {
        let (doc_x, doc_y) = fp.document_coords(result.transform);
        let category_pl = match fp.category {
            FeaturePointCategory::Isolated => "Izolowany (Isolated)",
            FeaturePointCategory::Endpoint => "Zakończenie (Endpoint)",
            FeaturePointCategory::PathPoint => "Punkt ścieżki (PathPoint)",
            FeaturePointCategory::Bifurcation => "Rozgałęzienie (Bifurcation)",
            FeaturePointCategory::Crossing => "Skrzyżowanie (Crossing)",
        };
        let boundary_tag = if fp.at_boundary { " [brzeg]" } else { "" };
        let _ = writeln!(
            out,
            "  - maska=({}, {}), dokument=({}, {}): CN={}, {}{}",
            fp.x,
            fp.y,
            doc_x,
            doc_y,
            fp.crossing_number.value(),
            category_pl,
            boundary_tag
        );
    }

    out.push_str("Szkielet (ASCII):\n");
    out.push_str(&result.skeleton.to_ascii());
    out
}

#[cfg(test)]
mod tests {
    use piwo_analysis::{MaskPreprocessor, Skeleton, ThinningMethod};

    use super::*;

    struct InvertedMaskPreprocessor;

    impl MaskPreprocessor for InvertedMaskPreprocessor {
        fn name(&self) -> &'static str {
            "invert-test"
        }

        fn preprocess(
            &self,
            mask: &BinaryMask,
            _cancel: &AtomicBool,
        ) -> Result<BinaryMask, piwo_analysis::AnalysisError> {
            let inverted: Vec<u8> = mask.values().iter().map(|&v| u8::from(v == 0)).collect();
            Ok(BinaryMask::new(mask.width(), mask.height(), inverted)?
                .with_transform(mask.transform()))
        }
    }

    struct EmptySkeletonThinning;

    impl ThinningMethod for EmptySkeletonThinning {
        fn name(&self) -> &'static str {
            "empty-skeleton-test"
        }

        fn thin(
            &self,
            mask: &BinaryMask,
            _cancel: &AtomicBool,
        ) -> Result<Skeleton, piwo_analysis::AnalysisError> {
            Ok(Skeleton::from_mask(
                BinaryMask::zeros(mask.width(), mask.height())?.with_transform(mask.transform()),
            ))
        }
    }

    #[test]
    fn runs_headless_analysis_and_swaps_methods_via_contract() {
        // Genuine 1px-wide cross: already thin, so Guo-Hall must preserve it.
        let ascii = "
            ..#..
            ..#..
            #####
            ..#..
            ..#..
        ";
        let options = HeadlessAnalysisOptions::default();
        let baseline = run_headless_ascii_analysis(ascii, &options).unwrap();
        assert_eq!(baseline.settings.thinning_method, "guo-hall");
        assert_eq!(baseline.feature_points.len(), 5); // 4 endpoints + 1 crossing (CN=4)

        // Replace both preprocessor and thinning through explicit trait contracts
        let mask = mask_from_ascii(ascii).unwrap();
        let cancel = AtomicBool::new(false);
        let classifier = CrossingNumberClassifier::new();
        let custom_pipeline = AnalysisPipeline::new(
            &InvertedMaskPreprocessor,
            &EmptySkeletonThinning,
            &classifier,
        );
        let replaced = run_mask_analysis_with(
            "custom-run",
            7,
            MaskPolarity::FreeSpace,
            &mask,
            &custom_pipeline,
            &cancel,
        )
        .unwrap();

        assert_eq!(replaced.settings.preprocessing_method, "invert-test");
        assert_eq!(replaced.settings.thinning_method, "empty-skeleton-test");
        assert_eq!(replaced.skeleton.pixel_count(), 0);
        assert!(replaced.feature_points.is_empty());
    }
}
