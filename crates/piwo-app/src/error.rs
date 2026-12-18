//! User-facing application errors formatted in Polish for GUI and CLI presentation.

use piwo_analysis::AnalysisError;
use piwo_domain::{DomainError, LayerKind, ObjectType};
use piwo_io::{IoError, LevelMapFileError, MalformedKind, MapLibraryIndexError};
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

    /// A `LevelMap` file could not be read from disk.
    #[error("Nie udało się odczytać pliku „{path}”: {reason}")]
    MapFileRead { path: String, reason: String },

    /// A `LevelMap` file could not be written to disk.
    #[error("Nie udało się zapisać pliku „{path}”: {reason}")]
    MapFileWrite { path: String, reason: String },

    /// The file is not JSON or does not have the structure of a `LevelMap` document.
    #[error("Plik jest uszkodzony albo nie jest dokumentem Level Map: {reason}.")]
    CorruptMapFile { reason: String },

    /// The file declares a format version this build cannot read.
    #[error(
        "Nieobsługiwana wersja formatu pliku Level Map: {found} (obsługiwana wersja: {supported})."
    )]
    UnsupportedMapFileVersion { found: String, supported: u32 },

    /// The file content breaks a `LevelMap` rule, e.g. an element outside `Dimensions`.
    #[error("Plik zawiera niepoprawną mapę: {reason}")]
    InvalidMapFile { reason: String },

    /// Underlying domain validation error.
    #[error("Błąd walidacji modelu: {0}")]
    Domain(DomainError),

    /// Underlying geometry analysis error.
    #[error("Błąd analizy geometrii: {0}")]
    Analysis(#[from] AnalysisError),

    /// Underlying file or serialization error.
    #[error("Błąd operacji wejścia/wyjścia: {0}")]
    Io(#[from] IoError),

    /// The `MapLibrary` index could not be read.
    #[error("Nie udało się wczytać biblioteki map „{path}”: {reason}")]
    MapLibraryRead { path: String, reason: String },

    /// The `MapLibrary` index could not be written.
    #[error("Nie udało się zapisać biblioteki map „{path}”: {reason}")]
    MapLibraryWrite { path: String, reason: String },

    /// The `MapLibrary` index file is damaged or has an unsupported version.
    #[error("Plik biblioteki map jest uszkodzony: {reason}")]
    CorruptMapLibrary { reason: String },
}

impl From<MapLibraryIndexError> for AppError {
    fn from(err: MapLibraryIndexError) -> Self {
        match err {
            MapLibraryIndexError::Read { path, source } => Self::MapLibraryRead {
                path: path.display().to_string(),
                reason: source.to_string(),
            },
            MapLibraryIndexError::Write { path, source } => Self::MapLibraryWrite {
                path: path.display().to_string(),
                reason: source.to_string(),
            },
            MapLibraryIndexError::Corrupt(reason) => Self::CorruptMapLibrary { reason },
            MapLibraryIndexError::UnsupportedVersion { found, supported } => {
                Self::CorruptMapLibrary {
                    reason: format!("nieobsługiwana wersja {found} (obsługiwana: {supported})"),
                }
            }
        }
    }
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
            (
                Self::MapFileRead {
                    path: p1,
                    reason: r1,
                },
                Self::MapFileRead {
                    path: p2,
                    reason: r2,
                },
            )
            | (
                Self::MapFileWrite {
                    path: p1,
                    reason: r1,
                },
                Self::MapFileWrite {
                    path: p2,
                    reason: r2,
                },
            ) => p1 == p2 && r1 == r2,
            (Self::CorruptMapFile { reason: a }, Self::CorruptMapFile { reason: b })
            | (Self::InvalidMapFile { reason: a }, Self::InvalidMapFile { reason: b }) => a == b,
            (
                Self::UnsupportedMapFileVersion {
                    found: f1,
                    supported: s1,
                },
                Self::UnsupportedMapFileVersion {
                    found: f2,
                    supported: s2,
                },
            ) => f1 == f2 && s1 == s2,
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

impl From<LevelMapFileError> for AppError {
    fn from(err: LevelMapFileError) -> Self {
        match err {
            LevelMapFileError::Read { path, source } => Self::MapFileRead {
                path: path.display().to_string(),
                reason: source.to_string(),
            },
            LevelMapFileError::Write { path, source } => Self::MapFileWrite {
                path: path.display().to_string(),
                reason: source.to_string(),
            },
            // `save_level_map` reports this case as `Write` with the path; only direct
            // `level_map_to_json` callers can get here.
            LevelMapFileError::Serialize(source) => Self::MapFileWrite {
                path: "—".to_owned(),
                reason: source.to_string(),
            },
            LevelMapFileError::Malformed {
                kind,
                line,
                column,
                detail,
            } => Self::CorruptMapFile {
                reason: malformed_reason(kind, line, column, &detail),
            },
            LevelMapFileError::MissingFormatVersion => Self::CorruptMapFile {
                reason: "brak pola format_version".to_owned(),
            },
            LevelMapFileError::UnsupportedVersion { found, supported } => {
                Self::UnsupportedMapFileVersion { found, supported }
            }
            LevelMapFileError::ElementOutOfBounds {
                layer,
                x,
                y,
                width,
                height,
            } => Self::InvalidMapFile {
                reason: format!(
                    "element na warstwie „{layer}” w komórce ({x}, {y}) leży poza wymiarami mapy ({width} × {height})."
                ),
            },
            LevelMapFileError::Invalid(domain) => Self::InvalidMapFile {
                reason: map_file_rule_reason(domain),
            },
        }
    }
}

/// Polish description of a file text that could not be parsed, with its position.
fn malformed_reason(kind: MalformedKind, line: usize, column: usize, detail: &str) -> String {
    let position = format!("wiersz {line}, kolumna {column}");
    match kind {
        MalformedKind::Syntax => format!("błąd składni JSON ({position})"),
        MalformedKind::UnexpectedEnd => {
            format!("plik urywa się przed końcem dokumentu ({position})")
        }
        MalformedKind::Structure => {
            format!("niezgodna struktura danych ({position}; {detail})")
        }
    }
}

/// Polish description of a `LevelMap` rule broken by stored file content.
fn map_file_rule_reason(err: DomainError) -> String {
    match err {
        DomainError::NoLayers => "mapa nie ma żadnej warstwy.".to_owned(),
        DomainError::DuplicateLayerId(_) => "dwie warstwy mają ten sam identyfikator.".to_owned(),
        DomainError::DuplicateCell { x, y } => {
            format!("komórka ({x}, {y}) występuje dwa razy na jednej warstwie.")
        }
        DomainError::LayerNotFound(_) => "wskazana aktywna warstwa nie istnieje.".to_owned(),
        DomainError::IncompatibleLayerKind { expected } => format!(
            "warstwa {} zawiera element innego rodzaju.",
            layer_kind_label(expected)
        ),
        DomainError::CellOccupied { x, y } => {
            format!("dwa markery zajmują komórkę ({x}, {y}).")
        }
        other => AppError::from(other).to_string(),
    }
}
