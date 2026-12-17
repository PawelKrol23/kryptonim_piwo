//! Błędy algorytmów analizy.

use thiserror::Error;

/// Błąd walidacji wejścia algorytmów analizy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum AnalysisError {
    #[error("wymiary muszą być dodatnie (podano {width}×{height})")]
    EmptyDimensions { width: u32, height: u32 },
    #[error("bufor ma {actual} elementów, a wymiary {width}×{height} wymagają {expected}")]
    BufferSizeMismatch {
        width: u32,
        height: u32,
        expected: usize,
        actual: usize,
    },
    #[error("maska zawiera wartość {0}; dozwolone są tylko 0 i 1")]
    NotBinary(u8),
    #[error("wycinek wykracza poza obraz {width}×{height}")]
    CropOutOfBounds { width: u32, height: u32 },
    #[error("skala musi być dodatnia")]
    InvalidScale,
}
