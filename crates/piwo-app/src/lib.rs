//! Application use cases: `LevelMap` lifecycle, `LevelMap` to `BinaryMask` conversion,
//! headless analysis execution, background analysis worker, and `MapLibrary`.
//!
//! Serves as the single entry point for `piwo-gui` and `piwo-cli`.

#![forbid(unsafe_code)]

mod analysis;
mod error;
mod mask_conversion;
mod session;

pub use analysis::{
    BuiltinThinning, HeadlessAnalysisOptions, analyze_level_map, analyze_occupied_terrain,
    format_analysis_result_json, format_analysis_result_text, run_headless_ascii_analysis,
    run_headless_file_analysis, run_headless_mask_analysis, run_mask_analysis_with,
};
pub use error::AppError;
pub use mask_conversion::{
    MaskConversionSource, convert_level_map_to_mask, format_binary_mask_preview,
    format_mask_zero_one_matrix,
};
pub use piwo_analysis::{
    AnalysisError, AnalysisPipeline, AnalysisResult, AnalysisSettings, BinaryMask,
    BoundaryConvention, CLOCKWISE_NEIGHBOR_OFFSETS, CoordinateTransform, CrossingNumber,
    CrossingNumberClassifier, Descriptor, FeaturePoint, FeaturePointCategory,
    FeaturePointClassifier, GuoHallThinning, LocalClassification, MaskPolarity, MaskPreprocessor,
    NoOpPreprocessor, PassThroughThinning, Skeleton, ThinningMethod, check_cancelled,
    clockwise_neighbors, compute_crossing_number, count_connected_components_8,
    count_enclosed_holes_4, inspect_skeleton_point, mask_from_ascii,
};
pub use piwo_domain::{
    Cell, DEFAULT_MAP_NAME, DEFAULT_TERRAIN_LAYER_NAME, Dimensions, GameplayObject, Grid, Layer,
    LayerId, LayerKind, LevelMap, MAX_DIMENSION, MapChanged, ObjectType, PlacedElement, Selection,
    TerrainElement,
};
pub use session::EditorSession;
