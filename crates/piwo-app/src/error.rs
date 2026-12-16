//! User-facing application errors formatted in Polish for GUI and CLI presentation.

use piwo_domain::DomainError;
use thiserror::Error;

/// Errors returned by `piwo-app` use cases, with Polish user-facing descriptions.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AppError {
    /// Width or height text field could not be parsed as an integer.
    #[error("Szerokość i wysokość muszą być poprawnymi liczbami całkowitymi.")]
    InvalidDimensionFormat,

    /// Width or height is zero or negative.
    #[error("Wymiary mapy muszą być dodatnie (większe od zera), podano: {width} × {height}.")]
    NonPositiveDimensions { width: i64, height: i64 },

    /// Width or height exceeds `MAX_DIMENSION`.
    #[error("Wymiary mapy przekraczają maksymalny obsługiwany rozmiar {max} × {max}.")]
    DimensionsTooLarge { max: u32 },

    /// Document or layer name is empty.
    #[error("Nazwa nie może być pusta.")]
    EmptyName,

    /// Operation attempted when no `LevelMap` is open.
    #[error("Brak otwartego dokumentu Level Map.")]
    NoOpenDocument,

    /// Underlying domain validation error.
    #[error("Błąd walidacji modelu: {0}")]
    Domain(DomainError),
}

impl From<DomainError> for AppError {
    fn from(err: DomainError) -> Self {
        match err {
            DomainError::NonPositiveDimensions { width, height } => {
                Self::NonPositiveDimensions { width, height }
            }
            DomainError::DimensionsTooLarge { max, .. } => Self::DimensionsTooLarge { max },
            DomainError::EmptyName => Self::EmptyName,
            other => Self::Domain(other),
        }
    }
}
