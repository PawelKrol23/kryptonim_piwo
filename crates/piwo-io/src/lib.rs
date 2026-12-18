//! Versioned `LevelMap` file format, `MapLibrary` index, `AnalysisResult` export,
//! and image decoding into raw RGB8 buffers.

#![forbid(unsafe_code)]

mod image_import;
mod level_map_file;
mod map_library_index;

use std::path::{Path, PathBuf};

use piwo_analysis::{AnalysisError, AnalysisResult, BinaryMask, mask_from_ascii};
use thiserror::Error;

pub use image_import::{ImageImportError, decode_image, read_image};
pub use level_map_file::{
    LEVEL_MAP_FORMAT_VERSION, LevelMapFileError, MalformedKind, level_map_from_json,
    level_map_to_json, load_level_map, save_level_map,
};
pub use map_library_index::{
    MAP_LIBRARY_FORMAT_VERSION, MapLibraryEntry, MapLibraryIndex, MapLibraryIndexError,
};

/// I/O and serialization errors returned by `piwo-io`.
#[derive(Debug, Error)]
pub enum IoError {
    /// Failed to read or write a filesystem path.
    #[error("failed to access file '{path}': {source}")]
    FileAccess {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    /// JSON serialization or deserialization failed.
    #[error("JSON serialization error: {0}")]
    Json(#[from] serde_json::Error),

    /// Input mask failed validation after reading.
    #[error("invalid mask data: {0}")]
    InvalidMask(#[from] AnalysisError),
}

/// Reads an ASCII binary mask (`#` = `1`, `.` = `0`) from a UTF-8 file on disk.
pub fn read_ascii_mask_file(path: &Path) -> Result<BinaryMask, IoError> {
    let content = std::fs::read_to_string(path).map_err(|source| IoError::FileAccess {
        path: path.to_path_buf(),
        source,
    })?;
    Ok(mask_from_ascii(&content)?)
}

/// Serializes an `AnalysisResult` into deterministic, human-readable pretty JSON.
pub fn serialize_analysis_result_json(result: &AnalysisResult) -> Result<String, IoError> {
    Ok(serde_json::to_string_pretty(result)?)
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicBool;

    use piwo_analysis::{
        AnalysisPipeline, CrossingNumberClassifier, MaskPolarity, NoOpPreprocessor,
        PassThroughThinning,
    };

    use super::*;

    #[test]
    fn reads_ascii_mask_from_temp_file_and_serializes_deterministic_json() {
        let dir = tempfile::tempdir().unwrap();
        let mask_path = dir.path().join("branch.mask");
        std::fs::write(&mask_path, "#.#\n.#.\n.#.\n").unwrap();

        let mask = read_ascii_mask_file(&mask_path).unwrap();
        let cancel = AtomicBool::new(false);
        let classifier = CrossingNumberClassifier::new();
        let pipeline = AnalysisPipeline::new(&NoOpPreprocessor, &PassThroughThinning, &classifier);
        let result = pipeline
            .run("branch.mask", 1, MaskPolarity::Terrain, &mask, &cancel)
            .unwrap();

        let json_first = serialize_analysis_result_json(&result).unwrap();
        let json_second = serialize_analysis_result_json(&result).unwrap();
        assert_eq!(json_first, json_second);
        assert!(json_first.contains("\"source_id\": \"branch.mask\""));
        assert!(json_first.contains("\"Bifurcation\""));
    }
}
