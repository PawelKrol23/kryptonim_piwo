//! Replaceable analysis method contracts and headless `AnalysisPipeline` (PIWO21).

use std::sync::atomic::{AtomicBool, Ordering};

use serde::{Deserialize, Serialize};

use crate::descriptor::Descriptor;
use crate::error::AnalysisError;
use crate::feature_point::{FeaturePoint, FeaturePointCategory, inspect_skeleton_point};
use crate::mask::{BinaryMask, BoundaryConvention, CoordinateTransform, MaskPolarity};
use crate::mask_preprocessing::MaskFilter;
use crate::skeleton::Skeleton;

/// Explicit contract for preparing or filtering a `BinaryMask` prior to `Thinning` (`PIWO05`, `PIWO21`).
pub trait MaskPreprocessor: Send + Sync {
    /// Stable identifier recorded in `AnalysisSettings`.
    fn name(&self) -> &'static str;

    /// Ordered `MaskFilter` steps with their parameters, recorded in `AnalysisSettings`.
    ///
    /// Empty for preprocessors that are not built from `MaskFilter` steps.
    fn steps(&self) -> Vec<MaskFilter> {
        Vec::new()
    }

    /// Transforms an input `BinaryMask`, checking `cancel` periodically.
    fn preprocess(
        &self,
        mask: &BinaryMask,
        cancel: &AtomicBool,
    ) -> Result<BinaryMask, AnalysisError>;
}

/// Explicit contract for thinning a `BinaryMask` into a `Skeleton` (`PIWO02`, `PIWO06`, `PIWO15`, `PIWO21`).
pub trait ThinningMethod: Send + Sync {
    /// Stable method identifier recorded in `AnalysisSettings`.
    fn name(&self) -> &'static str;

    /// Computes a `Skeleton` from `mask`, returning `Err(AnalysisError::Cancelled)` if interrupted.
    fn thin(&self, mask: &BinaryMask, cancel: &AtomicBool) -> Result<Skeleton, AnalysisError>;
}

/// Explicit contract for extracting `FeaturePoint` items from a `Skeleton` (`PIWO06`, `PIWO21`).
pub trait FeaturePointClassifier: Send + Sync {
    /// Stable classifier identifier recorded in `AnalysisSettings`.
    fn name(&self) -> &'static str;

    /// Classifies points on `skeleton` in deterministic order.
    fn classify(
        &self,
        skeleton: &Skeleton,
        cancel: &AtomicBool,
    ) -> Result<Vec<FeaturePoint>, AnalysisError>;
}

/// Disabled / identity `MaskPreprocessor` leaving the `BinaryMask` unchanged.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoOpPreprocessor;

impl MaskPreprocessor for NoOpPreprocessor {
    fn name(&self) -> &'static str {
        "none"
    }

    fn preprocess(
        &self,
        mask: &BinaryMask,
        cancel: &AtomicBool,
    ) -> Result<BinaryMask, AnalysisError> {
        check_cancelled(cancel)?;
        Ok(mask.clone())
    }
}

/// Baseline `ThinningMethod` that wraps an already-thin `BinaryMask` directly as a `Skeleton`.
///
/// Useful for testing `CrossingNumber` classification and pipeline orchestration independently
/// of specific iterative thinning algorithms (`Zhang-Suen`, `K3M`).
#[derive(Debug, Clone, Copy, Default)]
pub struct PassThroughThinning;

impl ThinningMethod for PassThroughThinning {
    fn name(&self) -> &'static str {
        "pass-through"
    }

    fn thin(&self, mask: &BinaryMask, cancel: &AtomicBool) -> Result<Skeleton, AnalysisError> {
        check_cancelled(cancel)?;
        Ok(Skeleton::from_mask(mask.clone()))
    }
}

/// Deterministic row-major `CrossingNumber` classifier (`Contract 5` and `Contract 6`).
#[derive(Debug, Clone, Copy, Default)]
pub struct CrossingNumberClassifier {
    include_path_points: bool,
}

impl CrossingNumberClassifier {
    /// Classifier emitting structural feature points (`Isolated`, `Endpoint`, `Bifurcation`, `Crossing`).
    #[must_use]
    pub const fn new() -> Self {
        Self {
            include_path_points: false,
        }
    }

    /// Classifier that optionally includes ordinary `PathPoint` (`CN = 2`) pixels as well.
    #[must_use]
    pub const fn with_include_path_points(include_path_points: bool) -> Self {
        Self {
            include_path_points,
        }
    }

    /// Whether ordinary `PathPoint` (`CN = 2`) pixels are included in output `FeaturePoint` lists.
    #[must_use]
    pub const fn includes_path_points(self) -> bool {
        self.include_path_points
    }
}

impl FeaturePointClassifier for CrossingNumberClassifier {
    fn name(&self) -> &'static str {
        if self.include_path_points {
            "crossing-number-all"
        } else {
            "crossing-number"
        }
    }

    fn classify(
        &self,
        skeleton: &Skeleton,
        cancel: &AtomicBool,
    ) -> Result<Vec<FeaturePoint>, AnalysisError> {
        let mut points = Vec::new();
        for y in 0..skeleton.height() {
            check_cancelled(cancel)?;
            for x in 0..skeleton.width() {
                let Some(local) = inspect_skeleton_point(skeleton, x, y)? else {
                    continue;
                };
                let should_emit = match local.category {
                    FeaturePointCategory::Isolated
                    | FeaturePointCategory::Endpoint
                    | FeaturePointCategory::Bifurcation
                    | FeaturePointCategory::Crossing => true,
                    FeaturePointCategory::PathPoint => self.include_path_points,
                };
                if should_emit {
                    points.push(FeaturePoint {
                        x: local.x,
                        y: local.y,
                        crossing_number: local.crossing_number,
                        category: local.category,
                        at_boundary: local.at_boundary,
                    });
                }
            }
        }
        Ok(points)
    }
}

/// Immutable record of configuration used to produce an `AnalysisResult`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnalysisSettings {
    pub polarity: MaskPolarity,
    pub boundary: BoundaryConvention,
    pub preprocessing_method: String,
    /// `Preprocessing` steps applied before `Thinning`, in order (`PIWO05`); empty when disabled.
    #[serde(default)]
    pub preprocessing_steps: Vec<MaskFilter>,
    pub thinning_method: String,
    pub classifier_method: String,
}

/// Immutable result of running geometry analysis on a specific source snapshot and version.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnalysisResult {
    pub source_id: String,
    pub source_version: u64,
    pub settings: AnalysisSettings,
    pub transform: CoordinateTransform,
    pub mask: BinaryMask,
    pub skeleton: Skeleton,
    pub feature_points: Vec<FeaturePoint>,
    pub descriptor: Option<Descriptor>,
}

/// Composable headless analysis runner parameterized by explicit method contracts
/// without requiring any dependency-injection container (`PIWO21`).
pub struct AnalysisPipeline<'a> {
    preprocessor: &'a dyn MaskPreprocessor,
    thinning: &'a dyn ThinningMethod,
    classifier: &'a dyn FeaturePointClassifier,
}

impl<'a> AnalysisPipeline<'a> {
    /// Assembles a pipeline from explicit algorithm trait references.
    #[must_use]
    pub fn new(
        preprocessor: &'a dyn MaskPreprocessor,
        thinning: &'a dyn ThinningMethod,
        classifier: &'a dyn FeaturePointClassifier,
    ) -> Self {
        Self {
            preprocessor,
            thinning,
            classifier,
        }
    }

    /// Executes preprocessing, thinning, and feature-point classification on `input_mask`.
    pub fn run(
        &self,
        source_id: impl Into<String>,
        source_version: u64,
        polarity: MaskPolarity,
        input_mask: &BinaryMask,
        cancel: &AtomicBool,
    ) -> Result<AnalysisResult, AnalysisError> {
        check_cancelled(cancel)?;
        let transform = input_mask.transform();
        let prepared_mask = self
            .preprocessor
            .preprocess(input_mask, cancel)?
            .with_transform(transform);
        let skeleton = self.thinning.thin(&prepared_mask, cancel)?;
        let feature_points = self.classifier.classify(&skeleton, cancel)?;

        let settings = AnalysisSettings {
            polarity,
            boundary: BoundaryConvention::ZeroPadding,
            preprocessing_method: self.preprocessor.name().to_owned(),
            preprocessing_steps: self.preprocessor.steps(),
            thinning_method: self.thinning.name().to_owned(),
            classifier_method: self.classifier.name().to_owned(),
        };

        Ok(AnalysisResult {
            source_id: source_id.into(),
            source_version,
            settings,
            transform,
            mask: prepared_mask,
            skeleton,
            feature_points,
            descriptor: None,
        })
    }
}

/// Checks a cancellation flag and returns `Err(AnalysisError::Cancelled)` if set.
pub fn check_cancelled(cancel: &AtomicBool) -> Result<(), AnalysisError> {
    if cancel.load(Ordering::Relaxed) {
        return Err(AnalysisError::Cancelled);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::mask::mask_from_ascii;

    use super::*;

    /// Custom `ThinningMethod` used to verify contract-based replacement without modifying
    /// `AnalysisPipeline`. Clears any isolated `CN = 0` pixels before returning a `Skeleton`.
    struct ClearIsolatedThinning;

    impl ThinningMethod for ClearIsolatedThinning {
        fn name(&self) -> &'static str {
            "clear-isolated-test"
        }

        fn thin(&self, mask: &BinaryMask, cancel: &AtomicBool) -> Result<Skeleton, AnalysisError> {
            check_cancelled(cancel)?;
            let initial = Skeleton::from_mask(mask.clone());
            let mut cleaned = mask.clone();
            for y in 0..mask.height() {
                for x in 0..mask.width() {
                    if let Some(info) = inspect_skeleton_point(&initial, x, y)?
                        && info.category == FeaturePointCategory::Isolated
                    {
                        cleaned.set(x, y, false)?;
                    }
                }
            }
            Ok(Skeleton::from_mask(cleaned))
        }
    }

    #[test]
    fn replaces_thinning_method_through_explicit_trait_contract() {
        let mask = mask_from_ascii(
            "
            #....
            ..#..
            ..#..
            ..#..
            .....
            ",
        )
        .unwrap();
        let cancel = AtomicBool::new(false);
        let pre = NoOpPreprocessor;
        let pass = PassThroughThinning;
        let clear_isolated = ClearIsolatedThinning;
        let classifier = CrossingNumberClassifier::new();

        let baseline_res = AnalysisPipeline::new(&pre, &pass, &classifier)
            .run("sample", 1, MaskPolarity::Terrain, &mask, &cancel)
            .unwrap();
        assert_eq!(baseline_res.settings.thinning_method, "pass-through");
        assert_eq!(baseline_res.feature_points.len(), 3); // 1 isolated + 2 endpoints

        let replaced_res = AnalysisPipeline::new(&pre, &clear_isolated, &classifier)
            .run("sample", 1, MaskPolarity::Terrain, &mask, &cancel)
            .unwrap();
        assert_eq!(replaced_res.settings.thinning_method, "clear-isolated-test");
        assert_eq!(replaced_res.feature_points.len(), 2); // only the 2 endpoints remain
        assert!(
            replaced_res
                .feature_points
                .iter()
                .all(|fp| fp.category == FeaturePointCategory::Endpoint)
        );
    }

    #[test]
    fn records_preprocessing_steps_and_thins_prepared_mask() {
        use crate::mask_preprocessing::{MaskFilterKind, MaskFilterPreprocessor};

        // A 1-cell spur on a 3-cell wall; opening removes it before thinning.
        let mask = mask_from_ascii(
            "
            ..........
            .#######..
            .########.
            .#######..
            ..........
            ",
        )
        .unwrap();
        let opening = MaskFilter::new(MaskFilterKind::Opening, 1).unwrap();
        let pre = MaskFilterPreprocessor::new(vec![opening]);
        let thin = PassThroughThinning;
        let classifier = CrossingNumberClassifier::new();

        let res = AnalysisPipeline::new(&pre, &thin, &classifier)
            .run(
                "spur",
                3,
                MaskPolarity::Terrain,
                &mask,
                &AtomicBool::new(false),
            )
            .unwrap();
        assert_eq!(res.settings.preprocessing_method, "mask-filters");
        assert_eq!(res.settings.preprocessing_steps, vec![opening]);
        assert_eq!(res.mask.foreground_count(), 21);
        assert_eq!(res.mask.get(8, 2), Ok(0));

        let disabled = AnalysisPipeline::new(&NoOpPreprocessor, &thin, &classifier)
            .run(
                "spur",
                3,
                MaskPolarity::Terrain,
                &mask,
                &AtomicBool::new(false),
            )
            .unwrap();
        assert_eq!(disabled.settings.preprocessing_method, "none");
        assert!(disabled.settings.preprocessing_steps.is_empty());
        assert_eq!(disabled.mask, mask);
    }

    #[test]
    fn respects_cancellation_token_without_partial_result() {
        let mask = mask_from_ascii(
            "
            .#.
            ###
            .#.
            ",
        )
        .unwrap();
        let cancel = AtomicBool::new(true);
        let pre = NoOpPreprocessor;
        let thin = PassThroughThinning;
        let classifier = CrossingNumberClassifier::new();

        let res = AnalysisPipeline::new(&pre, &thin, &classifier).run(
            "cancelled-map",
            2,
            MaskPolarity::FreeSpace,
            &mask,
            &cancel,
        );
        assert_eq!(res, Err(AnalysisError::Cancelled));
    }
}
