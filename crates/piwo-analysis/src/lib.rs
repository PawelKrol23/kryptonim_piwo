//! Biometric and geometric algorithms on standalone input types: `BinaryMask`,
//! preprocessing, segmentation, connected components, thinning, `CrossingNumber`,
//! `FeaturePoint`, `Descriptor`, `MapSimilarity`, `AnchoredThinning`, `Route`, and IoU.
//!
//! Independent of `LevelMap` and other workspace crates.

#![forbid(unsafe_code)]

mod descriptor;
mod error;
mod feature_point;
mod mask;
mod mask_preprocessing;
mod pipeline;
mod skeleton;
mod thinning;

pub use descriptor::Descriptor;
pub use error::AnalysisError;
pub use feature_point::{
    CLOCKWISE_NEIGHBOR_OFFSETS, CrossingNumber, FeaturePoint, FeaturePointCategory,
    LocalClassification, clockwise_neighbors, compute_crossing_number, inspect_skeleton_point,
};
pub use mask::{
    BinaryMask, BoundaryConvention, CoordinateTransform, MaskPolarity, mask_from_ascii,
};
pub use mask_preprocessing::{
    CellChange, MAX_FILTER_RADIUS, MIN_FILTER_RADIUS, MaskFilter, MaskFilterKind,
    MaskFilterPreprocessor, PreprocessingComparison,
};
pub use pipeline::{
    AnalysisPipeline, AnalysisResult, AnalysisSettings, CrossingNumberClassifier,
    FeaturePointClassifier, MaskPreprocessor, NoOpPreprocessor, PassThroughThinning,
    ThinningMethod, check_cancelled,
};
pub use skeleton::Skeleton;
pub use thinning::{GuoHallThinning, count_connected_components_8, count_enclosed_holes_4};
