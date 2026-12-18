//! Versioned JSON file format of a `LevelMap` (`PIWO13`).
//!
//! The format is described in `docs/format-pliku-level-map.md`. Writing is deterministic:
//! layers keep their stacking order and elements are listed in row-major order, so saving the
//! same `LevelMap` twice gives identical bytes. Reading parses and validates into a new
//! `LevelMap`; the caller replaces its document only after success.

use std::path::{Path, PathBuf};

use piwo_domain::{
    Dimensions, DomainError, GameplayObject, LayerContent, LayerId, LayerKind, LevelMap,
    LevelMapContent, ObjectType, PlacedElement, TerrainElement, Uuid,
};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Version written to the `format_version` field; the only version this build can read.
pub const LEVEL_MAP_FORMAT_VERSION: u32 = 1;

/// Errors returned when writing or reading a `LevelMap` file.
#[derive(Debug, Error)]
pub enum LevelMapFileError {
    /// The file could not be read.
    #[error("failed to read file '{path}': {source}")]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    /// The file could not be written.
    #[error("failed to write file '{path}': {source}")]
    Write {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    /// The `LevelMap` could not be turned into JSON.
    #[error("failed to serialize Level Map: {0}")]
    Serialize(#[source] serde_json::Error),

    /// The text is not JSON or does not match the structure of the declared format version.
    #[error("file is not a valid Level Map document at line {line}, column {column}: {detail}")]
    Malformed {
        kind: MalformedKind,
        line: usize,
        column: usize,
        detail: String,
    },

    /// The top-level `format_version` field is missing.
    #[error("file has no 'format_version' field")]
    MissingFormatVersion,

    /// The file declares a format version this build cannot read.
    #[error("unsupported format version {found}; supported version is {supported}")]
    UnsupportedVersion { found: String, supported: u32 },

    /// A stored element lies outside the declared `Dimensions` (no silent resize).
    #[error("element ({x}, {y}) on layer '{layer}' lies outside dimensions {width}x{height}")]
    ElementOutOfBounds {
        layer: String,
        x: i64,
        y: i64,
        width: u32,
        height: u32,
    },

    /// The content breaks a `LevelMap` rule, e.g. two `Start` markers.
    #[error("invalid Level Map content: {0}")]
    Invalid(#[from] DomainError),
}

/// Why the text of a `LevelMap` file could not be parsed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MalformedKind {
    /// The text is not valid JSON.
    Syntax,
    /// The text ends before the JSON document is complete.
    UnexpectedEnd,
    /// Valid JSON whose fields or values do not match the format.
    Structure,
}

/// Top-level fields read before the rest, to pick the format version.
#[derive(Deserialize)]
struct FileHeader {
    format_version: Option<serde_json::Value>,
}

#[derive(Serialize, Deserialize)]
struct LevelMapFileV1 {
    format_version: u32,
    id: Uuid,
    name: String,
    version: u64,
    dimensions: DimensionsV1,
    active_layer_id: LayerId,
    layers: Vec<LayerV1>,
}

/// Signed, so that zero or negative values reach domain validation instead of a parse error.
#[derive(Serialize, Deserialize)]
struct DimensionsV1 {
    width: i64,
    height: i64,
}

#[derive(Serialize, Deserialize)]
struct LayerV1 {
    id: LayerId,
    name: String,
    kind: LayerKindV1,
    order: u32,
    visible: bool,
    elements: Vec<ElementV1>,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum LayerKindV1 {
    Terrain,
    GameplayObject,
}

/// Signed coordinates, so that a negative position is reported as outside `Dimensions`.
#[derive(Serialize, Deserialize)]
#[serde(tag = "category", rename_all = "snake_case")]
enum ElementV1 {
    Terrain {
        x: i64,
        y: i64,
        terrain_type: String,
        variant: u16,
    },
    GameplayObject {
        x: i64,
        y: i64,
        object_type: ObjectTypeV1,
    },
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum ObjectTypeV1 {
    Start,
    Exit,
    Key,
    Enemy,
}

impl From<LayerKind> for LayerKindV1 {
    fn from(kind: LayerKind) -> Self {
        match kind {
            LayerKind::Terrain => Self::Terrain,
            LayerKind::GameplayObject => Self::GameplayObject,
        }
    }
}

impl From<LayerKindV1> for LayerKind {
    fn from(kind: LayerKindV1) -> Self {
        match kind {
            LayerKindV1::Terrain => Self::Terrain,
            LayerKindV1::GameplayObject => Self::GameplayObject,
        }
    }
}

impl From<ObjectType> for ObjectTypeV1 {
    fn from(object_type: ObjectType) -> Self {
        match object_type {
            ObjectType::Start => Self::Start,
            ObjectType::Exit => Self::Exit,
            ObjectType::Key => Self::Key,
            ObjectType::Enemy => Self::Enemy,
        }
    }
}

impl From<ObjectTypeV1> for ObjectType {
    fn from(object_type: ObjectTypeV1) -> Self {
        match object_type {
            ObjectTypeV1::Start => Self::Start,
            ObjectTypeV1::Exit => Self::Exit,
            ObjectTypeV1::Key => Self::Key,
            ObjectTypeV1::Enemy => Self::Enemy,
        }
    }
}

/// Serializes `map` into the current file format as pretty-printed JSON.
pub fn level_map_to_json(map: &LevelMap) -> Result<String, LevelMapFileError> {
    let dimensions = map.dimensions();
    let file = LevelMapFileV1 {
        format_version: LEVEL_MAP_FORMAT_VERSION,
        id: map.id(),
        name: map.name().to_owned(),
        version: map.version(),
        dimensions: DimensionsV1 {
            width: i64::from(dimensions.width()),
            height: i64::from(dimensions.height()),
        },
        active_layer_id: map.active_layer_id(),
        layers: map
            .layers()
            .iter()
            .map(|layer| LayerV1 {
                id: layer.id(),
                name: layer.name().to_owned(),
                kind: layer.kind().into(),
                order: layer.order(),
                visible: layer.is_visible(),
                elements: layer
                    .elements()
                    .map(|(x, y, element)| element_to_v1(x, y, element))
                    .collect(),
            })
            .collect(),
    };
    let mut json = serde_json::to_string_pretty(&file).map_err(LevelMapFileError::Serialize)?;
    json.push('\n');
    Ok(json)
}

/// Parses and validates file text into a new `LevelMap`.
///
/// The `format_version` field is checked first, so a file from a newer format is reported as
/// `UnsupportedVersion` even if the rest of its structure differs.
pub fn level_map_from_json(text: &str) -> Result<LevelMap, LevelMapFileError> {
    let header: FileHeader = serde_json::from_str(text).map_err(malformed)?;
    match header.format_version {
        None => return Err(LevelMapFileError::MissingFormatVersion),
        Some(serde_json::Value::Number(number))
            if number.as_u64() == Some(u64::from(LEVEL_MAP_FORMAT_VERSION)) => {}
        Some(other) => {
            return Err(LevelMapFileError::UnsupportedVersion {
                found: other.to_string(),
                supported: LEVEL_MAP_FORMAT_VERSION,
            });
        }
    }

    let file: LevelMapFileV1 = serde_json::from_str(text).map_err(malformed)?;
    let content = content_from_v1(file)?;
    Ok(LevelMap::restore(content)?)
}

/// Writes `map` to `path`; every failure is reported as `LevelMapFileError::Write` with the path.
///
/// The JSON goes to a temporary file next to `path` first and then replaces `path`, so a
/// failed write never leaves a half-written map under the target name.
pub fn save_level_map(map: &LevelMap, path: &Path) -> Result<(), LevelMapFileError> {
    let write_error = |source| LevelMapFileError::Write {
        path: path.to_path_buf(),
        source,
    };
    let json = match level_map_to_json(map) {
        Ok(json) => json,
        Err(LevelMapFileError::Serialize(source)) => {
            return Err(write_error(std::io::Error::other(source)));
        }
        Err(other) => return Err(other),
    };
    let temp_path = temporary_path(path);

    if let Err(source) = std::fs::write(&temp_path, json) {
        // Best effort: the write error is the one worth reporting.
        let _ = std::fs::remove_file(&temp_path);
        return Err(write_error(source));
    }
    std::fs::rename(&temp_path, path).map_err(|source| {
        let _ = std::fs::remove_file(&temp_path);
        write_error(source)
    })
}

/// Reads, parses and validates the `LevelMap` stored in `path`.
pub fn load_level_map(path: &Path) -> Result<LevelMap, LevelMapFileError> {
    let text = std::fs::read_to_string(path).map_err(|source| LevelMapFileError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    level_map_from_json(&text)
}

fn malformed(err: serde_json::Error) -> LevelMapFileError {
    let kind = match err.classify() {
        serde_json::error::Category::Eof => MalformedKind::UnexpectedEnd,
        serde_json::error::Category::Syntax | serde_json::error::Category::Io => {
            MalformedKind::Syntax
        }
        serde_json::error::Category::Data => MalformedKind::Structure,
    };
    LevelMapFileError::Malformed {
        kind,
        line: err.line(),
        column: err.column(),
        detail: err.to_string(),
    }
}

fn temporary_path(path: &Path) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".tmp");
    path.with_file_name(name)
}

fn element_to_v1(x: u32, y: u32, element: &PlacedElement) -> ElementV1 {
    let (x, y) = (i64::from(x), i64::from(y));
    match element {
        PlacedElement::Terrain(terrain) => ElementV1::Terrain {
            x,
            y,
            terrain_type: terrain.terrain_type_id.clone(),
            variant: terrain.variant,
        },
        PlacedElement::GameplayObject(object) => ElementV1::GameplayObject {
            x,
            y,
            object_type: object.object_type.into(),
        },
    }
}

fn content_from_v1(file: LevelMapFileV1) -> Result<LevelMapContent, LevelMapFileError> {
    let dimensions = Dimensions::try_from_signed(file.dimensions.width, file.dimensions.height)?;
    let layers = file
        .layers
        .into_iter()
        .map(|layer| layer_from_v1(layer, dimensions))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(LevelMapContent {
        id: file.id,
        name: file.name,
        dimensions,
        version: file.version,
        active_layer_id: file.active_layer_id,
        layers,
    })
}

fn layer_from_v1(
    layer: LayerV1,
    dimensions: Dimensions,
) -> Result<LayerContent, LevelMapFileError> {
    let mut elements = Vec::with_capacity(layer.elements.len());
    for element in layer.elements {
        let (x, y, placed) = match element {
            ElementV1::Terrain {
                x,
                y,
                terrain_type,
                variant,
            } => (
                x,
                y,
                PlacedElement::Terrain(TerrainElement {
                    terrain_type_id: terrain_type,
                    variant,
                }),
            ),
            ElementV1::GameplayObject { x, y, object_type } => (
                x,
                y,
                PlacedElement::GameplayObject(GameplayObject::new(object_type.into())),
            ),
        };
        let cell = u32::try_from(x)
            .ok()
            .zip(u32::try_from(y).ok())
            .filter(|&(cx, cy)| dimensions.contains(cx, cy));
        let Some((cx, cy)) = cell else {
            return Err(LevelMapFileError::ElementOutOfBounds {
                layer: layer.name,
                x,
                y,
                width: dimensions.width(),
                height: dimensions.height(),
            });
        };
        elements.push((cx, cy, placed));
    }
    Ok(LayerContent {
        id: layer.id,
        name: layer.name,
        kind: layer.kind.into(),
        order: layer.order,
        visible: layer.visible,
        elements,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn temporary_path_sits_next_to_target() {
        let path = Path::new("maps").join("level.json");
        assert_eq!(
            temporary_path(&path),
            Path::new("maps").join("level.json.tmp")
        );
    }

    #[test]
    fn format_version_is_checked_before_structure() {
        let err = level_map_from_json(r#"{"format_version": 2, "anything": true}"#).unwrap_err();
        assert!(matches!(
            err,
            LevelMapFileError::UnsupportedVersion { ref found, supported: 1 } if found == "2"
        ));

        let err = level_map_from_json(r#"{"format_version": "1"}"#).unwrap_err();
        assert!(matches!(
            err,
            LevelMapFileError::UnsupportedVersion { ref found, .. } if found == "\"1\""
        ));

        let err = level_map_from_json(r#"{"name": "bez wersji"}"#).unwrap_err();
        assert!(matches!(err, LevelMapFileError::MissingFormatVersion));
    }
}
