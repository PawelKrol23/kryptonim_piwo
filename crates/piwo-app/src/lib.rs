//! Application use cases: `LevelMap` lifecycle and editing, image import into a `Structure`,
//! `LevelMap` to `BinaryMask` conversion, headless analysis execution, background analysis
//! worker, and `MapLibrary`.
//!
//! Serves as the single entry point for `piwo-gui` and `piwo-cli`.

#![forbid(unsafe_code)]

mod analysis;
mod error;
mod import;
mod labels;
mod library;
mod mask_conversion;
mod preprocessing;
mod session;
mod terrain_variants;
mod thinning_comparison;
pub use terrain_variants::terrain_variant_details;
pub use thinning_comparison::{
    COMPARED_THINNING_METHODS, ThinningComparison, ThinningRun, compare_thinning_methods,
    format_thinning_comparison_text, thinning_benchmark_mask, thinning_comparison_examples,
    thinning_method_label, thinning_method_source,
};

pub use analysis::{
    BuiltinThinning, HeadlessAnalysisOptions, analyze_level_map, analyze_occupied_terrain,
    format_analysis_result_json, format_analysis_result_text, run_headless_ascii_analysis,
    run_headless_file_analysis, run_headless_mask_analysis, run_mask_analysis_with,
};
pub use error::AppError;
pub use import::{
    ImageSelection, ImportError, ImportSettings, StructureParams, load_image, preview_mask,
    structure_from_mask,
};
pub use labels::{layer_kind_label, object_type_label, terrain_type_label, tool_label};
pub use library::{
    LibraryGroup, LibraryGrouping, LibraryOpen, LibrarySort, LibrarySortKey, MAP_LIBRARY_FILE_NAME,
    MapLibrary, NEVER_OPENED_GROUP_LABEL, format_last_opened,
};
pub use mask_conversion::{
    MaskConversionSource, convert_level_map_to_mask, format_binary_mask_preview,
    format_mask_zero_one_matrix,
};
pub use piwo_analysis::{
    AnalysisError, AnalysisPipeline, AnalysisResult, AnalysisSettings, BinaryMask,
    BoundaryConvention, CLOCKWISE_NEIGHBOR_OFFSETS, CellChange, CoordinateTransform,
    CrossingNumber, CrossingNumberClassifier, Descriptor, FeaturePoint, FeaturePointCategory,
    FeaturePointClassifier, Foreground, GuoHallThinning, ImagePreprocessingSettings,
    LocalClassification, MAX_FILTER_RADIUS, MIN_FILTER_RADIUS, MaskFilter, MaskFilterKind,
    MaskFilterPreprocessor, MaskPolarity, MaskPreprocessor, NoOpPreprocessor, PassThroughThinning,
    PreprocessingComparison, RgbImage, SegmentationSettings, SequentialThinning, Skeleton,
    ThinningMethod, Threshold, check_cancelled, clockwise_neighbors, compute_crossing_number,
    count_connected_components_8, count_enclosed_holes_4, inspect_skeleton_point, mask_from_ascii,
};
pub use piwo_domain::{
    Cell, DEFAULT_MAP_NAME, DEFAULT_OBJECT_LAYER_NAME, DEFAULT_TERRAIN_LAYER_NAME, Dimensions,
    GameplayObject, Grid, Layer, LayerId, LayerKind, LevelMap, MAX_DIMENSION, MapChanged,
    ObjectType, PlacedElement, Position, Selection, Structure, StructureElement, TerrainElement,
    TerrainType, Tool,
};
pub use piwo_io::MapLibraryEntry;
pub use preprocessing::{
    PreprocessingExample, compare_ascii_mask_preprocessing, compare_file_mask_preprocessing,
    compare_mask_preprocessing, describe_mask_filter, describe_preprocessing,
    format_preprocessing_comparison_text, mask_filter_kind_label, parse_mask_filter,
};
pub use session::{EditorSession, FreeSpaceAnalysis};
