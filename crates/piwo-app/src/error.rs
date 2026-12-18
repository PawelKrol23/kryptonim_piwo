//! User-facing application errors formatted in Polish for GUI and CLI presentation.

use piwo_analysis::AnalysisError;
use piwo_domain::{DomainError, LayerKind, ObjectType};
use piwo_io::IoError;
use thiserror::Error;

use crate::labels::{layer_kind_label, object_type_label};

/// Errors returned by `piwo-app` use cases, with Polish user-facing descriptions.
#[derive(Debug, Error)]
pub enum AppError {
    /// Width or height text field could not be parsed as an integer.
    #[error("Szerokość i wysokość muszą być poprawnymi liczbami całkowitymi.")]
    InvalidDimensionFormat,

    /// Selection coordinate or size field could not be parsed as an integer.
    #[error("Współrzędne i wymiary zaznaczenia (Selection) muszą być liczbami całkowitymi.")]
    InvalidSelectionFormat,

    /// Rectangular `Selection` extends outside `LevelMap` `Dimensions`.
    #[error(
        "Zaznaczenie (x={x}, y={y}, {width} × {height}) wykracza poza wymiary mapy ({map_width} × {map_height})."
    )]
    SelectionOutOfBounds {
        x: i64,
        y: i64,
        width: u32,
        height: u32,
        map_width: u32,
        map_height: u32,
    },

    /// Width or height is zero or negative.
    #[error("Wymiary mapy muszą być dodatnie (większe od zera), podano: {width} × {height}.")]
    NonPositiveDimensions { width: i64, height: i64 },

    /// Width or height exceeds `MAX_DIMENSION`.
    #[error("Wymiary mapy przekraczają maksymalny obsługiwany rozmiar {max} × {max}.")]
    DimensionsTooLarge { max: u32 },

    /// Document or layer name is empty.
    #[error("Nazwa nie może być pusta.")]
    EmptyName,

    /// Edited cell lies outside `LevelMap` `Dimensions`, e.g. a click outside the document.
    #[error("Komórka ({x}, {y}) leży poza wymiarami mapy ({width} × {height}).")]
    CellOutOfBounds {
        x: i64,
        y: i64,
        width: u32,
        height: u32,
    },

    /// Element category does not match the `LayerKind` of the target `Layer`.
    #[error(
        "Warstwa {} nie przyjmuje tego rodzaju elementu. Wybierz inną aktywną warstwę.",
        layer_kind_label(*.layer_kind)
    )]
    IncompatibleLayerKind { layer_kind: LayerKind },

    /// Marker target cell holds terrain (contract 10).
    #[error("Komórka ({x}, {y}) jest zajęta przez teren.")]
    OccupiedByTerrain { x: u32, y: u32 },

    /// Target cell already holds another `GameplayObject`.
    #[error("Komórka ({x}, {y}) jest zajęta przez inny obiekt.")]
    CellOccupied { x: u32, y: u32 },

    /// A second `Start`, `Exit` or `Key` would be placed (contract 10).
    #[error(
        "Na mapie jest już marker {}; może być tylko jeden.",
        object_type_label(*.0)
    )]
    DuplicateMarker(ObjectType),

    /// Operation attempted when no `LevelMap` is open.
    #[error("Brak otwartego dokumentu Level Map.")]
    NoOpenDocument,

    /// Unknown method name passed in CLI or configuration.
    #[error("Nieznana metoda analizy: „{0}”.")]
    UnknownAnalysisMethod(String),

    /// `Preprocessing` filter specification is not `kind[:radius]` with a known kind.
    #[error(
        "Nieprawidłowy filtr Preprocessing „{0}”. Użyj postaci rodzaj[:promień], np. median:1 (rodzaje: median, opening, closing)."
    )]
    InvalidMaskFilter(String),

    /// `Preprocessing` filter radius lies outside the supported range.
    #[error(
        "Promień filtra Preprocessing musi mieścić się w zakresie {min}–{max}, podano {radius}."
    )]
    MaskFilterRadiusOutOfRange { radius: u32, min: u32, max: u32 },

    /// Underlying domain validation error.
    #[error("Błąd walidacji modelu: {0}")]
    Domain(DomainError),

    /// Underlying geometry analysis error.
    #[error("Błąd analizy geometrii: {0}")]
    Analysis(#[from] AnalysisError),

    /// Underlying file or serialization error.
    #[error("Błąd operacji wejścia/wyjścia: {0}")]
    Io(#[from] IoError),
}

impl PartialEq for AppError {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::InvalidDimensionFormat, Self::InvalidDimensionFormat)
            | (Self::InvalidSelectionFormat, Self::InvalidSelectionFormat)
            | (Self::EmptyName, Self::EmptyName)
            | (Self::NoOpenDocument, Self::NoOpenDocument) => true,
            (
                Self::SelectionOutOfBounds {
                    x: x1,
                    y: y1,
                    width: w1,
                    height: h1,
                    map_width: mw1,
                    map_height: mh1,
                },
                Self::SelectionOutOfBounds {
                    x: x2,
                    y: y2,
                    width: w2,
                    height: h2,
                    map_width: mw2,
                    map_height: mh2,
                },
            ) => x1 == x2 && y1 == y2 && w1 == w2 && h1 == h2 && mw1 == mw2 && mh1 == mh2,
            (
                Self::NonPositiveDimensions {
                    width: w1,
                    height: h1,
                },
                Self::NonPositiveDimensions {
                    width: w2,
                    height: h2,
                },
            ) => w1 == w2 && h1 == h2,
            (Self::DimensionsTooLarge { max: m1 }, Self::DimensionsTooLarge { max: m2 }) => {
                m1 == m2
            }
            (
                Self::CellOutOfBounds {
                    x: x1,
                    y: y1,
                    width: w1,
                    height: h1,
                },
                Self::CellOutOfBounds {
                    x: x2,
                    y: y2,
                    width: w2,
                    height: h2,
                },
            ) => x1 == x2 && y1 == y2 && w1 == w2 && h1 == h2,
            (
                Self::IncompatibleLayerKind { layer_kind: k1 },
                Self::IncompatibleLayerKind { layer_kind: k2 },
            ) => k1 == k2,
            (
                Self::OccupiedByTerrain { x: x1, y: y1 },
                Self::OccupiedByTerrain { x: x2, y: y2 },
            )
            | (Self::CellOccupied { x: x1, y: y1 }, Self::CellOccupied { x: x2, y: y2 }) => {
                x1 == x2 && y1 == y2
            }
            (Self::DuplicateMarker(a), Self::DuplicateMarker(b)) => a == b,
            (Self::UnknownAnalysisMethod(a), Self::UnknownAnalysisMethod(b))
            | (Self::InvalidMaskFilter(a), Self::InvalidMaskFilter(b)) => a == b,
            (
                Self::MaskFilterRadiusOutOfRange {
                    radius: r1,
                    min: min1,
                    max: max1,
                },
                Self::MaskFilterRadiusOutOfRange {
                    radius: r2,
                    min: min2,
                    max: max2,
                },
            ) => r1 == r2 && min1 == min2 && max1 == max2,
            (Self::Domain(a), Self::Domain(b)) => a == b,
            (Self::Analysis(a), Self::Analysis(b)) => a == b,
            (Self::Io(a), Self::Io(b)) => a.to_string() == b.to_string(),
            _ => false,
        }
    }
}

impl Eq for AppError {}

impl From<DomainError> for AppError {
    fn from(err: DomainError) -> Self {
        match err {
            DomainError::NonPositiveDimensions { width, height } => {
                Self::NonPositiveDimensions { width, height }
            }
            DomainError::DimensionsTooLarge { max, .. } => Self::DimensionsTooLarge { max },
            DomainError::EmptyName => Self::EmptyName,
            DomainError::SelectionOutOfBounds {
                x,
                y,
                width,
                height,
                map_width,
                map_height,
            } => Self::SelectionOutOfBounds {
                x,
                y,
                width,
                height,
                map_width,
                map_height,
            },
            DomainError::OutOfBounds {
                x,
                y,
                width,
                height,
            } => Self::CellOutOfBounds {
                x: i64::from(x),
                y: i64::from(y),
                width,
                height,
            },
            DomainError::IncompatibleLayerKind { expected } => Self::IncompatibleLayerKind {
                layer_kind: expected,
            },
            DomainError::OccupiedByTerrain { x, y } => Self::OccupiedByTerrain { x, y },
            DomainError::CellOccupied { x, y } => Self::CellOccupied { x, y },
            DomainError::DuplicateMarker(object_type) => Self::DuplicateMarker(object_type),
            other => Self::Domain(other),
        }
    }
}
