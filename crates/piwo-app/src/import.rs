//! Importing an RGB image into a `Structure` (`PIWO01`).
//!
//! Flow: [`load_image`], then [`preview_mask`] (preview before confirmation), then
//! [`structure_from_mask`] with an explicit scale and anchor point. Conventions:
//! `docs/algorithms/segmentation.md`.

use std::path::Path;

use piwo_analysis::{
    AnalysisError, BinaryMask, CoordinateTransform, ImagePreprocessingSettings, RgbImage,
    SegmentationSettings, preprocess_image, segment,
};
use piwo_domain::{
    DomainError, LayerKind, PlacedElement, Position, Structure, StructureElement, TerrainElement,
    TerrainType,
};
use piwo_io::ImageImportError;
use thiserror::Error;

/// Import errors with Polish messages ready to show to the user.
#[derive(Debug, Error)]
pub enum ImportError {
    /// The image file could not be read.
    #[error("Nie udało się odczytać pliku obrazu: {0}")]
    FileRead(std::io::Error),

    /// The file is not a valid PNG or JPEG image.
    #[error("Plik nie jest poprawnym obrazem PNG ani JPEG ({0}).")]
    NotAnImage(String),

    /// The decoded image has invalid dimensions.
    #[error("Obraz ma niepoprawne wymiary.")]
    InvalidImage(AnalysisError),

    /// The selected image fragment is empty or extends outside the image.
    #[error("Zaznaczony fragment musi mieć dodatnie wymiary i mieścić się w obrazie.")]
    InvalidSelection(AnalysisError),

    /// Pixels per cell must be at least `1`.
    #[error("Skala (liczba pikseli na komórkę) musi być dodatnia.")]
    InvalidScale,

    /// The anchor pixel lies outside the mask.
    #[error("Punkt zakotwiczenia ({x}, {y}) leży poza maską {width} × {height}.")]
    AnchorOutOfBounds {
        x: u32,
        y: u32,
        width: u32,
        height: u32,
    },

    /// `Segmentation` found no foreground, or no cell reached the half-pixel rule.
    #[error("Segmentacja nie znalazła żadnej struktury w zaznaczonym fragmencie.")]
    EmptyMask,

    /// Local positions do not fit in the `Structure` coordinate range.
    #[error("Wynik jest zbyt duży, aby zapisać go jako strukturę.")]
    TooLarge,

    /// The `Structure` failed domain validation.
    #[error("Nie udało się utworzyć struktury: {0}")]
    Structure(DomainError),
}

impl From<ImageImportError> for ImportError {
    fn from(err: ImageImportError) -> Self {
        match err {
            ImageImportError::Io(source) => Self::FileRead(source),
            ImageImportError::Decode(detail) => Self::NotAnImage(detail),
            ImageImportError::InvalidImage(source) => Self::InvalidImage(source),
        }
    }
}

/// Rectangle in image pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageSelection {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// Preview settings: image `Preprocessing` and `Segmentation`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ImportSettings {
    pub preprocessing: ImagePreprocessingSettings,
    pub segmentation: SegmentationSettings,
}

/// Explicit pixel-to-cell mapping and anchor point (contract 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StructureParams {
    /// Mask pixels per cell (`>= 1`).
    pub scale: u32,
    /// Anchor point in mask pixels; its cell gets local position `(0, 0)`.
    pub anchor: (u32, u32),
    /// `TerrainType` of the created elements.
    pub terrain_type: TerrainType,
}

/// Reads an image file (PNG/JPEG) into RGB8.
pub fn load_image(path: &Path) -> Result<RgbImage, ImportError> {
    Ok(piwo_io::read_image(path)?)
}

/// Mask preview: image `Preprocessing` and `Segmentation` of the selected fragment (`None`
/// means the whole image). The mask records the fragment offset in the image.
pub fn preview_mask(
    image: &RgbImage,
    selection: Option<ImageSelection>,
    settings: &ImportSettings,
) -> Result<BinaryMask, ImportError> {
    let (part, offset) = match selection {
        None => (image.clone(), (0, 0)),
        Some(s) => (
            image
                .crop(s.x, s.y, s.width, s.height)
                .map_err(ImportError::InvalidSelection)?,
            (s.x, s.y),
        ),
    };
    let gray = preprocess_image(&part, &settings.preprocessing);
    let mask = segment(&gray, &settings.segmentation);
    let transform =
        CoordinateTransform::new(offset.0, offset.1, 1).map_err(ImportError::InvalidSelection)?;
    Ok(mask.with_transform(transform))
}

/// Creates a `Structure` from a mask.
///
/// The cell grid starts at the top-left corner of the mask. A cell is occupied when at least
/// half of its pixels (counting only pixels inside the mask) have value `1`. Local positions
/// are relative to the cell containing the anchor point.
pub fn structure_from_mask(
    mask: &BinaryMask,
    params: &StructureParams,
) -> Result<Structure, ImportError> {
    if params.scale == 0 {
        return Err(ImportError::InvalidScale);
    }
    let (width, height) = (mask.width(), mask.height());
    let (ax, ay) = params.anchor;
    if ax >= width || ay >= height {
        return Err(ImportError::AnchorOutOfBounds {
            x: ax,
            y: ay,
            width,
            height,
        });
    }
    if mask.is_empty_foreground() {
        return Err(ImportError::EmptyMask);
    }

    let scale = params.scale;
    let anchor_cell = (ax / scale, ay / scale);
    let cells_x = width.div_ceil(scale);
    let cells_y = height.div_ceil(scale);
    let mut elements = Vec::new();
    for cy in 0..cells_y {
        for cx in 0..cells_x {
            let (x0, y0) = (cx * scale, cy * scale);
            let (x1, y1) = (
                x0.saturating_add(scale).min(width),
                y0.saturating_add(scale).min(height),
            );
            let total = u64::from(x1 - x0) * u64::from(y1 - y0);
            let mut ones = 0u64;
            for y in y0..y1 {
                for x in x0..x1 {
                    if mask.get(x, y) == Ok(1) {
                        ones += 1;
                    }
                }
            }
            if ones * 2 >= total {
                let local_x = i32::try_from(i64::from(cx) - i64::from(anchor_cell.0))
                    .map_err(|_| ImportError::TooLarge)?;
                let local_y = i32::try_from(i64::from(cy) - i64::from(anchor_cell.1))
                    .map_err(|_| ImportError::TooLarge)?;
                elements.push(StructureElement {
                    offset: Position::new(local_x, local_y),
                    layer_kind: LayerKind::Terrain,
                    element: PlacedElement::Terrain(TerrainElement::of(params.terrain_type)),
                });
            }
        }
    }
    if elements.is_empty() {
        return Err(ImportError::EmptyMask);
    }
    Structure::new(elements).map_err(ImportError::Structure)
}

#[cfg(test)]
mod tests {
    use piwo_analysis::mask_from_ascii;

    use super::*;

    fn mask(ascii: &str) -> BinaryMask {
        mask_from_ascii(ascii).unwrap()
    }

    fn params(scale: u32, anchor: (u32, u32)) -> StructureParams {
        StructureParams {
            scale,
            anchor,
            terrain_type: TerrainType::Rock,
        }
    }

    fn offsets(s: &Structure) -> Vec<(i32, i32)> {
        s.elements()
            .iter()
            .map(|e| (e.offset.x, e.offset.y))
            .collect()
    }

    fn rgb_from_gray(values: &[u8], width: u32, height: u32) -> RgbImage {
        let data = values.iter().flat_map(|&v| [v, v, v]).collect();
        RgbImage::new(width, height, data).unwrap()
    }

    #[test]
    fn structure_uses_scale_one_and_anchor_offsets() {
        let s = structure_from_mask(&mask("##\n.#"), &params(1, (1, 1))).unwrap();
        assert_eq!(offsets(&s), vec![(-1, -1), (0, -1), (0, 0)]);
        assert!(s.elements().iter().all(|e| {
            e.element == PlacedElement::Terrain(TerrainElement::of(TerrainType::Rock))
        }));
    }

    #[test]
    fn scale_groups_pixels_into_cells_with_half_rule() {
        let s = structure_from_mask(&mask("##..\n##.#"), &params(2, (0, 0))).unwrap();
        assert_eq!(offsets(&s), vec![(0, 0)]);

        let half = structure_from_mask(&mask("#.\n#."), &params(2, (0, 0))).unwrap();
        assert_eq!(offsets(&half), vec![(0, 0)]);
    }

    #[test]
    fn partial_edge_block_counts_only_pixels_inside_mask() {
        let s = structure_from_mask(&mask("..#"), &params(2, (0, 0))).unwrap();
        assert_eq!(offsets(&s), vec![(1, 0)]);
    }

    #[test]
    fn anchor_cell_is_derived_from_pixel_and_scale() {
        let s = structure_from_mask(&mask("####\n####"), &params(2, (3, 1))).unwrap();
        assert_eq!(offsets(&s), vec![(-1, 0), (0, 0)]);
    }

    #[test]
    fn invalid_parameters_give_clear_errors() {
        let m = mask("#.\n..");
        assert!(matches!(
            structure_from_mask(&m, &params(0, (0, 0))),
            Err(ImportError::InvalidScale)
        ));
        assert!(matches!(
            structure_from_mask(&m, &params(1, (2, 0))),
            Err(ImportError::AnchorOutOfBounds {
                x: 2,
                y: 0,
                width: 2,
                height: 2
            })
        ));
    }

    #[test]
    fn empty_mask_and_mask_empty_after_downsampling_are_rejected() {
        assert!(matches!(
            structure_from_mask(&mask("..\n.."), &params(1, (0, 0))),
            Err(ImportError::EmptyMask)
        ));
        assert!(matches!(
            structure_from_mask(&mask("#...\n...."), &params(4, (0, 0))),
            Err(ImportError::EmptyMask)
        ));
    }

    #[test]
    fn preview_segments_whole_image_and_selection_with_offset() {
        let img = rgb_from_gray(&[255, 0, 255], 3, 1);
        let settings = ImportSettings::default();
        let whole = preview_mask(&img, None, &settings).unwrap();
        assert_eq!(whole.to_ascii(), ".#.");
        assert_eq!(whole.transform().offset_x(), 0);

        let sel = ImageSelection {
            x: 1,
            y: 0,
            width: 2,
            height: 1,
        };
        let part = preview_mask(&img, Some(sel), &settings).unwrap();
        assert_eq!(part.to_ascii(), "#.");
        assert_eq!(part.transform().offset_x(), 1);
    }

    #[test]
    fn preview_rejects_selection_outside_image() {
        let img = rgb_from_gray(&[0; 4], 2, 2);
        let sel = ImageSelection {
            x: 1,
            y: 1,
            width: 2,
            height: 2,
        };
        assert!(matches!(
            preview_mask(&img, Some(sel), &ImportSettings::default()),
            Err(ImportError::InvalidSelection(_))
        ));
    }

    #[test]
    fn uniform_image_gives_empty_mask_error_when_creating_structure() {
        let img = rgb_from_gray(&[200; 9], 3, 3);
        let mask = preview_mask(&img, None, &ImportSettings::default()).unwrap();
        let err = structure_from_mask(&mask, &params(1, (0, 0))).unwrap_err();
        assert!(matches!(err, ImportError::EmptyMask));
        assert!(err.to_string().contains("nie znalazła"));
    }

    #[test]
    fn invalid_and_missing_files_give_readable_errors() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("notes.png");
        std::fs::write(&path, "not an image").unwrap();
        let err = load_image(&path).unwrap_err();
        assert!(matches!(err, ImportError::NotAnImage(_)));
        assert!(
            err.to_string()
                .starts_with("Plik nie jest poprawnym obrazem PNG")
        );

        let missing = load_image(&dir.path().join("missing.png")).unwrap_err();
        assert!(matches!(missing, ImportError::FileRead(_)));
    }
}
