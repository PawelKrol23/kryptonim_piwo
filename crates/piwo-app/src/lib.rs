//! Application use cases: `LevelMap` lifecycle, `LevelMap` to `BinaryMask` conversion,
//! headless analysis execution, background analysis worker, and `MapLibrary`.
//!
//! Serves as the single entry point for `piwo-gui` and `piwo-cli`.

#![forbid(unsafe_code)]

mod analysis;
mod error;
mod labels;
mod mask_conversion;
mod preprocessing;
mod session;

pub use analysis::{
    BuiltinThinning, HeadlessAnalysisOptions, analyze_level_map, analyze_occupied_terrain,
    format_analysis_result_json, format_analysis_result_text, run_headless_ascii_analysis,
    run_headless_file_analysis, run_headless_mask_analysis, run_mask_analysis_with,
};
pub use error::AppError;
pub use labels::{layer_kind_label, object_type_label, terrain_type_label, tool_label};
pub use mask_conversion::{
    MaskConversionSource, convert_level_map_to_mask, format_binary_mask_preview,
    format_mask_zero_one_matrix,
};
pub use piwo_analysis::{
    AnalysisError, AnalysisPipeline, AnalysisResult, AnalysisSettings, BinaryMask,
    BoundaryConvention, CLOCKWISE_NEIGHBOR_OFFSETS, CellChange, CoordinateTransform,
    CrossingNumber, CrossingNumberClassifier, Descriptor, FeaturePoint, FeaturePointCategory,
    FeaturePointClassifier, GuoHallThinning, LocalClassification, MAX_FILTER_RADIUS,
    MIN_FILTER_RADIUS, MaskFilter, MaskFilterKind, MaskFilterPreprocessor, MaskPolarity,
    MaskPreprocessor, NoOpPreprocessor, PassThroughThinning, PreprocessingComparison, Skeleton,
    ThinningMethod, check_cancelled, clockwise_neighbors, compute_crossing_number,
    count_connected_components_8, count_enclosed_holes_4, inspect_skeleton_point, mask_from_ascii,
};
pub use piwo_domain::{
    Cell, DEFAULT_MAP_NAME, DEFAULT_OBJECT_LAYER_NAME, DEFAULT_TERRAIN_LAYER_NAME, Dimensions,
    GameplayObject, Grid, Layer, LayerId, LayerKind, LevelMap, MAX_DIMENSION, MapChanged,
    ObjectType, PlacedElement, Selection, TerrainElement, TerrainType, Tool,
};
pub use preprocessing::{
    PreprocessingExample, compare_ascii_mask_preprocessing, compare_file_mask_preprocessing,
    compare_mask_preprocessing, describe_mask_filter, describe_preprocessing,
    format_preprocessing_comparison_text, mask_filter_kind_label, parse_mask_filter,
};
pub use session::EditorSession;
