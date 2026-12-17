//! Przypadki użycia aplikacji: konwersja Level Map do Binary Mask, worker analizy,
//! Map Library. Jedyny crate, z którego korzystają `piwo-gui` i `piwo-cli`.
//!
//! Typy domenowe potrzebne interfejsom są re-eksportowane, bo `piwo-gui` i `piwo-cli`
//! zależą wyłącznie od tego crate'a.

#![forbid(unsafe_code)]

mod editor;
mod import;

pub use editor::Editor;
pub use import::{
    ImageSelection, ImportError, ImportSettings, StructureParams, load_image, preview_mask,
    structure_from_mask,
};

pub use piwo_analysis::{
    BinaryMask, Foreground, PreprocessingSettings, RgbImage, SegmentationSettings, Threshold,
};
pub use piwo_domain::{
    Dimensions, DimensionsError, EditError, LayerId, LayerKind, LevelMap, MapChanged, ObjectType,
    PlacedElement, Position, Structure, TerrainType, Tool,
};
