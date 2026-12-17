//! Import obrazu RGB do **Structure** (PIWO01).
//!
//! Przepływ: [`load_image`] → [`preview_mask`] (podgląd przed potwierdzeniem) →
//! [`structure_from_mask`] z jawną skalą i punktem zakotwiczenia. Konwencje:
//! `docs/algorithms/segmentation.md`.

use std::path::Path;

use piwo_analysis::{
    AnalysisError, BinaryMask, MaskTransform, PreprocessingSettings, RgbImage,
    SegmentationSettings, preprocess, segment,
};
use piwo_domain::{
    LayerKind, PlacedElement, Position, Structure, StructureElement, StructureError,
    TerrainElement, TerrainType,
};
use piwo_io::ImageImportError;
use thiserror::Error;

/// Błąd importu; komunikaty są gotowe do pokazania użytkownikowi.
#[derive(Debug, Error)]
pub enum ImportError {
    #[error(transparent)]
    Load(#[from] ImageImportError),
    #[error("zaznaczony fragment jest niepoprawny: {0}")]
    InvalidSelection(AnalysisError),
    #[error("skala (liczba pikseli na komórkę) musi być dodatnia")]
    InvalidScale,
    #[error("punkt zakotwiczenia ({x}, {y}) leży poza maską {width}×{height}")]
    AnchorOutOfBounds {
        x: u32,
        y: u32,
        width: u32,
        height: u32,
    },
    #[error("segmentacja nie znalazła żadnej struktury w zaznaczonym fragmencie")]
    EmptyMask,
    #[error("wynik jest zbyt duży, aby go zapisać jako strukturę")]
    TooLarge,
    #[error(transparent)]
    Structure(#[from] StructureError),
}

/// Prostokąt w pikselach obrazu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageSelection {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// Ustawienia podglądu: **Preprocessing** i **Segmentation**.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ImportSettings {
    pub preprocessing: PreprocessingSettings,
    pub segmentation: SegmentationSettings,
}

/// Jawne odwzorowanie piksel → komórka oraz punkt zakotwiczenia.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StructureParams {
    /// Liczba pikseli maski na jedną komórkę (>= 1).
    pub scale: u32,
    /// Punkt zakotwiczenia w pikselach maski; jego komórka ma pozycję lokalną (0, 0).
    pub anchor: (u32, u32),
    /// Rodzaj terenu tworzonych elementów.
    pub terrain_type: TerrainType,
}

/// Wczytuje obraz z pliku (PNG/JPEG) do RGB8.
pub fn load_image(path: &Path) -> Result<RgbImage, ImportError> {
    Ok(piwo_io::read_image(path)?)
}

/// Podgląd maski: **Preprocessing** i **Segmentation** wybranego fragmentu (`None` = cały
/// obraz). Maska zapamiętuje przesunięcie fragmentu w obrazie.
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
    let gray = preprocess(&part, &settings.preprocessing);
    let mask = segment(&gray, &settings.segmentation);
    let transform = MaskTransform {
        offset_x: i32::try_from(offset.0).map_err(|_| ImportError::TooLarge)?,
        offset_y: i32::try_from(offset.1).map_err(|_| ImportError::TooLarge)?,
        scale: 1,
    };
    Ok(mask.with_transform(transform))
}

/// Tworzy **Structure** z maski. Siatka komórek zaczyna się w lewym górnym rogu maski;
/// komórka jest zajęta, gdy co najmniej połowa jej pikseli (liczonych tylko w obrębie
/// maski) ma wartość 1. Pozycje lokalne liczone są względem komórki punktu zakotwiczenia.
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
    if mask.is_empty() {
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
            let (x1, y1) = ((x0 + scale).min(width), (y0 + scale).min(height));
            let total = u64::from(x1 - x0) * u64::from(y1 - y0);
            let mut ones = 0u64;
            for y in y0..y1 {
                for x in x0..x1 {
                    if mask.get(i64::from(x), i64::from(y)) {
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
                    element: PlacedElement::Terrain(TerrainElement {
                        terrain_type: params.terrain_type,
                    }),
                });
            }
        }
    }
    if elements.is_empty() {
        return Err(ImportError::EmptyMask);
    }
    Ok(Structure::new(elements)?)
}

#[cfg(test)]
mod tests {
    use piwo_analysis::testing::{mask_from_ascii, mask_to_ascii};

    use super::*;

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
        let s = structure_from_mask(&mask_from_ascii("##\n.#"), &params(1, (1, 1))).unwrap();
        assert_eq!(offsets(&s), vec![(-1, -1), (0, -1), (0, 0)]);
    }

    #[test]
    fn scale_groups_pixels_into_cells_with_half_rule() {
        let m = mask_from_ascii("##..\n##.#");
        let s = structure_from_mask(&m, &params(2, (0, 0))).unwrap();
        assert_eq!(offsets(&s), vec![(0, 0)]);

        let half = structure_from_mask(&mask_from_ascii("#.\n#."), &params(2, (0, 0))).unwrap();
        assert_eq!(offsets(&half), vec![(0, 0)]);
    }

    #[test]
    fn partial_edge_block_counts_only_pixels_inside_mask() {
        let s = structure_from_mask(&mask_from_ascii("..#"), &params(2, (0, 0))).unwrap();
        assert_eq!(offsets(&s), vec![(1, 0)]);
    }

    #[test]
    fn anchor_cell_is_derived_from_pixel_and_scale() {
        let s = structure_from_mask(&mask_from_ascii("####\n####"), &params(2, (3, 1))).unwrap();
        assert_eq!(offsets(&s), vec![(-1, 0), (0, 0)]);
    }

    #[test]
    fn invalid_parameters_give_clear_errors() {
        let m = mask_from_ascii("#.\n..");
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
            structure_from_mask(&mask_from_ascii("..\n.."), &params(1, (0, 0))),
            Err(ImportError::EmptyMask)
        ));
        assert!(matches!(
            structure_from_mask(&mask_from_ascii("#...\n...."), &params(4, (0, 0))),
            Err(ImportError::EmptyMask)
        ));
    }

    #[test]
    fn preview_segments_whole_image_and_selection_with_offset() {
        let img = rgb_from_gray(&[255, 0, 255], 3, 1);
        let settings = ImportSettings::default();
        let whole = preview_mask(&img, None, &settings).unwrap();
        assert_eq!(mask_to_ascii(&whole), ".#.");
        assert_eq!(whole.transform().offset_x, 0);

        let sel = ImageSelection {
            x: 1,
            y: 0,
            width: 2,
            height: 1,
        };
        let part = preview_mask(&img, Some(sel), &settings).unwrap();
        assert_eq!(mask_to_ascii(&part), "#.");
        assert_eq!(part.transform().offset_x, 1);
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
        assert!(matches!(
            structure_from_mask(&mask, &params(1, (0, 0))),
            Err(ImportError::EmptyMask)
        ));
    }

    #[test]
    fn invalid_file_gives_readable_error() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("notatki.png");
        std::fs::write(&path, "to nie jest obraz").unwrap();
        let err = load_image(&path).unwrap_err();
        assert!(matches!(
            err,
            ImportError::Load(ImageImportError::Decode(_))
        ));
        assert!(err.to_string().contains("PNG"));
    }
}
