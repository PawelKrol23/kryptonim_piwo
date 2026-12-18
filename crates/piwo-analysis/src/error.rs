//! Error types returned by `piwo-analysis` algorithms and data constructors.

use thiserror::Error;

/// Errors produced during `BinaryMask` validation or geometric analysis.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AnalysisError {
    /// Mask width or height is zero, or `width * height` overflows `usize`.
    #[error("mask dimensions must be positive, got {width}x{height}")]
    InvalidDimensions { width: u32, height: u32 },

    /// Coordinate transform scale factor must be positive (`>= 1`).
    #[error("coordinate transform scale must be positive, got {scale}")]
    InvalidScale { scale: u32 },

    /// Flat buffer length does not equal `width * height`.
    #[error("mask buffer length mismatch: expected {expected} cells, got {actual}")]
    BufferLengthMismatch { expected: usize, actual: usize },

    /// Mask buffer contained a byte other than `0` or `1`.
    #[error("binary mask values must be 0 or 1, got {value}")]
    InvalidMaskValue { value: u8 },

    /// Image crop rectangle extends outside the source image.
    #[error("crop rectangle exceeds image bounds {width}x{height}")]
    CropOutOfBounds { width: u32, height: u32 },

    /// Requested `(x, y)` lies outside `0 <= x < width` and `0 <= y < height`.
    #[error("coordinates ({x}, {y}) are outside mask bounds {width}x{height}")]
    OutOfBounds {
        x: u32,
        y: u32,
        width: u32,
        height: u32,
    },

    /// ASCII mask representation (`#` / `.`) is empty, ragged, or contains unknown characters.
    #[error("invalid ASCII binary mask: {0}")]
    InvalidAsciiMask(String),

    /// `MaskFilter` radius lies outside the supported `min..=max` range.
    #[error("mask filter radius must be in {min}..={max}, got {radius}")]
    InvalidFilterRadius { radius: u32, min: u32, max: u32 },

    /// Two masks compared cell by cell have different dimensions.
    #[error(
        "mask dimensions differ: {expected_width}x{expected_height} vs {actual_width}x{actual_height}"
    )]
    MaskDimensionMismatch {
        expected_width: u32,
        expected_height: u32,
        actual_width: u32,
        actual_height: u32,
    },

    /// Long-running computation was interrupted via cancellation token (`AtomicBool`).
    #[error("analysis cancelled")]
    Cancelled,
}
